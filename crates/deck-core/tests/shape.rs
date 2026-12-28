//! Measures what the shape of a part does to its sound.
#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::cast_precision_loss
)]

use deck_core::{
    BLOCK, Event, GROUPS, KEYS, Layer, Note, SOUNDS, STEP, Shape, ShapeDial, Song, Synth, changed,
    first_parts, name_of, render,
};
use std::sync::Arc;

const RATE: u32 = 48_000;
const SECOND: usize = 48_000;
const DIALS: [ShapeDial; 4] = [
    ShapeDial::Attack,
    ShapeDial::Release,
    ShapeDial::Cutoff,
    ShapeDial::Resonance,
];
const TIMES: usize = 6;
const FM_PADS: u8 = 2;
const CLASSIC: u8 = 4;
const KICK: u8 = 21;
/// No preset may be louder than this. The deck softens short peaks above 1.
const LOUDEST: f32 = 2.5;

type Turned<'a> = &'a [(ShapeDial, f32)];

fn turn(dial: ShapeDial, value: f32) -> Event {
    Event::Shape {
        part: KEYS,
        dial,
        value,
    }
}

fn press(note: u8) -> Event {
    Event::NoteOn {
        part: KEYS,
        note,
        velocity: 0.8,
    }
}

fn synth(rate: u32, sound: u8, turned: Turned) -> Synth {
    let mut synth = Synth::new(rate, first_parts());
    synth.apply(Event::Sound { part: KEYS, sound });
    for (dial, value) in turned {
        synth.apply(turn(*dial, *value));
    }
    synth
}

fn listen(synth: &mut Synth, seconds: f32) -> Vec<f32> {
    (0..(seconds * RATE as f32) as usize / BLOCK)
        .flat_map(|_| {
            let mut mix = [0.0; BLOCK];
            synth.render(&mut mix);
            mix
        })
        .collect()
}

/// Like `listen`, but it stops when nothing is left to hear.
fn listen_to_the_end(synth: &mut Synth, seconds: f32) -> Vec<f32> {
    (0..(seconds * 10.0) as usize)
        .map_while(|_| (!synth.is_silent()).then(|| listen(synth, 0.1)))
        .flatten()
        .collect()
}

/// A key held for a while, and what is heard after it.
fn play(sound: u8, turned: Turned, held: f32, after: f32) -> [Vec<f32>; 2] {
    let mut synth = synth(RATE, sound, turned);
    synth.apply(press(60));
    let during = listen(&mut synth, held);
    synth.apply(Event::AllOff);
    [during, listen(&mut synth, after)]
}

fn power(sound: &[f32]) -> f32 {
    sound.iter().map(|x| x * x).sum::<f32>() / sound.len() as f32
}

fn loudest(sound: &[f32]) -> f32 {
    sound.iter().fold(0.0, |top, x| top.max(x.abs()))
}

fn roughest(sound: &[f32]) -> f32 {
    sound
        .windows(2)
        .fold(0.0, |most, two| most.max((two[1] - two[0]).abs()))
}

/// Seconds until it stays 40 dB below `top`.
fn length(sound: &[f32], top: f32) -> f32 {
    let last = sound
        .chunks(480)
        .rposition(|part| power(part) > top * top * 1e-4);
    last.map_or(0.0, |at| (at + 1) as f32 / 100.0)
}

/// Seconds until it is half as loud as it gets.
fn rise(sound: &[f32]) -> f32 {
    let parts: Vec<f32> = sound.chunks(480).map(power).collect();
    let top = parts.iter().copied().fold(0.0, f32::max);
    parts.iter().position(|x| *x > top / 4.0).unwrap() as f32 / 100.0
}

/// The power near one frequency.
fn at_hz(sound: &[f32], hz: f32) -> f32 {
    let turn = |at: usize| std::f32::consts::TAU * hz * at as f32 / RATE as f32;
    let window = |at: usize| (std::f32::consts::PI * at as f32 / sound.len() as f32).sin();
    let sum = |wave: fn(f32) -> f32| {
        let each = sound.iter().enumerate();
        each.map(|(at, x)| x * window(at) * wave(turn(at)))
            .sum::<f32>()
            / sound.len() as f32
    };
    sum(f32::sin).powi(2) + sum(f32::cos).powi(2)
}

/// Noise is different every time, so it is played more than once.
fn average(measure: impl Fn() -> f32) -> f32 {
    (0..TIMES).map(|_| measure()).sum::<f32>() / TIMES as f32
}

fn numbers() -> impl Iterator<Item = u8> {
    0..SOUNDS.len() as u8
}

fn name(sound: u8) -> &'static str {
    SOUNDS[usize::from(sound)].name
}

/// Drums, strings and bells are never ended by their key.
fn rings(sound: u8) -> bool {
    let mut dials = SOUNDS[usize::from(sound)].dials();
    !dials.any(|dial| dial.name == "Fades out")
}

/// These are over too soon to measure.
const OVER_SOON: [&str; 3] = ["Donk", "Stab", "Quick synth"];
/// These fade while their key is held, so a long release makes them last less long.
const DIE_AWAY: [&str; 3] = ["Booming bass", "House piano", "Six waves"];
/// These are struck or plucked, and gone soon whatever the key does.
const STRUCK: [&str; 9] = [
    "Round guitar",
    "Bright guitar",
    "Soft bass guitar",
    "Plucked keys",
    "Hollow string",
    "Short pluck",
    "Warm electric piano",
    "Barking electric piano",
    "Struck bar",
];
/// By themselves they fade for longer than this. A dial that asks for less than that leaves them as they are.
const LONG: f32 = 0.6;

#[test]
fn a_sound_that_lasts_starts_as_slowly_as_the_attack_says() {
    for sound in [CLASSIC, 5, 9, 12] {
        let [at_once, soon, slowly] = [0.0, 0.5, 1.0]
            .map(|value| rise(&play(sound, &[(ShapeDial::Attack, value)], 4.0, 0.0)[0]));
        assert!(at_once < 0.05, "{} {at_once}", name(sound));
        assert!((0.15..0.35).contains(&soon), "{} {soon}", name(sound));
        assert!((0.8..1.3).contains(&slowly), "{} {slowly}", name(sound));
    }
}

#[test]
fn every_sound_starts_softer_with_an_attack() {
    for sound in numbers() {
        let [plain, soft] = [0.0, 0.7].map(|value| {
            average(|| power(&play(sound, &[(ShapeDial::Attack, value)], 0.1, 0.0)[0]))
        });
        assert!(soft < plain * 0.05, "{} {plain} {soft}", name(sound));
    }
}

#[test]
fn every_sound_can_be_cut_short() {
    for sound in numbers() {
        let turned = [(ShapeDial::Release, 0.0)];
        let mut synth = synth(RATE, sound, &turned);
        synth.apply(press(60));
        listen(&mut synth, 0.05);
        synth.apply(Event::AllOff);
        listen(&mut synth, 0.05);
        assert!(synth.is_silent(), "{}", name(sound));
    }
}

#[test]
fn a_sound_fades_as_slowly_as_the_release_says() {
    let mut bad = vec![];
    let left_out = |sound: u8| sound <= FM_PADS || rings(sound) || OVER_SOON.contains(&name(sound));
    for sound in numbers().filter(|sound| !left_out(*sound)) {
        let lengths = [0.1, 0.5, 0.75, 1.0].map(|value| {
            average(|| {
                let mut synth = synth(RATE, sound, &[(ShapeDial::Release, value)]);
                synth.apply(press(60));
                let during = listen(&mut synth, 0.5);
                synth.apply(Event::AllOff);
                let after = listen_to_the_end(&mut synth, 12.0);
                length(&after, power(&during[during.len() / 2..]).sqrt())
            })
        });
        let [shortest, own, longer, longest] = lengths;
        let (more, least) = if STRUCK.contains(&name(sound)) {
            (0.1, 0.0)
        } else if DIE_AWAY.contains(&name(sound)) {
            (0.5, 1.0)
        } else {
            (0.5, 2.0)
        };
        let is_longer = own < longer || (own > LONG && own <= longer);
        if !(shortest <= 0.2 && is_longer && longer + more < longest && longest > least) {
            bad.push(format!("{} {lengths:?}", name(sound)));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Many FM sounds fade while their key is held, so a long release can't always make them last.
#[test]
fn a_ready_made_fm_sound_never_ends_sooner_with_a_longer_release() {
    let mut bad = vec![];
    let presets = GROUPS.iter().flat_map(|group| group.presets);
    for preset in presets.filter(|preset| preset.sound <= FM_PADS) {
        let lengths = [0.1, 0.5, 0.75, 1.0].map(|release| {
            let mut synth = Synth::new(RATE, first_parts());
            synth.apply(Event::Ready {
                part: KEYS,
                sound: preset.sound,
                knobs: preset.knobs,
                shape: preset.shape,
            });
            synth.apply(turn(ShapeDial::Release, release));
            synth.apply(press(60));
            let during = listen(&mut synth, 0.3);
            synth.apply(Event::AllOff);
            length(&listen_to_the_end(&mut synth, 12.0), loudest(&during) / 2.0)
        });
        let [shortest, own, longer, longest] = lengths;
        let is_organ = preset.name.contains("organ");
        if shortest > 0.15
            || longer < own - 0.05
            || longest < longer - 0.05
            || (is_organ && longest < own + 0.5)
        {
            bad.push(format!("{} {lengths:?}", preset.name));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// The middle must not be a place where the sound suddenly changes.
#[test]
fn around_the_middle_the_release_changes_little() {
    for sound in [1, FM_PADS, CLASSIC] {
        let [below, own, above] = [0.49, 0.5, 0.51].map(|value| {
            let [during, after] = play(sound, &[(ShapeDial::Release, value)], 0.5, 6.0);
            length(&after, loudest(&during))
        });
        assert!((below / own - 1.0).abs() < 0.15, "{below} {own}");
        assert!((above / own - 1.0).abs() < 0.15, "{above} {own}");
    }
}

#[test]
fn a_drum_is_not_made_longer_by_its_key() {
    let play = |value| play(KICK, &[(ShapeDial::Release, value)], 0.05, 1.0);
    assert_eq!(play(0.5), play(1.0));
}

#[test]
fn the_filter_takes_away_what_is_high() {
    let highs = |sound: &[f32]| {
        let change: Vec<f32> = sound.windows(2).map(|two| two[1] - two[0]).collect();
        power(&change)
    };
    for sound in numbers() {
        let [open, half, closed] = [1.0, 0.4, 0.0].map(|value| {
            average(|| highs(&play(sound, &[(ShapeDial::Cutoff, value)], 1.0, 0.0)[0]))
        });
        assert!(half < open, "{}", name(sound));
        assert!(closed < open * 0.02, "{} {open} {closed}", name(sound));
    }
}

#[test]
fn the_filter_falls_12_db_an_octave_and_leaves_what_is_low() {
    let heard = |turned: Turned| play(CLASSIC, turned, 2.0, 0.0)[0][SECOND..].to_vec();
    let open = heard(&[]);
    // A cutoff of about 1100 Hz, two octaves above the key.
    let filtered = heard(&[(ShapeDial::Cutoff, 0.5)]);
    let key = 261.626;
    let left =
        |times: f32| 10.0 * (at_hz(&filtered, key * times) / at_hz(&open, key * times)).log10();
    assert!(left(1.0).abs() < 0.5);
    assert!((-15.0..-9.0).contains(&left(8.0)));
    assert!((-15.0..-9.0).contains(&(left(16.0) - left(8.0))));
}

#[test]
fn resonance_lifts_what_is_at_the_cutoff() {
    let key = 261.626;
    let ratio = |resonance| {
        let turned = [(ShapeDial::Cutoff, 0.49), (ShapeDial::Resonance, resonance)];
        let [sound, _] = play(CLASSIC, &turned, 2.0, 0.0);
        let sound = &sound[SECOND..];
        10.0 * (at_hz(sound, key * 4.0) / at_hz(sound, key)).log10()
    };
    assert!((9.0..15.0).contains(&(ratio(1.0) - ratio(0.0))));
}

#[test]
fn a_shaped_sound_stays_in_tune() {
    let peak = |sound: &[f32]| {
        (-40_i8..=40)
            .map(|step| 261.626 * (f32::from(step) / 480.0).exp2())
            .max_by(|a, b| at_hz(sound, *a).total_cmp(&at_hz(sound, *b)))
            .unwrap()
    };
    let turned = [
        (ShapeDial::Attack, 0.3),
        (ShapeDial::Release, 1.0),
        (ShapeDial::Cutoff, 0.4),
        (ShapeDial::Resonance, 1.0),
    ];
    for sound in [CLASSIC, 1] {
        let plain = peak(&play(sound, &[], 1.0, 0.0)[0]);
        let [during, after] = play(sound, &turned, 1.0, 1.0);
        for heard in [&during, &after] {
            let cents = 1200.0 * (peak(heard) / plain).log2();
            assert!(cents.abs() < 5.1, "{} {cents}", name(sound));
        }
    }
}

/// A low, round tone, so that a click stands out.
fn hum(turned: Turned) -> Synth {
    let mut synth = synth(RATE, CLASSIC, turned);
    synth.apply(Event::Knob {
        part: KEYS,
        knob: 1,
        value: 0.3,
    });
    synth
}

#[test]
fn a_dial_that_is_turned_during_a_note_does_not_click() {
    for dial in DIALS {
        for (from, to) in [(0.0, 1.0), (1.0, 0.0), (0.4, 0.6), (0.6, 0.4)] {
            for held in [true, false] {
                let mut synth = hum(&[
                    (ShapeDial::Attack, 0.4),
                    (ShapeDial::Release, 0.8),
                    (ShapeDial::Cutoff, 0.7),
                    (dial, from),
                ]);
                synth.apply(press(36));
                let mut plain = hum(&[]);
                plain.apply(press(36));
                let usual = roughest(&listen(&mut plain, 1.0)[4_800..]);
                listen(&mut synth, 0.15);
                if !held {
                    synth.apply(Event::AllOff);
                }
                let before = listen(&mut synth, 0.05);
                synth.apply(turn(dial, to));
                let sound = [before, listen(&mut synth, 0.3)].concat();
                let rough = roughest(&sound);
                assert!(
                    rough < usual * 1.6,
                    "{dial:?} {from} {to} {held}: {rough} {usual}"
                );
            }
        }
    }
}

#[test]
fn a_shaped_note_starts_and_ends_without_a_click() {
    let mut synth = hum(&[]);
    synth.apply(press(36));
    let plain = listen(&mut synth, 1.0)[4_800..].to_vec();
    let mut synth = hum(&[(ShapeDial::Attack, 0.1), (ShapeDial::Release, 0.0)]);
    synth.apply(press(36));
    let during = listen(&mut synth, 0.3);
    synth.apply(Event::AllOff);
    let sound = [during, listen(&mut synth, 0.2)].concat();
    assert!(roughest(&sound) < roughest(&plain) * 1.6);
    assert!(sound[0].abs() < 1e-3 && loudest(&sound[sound.len() - 480..]) < 1e-6);
}

/// More notes than there are voices, so each new one takes a voice that still sounds.
#[test]
fn a_voice_that_is_taken_over_does_not_click() {
    let rough = |attack: f32| {
        let mut synth = hum(&[(ShapeDial::Attack, attack), (ShapeDial::Release, 1.0)]);
        let sound: Vec<f32> = (0..40_u8)
            .flat_map(|at| {
                synth.apply(press(30 + at % 14));
                listen(&mut synth, 0.05)
            })
            .collect();
        roughest(&sound[SECOND..])
    };
    let [plain, soft] = [0.0, 0.3].map(rough);
    assert!(soft < plain * 1.2, "{plain} {soft}");
}

#[test]
fn every_sound_is_safe_at_every_corner_and_rate() {
    for rate in [22_050, 44_100, 48_000, 96_000] {
        for corner in 0..16_u8 {
            let turned: Vec<_> = (0..)
                .zip(DIALS)
                .map(|(bit, dial)| (dial, f32::from(corner >> bit & 1)))
                .collect();
            for sound in numbers() {
                let mut synth = synth(rate, sound, &turned);
                for note in [0, 60, 127] {
                    synth.apply(press(note));
                    for block in 0..600 {
                        if block == 300 {
                            synth.apply(Event::AllOff);
                        }
                        let mut mix = [0.0; BLOCK];
                        synth.render(&mut mix);
                        // The lowest and highest notes of some sounds are too loud by themselves.
                        let most = if note == 60 { LOUDEST } else { f32::MAX };
                        assert!(
                            mix.iter().all(|x| x.abs() < most),
                            "{} {rate} {turned:?} {note}",
                            name(sound)
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn no_ready_made_sound_gets_too_loud_with_the_filter() {
    for preset in GROUPS.iter().flat_map(|group| group.presets) {
        for cutoff in [0.3, 0.4, 0.5, 0.6, 0.8, 1.0] {
            let mut synth = Synth::new(RATE, first_parts());
            synth.apply(Event::Ready {
                part: KEYS,
                sound: preset.sound,
                knobs: preset.knobs,
                shape: preset.shape,
            });
            synth.apply(turn(ShapeDial::Cutoff, cutoff));
            synth.apply(turn(ShapeDial::Resonance, 1.0));
            synth.apply(press(60));
            let loud = loudest(&listen(&mut synth, 1.0));
            assert!(loud < LOUDEST, "{} {cutoff} {loud}", preset.name);
        }
    }
}

#[test]
fn every_shaped_sound_ends() {
    for sound in numbers() {
        let turned = [(ShapeDial::Attack, 1.0), (ShapeDial::Release, 1.0)];
        let mut synth = synth(RATE, sound, &turned);
        synth.apply(press(60));
        listen(&mut synth, 0.5);
        synth.apply(Event::AllOff);
        listen(&mut synth, 25.0);
        assert!(synth.is_silent(), "{}", name(sound));
    }
}

#[test]
fn a_shaped_sound_keeps_its_name() {
    let [mut part, ..] = first_parts();
    part.shape.cutoff = 0.3;
    assert_eq!(name_of(&part), "Grand piano");
}

#[test]
fn a_picked_sound_loses_the_shape_of_the_one_before() {
    let shaped = DIALS
        .into_iter()
        .fold(first_parts(), |parts, dial| changed(parts, turn(dial, 0.3)));
    assert_eq!(
        shaped[0].shape,
        Shape {
            attack: 0.3,
            release: 0.3,
            cutoff: 0.3,
            resonance: 0.3
        }
    );
    let ready = Event::Ready {
        part: KEYS,
        sound: 1,
        knobs: [0.5; 4],
        shape: Shape::PLAIN,
    };
    for event in [
        ready,
        Event::Sound {
            part: KEYS,
            sound: 1,
        },
    ] {
        assert_eq!(changed(shaped, event)[0].shape, Shape::default());
    }
    let knob = Event::Knob {
        part: KEYS,
        knob: 1,
        value: 0.2,
    };
    assert_eq!(changed(shaped, knob)[0].shape, shaped[0].shape);
}

#[test]
fn a_shape_stays_in_range() {
    let parts = first_parts();
    for dial in DIALS {
        assert_eq!(changed(parts, turn(dial, f32::NAN)), parts);
        let nowhere = Event::Shape {
            part: 99,
            dial,
            value: 0.3,
        };
        assert_eq!(changed(parts, nowhere), parts);
    }
    let high = changed(parts, turn(ShapeDial::Attack, 7.0));
    assert_eq!(high[0].shape.attack, 1.0);
}

#[test]
fn a_song_with_a_shape_out_of_range_is_not_played() {
    assert!(Song::default().is_sound());
    let turns: [fn(&mut Shape) -> &mut f32; 4] = [
        |shape| &mut shape.attack,
        |shape| &mut shape.release,
        |shape| &mut shape.cutoff,
        |shape| &mut shape.resonance,
    ];
    for turn in turns {
        for wrong in [-0.1, 1.1, f32::NAN] {
            let mut song = Song::default();
            *turn(&mut song.parts[3].shape) = wrong;
            assert!(!song.is_sound(), "{:?}", song.parts[3].shape);
        }
    }
}

#[test]
fn a_ready_made_sound_with_a_wrong_shape_is_kept_out_or_brought_into_range() {
    let parts = first_parts();
    let picked = |cutoff| {
        let shape = Shape {
            cutoff,
            ..Shape::PLAIN
        };
        let ready = Event::Ready {
            part: KEYS,
            sound: 1,
            knobs: [0.5; 4],
            shape,
        };
        changed(parts, ready)
    };
    assert_eq!(picked(f32::NAN), parts);
    assert_eq!(picked(-3.0)[0].shape.cutoff, 0.0);
    assert_eq!(picked(3.0)[0].shape, Shape::PLAIN);
}

#[test]
fn a_layer_keeps_the_shape_it_was_recorded_with() {
    let song = |recorded: Shape, now: Shape| {
        let mut parts = first_parts();
        parts[0].sound = CLASSIC;
        let voice = deck_core::Part {
            shape: recorded,
            ..parts[0]
        };
        parts[0].shape = now;
        let note = Note {
            at: 0,
            length: STEP,
            part: KEYS,
            note: 60,
            velocity: 0.8,
            voice,
        };
        let song = Song {
            bars: 1,
            parts: parts.to_vec(),
            layers: vec![Layer {
                notes: vec![note],
                ..Layer::default()
            }],
            ..Song::default()
        };
        render(&Arc::new(song), RATE, 1)
    };
    let plain = Shape::default();
    let dark = Shape {
        cutoff: 0.2,
        ..plain
    };
    assert_eq!(song(dark, plain), song(dark, dark));
    assert_ne!(song(dark, plain), song(plain, plain));
}
