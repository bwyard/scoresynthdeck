//! In which bars of its place a layer or the beat is heard. That makes a fill: another beat in the last bar,
//! and the usual one in all others.

use crate::song::BAR;
use serde::{Deserialize, Serialize};
use std::ops::Range;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum When {
    #[default]
    Always,
    /// Only in the bar before the next place, or before the part goes round again.
    LastBar,
    NotLastBar,
}

impl When {
    /// From where to where it is heard, in a place that is so long. In ticks.
    pub(crate) fn window(self, whole: i64) -> Range<i64> {
        let last = whole - BAR;
        match self {
            Self::Always => 0..whole,
            Self::LastBar => last..whole,
            Self::NotLastBar => 0..last,
        }
    }

    /// How long a note is that begins now. It does not sound on into a bar where its layer is silent.
    pub(crate) fn heard_length(self, length: i64, now: i64, whole: i64) -> i64 {
        match self {
            Self::NotLastBar => length.min(self.window(whole).end - now),
            Self::Always | Self::LastBar => length,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_bar_and_the_others_are_all_of_a_place() {
        for bars in 1..=8 {
            let whole = bars * BAR;
            let [last, others] = [When::LastBar, When::NotLastBar].map(|when| when.window(whole));
            assert_eq!((others.start, others.end), (0, last.start));
            assert_eq!((last.end, last.end - last.start), (whole, BAR));
            assert_eq!(When::Always.window(whole), 0..whole);
        }
    }

    #[test]
    fn a_long_note_ends_where_its_layer_does() {
        let length = |when: When, now| when.heard_length(3 * BAR, now, 4 * BAR);
        assert_eq!(length(When::NotLastBar, 2 * BAR), BAR);
        assert_eq!(length(When::NotLastBar, 0), 3 * BAR);
        assert_eq!(length(When::Always, 2 * BAR), 3 * BAR);
        assert_eq!(length(When::LastBar, 3 * BAR), 3 * BAR);
    }
}
