//! Four soft filters in a row, with the end fed back into the start.

use std::f32::consts::PI;

/// At 4 it would whistle for ever.
const MOST_BACK: f32 = 3.9;

/// What the four filters hold, from the first.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LadderState([f32; 4]);

impl LadderState {
    pub const REST: Self = Self([0.0; 4]);
}

/// The settings of [`ladder_step`] for a cutoff in Hz and an edge from 0 to 1.
pub(crate) fn tuned(cutoff: f32, edge: f32, rate: f32) -> [f32; 2] {
    let g = (PI * cutoff / rate).tan();
    [g / (1.0 + g), MOST_BACK * edge]
}

/// The end is worked out before the start, so that nothing is fed back a sample too late. That keeps the
/// whistle in tune. The sound stays within 1 up to a quarter of the sample rate. With a cutoff above that, a
/// loud wave can go a little past it.
pub(crate) fn ladder_step(
    LadderState(held): LadderState,
    input: f32,
    [step, back]: [f32; 2],
) -> (f32, LadderState) {
    let rest = (1.0 - step) * held.iter().fold(0.0, |sum, held| sum * step + held);
    let fed = (input - back * rest) / (1.0 + back * step.powi(4));
    let mut sound = fed.tanh();
    let held = held.map(|held| {
        let change = (sound - held) * step;
        sound = held + change;
        sound + change
    });
    (sound, LadderState(held))
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    /// How much is left of a quiet wave, in decibels.
    fn left(hz: f32, cutoff: f32, edge: f32) -> f32 {
        let settings = tuned(cutoff, edge, RATE);
        let loudest = (0_u16..48_000)
            .map(|at| 0.01 * (2.0 * PI * (hz * f32::from(at) / RATE).fract()).sin())
            .scan(LadderState::REST, |state, x| {
                let (sound, after) = ladder_step(*state, x, settings);
                *state = after;
                Some(sound)
            })
            .skip(24_000)
            .fold(0.0, |loudest: f32, x| loudest.max(x.abs()));
        20.0 * (loudest / 0.01).log10()
    }

    #[test]
    fn takes_away_24_decibels_an_octave() {
        assert!(left(50.0, 1000.0, 0.0).abs() < 0.2);
        assert!((left(1000.0, 1000.0, 0.0) + 12.0).abs() < 0.2);
        let octave = left(4000.0, 1000.0, 0.0) - left(8000.0, 1000.0, 0.0);
        assert!((22.0..27.0).contains(&octave), "{octave}");
    }

    #[test]
    fn an_edge_lifts_what_is_at_the_cutoff() {
        let lift = left(1000.0, 1000.0, 0.8) - left(1000.0, 1000.0, 0.0);
        assert!(lift > 12.0, "{lift}");
        assert!(left(1000.0, 1000.0, 0.8) > left(1200.0, 1000.0, 0.8));
        assert!(left(1000.0, 1000.0, 0.8) > left(800.0, 1000.0, 0.8));
    }
}
