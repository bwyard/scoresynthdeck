//! A wave drawn in sixteen steps, each a fall or a rise at a fixed place in the turn.

use crate::past::Past;
use crate::source::{Place, Source, mix};
use crate::waves::falls_step;
use prime_osc::{lfo_sine, lfo_square};

const STEPS: usize = 16;
const NARROW: f32 = 0.25;
/// How many heights there are when it is fine, and when it is coarse.
const FINE: f32 = 16.0;
const COARSE: f32 = 3.0;
/// A broken wave takes its steps in another order: every seventh.
const ORDER: usize = 7;
/// All the way would be another note.
const MOST_BROKEN: f32 = 0.5;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Toy {
    phase: f32,
}

fn heights([wave, coarse, glitch, _]: [f32; 4]) -> [f32; STEPS] {
    let size = 2.0 / (mix(FINE, COARSE, coarse) - 1.0);
    let whole: [f32; STEPS] = std::array::from_fn(|step| {
        let phase = (step as f32 + 0.5) / STEPS as f32;
        let drawn = mix(lfo_sine(phase), lfo_square(phase, NARROW), wave);
        (drawn / size).round() * size
    });
    std::array::from_fn(|step| {
        let at = |step: usize| whole.get(step % STEPS).copied().unwrap_or(0.0);
        mix(at(step), at(step * ORDER), MOST_BROKEN * glitch)
    })
}

/// Half of how far the wave falls at the start of every step.
fn depths(heights: [f32; STEPS]) -> [f32; STEPS] {
    let [.., last] = heights;
    let mut before = last;
    heights.map(|height| (std::mem::replace(&mut before, height) - height) / 2.0)
}

impl Source<17> for Toy {
    fn new(_: u32) -> Self {
        Self { phase: 0.0 }
    }

    fn settings(place: Place, _: f32) -> [f32; 17] {
        let mut depths = depths(heights(place.knobs)).into_iter();
        std::array::from_fn(|at| match at {
            0 => place.hz,
            _ => depths.next().unwrap_or(0.0),
        })
    }

    fn step(self, [hz, depths @ ..]: [f32; 17], _: &Past, rate: f32) -> (f32, Self) {
        let places = (0_u8..).map(|step| f32::from(step) / STEPS as f32);
        let (sound, phase) = falls_step(self.phase, hz, rate, places.zip(depths));
        (sound, Self { phase })
    }
}
