use crate::song::{BAR, MAX_BARS};
use crate::when::When;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::ops::Range;
use std::sync::Arc;

/// A recording from the microphone, which begins where the loop begins.
#[derive(Clone, Serialize, Deserialize)]
pub struct Take {
    /// No other recording has it. Its sound is kept in a file of its own with this in the name.
    pub id: u64,
    /// How much of the loop it fills. It follows the tempo as a tape does: faster is also higher.
    pub ticks: i64,
    pub sample_rate: u32,
    #[serde(skip)]
    pub sound: Arc<[f32]>,
}

impl PartialEq for Take {
    fn eq(&self, other: &Self) -> bool {
        (self.id, self.ticks, self.sample_rate) == (other.id, other.ticks, other.sample_rate)
    }
}

impl fmt::Debug for Take {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Take")
            .field("id", &self.id)
            .field("ticks", &self.ticks)
            .field("samples", &self.sound.len())
            .finish_non_exhaustive()
    }
}

impl Take {
    pub(crate) fn is_sound(&self) -> bool {
        (1..=i64::from(MAX_BARS) * BAR).contains(&self.ticks) && self.sample_rate > 0
    }

    /// The sound this many ticks after the loop began. Silent after its end.
    pub(crate) fn at(&self, tick: f64) -> f32 {
        let place = tick / self.ticks as f64 * self.sound.len() as f64;
        let before = place as usize;
        let sample = |at: usize| self.sound.get(at).copied().unwrap_or_default();
        let part = (place - before as f64) as f32;
        sample(before) * (1.0 - part) + sample(before + 1) * part
    }
}

/// How many samples it takes to go silent where a recording is cut off, and to come back. About 5 ms.
const CUT_FRAMES: f64 = 240.0;

/// Where a recording is cut off because its layer or its part begins again before it is over.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Cut {
    /// Ticks, like the part that it is in.
    pub round: f64,
    pub part: f64,
    pub ticks_per_frame: f64,
}

impl Cut {
    /// How much of it is heard at this moment of the part, so that there is no click where it is cut.
    pub(crate) fn level(self, tick: f64) -> f32 {
        let since = tick % self.round;
        let left = (self.round - since).min(self.part - tick);
        openness(since.min(left) / self.ticks_per_frame)
    }
}

/// How far a recording is open, so many samples from where it is cut.
fn openness(frames: f64) -> f32 {
    (frames / CUT_FRAMES).clamp(0.0, 1.0) as f32
}

/// The bars of a place in which a recording is heard.
#[derive(Clone, Debug)]
pub(crate) struct Window {
    /// Nothing when that is always.
    bars: Option<Range<f64>>,
    whole: f64,
    ticks_per_frame: f64,
}

impl Window {
    pub fn of(when: When, whole: i64, ticks_per_frame: f64) -> Self {
        let Range { start, end } = when.window(whole);
        Self {
            bars: (when != When::Always).then_some(start as f64..end as f64),
            whole: whole as f64,
            ticks_per_frame,
        }
    }

    /// How much of it is heard so long after its place began, without a click at both ends.
    pub fn level(&self, passed: f64) -> f32 {
        let now = passed % self.whole;
        self.bars.as_ref().map_or(1.0, |bars| {
            openness((now - bars.start).min(bars.end - now) / self.ticks_per_frame)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_take_is_stretched_over_its_ticks_and_silent_after_them() {
        let take = Take {
            id: 1,
            ticks: 8,
            sample_rate: 48_000,
            sound: Arc::from([0.0, 1.0, 0.5, 0.25]),
        };
        let heard = [0.0, 1.0, 2.0, 3.0, 4.0, 6.0, 7.0, 8.0, 100.0].map(|tick| take.at(tick));
        assert_eq!(heard, [0.0, 0.5, 1.0, 0.75, 0.5, 0.25, 0.125, 0.0, 0.0]);
    }

    #[test]
    fn a_take_without_sound_is_silent() {
        let take = Take {
            id: 1,
            ticks: BAR,
            sample_rate: 48_000,
            sound: Arc::from([]),
        };
        assert_eq!([0.0, 1.0].map(|tick| take.at(tick)), [0.0, 0.0]);
    }
}
