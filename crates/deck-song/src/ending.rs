//! How a place in the order of a song ends, just before the next one begins.

use crate::time::BEAT;
use serde::{Deserialize, Serialize};

const MOST_BEATS: u8 = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum EndingKind {
    /// Nothing is heard, and what comes next begins by itself.
    Silence,
    /// Noise that gets higher and louder.
    Rise,
    /// Everything gets softer, until it is silent.
    Fade,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
pub struct Ending {
    pub kind: EndingKind,
    /// How long before the end it begins. It never takes longer than its place.
    pub beats: u8,
}

/// Where an ending is: 0 when it begins, and 1 when it is over.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Closing {
    pub kind: EndingKind,
    pub passed: f32,
}

impl Ending {
    #[must_use]
    pub fn kept(self) -> Self {
        Self {
            beats: self.beats.clamp(1, MOST_BEATS),
            ..self
        }
    }

    pub fn is_sound(self) -> bool {
        (1..=MOST_BEATS).contains(&self.beats)
    }

    /// Where it is at this moment of a place that is so long, in ticks.
    pub fn at(self, tick: f64, span: i64) -> Option<Closing> {
        let length = (i64::from(self.beats) * BEAT).min(span).max(1);
        let passed = (tick - (span - length) as f64) / length as f64;
        // A part that was made shorter goes on until its bar is over.
        (passed >= 0.0).then_some(Closing {
            kind: self.kind,
            passed: passed.min(1.0) as f32,
        })
    }
}

impl Closing {
    /// How loud everything is.
    pub fn openness(self) -> f32 {
        match self.kind {
            EndingKind::Silence => 0.0,
            EndingKind::Rise => 1.0,
            EndingKind::Fade => (1.0 - self.passed) * (1.0 - self.passed),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::time::BAR;

    #[test]
    fn an_ending_is_only_at_the_end_and_never_longer_than_its_place() {
        let bar = Ending {
            kind: EndingKind::Fade,
            beats: 4,
        };
        let at = |tick: i64, span| bar.at(tick as f64, span).map(|it| it.passed);
        assert_eq!(at(0, 2 * BAR), None);
        assert_eq!(at(BAR - 1, 2 * BAR), None);
        assert_eq!(at(BAR, 2 * BAR), Some(0.0));
        assert_eq!(at(BAR + BAR / 2, 2 * BAR), Some(0.5));
        assert_eq!(at(2 * BAR, 2 * BAR), Some(1.0));
        assert_eq!(at(2 * BAR + 1, 2 * BAR), Some(1.0));
        assert_eq!(at(0, BEAT), Some(0.0));
    }
}
