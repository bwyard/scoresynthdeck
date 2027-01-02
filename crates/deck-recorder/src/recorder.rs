//! The song, and what is being recorded into it.

mod edit;
mod hearing;
mod recording;
#[cfg(test)]
mod tests;
mod turning;
mod undo;

use deck_core::{
    Ahead, Change, Clip, Event, PARTS, Part, Pull, Rig, Sample, Song, changed, first_parts,
};
use recording::Recording;
use std::sync::Arc;
use undo::Before;

type Key = (u8, u8);

type Parts = [Part; PARTS];

/// The song, and what is being recorded into it. Every step gives the next one back.
#[derive(Clone, Debug)]
#[must_use]
pub struct Recorder {
    parts: [Part; PARTS],
    /// The knobs that turned by themselves since a hand chose, by part, where that hand left them.
    chosen: [Option<Event>; PARTS],
    song: Arc<Song>,
    before: Vec<Before>,
    recording: Option<Recording>,
    /// The last turn of a knob for a note, or for many, and the song after it.
    turned: Option<(Change, Arc<Song>)>,
    /// What was copied last. It is no part of the song, so another song can get it too.
    clip: Arc<Clip>,
    /// The samples it needs, for a song that does not have them.
    clip_samples: Vec<Sample>,
    /// The effects of the song when it was copied.
    clip_rigs: Vec<Rig>,
    /// How notes are quantized while they are recorded. It is no part of the song either.
    pull: Option<Pull>,
    /// What was written just now, at a moment that the song still comes to.
    ahead: Vec<Ahead>,
    /// Somebody said how long the loop is, so no recording does.
    is_picked: bool,
}

impl Default for Recorder {
    fn default() -> Self {
        Self {
            parts: first_parts(),
            chosen: [None; PARTS],
            song: Arc::default(),
            before: Vec::new(),
            recording: None,
            turned: None,
            clip: Arc::default(),
            clip_samples: Vec::new(),
            clip_rigs: Vec::new(),
            pull: None,
            ahead: Vec::new(),
            is_picked: false,
        }
    }
}

impl Recorder {
    pub fn parts(&self) -> &[Part; PARTS] {
        &self.parts
    }

    pub fn song(&self) -> &Arc<Song> {
        &self.song
    }

    /// The sounds as a hand chose them, without what turned by itself since.
    fn chosen_parts(&self) -> Parts {
        self.chosen.into_iter().flatten().fold(self.parts, changed)
    }

    /// The song to write down. In the first recording it is as long as what was played until now.
    pub fn to_save(&self) -> Song {
        self.to_save_at(None)
    }

    /// The same when it is known where the song is.
    pub fn to_save_at(&self, now: Option<i64>) -> Song {
        if self.is_first_loop() {
            return self.clone().reaching(now).measured().as_it_plays();
        }
        self.as_it_plays()
    }

    /// The song with the sounds as they are now.
    pub fn as_it_plays(&self) -> Song {
        Song {
            parts: self.chosen_parts().to_vec(),
            ..Song::clone(&self.song)
        }
        .with_needed_samples()
    }

    /// Without anything in it, for another song. A length that nobody picked does not stay.
    pub fn cleared(&self) -> Song {
        let song = self.to_save().changed(Change::Clear).without_unused_rigs();
        if self.is_picked {
            return song;
        }
        Song {
            bars: Song::default().bars,
            ..song
        }
    }

    /// Goes on with another song that has nothing in it. A length that somebody picked is still picked.
    pub fn begun(self) -> Self {
        let (song, is_picked) = (self.cleared(), self.is_picked);
        Self {
            is_picked,
            ..self.opened(song)
        }
    }

    pub fn opened(self, song: Song) -> Self {
        Self {
            // One with something in it can have the length of its first recording.
            is_picked: song.is_empty() && song.bars != Song::default().bars,
            parts: song.parts.as_slice().try_into().unwrap_or(self.parts),
            chosen: [None; PARTS],
            song: Arc::new(song),
            before: Vec::new(),
            recording: None,
            turned: None,
            clip: self.clip,
            clip_samples: self.clip_samples,
            clip_rigs: self.clip_rigs,
            pull: self.pull,
            ahead: self.ahead,
        }
    }

    /// Goes back to how all of it was. What was copied since can still be put somewhere.
    pub fn back_to(self, before: Self) -> Self {
        Self {
            clip: self.clip,
            clip_samples: self.clip_samples,
            clip_rigs: self.clip_rigs,
            pull: self.pull,
            ..before
        }
    }

    /// Which part this place in the order plays.
    pub fn section_at(&self, place: usize) -> Option<usize> {
        self.song.order.get(place).map(|place| place.section)
    }

    /// What it goes on with. Where the open part is played differently, what is not different goes with it.
    fn next(&self, song: Song) -> Arc<Song> {
        Arc::new(song.followed_from(&self.song))
    }

    /// From now on every note that a hand plays into a recording is quantized like this, or none is.
    pub fn pulling(self, pull: Option<Pull>) -> Self {
        Self { pull, ..self }
    }

    /// What was written by the last step, at a moment that the song still comes to.
    pub fn ahead(&self) -> &[Ahead] {
        &self.ahead
    }

    pub fn clip(&self) -> &Clip {
        &self.clip
    }

    pub fn is_recording(&self) -> bool {
        self.recording.is_some()
    }

    /// Whether a change of the effects is refused because they take too much already.
    pub fn has_no_room_for(&self, change: Change) -> bool {
        matches!(change, Change::Effects { .. }) && self.as_it_plays().has_no_room_for(change)
    }

    /// Whether the loop goes on for as long as the first recording does.
    pub fn is_first_loop(&self) -> bool {
        let recording = self.recording.as_ref();
        recording.is_some_and(|recording| recording.first_loop.is_some())
    }
}
