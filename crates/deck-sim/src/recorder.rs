use deck_core::{Change, Event, Layer, Note, PARTS, Part, STEP, Song, changed};
use std::collections::HashMap;
use std::sync::Arc;

const MOST_UNDOS: usize = 200;

#[derive(Default)]
struct Recording {
    /// Made by the first note, so that recording nothing adds nothing.
    layer: Option<usize>,
    /// The notes that are held, by part and note.
    held: HashMap<(u8, u8), Note>,
}

/// Keeps the song, and writes what is played into it.
pub struct Recorder {
    pub parts: [Part; PARTS],
    song: Arc<Song>,
    before: Vec<Arc<Song>>,
    recording: Option<Recording>,
    /// Songs the sound thread may still have. They are kept, so that it never frees one.
    lent: Vec<Arc<Song>>,
}

impl Recorder {
    pub fn new() -> Self {
        let mut recorder = Self {
            parts: deck_core::first_parts(),
            song: Arc::new(Song::default()),
            before: Vec::new(),
            recording: None,
            lent: Vec::new(),
        };
        recorder.lend();
        recorder
    }

    pub fn song(&self) -> Arc<Song> {
        Arc::clone(&self.song)
    }

    pub fn can_undo(&self) -> bool {
        !self.before.is_empty()
    }

    /// The song with the sounds as they are now.
    pub fn to_save(&self) -> Song {
        Song {
            parts: self.parts.to_vec(),
            ..Song::clone(&self.song)
        }
    }

    fn lend(&mut self) -> Arc<Song> {
        self.lent.retain(|song| Arc::strong_count(song) > 1);
        self.lent.push(self.song());
        self.song()
    }

    fn remember(&mut self) {
        if self.before.len() >= MOST_UNDOS {
            self.before.remove(0);
        }
        self.before.push(self.song());
    }

    pub fn edit(&mut self, change: Change) -> Arc<Song> {
        if !matches!(change, Change::Tempo { .. }) {
            self.remember();
        }
        self.song = Arc::new(Song::clone(&self.song).changed(change));
        self.new_layer();
        self.lend()
    }

    pub fn undo(&mut self) -> Arc<Song> {
        if let Some(song) = self.before.pop() {
            let tempo = self.song.tempo;
            self.song = Arc::new(Song {
                tempo,
                ..Song::clone(&song)
            });
        }
        self.new_layer();
        self.lend()
    }

    pub fn open(&mut self, song: Song) -> Arc<Song> {
        self.recording = None;
        self.before.clear();
        if let Ok(parts) = song.parts.as_slice().try_into() {
            self.parts = parts;
        }
        self.song = Arc::new(song);
        self.lend()
    }

    /// Makes the next note begin another layer when the one that was recorded into is gone.
    fn new_layer(&mut self) {
        if let Some(recording) = &mut self.recording
            && recording
                .layer
                .is_some_and(|at| at >= self.song.layers.len())
        {
            recording.layer = None;
        }
    }

    pub fn start(&mut self) {
        self.recording = Some(Recording::default());
    }

    /// Ends the recording, with the notes that are still held.
    pub fn finish(&mut self, now: Option<i64>) -> Option<Arc<Song>> {
        let held: Vec<Note> = self.recording.as_ref()?.held.values().copied().collect();
        let mut added = false;
        if let Some(now) = now {
            for note in held {
                added |= self.add(note, now);
            }
        }
        self.recording = None;
        added.then(|| self.lend())
    }

    /// Follows what is played by hand. Gives the song back when a note was added to it.
    pub fn hear(&mut self, at: Option<i64>, event: Event) -> Option<Arc<Song>> {
        self.parts = changed(self.parts, event);
        let recording = self.recording.as_mut()?;
        let at = at?;
        match event {
            Event::NoteOn {
                part,
                note,
                velocity,
            } => {
                // A first note is often a little early.
                let voice = *self.parts.get(usize::from(part))?;
                let at = if at >= -STEP / 2 {
                    at.max(0)
                } else {
                    return None;
                };
                let before = recording.held.insert(
                    (part, note),
                    Note {
                        at,
                        length: 0,
                        part,
                        note,
                        velocity: velocity.clamp(0.0, 1.0),
                        voice,
                    },
                )?;
                self.add(before, at).then(|| self.lend())
            }
            Event::NoteOff { part, note } => {
                let held = recording.held.remove(&(part, note))?;
                self.add(held, at).then(|| self.lend())
            }
            _ => None,
        }
    }

    fn add(&mut self, note: Note, end: i64) -> bool {
        let Some(layer) = self.recording.as_ref().map(|recording| recording.layer) else {
            return false;
        };
        if layer.is_none() {
            self.remember();
        }
        let mut song = Song::clone(&self.song);
        let at = layer.unwrap_or(song.layers.len());
        if layer.is_none() {
            song.layers.push(Layer::default());
        }
        let length = song.length();
        let Some(layer) = song.layers.get_mut(at) else {
            return false;
        };
        layer.notes.push(Note {
            at: note.at % length,
            length: (end - note.at).clamp(1, length),
            ..note
        });
        self.song = Arc::new(song);
        if let Some(recording) = &mut self.recording {
            recording.layer = Some(at);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use deck_core::BAR;

    fn on(note: u8) -> Event {
        Event::NoteOn {
            part: 0,
            note,
            velocity: 1.0,
        }
    }

    fn off(note: u8) -> Event {
        Event::NoteOff { part: 0, note }
    }

    fn times(recorder: &Recorder) -> Vec<Vec<(i64, i64)>> {
        let song = recorder.song();
        let layer = |layer: &Layer| {
            layer
                .notes
                .iter()
                .map(|note| (note.at, note.length))
                .collect()
        };
        song.layers.iter().map(layer).collect()
    }

    #[test]
    fn notes_go_round_the_loop_into_one_layer() {
        let mut recorder = Recorder::new();
        recorder.start();
        assert!(recorder.hear(Some(-50), on(60)).is_none());
        assert!(recorder.hear(Some(400), off(60)).is_some());
        recorder.hear(Some(2 * BAR + 100), on(62));
        recorder.hear(Some(2 * BAR + 150), off(62));
        recorder.hear(Some(2 * BAR + 200), on(64));
        assert!(recorder.finish(Some(2 * BAR + 500)).is_some());
        assert_eq!(times(&recorder), [[(0, 400), (100, 50), (200, 300)]]);
    }

    #[test]
    fn nothing_is_added_without_recording_or_during_the_count_in() {
        let mut recorder = Recorder::new();
        recorder.hear(Some(10), on(60));
        recorder.hear(Some(20), off(60));
        recorder.start();
        recorder.hear(Some(-900), on(60));
        recorder.hear(Some(-700), off(60));
        assert!(recorder.finish(Some(500)).is_none());
        assert!(recorder.song().is_empty());
        assert!(!recorder.can_undo());
    }

    #[test]
    fn a_layer_keeps_its_sound_and_undo_takes_all_of_it_away() {
        let mut recorder = Recorder::new();
        recorder.start();
        recorder.hear(Some(0), Event::Sound { part: 0, sound: 5 });
        for at in [100, 300] {
            recorder.hear(Some(at), on(60));
            recorder.hear(Some(at + 50), off(60));
        }
        recorder.finish(Some(500));
        recorder.hear(None, Event::Sound { part: 0, sound: 9 });
        let song = recorder.song();
        assert!(
            song.layers[0]
                .notes
                .iter()
                .all(|note| note.voice.sound == 5)
        );
        assert_eq!(recorder.to_save().parts[0].sound, 9);
        recorder.undo();
        assert!(recorder.song().is_empty());
    }

    #[test]
    fn clearing_while_recording_begins_another_layer() {
        let mut recorder = Recorder::new();
        recorder.start();
        recorder.hear(Some(0), on(60));
        recorder.hear(Some(10), off(60));
        recorder.edit(Change::Clear);
        recorder.hear(Some(20), on(60));
        recorder.hear(Some(50), off(60));
        assert_eq!(times(&recorder), [[(20, 30)]]);
        recorder.undo();
        recorder.undo();
        assert_eq!(times(&recorder), [[(0, 10)]]);
    }

    #[test]
    fn a_saved_song_opens_the_same() -> Result<(), serde_json::Error> {
        let mut recorder = Recorder::new();
        recorder.edit(Change::Step {
            part: 1,
            step: 4,
            note: Some(33),
        });
        recorder.start();
        recorder.hear(Some(0), on(60));
        recorder.finish(Some(100));
        let song = recorder.to_save();
        let read: Song = serde_json::from_str(&serde_json::to_string(&song)?)?;
        assert!(read.is_sound());
        assert_eq!(read, song);
        Ok(())
    }
}
