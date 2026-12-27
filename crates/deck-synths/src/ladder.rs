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

    /// The same on paper: 1 / (k + (1 + s)^4), from Stilson and Smith, "Analyzing the Moog VCF with Considerations
    /// for Digital Implementation". Here s is the pitch as a share of the cutoff, a quarter turn ahead.
    fn on_paper(hz: f32, cutoff: f32, edge: f32) -> f32 {
        let s = f64::from(hz) / f64::from(cutoff);
        let (size, turn) = ((1.0 + s * s).powi(2), 4.0 * s.atan());
        let below = (f64::from(MOST_BACK * edge) + size * turn.cos()).hypot(size * turn.sin());
        (-20.0 * below.log10()) as f32
    }

    /// Up to 3 kHz. Above that the steps of the filter take away more than it says on paper.
    #[test]
    fn a_quiet_sound_is_filtered_as_on_paper() {
        for cutoff in [150.0, 1000.0, 3000.0, 6000.0] {
            for edge in [0.0, 0.3, 0.6, 0.8] {
                for hz in [
                    30.0, 75.0, 150.0, 200.0, 500.0, 1000.0, 1400.0, 2000.0, 3000.0,
                ] {
                    let paper = on_paper(hz, cutoff, edge);
                    let off = left(hz, cutoff, edge) - paper;
                    // What is hardly there drowns in the rounding.
                    let is_heard = paper > -70.0;
                    assert!(!is_heard || off.abs() < 0.5, "{hz} {cutoff} {edge}: {off}");
                }
            }
        }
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
