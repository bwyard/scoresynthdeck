//! A tube that is closed at one end: what comes back out of it is upside down after half a turn of the
//! note. That keeps every second overtone and takes the ones between them away.

use crate::past::{Past, SHORTEST};
use crate::source::{Place, Source, above, mix};
use prime_osc::saw_step;
use prime_random::prng_next;
use prime_signal::low_pass;
use std::f32::consts::TAU;

/// The most that comes back. With more, a low note takes too long to begin.
const MOST_BACK: f32 = 0.92;
const LEAST_BACK: f32 = 0.3;
/// There is always some of the wave, so that every key keeps its pitch.
const LEAST_WAVE: f32 = 0.35;
const BREATH_LEVEL: f32 = 0.9;
/// The filter of the tube, in octaves above the note.
const DARKEST: f32 = 0.5;
const OCTAVES: f32 = 5.5;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Comb {
    phase: f32,
    seed: u32,
    air: f32,
}

/// How many samples later a wave comes out of the filter. The tube has to be shorter by as much, or it
/// is out of tune. `turns` is how far the wave goes in a sample, `samples` how slow the filter is.
fn filter_delay(turns: f32, samples: f32) -> f32 {
    let kept = (-1.0 / samples).exp();
    let angle = TAU * turns;
    (kept * angle.sin()).atan2(1.0 - kept * angle.cos()) / angle
}

impl Source<6> for Comb {
    fn new(seed: u32) -> Self {
        Self {
            phase: 0.0,
            seed,
            air: 0.0,
        }
    }

    fn settings(place: Place, rate: f32) -> [f32; 6] {
        let [tube, brightness, breath, _] = place.knobs;
        let cutoff = above(place.hz, DARKEST + OCTAVES * brightness, rate);
        let seconds = 1.0 / (TAU * cutoff);
        let filtered = filter_delay(place.hz / rate, seconds * rate);
        let delay = (rate / (2.0 * place.hz) - filtered).max(SHORTEST);
        let back = mix(LEAST_BACK, MOST_BACK, tube.sqrt());
        // The tube lifts a wave that fits by more than it lifts noise.
        let wave = (1.0 - back) * mix(1.0, LEAST_WAVE, breath);
        let noise = (1.0 - back * back).sqrt() * breath * BREATH_LEVEL;
        [place.hz, delay, seconds, back, wave, noise]
    }

    fn step(self, settings: [f32; 6], past: &Past, rate: f32) -> (f32, Self) {
        let [hz, delay, seconds, back, wave_level, noise_level] = settings;
        let (wave, phase) = saw_step(self.phase, hz, rate);
        let (noise, seed) = prng_next(self.seed);
        let blown = wave * wave_level + (2.0 * noise - 1.0) * noise_level;
        let around = blown - back * past.read(delay);
        let air = low_pass(self.air, around, seconds, 1.0 / rate);
        (air, Self { phase, seed, air })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tube alone, after one knock on it.
    fn knocked(place: Place, rate: f32, samples: usize) -> Vec<f32> {
        let [_, delay, seconds, back, ..] = Comb::settings(place, rate);
        let mut past = Past::new(rate);
        let mut air = 0.0;
        (0..samples)
            .map(|at| {
                let knock = if at == 0 { 1.0 } else { 0.0 };
                let around = knock - back * past.read(delay);
                air = low_pass(air, around, seconds, 1.0 / rate);
                past.push(air);
                air
            })
            .collect()
    }

    /// How far a sound is ahead of a wave of exactly `hz`, in turns.
    fn ahead(sound: &[f32], range: std::ops::Range<usize>, turns: f64) -> f64 {
        let (sin, cos) = range
            .filter_map(|at| sound.get(at).map(|x| (f64::from(*x), turns * at as f64)))
            .map(|(x, turn)| (x, turn.fract() * std::f64::consts::TAU))
            .fold((0.0, 0.0), |(sin, cos), (x, angle)| {
                (sin + x * angle.sin(), cos + x * angle.cos())
            });
        // A later sine has more cosine against it.
        cos.atan2(sin) / std::f64::consts::TAU
    }

    #[test]
    fn a_knock_on_the_tube_rings_at_the_note() {
        for rate in [44_100.0, 48_000.0] {
            for (hz, brightness) in [(55.0, 0.9), (220.0, 0.6), (880.0, 0.6), (1760.0, 0.3)] {
                let place = Place {
                    hz,
                    knobs: [1.0, brightness, 0.0, 0.0],
                    age: 0.0,
                };
                let samples = |turns: f32| (turns * rate / hz).round() as usize;
                let sound = knocked(place, rate, samples(30.0));
                let turns = f64::from(hz) / f64::from(rate);
                let first = ahead(&sound, samples(5.0)..samples(15.0), turns);
                let later = ahead(&sound, samples(15.0)..samples(25.0), turns);
                let gained = later - first;
                let cents = 1200.0 * (1.0 + (gained - gained.round()) / 10.0).log2();
                assert!(cents.abs() < 3.0, "{hz} at {rate}: {cents} cents");
            }
        }
    }
}
