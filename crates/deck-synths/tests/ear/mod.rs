//! Plays voices and measures what is heard.

#![allow(dead_code, clippy::indexing_slicing)]

use deck_synths::{KNOBS, Kind, Note, Voice};
use std::f64::consts::TAU;

pub const RATE: f32 = 48_000.0;

pub fn note(hz: f32) -> Note {
    Note {
        hz,
        velocity: 1.0,
        glide: 0.0,
        seed: 1,
    }
}

pub fn hz_of(key: u8) -> f32 {
    440.0 * ((f32::from(key) - 69.0) / 12.0).exp2()
}

pub fn samples(seconds: f32, rate: f32) -> usize {
    (seconds * rate) as usize
}

pub fn go_on(voice: Voice, knobs: [f32; KNOBS], samples: usize) -> (Vec<f32>, Voice) {
    let mut sound = vec![0.0; samples];
    let voice = voice.render(knobs, &mut sound);
    (sound, voice)
}

pub fn played(kind: Kind, hz: f32, knobs: [f32; KNOBS], rate: f32, seconds: f32) -> Vec<f32> {
    let voice = Voice::new(rate).play(kind, note(hz));
    go_on(voice, knobs, samples(seconds, rate)).0
}

/// The knobs a sound begins with, with some of them somewhere else.
pub fn with(kind: Kind, moved: &[(usize, f32)]) -> [f32; KNOBS] {
    let mut knobs = kind.sound().knobs;
    for (knob, value) in moved {
        knobs[*knob] = *value;
    }
    knobs
}

/// Where the pitch is clear and nothing moves by itself.
pub fn plain(kind: Kind) -> [f32; KNOBS] {
    match kind {
        Kind::Ring => [0.55, 0.3, 0.0, 1.0],
        Kind::Comb | Kind::WarmPoly => with(kind, &[(2, 0.0)]),
        Kind::BigMono => with(kind, &[(0, pick(3, 6)), (2, 0.0)]),
        Kind::SyncLead => with(kind, &[(1, 0.0)]),
        Kind::LittleMono => with(kind, &[(0, pick(0, 7)), (2, 0.0)]),
        Kind::RoyalPoly => with(kind, &[(2, 0.0), (3, 0.0)]),
        // The FM flute: one wave that is heard, and one that bends it less and less.
        Kind::BeepBoxFm => [pick(2, 91), 0.5, 0.5, 0.5],
        Kind::Toy | Kind::PocketChip => kind.sound().knobs,
    }
}

/// The middle of a place in a list.
pub fn pick(at: u8, count: u8) -> f32 {
    (f32::from(at) + 0.5) / (f32::from(count) * 1.02)
}

pub fn later(sound: &[f32]) -> &[f32] {
    &sound[sound.len() / 2..]
}

pub fn loudness(sound: &[f32]) -> f32 {
    (sound.iter().map(|x| x * x).sum::<f32>() / sound.len() as f32).sqrt()
}

pub fn loudest(sound: &[f32]) -> f32 {
    sound.iter().fold(0.0, |loudest, x| loudest.max(x.abs()))
}

/// Grows with how much of a sound is high.
pub fn height(sound: &[f32]) -> f32 {
    let steps: Vec<f32> = sound.windows(2).map(|two| two[1] - two[0]).collect();
    loudness(&steps) / loudness(sound)
}

/// How far it jumps at most from one moment to the next, on the same side.
pub fn steepest(sound: &[f32], sides: usize) -> f32 {
    let steps = sound.windows(sides + 1).map(|x| (x[sides] - x[0]).abs());
    steps.fold(0.0, f32::max)
}

/// The sharpest corner in a sound. A click is one.
pub fn sharpest(sound: &[f32]) -> f32 {
    let corners = sound.windows(3).map(|x| (x[2] - 2.0 * x[1] + x[0]).abs());
    corners.fold(0.0, f32::max)
}

/// How much there is of one pitch, and how far it has turned. The edges are faded, so that other pitches
/// do not count.
pub fn tone(sound: &[f32], hz: f64, rate: f32) -> (f64, f64) {
    let size = sound.len() as f64;
    let (cos, sin) = sound
        .iter()
        .enumerate()
        .map(|(at, x)| {
            let edges = 0.5 - 0.5 * (TAU * (at as f64 + 0.5) / size).cos();
            let angle = TAU * (hz * at as f64 / f64::from(rate)).fract();
            (f64::from(*x) * edges, angle)
        })
        .fold((0.0, 0.0), |(cos, sin), (x, angle)| {
            (cos + x * angle.cos(), sin + x * angle.sin())
        });
    (cos.hypot(sin) * 4.0 / size, (-sin).atan2(cos) / TAU)
}

/// How many cents the sound is above `hz`.
pub fn cents_off(sound: &[f32], hz: f32, rate: f32) -> f64 {
    let half = sound.len() / 2;
    let wanted = f64::from(hz);
    let turn = |start: usize| tone(&sound[start..start + half], wanted, rate).1;
    let turns = wanted * half as f64 / f64::from(rate);
    let more = turn(half) - turn(0) - turns;
    1200.0 * (1.0 + (more - more.round()) / turns).log2()
}

/// The pitch of a short piece, from how often it goes up through zero.
pub fn pitch(sound: &[f32]) -> f32 {
    let ups: Vec<usize> = (1..sound.len())
        .filter(|at| sound[at - 1] < 0.0 && sound[*at] >= 0.0)
        .collect();
    (ups.len() - 1) as f32 * RATE / (ups[ups.len() - 1] - ups[0]) as f32
}

/// How much of the power of a sound is not at a multiple of `hz`. There have to be a whole number of turns
/// in it, more than a few.
pub fn beside(sound: &[f32], hz: f32) -> f64 {
    let whole = f64::from(loudness(sound)).powi(2);
    let edges = 1.5;
    let around = f64::from(RATE) / sound.len() as f64;
    let highest = (RATE / 2.0 / hz) as u16;
    let tones: f64 = (1..=highest)
        .map(|times| f64::from(hz) * f64::from(times))
        .flat_map(|hz| [-around, 0.0, around].map(|beside| hz + beside))
        .map(|hz| tone(sound, hz, RATE).0.powi(2) / 2.0)
        .sum();
    (whole - tones / edges).max(1e-12) / whole
}

/// How loud a sound is to an ear, in decibels: with less of what is low and more of what is high, as in
/// ITU-R BS.1770. The numbers of both filters are from `loudness.py` by Brecht De Man (MIT).
pub fn heard_level(sound: &[f32], rate: f32) -> f64 {
    let turn = |hz: f64| (std::f64::consts::PI * hz / f64::from(rate)).tan();
    let (k, q) = (turn(1_681.974_450_955_532), 0.707_175_236_955_419_3);
    let high = 10.0_f64.powf(3.999_843_853_97 / 20.0);
    let band = high.powf(0.499_666_774_155);
    let all = 1.0 + k / q + k * k;
    let shelf = [
        (high + band * k / q + k * k) / all,
        2.0 * (k * k - high) / all,
        (high - band * k / q + k * k) / all,
        2.0 * (k * k - 1.0) / all,
        (1.0 - k / q + k * k) / all,
    ];
    let (k, q) = (turn(38.135_470_876_139_82), 0.500_327_037_325_395_3);
    let all = 1.0 + k / q + k * k;
    let low = [
        1.0,
        -2.0,
        1.0,
        2.0 * (k * k - 1.0) / all,
        (1.0 - k / q + k * k) / all,
    ];
    let filtered = through(through(sound.iter().map(|x| f64::from(*x)), shelf), low);
    let (sum, count) = filtered.fold((0.0, 0.0), |(sum, count), x| (sum + x * x, count + 1.0));
    -0.691 + 10.0 * (sum / count).max(1e-20_f64).log10()
}

/// The same for the loudest 0.4 seconds.
pub fn loudest_part(sound: &[f32], rate: f32) -> f64 {
    let [long, step] = [0.4, 0.05].map(|seconds| samples(seconds, rate));
    (0..=sound.len() - long)
        .step_by(step)
        .map(|at| heard_level(&sound[at..at + long], rate))
        .fold(f64::MIN, f64::max)
}

fn through(
    sound: impl Iterator<Item = f64>,
    [b0, b1, b2, a1, a2]: [f64; 5],
) -> impl Iterator<Item = f64> {
    sound.scan([0.0; 2], move |held, x| {
        let y = b0 * x + held[0];
        *held = [b1 * x - a1 * y + held[1], b2 * x - a2 * y];
        Some(y)
    })
}

/// How much there is at every pitch, from 0 to half the sample rate. The edges are faded far enough that a loud
/// tone hides nothing that is 100 dB softer, except right beside it.
pub fn spectrum(sound: &[f32]) -> Vec<f64> {
    let size = if sound.len().is_power_of_two() {
        sound.len()
    } else {
        sound.len().next_power_of_two() / 2
    };
    let edge = |at: usize| {
        let turn = TAU * at as f64 / size as f64;
        0.355_768 - 0.487_396 * turn.cos() + 0.144_232 * (2.0 * turn).cos()
            - 0.012_604 * (3.0 * turn).cos()
    };
    let bits = size.trailing_zeros();
    let mut parts: Vec<(f64, f64)> = (0..size)
        .map(|at| at.reverse_bits() >> (usize::BITS - bits))
        .map(|at| (f64::from(sound[at]) * edge(at), 0.0))
        .collect();
    let mut half = 1;
    while half < size {
        for start in (0..size).step_by(2 * half) {
            for at in 0..half {
                let (sin, cos) = (-TAU * at as f64 / (2 * half) as f64).sin_cos();
                let (a, b) = (parts[start + at], parts[start + at + half]);
                let b = (b.0 * cos - b.1 * sin, b.0 * sin + b.1 * cos);
                parts[start + at] = (a.0 + b.0, a.1 + b.1);
                parts[start + at + half] = (a.0 - b.0, a.1 - b.1);
            }
        }
        half *= 2;
    }
    let all = parts[..size / 2].iter();
    all.map(|(a, b)| a.hypot(*b)).collect()
}

/// The loudest tone up to 5 kHz that is no overtone of `hz`, against the loudest one that is, in decibels.
pub fn false_tones(sound: &[f32], hz: f32) -> f64 {
    false_tones_beside(sound, hz, 0.0)
}

/// The same without what is within this many Hz of an overtone.
pub fn false_tones_beside(sound: &[f32], hz: f32, near: f32) -> f64 {
    let spectrum = spectrum(sound);
    let around = f64::from(RATE) / (2 * spectrum.len()) as f64;
    let beside = |at: usize| {
        let times = at as f64 * around / f64::from(hz);
        // What stays on one side of zero is no tone.
        let nearest = if times < 0.5 { 0.0 } else { times.round() };
        (times - nearest).abs() * f64::from(hz) / around
    };
    let most = |is_wanted: &dyn Fn(usize) -> bool| {
        let all = spectrum.iter().enumerate();
        all.filter(|(at, _)| is_wanted(*at))
            .fold(0.0_f64, |most, (_, x)| most.max(*x))
    };
    let own = most(&|at| at as f64 * around > f64::from(hz) / 2.0 && beside(at) < 5.0);
    let other =
        most(&|at| at as f64 * around < 5_000.0 && beside(at) > 8.0 + f64::from(near) / around);
    20.0 * (other / own).max(1e-12).log10()
}
