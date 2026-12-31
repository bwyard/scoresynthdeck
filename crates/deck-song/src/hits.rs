//! Notes of the beat that begin between its 16 steps, such as triplets and 32nds.
//!
//! The 16 steps stay as they always were, so an old beat is still written in the same way.

use crate::easy::NOTES;
use crate::parts::PARTS;
use crate::time::{BAR, STEP};
use serde::{Deserialize, Serialize};

/// A 64th, and the triplet of a 32nd. Every longer step ends on one of them too.
const FINEST: [i64; 2] = [STEP / 4, STEP / 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
pub struct Hit {
    pub part: u8,
    /// In ticks from the start of the bar.
    #[cfg_attr(feature = "types", ts(type = "number"))]
    pub at: i64,
    pub note: u8,
}

/// Whether a step of the beat can be here.
pub fn is_in_beat(at: i64) -> bool {
    (0..BAR).contains(&at) && at % STEP == 0 || is_between(at)
}

fn is_between(at: i64) -> bool {
    (0..BAR).contains(&at) && at % STEP != 0 && FINEST.iter().any(|finest| at % finest == 0)
}

impl Hit {
    /// In ticks. It is over just before the next step of its own kind, as on the 16 steps.
    pub fn length(self) -> i64 {
        let kinds = [STEP * 2 / 3, STEP / 2, STEP / 3];
        let kind = kinds.into_iter().find(|kind| self.at % kind == 0);
        kind.unwrap_or(STEP / 4) * 9 / 10
    }

    pub fn is_sound(self) -> bool {
        is_between(self.at) && usize::from(self.part) < PARTS && self.note < NOTES
    }

    fn place(self) -> (i64, u8) {
        (self.at, self.part)
    }

    /// In the order that they are kept in.
    pub fn in_time(mut hits: Vec<Self>) -> Vec<Self> {
        hits.sort_unstable_by_key(|hit| hit.place());
        hits
    }

    /// Whether they can be played: in the order of time, and never two of a part at the same moment.
    pub fn are_sound(hits: &[Self]) -> bool {
        hits.iter().all(|hit| hit.is_sound())
            && hits.is_sorted_by(|one, next| one.place() < next.place())
    }
}
