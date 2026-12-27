//! Measures the ready-made sounds with settings from `BeepBox` against what those settings mean.
#![allow(clippy::unwrap_used, clippy::cast_precision_loss)]

use deck_core::{BLOCK, Event, GROUPS, Group, KEYS, Preset, Shape, Synth, first_parts};
use std::collections::BTreeSet;
use std::f32::consts::TAU;

const RATE: u32 = 48_000;
const SECOND: usize = 48_000;
const NOTE: u8 = 60;
const HZ: f32 = 261.625_58;
/// Softer than this next to the first overtone does not count.
const SOFTEST: f32 = -30.0;
const NEAR: f32 = 4.5;

struct Meant {
    name: &'static str,
    /// The overtones of middle C in dB next to the first one, worked out from the waves and filters of `BeepBox`.
    overtones: [f32; 8],
    /// Seconds until it is at its loudest.
    rises: f32,
    /// Seconds until it is 20 dB down, at 150 beats in a minute.
    fades: f32,
}

const fn meant(name: &'static str, overtones: [f32; 8], rises: f32, fades: f32) -> Meant {
    Meant {
        name,
        overtones,
        rises,
        fades,
    }
}

const NONE: f32 = -90.0;

#[rustfmt::skip]
const SOUNDS: [Meant; 7] = [
    meant("Synth strings", [0.0, -5.6, -8.6, -10.9, -13.5, -16.8, -20.4, -23.8], 0.0575, 0.63),
    meant("Saw lead", [0.0, -6.1, -9.8, -12.6, -14.8, -16.7, -18.5, -20.1], 0.0, 0.02),
    meant("Reedy lead", [0.0, -1.4, -3.9, -8.3, -17.1, -24.0, -14.1, -12.0], 0.0, 0.02),
    meant("Triangle wave", [0.0, NONE, -19.3, NONE, -28.7, NONE, -35.3, NONE], 0.0, 0.02),
    meant("Ocarina", [0.0, -45.9, -22.4, -46.8, -37.7, -46.6, -46.3, -46.0], 0.026, 0.02),
    meant("Soft voice", [0.0, -21.3, -28.4, -27.8, -44.8, -47.0, NONE, NONE], 0.026, 0.02),
    meant("Synth voice", [0.0, -22.7, -17.0, -33.8, -34.3, -39.2, -34.7, -35.7], 0.0125, 0.47),
];

fn made(name: &str) -> &'static Preset {
    let mut all = GROUPS.iter().flat_map(Group::presets);
    all.find(|preset| preset.name == name).unwrap()
}

/// Two seconds, with the key held for the first one.
fn play(preset: &Preset) -> Vec<f32> {
    let mut synth = Synth::new(RATE, first_parts());
    synth.apply(Event::Ready {
        part: KEYS,
        sound: preset.sound,
        knobs: preset.knobs,
        shape: preset.shape,
    });
    synth.apply(Event::NoteOn {
        part: KEYS,
        note: NOTE,
        velocity: 0.8,
    });
    let held = listen(&mut synth);
    synth.apply(Event::NoteOff {
        part: KEYS,
        note: NOTE,
    });
    [held, listen(&mut synth)].concat()
}

fn listen(synth: &mut Synth) -> Vec<f32> {
    let blocks = (0..SECOND / BLOCK).flat_map(|_| {
        let mut mix = [0.0; BLOCK];
        synth.render(&mut mix);
        mix
    });
    blocks.collect()
}

/// How much of a pitch is in a sound, in dB.
fn level(sound: &[f32], hz: f32) -> f32 {
    let (re, im) = sound
        .iter()
        .enumerate()
        .fold((0.0, 0.0), |(re, im), (at, x)| {
            let window = 0.5 - 0.5 * (TAU * at as f32 / sound.len() as f32).cos();
            let (sin, cos) = (TAU * (hz * at as f32 / RATE as f32).fract()).sin_cos();
            (re + x * window * cos, im + x * window * sin)
        });
    10.0 * (re * re + im * im).max(1e-12).log10()
}

fn loudest(sound: &[f32]) -> f32 {
    sound.iter().fold(0.0, |loudest, x| x.abs().max(loudest))
}

/// Only these and the synths of our own have a shape, so a new one cannot be forgotten here.
#[test]
fn every_sound_from_there_is_measured() {
    let from_there = GROUPS
        .iter()
        .flat_map(Group::presets)
        .filter(|preset| preset.shape != Shape::PLAIN && preset.sound < 49)
        .map(|preset| preset.name);
    // They can move to another group.
    let measured: BTreeSet<_> = SOUNDS.iter().map(|meant| meant.name).collect();
    assert_eq!(from_there.collect::<BTreeSet<_>>(), measured);
}

#[test]
fn overtones_are_near_what_the_settings_mean() {
    let mut bad = vec![];
    for meant in &SOUNDS {
        let sound = play(made(meant.name));
        let steady = sound.get(SECOND / 5..SECOND * 2 / 5).unwrap();
        let first = level(steady, HZ);
        for (number, wanted) in (1_u8..).zip(meant.overtones) {
            let found = level(steady, HZ * f32::from(number)) - first;
            let is_near = (found.max(SOFTEST) - wanted.max(SOFTEST)).abs() < NEAR;
            if !is_near {
                bad.push(format!("{} {number}: {found:.1}, not {wanted}", meant.name));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// A key that is let go is never cut off as hard as there, because that clicks.
#[test]
fn they_rise_and_fade_as_there() {
    let mut bad = vec![];
    for meant in &SOUNDS {
        let sound = play(made(meant.name));
        let steps: Vec<f32> = sound.chunks(SECOND / 200).map(loudest).collect();
        let steady = loudest(sound.get(SECOND / 2..SECOND).unwrap());
        let rises = steps.iter().position(|x| *x > steady * 0.9).unwrap() as f32 / 200.0;
        let last = steps.iter().rposition(|x| *x > steady * 0.1).unwrap();
        let fades = last as f32 / 200.0 - 1.0;
        if (rises - meant.rises).abs() > 0.02 || (fades - meant.fades).abs() > 0.12 {
            bad.push(format!("{} {rises:.3} {fades:.3}", meant.name));
        }
        if loudest(&sound) >= 1.0 {
            bad.push(format!("{} is too loud", meant.name));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
