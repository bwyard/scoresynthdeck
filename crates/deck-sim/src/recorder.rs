use deck_core::{Change, Event, Layer, Note, PARTS, Part, STEP, Song, Take, changed, first_parts};
use std::collections::BTreeMap;
use std::sync::Arc;

const MOST_UNDOS: usize = 200;
/// A first note is often a little early.
const EARLY: i64 = STEP / 2;

type Key = (u8, u8);

#[derive(Clone, Debug, Default)]
struct Recording {
    /// Made by the first note, so that recording nothing adds nothing.
    layer: Option<usize>,
    /// The notes that are held, by part and note.
    held: BTreeMap<Key, Note>,
}

/// The song, and what is being recorded into it. Every step gives the next one back.
#[derive(Clone, Debug)]
pub struct Recorder {
    parts: [Part; PARTS],
    song: Arc<Song>,
    before: Vec<Arc<Song>>,
    recording: Option<Recording>,
}

impl Default for Recorder {
    fn default() -> Self {
        Self {
            parts: first_parts(),
            song: Arc::default(),
            before: Vec::new(),
            recording: None,
        }
    }
}

fn remembered(before: Vec<Arc<Song>>, song: &Arc<Song>) -> Vec<Arc<Song>> {
    let too_many = (before.len() + 1).saturating_sub(MOST_UNDOS);
    before
        .into_iter()
        .skip(too_many)
        .chain([Arc::clone(song)])
        .collect()
}

/// The song with a note in this layer, or in a new one after the last.
fn with_note(song: &Song, layer: usize, note: Note) -> Song {
    let missing = (layer + 1).saturating_sub(song.layers.len());
    let layers = song
        .layers
        .iter()
        .cloned()
        .chain(std::iter::repeat_n(Layer::default(), missing))
        .enumerate()
        .map(|(at, old)| Layer {
            notes: old
                .notes
                .into_iter()
                .chain((at == layer).then_some(note))
                .collect(),
            ..old
        })
        .collect();
    Song {
        layers,
        ..song.clone()
    }
}

impl Recorder {
    pub fn parts(&self) -> &[Part; PARTS] {
        &self.parts
    }

    pub fn song(&self) -> &Arc<Song> {
        &self.song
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

    pub fn edited(self, change: Change) -> Self {
        let song = Arc::new(Song::clone(&self.song).changed(change));
        let before = if matches!(change, Change::Tempo { .. } | Change::Effect { .. }) {
            self.before
        } else {
            remembered(self.before, &self.song)
        };
        Self {
            song,
            before,
            parts: self.parts,
            recording: self.recording,
        }
        .without_lost_layer()
    }

    /// Adds what the microphone heard, as a layer of its own.
    pub fn with_take(self, take: Take) -> Self {
        let layer = Layer {
            take: Some(take),
            ..Layer::default()
        };
        let layers = self.song.layers.iter().cloned().chain([layer]).collect();
        Self {
            song: Arc::new(Song {
                layers,
                ..Song::clone(&self.song)
            }),
            before: remembered(self.before, &self.song),
            ..self
        }
    }

    /// Goes back one change, but keeps the tempo and the effects.
    pub fn undone(self) -> Self {
        let Some((last, before)) = self.before.split_last() else {
            return self;
        };
        let song = Arc::new(Song {
            tempo: self.song.tempo,
            effects: self.song.effects,
            ..Song::clone(last)
        });
        Self {
            song,
            before: before.to_vec(),
            ..self
        }
        .without_lost_layer()
    }

    pub fn opened(self, song: Song) -> Self {
        Self {
            parts: song.parts.as_slice().try_into().unwrap_or(self.parts),
            song: Arc::new(song),
            before: Vec::new(),
            recording: None,
        }
    }

    pub fn started(self) -> Self {
        Self {
            recording: Some(Recording::default()),
            ..self
        }
    }

    /// Ends the recording, with the notes that are still held.
    pub fn finished(self, now: Option<i64>) -> Self {
        let held: Vec<Key> = self
            .recording
            .iter()
            .flat_map(|recording| recording.held.keys().copied())
            .collect();
        let done = match now {
            Some(now) => held
                .into_iter()
                .fold(self, |recorder, key| recorder.released(key, now)),
            None => self,
        };
        Self {
            recording: None,
            ..done
        }
    }

    /// Follows what is played by hand. `at` is where the song was, if it was playing.
    pub fn heard(self, at: Option<i64>, event: Event) -> Self {
        let next = Self {
            parts: changed(self.parts, event),
            ..self
        };
        match (at, event) {
            (
                Some(at),
                Event::NoteOn {
                    part,
                    note,
                    velocity,
                },
            ) if at >= -EARLY => next.pressed((part, note), velocity, at.max(0)),
            (Some(at), Event::NoteOff { part, note }) => next.released((part, note), at),
            _ => next,
        }
    }

    fn pressed(self, key: Key, velocity: f32, at: i64) -> Self {
        let (part, note) = key;
        let Some(voice) = self.parts.get(usize::from(part)).copied() else {
            return self;
        };
        let begun = Note {
            at,
            length: 0,
            part,
            note,
            velocity: velocity.clamp(0.0, 1.0),
            voice,
        };
        let next = self.released(key, at);
        Self {
            recording: next.recording.map(|recording| Recording {
                held: recording.held.into_iter().chain([(key, begun)]).collect(),
                ..recording
            }),
            ..next
        }
    }

    /// Writes a held note into the song, now that its length is known.
    fn released(self, key: Key, end: i64) -> Self {
        let Some(recording) = &self.recording else {
            return self;
        };
        let Some(note) = recording.held.get(&key).copied() else {
            return self;
        };
        let length = self.song.length();
        let played = Note {
            at: note.at % length,
            length: (end - note.at).clamp(1, length),
            ..note
        };
        let layer = recording.layer.unwrap_or(self.song.layers.len());
        let held = recording
            .held
            .iter()
            .filter(|(other, _)| **other != key)
            .map(|(other, note)| (*other, *note))
            .collect();
        let before = if recording.layer.is_some() {
            self.before
        } else {
            remembered(self.before, &self.song)
        };
        Self {
            parts: self.parts,
            song: Arc::new(with_note(&self.song, layer, played)),
            before,
            recording: Some(Recording {
                layer: Some(layer),
                held,
            }),
        }
    }

    /// Makes the next note begin another layer when the one that was recorded into is gone.
    fn without_lost_layer(self) -> Self {
        let layers = self.song.layers.len();
        Self {
            recording: self.recording.map(|recording| Recording {
                layer: recording.layer.filter(|at| *at < layers),
                ..recording
            }),
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use deck_core::{BAR, EffectDial, ShapeDial};
    use proptest::prelude::*;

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

    fn played(recorder: Recorder, events: &[(i64, Event)]) -> Recorder {
        events.iter().fold(recorder, |recorder, (at, event)| {
            recorder.heard(Some(*at), *event)
        })
    }

    fn recording(events: &[(i64, Event)]) -> Recorder {
        played(Recorder::default().started(), events)
    }

    fn times(recorder: &Recorder) -> Vec<Vec<(i64, i64)>> {
        let layer = |layer: &Layer| {
            layer
                .notes
                .iter()
                .map(|note| (note.at, note.length))
                .collect()
        };
        recorder.song().layers.iter().map(layer).collect()
    }

    #[test]
    fn notes_go_round_the_loop_into_one_layer() {
        let recorder = recording(&[
            (-50, on(60)),
            (400, off(60)),
            (2 * BAR + 100, on(62)),
            (2 * BAR + 150, off(62)),
            (2 * BAR + 200, on(64)),
        ])
        .finished(Some(2 * BAR + 500));
        assert_eq!(times(&recorder), [[(0, 400), (100, 50), (200, 300)]]);
    }

    #[test]
    fn nothing_is_added_without_recording_or_during_the_count_in() {
        let before = played(Recorder::default(), &[(10, on(60)), (20, off(60))]);
        let recorder =
            played(before.started(), &[(-900, on(60)), (-700, off(60))]).finished(Some(500));
        assert!(recorder.song().is_empty());
        assert!(!recorder.can_undo());
    }

    #[test]
    fn a_note_held_when_the_song_stops_is_not_added() {
        let recorder = recording(&[(100, on(60))]).finished(None);
        assert!(recorder.song().is_empty());
    }

    #[test]
    fn a_key_pressed_twice_without_letting_go_makes_two_notes() {
        let recorder = recording(&[(0, on(60)), (100, on(60)), (250, off(60))]);
        assert_eq!(times(&recorder), [[(0, 100), (100, 150)]]);
    }

    #[test]
    fn a_note_for_a_part_that_does_not_exist_is_ignored() {
        let nowhere = Event::NoteOn {
            part: 200,
            note: 60,
            velocity: 1.0,
        };
        let recorder = recording(&[(0, nowhere)]).finished(Some(100));
        assert!(recorder.song().is_empty());
    }

    #[test]
    fn a_layer_keeps_its_sound_and_undo_takes_all_of_it_away() {
        let sound = |sound| Event::Sound { part: 0, sound };
        let recorder = recording(&[
            (0, sound(5)),
            (100, on(60)),
            (150, off(60)),
            (300, on(60)),
            (350, off(60)),
        ])
        .finished(Some(500))
        .heard(None, sound(9));
        let notes = &recorder.song().layers[0].notes;
        assert!(notes.iter().all(|note| note.voice.sound == 5));
        assert_eq!(recorder.to_save().parts[0].sound, 9);
        assert!(recorder.undone().song().is_empty());
    }

    #[test]
    fn a_note_is_recorded_with_the_shape_it_began_with() {
        let dark = |value| Event::Shape {
            part: 0,
            dial: ShapeDial::Cutoff,
            value,
        };
        let recorder = recording(&[
            (0, dark(0.2)),
            (100, on(60)),
            (120, dark(0.9)),
            (150, off(60)),
        ]);
        assert_eq!(recorder.song().layers[0].notes[0].voice.shape.cutoff, 0.2);
        assert_eq!(recorder.to_save().parts[0].shape.cutoff, 0.9);
    }

    #[test]
    fn clearing_while_recording_begins_another_layer() {
        let cleared = recording(&[(0, on(60)), (10, off(60))]).edited(Change::Clear);
        let recorder = played(cleared, &[(20, on(60)), (50, off(60))]);
        assert_eq!(times(&recorder), [[(20, 30)]]);
        assert_eq!(times(&recorder.undone().undone()), [[(0, 10)]]);
    }

    #[test]
    fn undo_keeps_the_tempo_and_the_effects_and_does_nothing_at_the_start() {
        let recorder = Recorder::default()
            .edited(Change::Bars { bars: 4 })
            .edited(Change::Tempo { tempo: 140.0 })
            .edited(Change::Effect {
                dial: EffectDial::Echo,
                value: 1.0,
            })
            .undone();
        assert!((recorder.song().effects.echo - 1.0).abs() < f32::EPSILON);
        assert_eq!(recorder.song().bars, Song::default().bars);
        assert!((recorder.song().tempo - 140.0).abs() < f32::EPSILON);
        let song = Arc::clone(recorder.song());
        assert!(Arc::ptr_eq(&song, recorder.undone().song()));
    }

    #[test]
    fn opening_a_song_ends_the_recording_and_forgets_the_undos() {
        let other = Song::default().changed(Change::Bars { bars: 8 });
        let recorder = recording(&[(0, on(60)), (10, off(60)), (20, on(62))]).opened(other.clone());
        assert!(!recorder.can_undo());
        assert_eq!(**recorder.finished(Some(500)).song(), other);
    }

    #[test]
    fn a_saved_song_opens_the_same() -> Result<(), serde_json::Error> {
        let song = recording(&[(0, on(60))])
            .edited(Change::Step {
                part: 1,
                step: 4,
                note: Some(33),
            })
            .finished(Some(100))
            .to_save();
        let read: Song = serde_json::from_str(&serde_json::to_string(&song)?)?;
        assert!(read.is_sound());
        assert_eq!(read, song);
        Ok(())
    }

    #[derive(Clone, Debug)]
    enum Act {
        Edit(Change),
        Undo,
        Start,
        Finish(i64),
        Play(i64, Event),
    }

    fn acts() -> impl Strategy<Value = Vec<Act>> {
        let at = -2 * BAR..20 * BAR;
        let key = (0_u8..20, 0_u8..128);
        let act = prop_oneof![
            (0_u8..20, 0_u8..20, proptest::option::of(any::<u8>()))
                .prop_map(|(part, step, note)| Act::Edit(Change::Step { part, step, note })),
            any::<u8>().prop_map(|bars| Act::Edit(Change::Bars { bars })),
            any::<f32>().prop_map(|tempo| Act::Edit(Change::Tempo { tempo })),
            Just(Act::Edit(Change::Clear)),
            Just(Act::Undo),
            Just(Act::Start),
            at.clone().prop_map(Act::Finish),
            (at.clone(), key.clone(), 0.0_f32..2.0).prop_map(|(at, (part, note), velocity)| {
                Act::Play(
                    at,
                    Event::NoteOn {
                        part,
                        note,
                        velocity,
                    },
                )
            }),
            (at, key).prop_map(|(at, (part, note))| Act::Play(at, Event::NoteOff { part, note })),
        ];
        proptest::collection::vec(act, 0..60)
    }

    fn done(recorder: Recorder, act: &Act) -> Recorder {
        match *act {
            Act::Edit(change) => recorder.edited(change),
            Act::Undo => recorder.undone(),
            Act::Start => recorder.started(),
            Act::Finish(at) => recorder.finished(Some(at)),
            Act::Play(at, event) => recorder.heard(Some(at), event),
        }
    }

    proptest! {
        #[test]
        fn whatever_is_done_the_song_can_be_played_and_undone(acts in acts()) {
            let recorder = acts.iter().fold(Recorder::default(), done);
            prop_assert!(recorder.to_save().is_sound());
            let first = (0..MOST_UNDOS).fold(recorder, |recorder, _| recorder.undone());
            prop_assert!(first.song().is_empty());
            prop_assert!(!first.can_undo());
        }
    }
}
