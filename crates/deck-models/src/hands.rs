//! What somebody plays, made safe before any model hears it.

pub const KNOBS: usize = 4;
/// From 0 to 1 each.
pub type Knobs = [f32; KNOBS];

pub(crate) const MIDDLE_C: f32 = 261.626;
const SAMPLE_RATES: (f32, f32) = (8_000.0, 192_000.0);
const USUAL_RATE: f32 = 48_000.0;
/// STK's own numbers are for this many samples in a second.
const STK_RATE: f32 = 44_100.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Note {
    pub hz: f32,
    /// How hard it is played, from 0 to 1.
    pub velocity: f32,
    /// Everything that is left to chance comes from this.
    pub seed: u32,
    pub sample_rate: f32,
}

/// What the hands do during one sample.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hands {
    pub knobs: Knobs,
    /// Whether the key is still down.
    pub held: bool,
}

fn number_or(x: f32, instead: f32) -> f32 {
    if x.is_finite() { x } else { instead }
}

/// The same note in the octave nearest to the range, which is at least an octave wide.
fn into_range(hz: f32, (lowest, highest): (f32, f32)) -> f32 {
    let up = (lowest / hz).log2().ceil().max(0.0);
    let down = (hz / highest).log2().ceil().max(0.0);
    (hz * (up - down).exp2()).clamp(lowest, highest)
}

pub(crate) fn safe_rate(sample_rate: f32) -> f32 {
    let (lowest, highest) = SAMPLE_RATES;
    number_or(sample_rate, USUAL_RATE).clamp(lowest, highest)
}

impl Note {
    pub(crate) fn safe(self, range: (f32, f32)) -> Self {
        let hz = if self.hz.is_normal() && self.hz > 0.0 {
            self.hz
        } else {
            MIDDLE_C
        };
        Self {
            hz: into_range(hz, range),
            velocity: number_or(self.velocity, 0.0).clamp(0.0, 1.0),
            seed: self.seed,
            sample_rate: safe_rate(self.sample_rate),
        }
    }

    /// Seconds between two samples.
    pub(crate) fn dt(&self) -> f32 {
        1.0 / self.sample_rate
    }

    /// How many of STK's samples one sample here is.
    pub(crate) fn stk_samples(&self) -> f32 {
        STK_RATE / self.sample_rate
    }
}

impl Hands {
    /// A knob that is no number stays where it was.
    pub(crate) fn safe(self, before: Knobs) -> Self {
        let mut knobs = before;
        for (knob, wanted) in knobs.iter_mut().zip(self.knobs) {
            *knob = number_or(wanted, *knob).clamp(0.0, 1.0);
        }
        Self { knobs, ..self }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_note_outside_the_range_moves_by_octaves() {
        let range = (100.0, 1_000.0);
        assert_eq!(into_range(440.0, range), 440.0);
        assert_eq!(into_range(55.0, range), 110.0);
        assert_eq!(into_range(3_520.0, range), 880.0);
    }

    #[test]
    fn nonsense_becomes_something_that_can_be_played() {
        let note = Note {
            hz: f32::NAN,
            velocity: f32::INFINITY,
            seed: 0,
            sample_rate: 0.0,
        };
        let safe = note.safe((50.0, 2_000.0));
        assert_eq!(
            (safe.hz, safe.velocity, safe.sample_rate),
            (MIDDLE_C, 0.0, 8_000.0)
        );
        let hands = Hands {
            knobs: [f32::NAN, 7.0, -1.0, 0.3],
            held: true,
        };
        assert_eq!(hands.safe([0.5; KNOBS]).knobs, [0.5, 1.0, 0.0, 0.3]);
    }
}
