//! How far apart two sounds are for an ear, about: how loud each of 24 bands is, from moment to moment.

use std::f32::consts::TAU;

const BANDS: u8 = 24;
const LOWEST: f32 = 40.0;
/// From one band to the next. The highest is at 13 kHz.
const STEP: f32 = 1.286;
const MOMENT: usize = 4_800;
/// This much softer than the loudest band is not heard next to it, in dB.
const FLOOR: f32 = -50.0;

/// In dB, below the loudest one: every band of every moment.
pub type Heard = Vec<f32>;

/// The power that a filter around these Hz lets through, for each moment.
fn band(sound: &[f32], hz: f32, rate: f32) -> Vec<f32> {
    let turn = TAU * hz / rate;
    let narrow = turn.sin() / 8.0;
    let [scale, back, back_2] = [
        narrow / (1.0 + narrow),
        2.0 * turn.cos() / (1.0 + narrow),
        (1.0 - narrow) / (1.0 + narrow),
    ];
    let (mut x, mut y) = ([0.0; 2], [0.0; 2]);
    let through: Vec<f32> = sound
        .iter()
        .map(|&now| {
            let out = scale * (now - x[1]) + back * y[0] - back_2 * y[1];
            x = [now, x[0]];
            y = [out, y[0]];
            out
        })
        .collect();
    through
        .chunks(MOMENT)
        .map(|part| part.iter().map(|x| x * x).sum())
        .collect()
}

pub fn heard(sound: &[f32], rate: f32) -> Heard {
    let powers: Vec<f32> = (0..BANDS)
        .flat_map(|at| band(sound, LOWEST * STEP.powi(at.into()), rate))
        .collect();
    let loudest = powers.iter().copied().fold(1e-12, f32::max);
    powers
        .iter()
        .map(|power| (10.0 * (power / loudest).max(1e-12).log10()).max(FLOOR))
        .collect()
}

/// How many dB they differ, on average, wherever at least one of them is heard.
pub fn between(a: &Heard, b: &Heard) -> f32 {
    let both = a.iter().zip(b).filter(|(a, b)| a.max(**b) > FLOOR);
    let (sum, count) = both.fold((0.0, 0.0), |(sum, count), (a, b)| {
        (sum + (a - b).abs(), count + 1.0)
    });
    sum / f32::max(count, 1.0)
}
