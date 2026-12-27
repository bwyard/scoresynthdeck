//! Waves that more than one voice uses, built from the clean ones of Prime.

use prime_osc::{lfo_sawtooth, osc_step, pulse_step, saw_step, triangle_step};

fn onward(phase: f32, hz: f32, rate: f32) -> f32 {
    osc_step(phase, hz, rate, lfo_sawtooth).1
}

pub(crate) fn blend_step(phase: f32, hz: f32, rate: f32, shape: [f32; 3]) -> (f32, f32) {
    let [triangle, saw, pulse] = shape;
    let sound = heard(triangle, || triangle_step(phase, hz, rate).0)
        + heard(saw, || saw_step(phase, hz, rate).0)
        + heard(pulse, || pulse_step(phase, hz, rate, 0.5).0);
    (sound, onward(phase, hz, rate))
}

/// What is not heard is not worked out.
fn heard(share: f32, sound: impl FnOnce() -> f32) -> f32 {
    if share == 0.0 { 0.0 } else { share * sound() }
}

/// A wave of straight lines that falls at a few fixed places in its turn. Every fall is a place, from 0 to
/// 1, and half its depth. The wave between the falls rises by as much as they take away.
///
/// A saw falls once by 2, so any such wave is a sum of saws of the same pitch. Each of them is as clean as
/// [`saw_step`], and so is the sum.
pub(crate) fn falls_step(
    phase: f32,
    hz: f32,
    rate: f32,
    falls: impl Iterator<Item = (f32, f32)>,
) -> (f32, f32) {
    let sound = falls
        .map(|(place, depth)| heard(depth, || saw_step(phase + 1.0 - place, hz, rate).0))
        .sum();
    (sound, onward(phase, hz, rate))
}
