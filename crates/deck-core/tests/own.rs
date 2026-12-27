//! The synths of our own among the others: how loud they are, and how one that plays a note at a time is played.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

#[path = "../../deck-synths/tests/ear/mod.rs"]
mod ear;

use deck_core::{
    BEAT, BLOCK, Event, Extra, GROUPS, KEYS, KNOBS, Layer, Note, Part, Preset, SOUNDS, Song, Synth,
    first_parts, render,
};
use ear::{heard_level, hz_of, loudest, pitch, sharpest};
use std::sync::Arc;

const RATE: u32 = 48_000;
/// The first one of our own.
const OURS: u8 = 49;
const SECOND: usize = RATE as usize;

fn presets() -> impl Iterator<Item = (&'static str, &'static Preset)> {
    let of = |group: &'static deck_core::Group| group.presets.iter().map(|one| (group.name, one));
    GROUPS.iter().flat_map(of)
}

fn number(name: &str) -> u8 {
    SOUNDS.iter().position(|sound| sound.name == name).unwrap() as u8
}

fn listen(synth: &mut Synth, seconds: f32) -> Vec<f32> {
    let blocks = (seconds * RATE as f32) as usize / BLOCK;
    let block = |_| {
        let mut mix = [0.0; BLOCK];
        synth.render(&mut mix);
        mix
    };
    (0..blocks).flat_map(block).collect()
}

fn on(note: u8) -> Event {
    Event::NoteOn {
        part: KEYS,
        note,
        velocity: 0.8,
    }
}

fn off(note: u8) -> Event {
    Event::NoteOff { part: KEYS, note }
}

/// The loudest 0.4 seconds, as heard by an ear.
fn level(preset: &Preset, note: u8) -> f64 {
    let mut synth = Synth::new(RATE, first_parts());
    synth.apply(Event::Ready {
        part: KEYS,
        sound: preset.sound,
        knobs: preset.knobs,
        shape: preset.shape,
    });
    synth.apply(on(note));
    let sound = listen(&mut synth, 1.0);
    let starts = (0..=SECOND * 6 / 10).step_by(SECOND / 20);
    starts
        .map(|at| heard_level(&sound[at..at + SECOND * 4 / 10], RATE as f32))
        .fold(f64::MIN, f64::max)
}

#[test]
fn our_ready_made_sounds_are_as_loud_as_those_that_were_there() {
    const NEAR: f64 = 2.0;
    // Effects and drums are meant to stand out or stay behind.
    let is_played_as_notes = |group: &str| !["Effects", "Drums"].contains(&group);
    let (ours, others): (Vec<_>, Vec<_>) = presets()
        .filter(|(group, _)| is_played_as_notes(group))
        .partition(|(_, preset)| preset.sound >= OURS);
    let mut levels: Vec<f64> = others.iter().map(|(_, one)| level(one, 60)).collect();
    levels.sort_by(f64::total_cmp);
    let middle = levels[levels.len() / 2];
    let heard = ours.iter().map(|(_, one)| (one.name, level(one, 60)));
    let bad: Vec<_> = heard
        .filter(|(_, level)| (level - middle).abs() > NEAR)
        .collect();
    assert!(!ours.is_empty() && bad.is_empty(), "{middle}: {bad:?}");
}

/// They play one note at a time.
const ALONE: [&str; 2] = ["Big mono", "Little mono"];

/// One of those with one clean wave and this much glide.
fn mono(name: &str, glide: f32) -> Synth {
    let mut synth = Synth::new(RATE, first_parts());
    synth.apply(Event::Ready {
        part: KEYS,
        sound: number(name),
        knobs: knobs(name, glide),
        shape: deck_core::Shape::PLAIN,
    });
    synth
}

fn knobs(name: &str, glide: f32) -> [f32; KNOBS] {
    let clean = if name == "Big mono" {
        ear::pick(3, 6)
    } else {
        ear::pick(0, 7)
    };
    [clean, 0.0, 0.0, glide]
}

fn is_near(sound: &[f32], key: u8) -> bool {
    (pitch(sound) / hz_of(key) - 1.0).abs() < 0.01
}

#[test]
fn only_the_last_key_sounds_and_the_one_below_comes_back() {
    ALONE.into_iter().for_each(goes_back_to_the_key_below);
}

fn goes_back_to_the_key_below(name: &str) {
    let mut synth = mono(name, 0.0);
    for key in [48, 60, 55] {
        synth.apply(on(key));
        let sound = listen(&mut synth, 0.3);
        assert!(is_near(&sound[SECOND / 10..], key), "{key}");
        assert!(loudest(&sound) < 1.0);
    }
    // A key under it that is let go is not heard, and does not come back later.
    synth.apply(off(60));
    assert!(is_near(&listen(&mut synth, 0.3), 55));
    synth.apply(off(55));
    assert!(is_near(&listen(&mut synth, 0.3)[SECOND / 10..], 48));
    synth.apply(off(48));
    listen(&mut synth, 2.0);
    assert!(synth.is_silent());
}

#[test]
fn with_glide_a_note_slides_there_and_without_it_starts_again() {
    ALONE.into_iter().for_each(slides_there);
}

fn slides_there(name: &str) {
    let after = |glide: f32| {
        let mut synth = mono(name, glide);
        synth.apply(on(48));
        let before = listen(&mut synth, 0.5);
        synth.apply(on(60));
        (before, listen(&mut synth, 1.0))
    };
    let (before, slid) = after(0.5);
    let soon = pitch(&slid[SECOND / 100..SECOND / 10]);
    assert!(hz_of(48) * 1.05 < soon && soon < hz_of(60) * 0.8, "{soon}");
    assert!(is_near(&slid[SECOND * 6 / 10..], 60));
    // It goes on without a seam.
    let seam: Vec<f32> = before[before.len() - 100..]
        .iter()
        .chain(&slid[..200])
        .copied()
        .collect();
    assert!(sharpest(&seam) < 1.5 * sharpest(&before[SECOND / 4..]));
    let (_, hit) = after(0.0);
    assert!(is_near(&hit[SECOND / 20..SECOND / 5], 60));
}

fn layer(note: impl Fn(Note) -> Vec<Note>) -> Layer {
    let voice = Part {
        sound: number("Big mono"),
        knobs: knobs("Big mono", 0.4),
        ..first_parts()[usize::from(KEYS)]
    };
    let first = Note {
        at: 0,
        length: BEAT * 2,
        part: KEYS,
        note: 48,
        velocity: 0.8,
        voice,
        extra: Extra::default(),
    };
    Layer {
        notes: note(first),
        ..Layer::default()
    }
}

fn file(layers: Vec<Layer>) -> Vec<f32> {
    let song = Song {
        tempo: 120.0,
        bars: 1,
        layers,
        ..Song::default()
    };
    render(&Arc::new(song), RATE, 1)
}

/// Every layer has a voice of its own, also when they have the same sound.
#[test]
fn two_layers_do_not_take_each_others_note() {
    let one = || layer(|note| vec![note]);
    let other = || {
        layer(|note| {
            vec![Note {
                note: 55,
                at: BEAT,
                ..note
            }]
        })
    };
    let bare = |sound: Vec<f32>| sound.into_iter().map(f32::atanh).collect::<Vec<_>>();
    let [both, one, other] =
        [vec![one(), other()], vec![one()], vec![other()]].map(|layers| bare(file(layers)));
    let apart = both.iter().zip(one.iter().zip(&other));
    let most = apart.map(|(both, (one, other))| (both - one - other).abs());
    assert!(most.fold(0.0, f32::max) < 1e-3);
    assert!(loudest(&other) > 0.1);
}

#[test]
fn recorded_notes_that_overlap_slide_into_each_other_in_the_sound_file() {
    let sound = file(vec![layer(|note| {
        let next = Note {
            note: 60,
            at: BEAT,
            ..note
        };
        vec![note, next]
    })]);
    // A beat is half a second.
    assert!(is_near(&sound[SECOND / 5..SECOND / 2], 48));
    let soon = pitch(&sound[SECOND * 51 / 100..SECOND * 58 / 100]);
    assert!(hz_of(48) * 1.05 < soon && soon < hz_of(60) * 0.9, "{soon}");
    assert!(is_near(&sound[SECOND * 12 / 10..SECOND * 14 / 10], 60));
}

#[test]
fn our_sounds_are_the_same_every_time() {
    for sound in OURS..SOUNDS.len() as u8 {
        let played = || {
            let mut synth = Synth::new(RATE, first_parts());
            synth.apply(Event::Sound { part: KEYS, sound });
            [40, 52, 90].map(|key| {
                synth.apply(on(key));
                listen(&mut synth, 0.3)
            })
        };
        assert!(played() == played(), "{}", SOUNDS[usize::from(sound)].name);
    }
}

/// A wrong number would play another of the 91 under this name.
#[test]
fn every_sound_of_beepbox_is_ready_made_once_under_its_own_name() {
    let sound = &SOUNDS[usize::from(number("BeepBox FM"))];
    let names = sound.dials().next().unwrap().choices();
    let mut ready: Vec<_> = presets()
        .filter(|(_, preset)| preset.sound == number("BeepBox FM"))
        .map(|(_, preset)| {
            let place = names.iter().rposition(|name| name.from <= preset.knobs[0]);
            assert_eq!(preset.knobs[1..], [0.5; KNOBS - 1]);
            (place.unwrap(), preset.name.to_owned())
        })
        .collect();
    ready.sort_unstable();
    let wanted = names.iter().map(|name| name.name.clone()).enumerate();
    assert!(wanted.eq(ready), "{names:?}");
}
