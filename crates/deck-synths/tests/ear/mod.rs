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
        Kind::Comb => with(kind, &[(2, 0.0)]),
        Kind::BigAnalog | Kind::SyncLead => with(kind, &[(1, 0.0)]),
        Kind::Toy => kind.sound().knobs,
    }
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
