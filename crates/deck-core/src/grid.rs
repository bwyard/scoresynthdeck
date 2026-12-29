//! How long the steps are that something falls on.

use crate::song::BEAT;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum NoteLength {
    /// One beat.
    Quarter,
    Eighth,
    #[default]
    Sixteenth,
    ThirtySecond,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
pub struct Grid {
    pub length: NoteLength,
    /// Three of them take the time of two.
    pub triplet: bool,
}

impl Grid {
    pub fn ticks(self) -> i64 {
        let straight = match self.length {
            NoteLength::Quarter => BEAT,
            NoteLength::Eighth => BEAT / 2,
            NoteLength::Sixteenth => BEAT / 4,
            NoteLength::ThirtySecond => BEAT / 8,
        };
        if self.triplet {
            straight * 2 / 3
        } else {
            straight
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_triplets_take_the_time_of_two() {
        let ticks = |triplet| {
            [
                NoteLength::Quarter,
                NoteLength::Eighth,
                NoteLength::Sixteenth,
                NoteLength::ThirtySecond,
            ]
            .map(|length| Grid { length, triplet }.ticks())
        };
        assert_eq!(ticks(false), [960, 480, 240, 120]);
        assert_eq!(ticks(true), [640, 320, 160, 80]);
        assert_eq!(ticks(false).map(|it| it * 2), ticks(true).map(|it| it * 3));
    }
}
