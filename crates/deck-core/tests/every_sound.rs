//! Every sound by itself, as it was. A few numbers of each are kept in a file, so a change in Score, in Prime or
//! in the deck shows, and which sounds it is.
//!
//! When a sound has to be different from now on: `KNOWN_SOUNDS=write cargo test --release --test every_sound`,
//! and listen to it before it is kept. A new sound needs its lines too. The test also prints the whole file when
//! something is not as it was.
//!
//! Not here: how hard a key is hit, the shape and the movement of a sound, a long fade, and each of the words that
//! the robot voice can say.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::cast_precision_loss
)]
#![allow(
    clippy::disallowed_methods,
    clippy::disallowed_macros,
    reason = "a test may write and use files. Only the sound thread may not"
)]

use deck_core::{BLOCK, Event, KEYS, KNOBS, SOUNDS, Synth, first_parts};
use std::collections::HashMap;
use std::path::PathBuf;

const RATE: u32 = 48_000;
/// Blocks in a tenth of a second.
const TENTH: usize = RATE as usize / 10 / BLOCK;
/// Tenths of a second that the key is down, and those after it.
const HELD: usize = 4;
const AFTER: usize = 2;
/// How far a number may be from what is in the file. Windows and Linux are 0.0001 apart at most, except in
/// the ones below.
const NEAR: f32 = 0.000_5;

/// These four feed so much of themselves back that the last digits grow until they count.
const FED_BACK: [&str; 4] = [
    "BeepBox FM, knobs up",
    "BeepBox FM, Sound 34 ",
    "BeepBox FM, Sound 46 ",
    "BeepBox FM, Sound 75 ",
];
/// Twice as much as Windows and Linux are apart there.
const NEAR_FED_BACK: f32 = 0.01;
/// Its pea flies about, and after a while it is at another place on another computer. So only how loud it is is kept.
/// `more_sounds.rs` measures its pitch.
const BOUNCES: &str = "Referee whistle";

/// How far this one may be from what is in the file.
fn near(name: &str) -> f32 {
    if name.starts_with(BOUNCES) || FED_BACK.iter().any(|begin| name.starts_with(begin)) {
        NEAR_FED_BACK
    } else {
        NEAR
    }
}

const MIDDLE: u8 = 60;
/// A key, and where all the knobs are when they are not where the sound has them.
const PLAYS: [(&str, u8, Option<f32>); 5] = [
    ("low", 36, None),
    ("middle", MIDDLE, None),
    ("high", 108, None),
    ("knobs down", MIDDLE, Some(0.1)),
    ("knobs up", MIDDLE, Some(0.9)),
];

type Numbers = [f32; HELD + AFTER];

fn play(sound: u8, note: u8, knobs: impl IntoIterator<Item = (u8, f32)>) -> Vec<f32> {
    let part = KEYS;
    let mut synth = Synth::new(RATE, first_parts());
    synth.apply(Event::Sound { part, sound });
    for (knob, value) in knobs {
        synth.apply(Event::Knob { part, knob, value });
    }
    synth.apply(Event::NoteOn {
        part,
        note,
        velocity: 0.8,
    });
    let blocks = (0..(HELD + AFTER) * TENTH).flat_map(|block| {
        if block == HELD * TENTH {
            synth.apply(Event::NoteOff { part, note });
        }
        let mut mix = [0.0; BLOCK];
        synth.render(&mut mix);
        mix
    });
    blocks.collect()
}

/// One number for every tenth of a second. All its samples are added up, some with a plus and some with a minus in
/// an order that looks like chance, so another level, pitch, wave or moment gives another number.
fn numbers(sound: &[f32]) -> Numbers {
    let tenth = TENTH * BLOCK;
    std::array::from_fn(|at| {
        let signed = sound[at * tenth..][..tenth].iter().zip(0_u32..);
        let sum: f64 = signed
            .map(|(x, n)| {
                let is_plus = n.wrapping_mul(0x9e37_79b9).count_ones().is_multiple_of(2);
                f64::from(if is_plus { *x } else { -*x })
            })
            .sum();
        (sum / (tenth as f64).sqrt()) as f32
    })
}

/// How loud each tenth of a second is.
fn loudness(sound: &[f32]) -> Numbers {
    let tenth = TENTH * BLOCK;
    std::array::from_fn(|at| {
        let squares = sound[at * tenth..][..tenth].iter().map(|x| x * x);
        (squares.sum::<f32>() / tenth as f32).sqrt()
    })
}

/// What is kept of a sound.
fn kept_of(name: &str, sound: &[f32]) -> Numbers {
    if name.starts_with(BOUNCES) {
        loudness(sound)
    } else {
        numbers(sound)
    }
}

/// Every note has its own noise that is the same each time, so the order does not matter.
fn all() -> Vec<(String, Numbers)> {
    let plays = (0_u8..).zip(&SOUNDS).flat_map(|(at, sound)| {
        PLAYS.map(|(how, note, knobs)| {
            let name = format!("{}, {how}", sound.name);
            let knobs = (0..KNOBS as u8).zip(knobs.into_iter().cycle());
            let kept = kept_of(&name, &play(at, note, knobs));
            (name, kept)
        })
    });
    plays.chain(choices()).collect()
}

/// Everything that a list can pick, each in the middle of its place on the dial.
fn choices() -> impl Iterator<Item = (String, Numbers)> {
    let dials = (0_u8..).zip(&SOUNDS).flat_map(|(at, sound)| {
        (0_u8..)
            .zip(sound.dials())
            .map(move |dial| (at, sound, dial))
    });
    dials.flat_map(|(at, sound, (knob, dial))| {
        let choices = dial.choices();
        let ends = choices.iter().skip(1).map(|one| one.from).chain([1.0]);
        let plays = (1..).zip(&choices).zip(ends).map(|((count, one), end)| {
            let name = format!("{}, {} {count} {}", sound.name, dial.name, one.name);
            let place = f32::midpoint(one.from, end);
            let kept = kept_of(&name, &play(at, MIDDLE, [(knob, place)]));
            (name, kept)
        });
        plays.collect::<Vec<_>>()
    })
}

fn file() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/known/every-sound.txt")
}

fn written(all: &[(String, Numbers)]) -> String {
    let line = |(name, numbers): &(String, Numbers)| {
        let numbers = numbers.map(|x| format!("{x:.4}")).join(" ");
        format!("{name}: {numbers}\n")
    };
    all.iter().map(line).collect()
}

fn read(text: &str) -> HashMap<&str, Vec<f32>> {
    let line = |line| {
        let (name, numbers) = str::rsplit_once(line, ": ").unwrap();
        let numbers = numbers.split(' ').map(|x| x.parse().unwrap());
        (name, numbers.collect())
    };
    text.lines().map(line).collect()
}

/// The most that they are apart. What is not a number is apart from everything.
fn apart(now: &[f32], before: &[f32]) -> f32 {
    let pairs = now.iter().zip(before);
    let apart = pairs.map(|(a, b)| (a - b).abs());
    apart.fold(0.0, |most, x| {
        if x.is_nan() {
            f32::INFINITY
        } else {
            most.max(x)
        }
    })
}

#[test]
fn every_sound_is_as_it_was() {
    let now = all();
    let text = written(&now);
    if std::env::var_os("KNOWN_SOUNDS").is_some() {
        std::fs::write(file(), &text).unwrap();
    }
    let kept = std::fs::read_to_string(file()).unwrap_or_default();
    let before = read(&kept);
    let changed: Vec<String> = (now.iter())
        .filter_map(|(name, numbers)| match before.get(name.as_str()) {
            None => Some(format!("{name}: not in the file")),
            Some(before) => {
                let apart = apart(numbers, before);
                let is_near = apart <= near(name) && before.len() == numbers.len();
                (!is_near).then(|| format!("{name}: {apart} from what is kept"))
            }
        })
        .collect();
    if !changed.is_empty() {
        println!("What every sound is now:\n{text}");
    }
    assert!(changed.is_empty(), "\n{}", changed.join("\n"));
    assert_eq!(before.len(), now.len(), "a sound in the file is gone");
    let is_there = |begin: &str| now.iter().any(|(name, _)| name.starts_with(begin));
    assert!(is_there(BOUNCES) && FED_BACK.into_iter().all(is_there));
}

#[test]
fn a_small_change_gives_other_numbers() {
    let tone = |hertz: f32, level: f32, late: usize| -> Numbers {
        let turn = hertz * std::f32::consts::TAU / RATE as f32;
        let samples = (0..(HELD + AFTER) * TENTH * BLOCK).map(|n| n + late);
        let sound: Vec<f32> = samples.map(|n| (n as f32 * turn).sin() * level).collect();
        numbers(&sound)
    };
    let usual = tone(261.6, 0.2, 0);
    let differs = |other: Numbers| apart(&usual, &other) > NEAR * 2.0;
    assert!(!differs(tone(261.6, 0.2, 0)));
    assert!(differs(tone(261.6, 0.204, 0)), "a little louder");
    assert!(differs(tone(261.9, 0.2, 0)), "two cents higher");
    assert!(differs(tone(261.6, 0.2, 1)), "one sample late");
}

#[test]
fn what_is_not_a_number_is_never_near() {
    assert!(apart(&[f32::NAN, 0.1], &[0.1, 0.1]) > NEAR);
    assert!(apart(&[0.1, f32::INFINITY], &[0.1, 0.1]) > NEAR);
}
