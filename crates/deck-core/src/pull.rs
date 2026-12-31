//! Pulls the notes of a layer into time.

use crate::song::{Layer, Note, Song};
use deck_song::Pull;

/// A note that is written later than it was played. The song comes to it only now, and must not play it again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ahead {
    pub part: u8,
    pub note: u8,
    /// Ticks since the open part first began to go round.
    pub at: i64,
}

/// With one more note, unless it is there already. Then that one is as loud and as long as the larger of both, and plays as
/// often.
#[must_use]
pub fn with_once(mut notes: Vec<Note>, new: Note) -> Vec<Note> {
    let is_same = |old: &&mut Note| {
        (old.at, old.part, old.note) == (new.at, new.part, new.note) && old.voice == new.voice
    };
    match notes.iter_mut().find(is_same) {
        Some(old) => {
            old.velocity = old.velocity.max(new.velocity);
            old.length = old.length.max(new.length);
            old.extra.chance = old.extra.chance.max(new.extra.chance);
        }
        None => notes.push(new),
    }
    notes
}

impl Layer {
    /// After its last step comes the first one again. What is not heard, because the layer is shorter now, stays.
    fn pulled(self, pull: Pull, round: i64) -> Self {
        let pulled = |note: Note| {
            let at = if note.at < round {
                pull.moved(note.at) % round
            } else {
                note.at
            };
            Note { at, ..note }
        };
        Self {
            notes: self
                .notes
                .into_iter()
                .map(pulled)
                .fold(Vec::new(), with_once),
            ..self
        }
    }
}

impl Song {
    /// With the notes of a layer of the open part in time.
    #[must_use]
    pub(crate) fn pulled(mut self, layer: usize, pull: Pull) -> Self {
        let round = self.round_of(layer);
        if let Some(layer) = self.layers.get_mut(layer) {
            *layer = std::mem::take(layer).pulled(pull, round);
        }
        self
    }
}
