//! Pull into time: a note that was played a little early or late goes to the nearest step.
//!
//! Only the start of a note moves. How long it lasts belongs to how it was played, so that stays. The steps are the
//! straight ones, and with swing they are heard as late as everything else on them.

use crate::grid::Grid;
use crate::song::{Layer, Note, Song};
use serde::{Deserialize, Serialize};

/// How much of the way to the step a note goes, in percent. More than all of it is all of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
pub struct HowFar(pub u8);

impl HowFar {
    /// Half of the way, so that it still sounds as if somebody played it.
    pub const LITTLE: Self = Self(50);
    pub const FULLY: Self = Self(100);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Pull {
    pub grid: Grid,
    pub how_far: HowFar,
}

/// A note that is written later than it was played. The song comes to it only now, and must not play it again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ahead {
    pub part: u8,
    pub note: u8,
    /// Ticks since the open part first began to go round.
    pub at: i64,
}

impl Pull {
    /// Where a note begins that was played here. What was right in the middle was late, or it would be a step.
    pub fn moved(self, at: i64) -> i64 {
        let step = self.grid.ticks();
        let nearest = (at + step / 2).div_euclid(step) * step;
        let percent = i64::from(self.how_far.0.min(HowFar::FULLY.0));
        at + (nearest - at) * percent / 100
    }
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
