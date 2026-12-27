use crate::song::{BAR, MAX_BARS};
use serde::{Deserialize, Serialize};
use std::fmt;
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
