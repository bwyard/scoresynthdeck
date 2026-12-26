//! A saw that is made to start again with every turn of a slower one.

use crate::past::Past;
use crate::source::{Place, Source, above};
use crate::waves::falls_step;
use prime_signal::{SvfState, svf_step};

const OCTAVES: f32 = 3.0;
const SWEEP_OCTAVES: f32 = 1.5;
const SWEEP_SECONDS: f32 = 0.25;
/// The fastest the inner wave goes, as a share of the sample rate.
const FASTEST: f32 = 0.25;
/// Neither lifts nor lowers what is at the cutoff.
const FLAT: f32 = std::f32::consts::FRAC_1_SQRT_2;
/// Above the inner wave, so that the darkest sound still has it.
const FILTER_OCTAVES: f32 = 6.0;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Sync {
    phase: f32,
    filter: SvfState,
}

/// Where a wave falls that goes around `times` in one turn. The last fall is when it has to start again.
fn falls(times: f32) -> impl Iterator<Item = (f32, f32)> {
    let whole = (1_u8..=times as u8).map(move |fall| (f32::from(fall) / times, 1.0));
    whole.chain([(0.0, times.fract())])
}

impl Source<3> for Sync {
    fn new(_: u32) -> Self {
        Self {
            phase: 0.0,
            filter: SvfState::REST,
        }
    }

    fn settings(place: Place, rate: f32) -> [f32; 3] {
        let [bite, sweep, brightness, _] = place.knobs;
        let swept = SWEEP_OCTAVES * sweep * (-place.age / SWEEP_SECONDS).exp();
        let most = (FASTEST * rate / place.hz).max(1.0);
        let times = (OCTAVES * bite + swept).exp2().min(most);
        let cutoff = above(place.hz * times, FILTER_OCTAVES * brightness, rate);
        [place.hz, times, cutoff]
    }

    fn step(self, [hz, times, cutoff]: [f32; 3], _: &Past, rate: f32) -> (f32, Self) {
        let (wave, phase) = if cfg!(feature = "sync") {
            prime_osc::sync_saw_step(self.phase, hz, times, rate)
        } else {
            falls_step(self.phase, hz, rate, falls(times))
        };
        let (sound, filter) = svf_step(self.filter, wave, cutoff, FLAT, rate);
        (sound.low, Self { phase, filter })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sum_is_the_wave_that_starts_again() {
        let summed = |phase, times| falls_step(phase, 1e-3, 48_000.0, falls(times)).0;
        let plain = |phase: f32, times: f32| 2.0 * (phase * times).fract() - 1.0;
        for times in [1.0, 1.5, 2.0, 3.7, 8.0] {
            let apart: Vec<f32> = (0_u8..100)
                .map(|at| (f32::from(at) + 0.37) / 100.0)
                .map(|phase| summed(phase, times) - plain(phase, times))
                .collect();
            let first = apart.first().copied().unwrap_or_default();
            assert!(
                apart.iter().all(|x| (x - first).abs() < 1e-3),
                "{times} {apart:?}"
            );
        }
    }
}
