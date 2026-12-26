//! Measures whether the sounds do what the words on their dials say.
#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::cast_precision_loss
)]

use deck_core::{
    BLOCK, Event, GROUPS, KEYS, Part, Preset, SOUNDS, Shape, Sound, Synth, first_parts, name_of,
};

const RATE: u32 = 48_000;
const SECOND: usize = 48_000;
/// Noise and plucks differ every time, so they are played more than once.
const TIMES: usize = 6;
/// Made of noise or of clashing tones, so they have no note to measure.
const NO_NOTE: [&str; 8] = [
    "Swarm",
    "Wind",
    "Rain",
    "Bells",
    "Kick",
    "Snare",
    "Hi-hat",
    "Robot voice",
];

fn play(sound: u8, note: u8, dials: &[(u8, f32)]) -> Vec<f32> {
    let knobs = dials.iter().map(|(knob, value)| Event::Knob {
        part: KEYS,
        knob: *knob,
        value: *value,
    });
    let chosen = [Event::Sound { part: KEYS, sound }];
    heard(chosen.into_iter().chain(knobs), note)
}

fn ready(preset: &Preset, note: u8) -> Vec<f32> {
    let Preset {
        sound,
        knobs,
        shape,
        ..
    } = *preset;
    let chosen = Event::Ready {
        part: KEYS,
        sound,
        knobs,
        shape,
    };
    heard_for(3, [chosen], note)
}

fn heard(settings: impl IntoIterator<Item = Event>, note: u8) -> Vec<f32> {
    heard_for(12, settings, note)
}

/// A key that is held for the first second.
fn heard_for(seconds: usize, settings: impl IntoIterator<Item = Event>, note: u8) -> Vec<f32> {
    let mut synth = Synth::new(RATE, first_parts());
    for setting in settings {
        synth.apply(setting);
    }
    synth.apply(Event::NoteOn {
        part: KEYS,
        note,
        velocity: 0.8,
    });
    (0..seconds * SECOND / BLOCK)
        .flat_map(|block| {
            if block == SECOND / BLOCK {
                synth.apply(Event::NoteOff { part: KEYS, note });
            }
            let mut mix = [0.0; BLOCK];
            synth.render(&mut mix);
            mix
        })
        .collect()
}

fn power(sound: &[f32]) -> f32 {
    sound.iter().map(|x| x * x).sum::<f32>() / sound.len() as f32
}

/// The middle of the sound's energy, in Hz.
fn brightness(sound: &[f32]) -> f32 {
    let change: Vec<f32> = sound.windows(2).map(|two| two[1] - two[0]).collect();
    (power(&change) / power(sound).max(1e-12)).sqrt() * RATE as f32 / std::f32::consts::TAU
}

/// Seconds until it stays 40 dB below its loudest.
fn length(sound: &[f32]) -> f32 {
    let parts: Vec<f32> = sound.chunks(480).map(power).collect();
    let top = parts.iter().fold(0.0_f32, |a, b| a.max(*b));
    parts.iter().rposition(|x| *x > top * 1e-4).unwrap_or(0) as f32 / 100.0
}

/// How loud the loudest tenth of a second is, in dB. The ear hears less of what is very low.
fn loudness(sound: &[f32]) -> f32 {
    let follow = 1.0 - (-std::f32::consts::TAU * 200.0 / RATE as f32).exp();
    let mut low = 0.0;
    let heard: Vec<f32> = sound
        .iter()
        .map(|x| {
            low += follow * (x - low);
            x - low
        })
        .collect();
    let loudest = heard
        .chunks(SECOND / 10)
        .map(power)
        .fold(1e-12_f32, f32::max);
    10.0 * loudest.log10()
}

/// How many cents a sound is above this many Hz, up to 60.
fn cents_off(sound: &[f32], hz: f32) -> i16 {
    // Eight waves show a small difference better than one.
    let alike = |cents: i16| repeats(sound, hz / 8.0 * (f32::from(cents) / 1200.0).exp2());
    (-60..=60)
        .max_by(|a, b| alike(*a).total_cmp(&alike(*b)))
        .unwrap()
}

fn ready_made() -> impl Iterator<Item = &'static Preset> {
    GROUPS.iter().flat_map(|group| group.presets)
}

/// How alike the sound is to itself one wave of this many Hz later. 1 is the same.
fn repeats(sound: &[f32], hz: f32) -> f32 {
    let lag = RATE as f32 / hz;
    let (whole, part) = (lag as usize, lag.fract());
    let (mut same, mut a2, mut b2) = (0.0, 0.0, 0.0);
    for at in 0..8_000 {
        let a = sound[at];
        let b = sound[at + whole] * (1.0 - part) + sound[at + whole + 1] * part;
        same += a * b;
        a2 += a * a;
        b2 += b * b;
    }
    same / (a2 * b2).sqrt().max(1e-9)
}

fn average(sound: u8, dials: &[(u8, f32)], measure: impl Fn(&[f32]) -> f32) -> f32 {
    (0..TIMES)
        .map(|_| measure(&play(sound, 60, dials)))
        .sum::<f32>()
        / TIMES as f32
}

fn sounds() -> impl Iterator<Item = (u8, &'static Sound)> {
    (0..).zip(&SOUNDS)
}

/// The numbers of the dials with this name.
fn dials(sound: &Sound, name: &str) -> Vec<u8> {
    (0..)
        .zip(sound.dials())
        .filter(|(_, dial)| dial.name == name)
        .map(|(at, _)| at)
        .collect()
}

#[test]
fn a_key_plays_its_own_note() {
    let mut bad = vec![];
    for (number, sound) in sounds().filter(|(_, sound)| !NO_NOTE.contains(&sound.name)) {
        // Other chords have notes of their own.
        let octaves: Vec<_> = dials(sound, "Chord")
            .into_iter()
            .map(|dial| (dial, 0.0))
            .collect();
        for note in [48_u8, 60, 67] {
            let hz = 440.0 * ((f32::from(note) - 69.0) / 12.0).exp2();
            let played = play(number, note, &octaves);
            // A chord or a bass repeats at a lower octave of the key.
            let best = [1.0, 2.0, 4.0, 8.0, 16.0]
                .map(|down| repeats(&played[SECOND / 4..], hz / down))
                .into_iter()
                .fold(0.0, f32::max);
            if best < 0.8 {
                bad.push(format!("{} {note} {best:.2}", sound.name));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn dials_do_what_their_words_say() {
    let mut bad = vec![];
    for (number, sound) in sounds() {
        for (name, measure, least) in [
            ("Brightness", brightness as fn(&[f32]) -> f32, 1.2),
            ("Length", length, 1.3),
            ("Fades out", length, 1.1),
        ] {
            for dial in dials(sound, name) {
                let [low, high] =
                    [0.1, 0.9].map(|value| average(number, &[(dial, value)], measure));
                if high < low * least {
                    bad.push(format!("{} {name}: {low:.2} to {high:.2}", sound.name));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn rain_and_wind_fade_as_slowly_as_the_dial_says() {
    let after = |sound: &[f32]| power(&sound[SECOND * 5 / 4..SECOND * 3]);
    for (number, sound) in sounds().filter(|(_, sound)| ["Rain", "Wind"].contains(&sound.name)) {
        let [quickly, slowly] = [0.1, 0.9].map(|value| average(number, &[(3, value)], after));
        assert!(
            slowly > quickly * 3.0,
            "{}: {quickly} to {slowly}",
            sound.name
        );
    }
}

/// It is quiet between its drops, and that must not end the note.
#[test]
fn rain_falls_for_as_long_as_the_key_is_held() {
    let (rain, _) = sounds().find(|(_, sound)| sound.name == "Rain").unwrap();
    for drops in [0.0, 0.25, 0.6] {
        let mut synth = Synth::new(RATE, first_parts());
        for event in [
            Event::Sound {
                part: KEYS,
                sound: rain,
            },
            Event::Knob {
                part: KEYS,
                knob: 1,
                value: drops,
            },
            Event::NoteOn {
                part: KEYS,
                note: 60,
                velocity: 0.8,
            },
        ] {
            synth.apply(event);
        }
        let mut heard = |seconds: usize| {
            (0..seconds * SECOND / BLOCK).fold(0.0_f32, |loudest, _| {
                let mut mix = [0.0; BLOCK];
                synth.render(&mut mix);
                mix.iter().fold(loudest, |a, b| a.max(b.abs()))
            })
        };
        heard(10);
        assert!(heard(10) > 0.01, "{drops}");
        synth.apply(Event::NoteOff {
            part: KEYS,
            note: 60,
        });
        for _ in 0..20 * SECOND / BLOCK {
            synth.render(&mut [0.0; BLOCK]);
        }
        assert!(synth.is_silent(), "{drops} never ends");
    }
}

#[test]
fn wind_goes_from_a_rumble_to_brighter() {
    let [rumble, whoosh] = [0.0, 1.0].map(|kind| average(17, &[(0, kind), (2, 0.0)], brightness));
    assert!(whoosh > rumble * 1.2, "{rumble} to {whoosh}");
}

/// The game chip can also step through a chord by itself. Then a key plays another note each time.
#[test]
fn a_key_sounds_the_same_every_time() {
    let (game_chip, _) = sounds()
        .find(|(_, sound)| sound.name == "Game chip")
        .unwrap();
    let mut synth = Synth::new(RATE, first_parts());
    synth.apply(Event::Sound {
        part: KEYS,
        sound: game_chip,
    });
    synth.apply(Event::Knob {
        part: KEYS,
        knob: 0,
        value: 0.3,
    });
    let heard = [(); 14].map(|()| {
        synth.apply(Event::NoteOn {
            part: KEYS,
            note: 60,
            velocity: 0.8,
        });
        let mut sound = vec![];
        for block in 0..SECOND / BLOCK {
            if block == SECOND / BLOCK / 4 {
                synth.apply(Event::NoteOff {
                    part: KEYS,
                    note: 60,
                });
            }
            let mut mix = [0.0; BLOCK];
            synth.render(&mut mix);
            sound.extend(mix);
        }
        brightness(&sound[2_000..10_000])
    });
    assert!(
        heard.iter().all(|one| (one / heard[0] - 1.0).abs() < 0.1),
        "{heard:?}"
    );
}

#[test]
fn every_ready_made_sound_is_heard_and_none_is_far_too_loud() {
    let mut bad = vec![];
    for preset in ready_made() {
        for note in [36, 60, 84] {
            let sound = ready(preset, note);
            let loudest = sound.iter().fold(0.0_f32, |a, b| a.max(b.abs()));
            // The deck softens short peaks above 1. High drops of rain can be higher still.
            let most = if note == 60 { 2.5 } else { 8.0 };
            if !(0.05..most).contains(&loudest) {
                bad.push(format!("{} {note} {loudest}", preset.name));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Going from one to the next must not be a shock, and not sound broken.
#[test]
fn ready_made_sounds_are_about_as_loud_as_each_other() {
    const NEAR: f32 = 17.0;
    let level = |preset: &Preset| {
        let all = (0..TIMES).map(|_| loudness(&ready(preset, 60)));
        all.sum::<f32>() / TIMES as f32
    };
    let all: Vec<_> = ready_made()
        .map(|preset| (preset.name, level(preset)))
        .collect();
    let mut levels: Vec<f32> = all.iter().map(|(_, level)| *level).collect();
    levels.sort_by(f32::total_cmp);
    let middle = levels[levels.len() / 2];
    let bad: Vec<_> = all
        .iter()
        .filter(|(_, level)| (level - middle).abs() > NEAR)
        .collect();
    assert!(bad.is_empty(), "{middle}: {bad:#?}");
}

/// Noise, metal, drums and chords have no single note.
const NOT_ONE_NOTE: [&str; 3] = ["Chords", "Effects", "Drums"];
const METAL: [&str; 7] = [
    "Handbells",
    "Big bell",
    "Tubular bells",
    "Gong",
    "Clanging metal",
    "Clanging bell",
    "Metal wave",
];

/// These are up to a fifth of a semitone off in the banks they come from.
const A_LITTLE_OFF: [&str; 6] = [
    "Synth clavinet",
    "Big church organ",
    "Deep bass",
    "Old film",
    "Old synth",
    "Texture",
];
/// Its waves drift so far apart that it has no steady pitch.
const DRIFTS: &str = "Planets";

#[test]
fn a_ready_made_sound_is_in_tune() {
    let mut bad = vec![];
    for preset in GROUPS
        .iter()
        .filter(|group| !NOT_ONE_NOTE.contains(&group.name))
        .flat_map(|group| group.presets)
        .filter(|preset| !METAL.contains(&preset.name))
    {
        let played = ready(preset, 60);
        let hz = 440.0 * (-9.0_f32 / 12.0).exp2();
        let best = [1.0, 2.0, 4.0]
            .map(|down| repeats(&played[SECOND / 10..], hz / down))
            .into_iter()
            .fold(0.0, f32::max);
        if best < 0.8 {
            bad.push(format!("{} {best:.2}", preset.name));
        }
        let most = if A_LITTLE_OFF.contains(&preset.name) {
            22
        } else {
            10
        };
        let cents = usual_cents_off(preset, hz);
        if preset.name != DRIFTS && cents.abs() > most {
            bad.push(format!("{} {cents} cents", preset.name));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// The middle of a few plays, because a plucked string begins with other noise every time.
fn usual_cents_off(preset: &Preset, hz: f32) -> i16 {
    let mut all = [(); 5].map(|()| cents_off(&ready(preset, 60)[SECOND / 10..], hz));
    all.sort_unstable();
    all[2]
}

/// A name that is gone would leave out nothing, and nobody would see it.
#[test]
fn what_is_left_out_is_still_there() {
    let synths = SOUNDS.map(|sound| sound.name);
    assert!(NO_NOTE.iter().all(|name| synths.contains(name)));
    let groups = GROUPS.map(|group| group.name);
    assert!(NOT_ONE_NOTE.iter().all(|name| groups.contains(name)));
    let ready: Vec<_> = ready_made().map(|preset| preset.name).collect();
    for name in METAL.iter().chain(&A_LITTLE_OFF).chain([&DRIFTS]) {
        assert!(ready.contains(name), "{name}");
    }
}

/// Only what somebody can hear may use up the loudness.
#[test]
fn a_ready_made_sound_does_not_rumble_below_what_can_be_heard() {
    let mut bad = vec![];
    for preset in ready_made() {
        let played = ready(preset, 60);
        let slow: Vec<f32> = played[..2 * SECOND]
            .chunks(SECOND / 10)
            .map(|part| part.iter().sum::<f32>() / part.len() as f32)
            .collect();
        let share = power(&slow) / power(&played[..2 * SECOND]);
        if share > 0.03 {
            bad.push(format!("{} {share:.3}", preset.name));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn a_ready_made_sound_has_a_name_of_its_own_until_a_knob_is_turned() {
    let mut names = std::collections::BTreeSet::new();
    let [first, ..] = first_parts();
    for preset in ready_made() {
        let part = Part {
            sound: preset.sound,
            knobs: preset.knobs,
            ..first
        };
        assert_eq!(name_of(&part), preset.name);
        assert!(names.insert(preset.name), "{} is there twice", preset.name);
        let mut turned = part;
        turned.knobs[1] = (turned.knobs[1] - 0.5).abs() / 2.0 + 0.11;
        assert_eq!(name_of(&turned), SOUNDS[usize::from(preset.sound)].name);
    }
    assert_eq!(name_of(&first), "Grand piano");
}

/// Both are in the list. A part with this name must not be one of two different sounds.
#[test]
fn a_ready_made_sound_has_the_name_of_a_synth_only_when_that_synth_makes_it() {
    let mut names = std::collections::BTreeSet::new();
    assert!(SOUNDS.iter().all(|sound| names.insert(sound.name)));
    for preset in ready_made() {
        let same = SOUNDS.iter().position(|sound| sound.name == preset.name);
        assert!(
            same.is_none_or(|synth| synth == usize::from(preset.sound)),
            "{} is also another synth",
            preset.name
        );
    }
}

#[test]
fn a_ready_made_sound_is_chosen_at_once_and_only_when_it_exists() {
    let before = first_parts();
    let ready = |sound, knob| {
        let knobs = [knob; 4];
        deck_core::changed(
            before,
            Event::Ready {
                part: 3,
                sound,
                knobs,
                shape: Shape::PLAIN,
            },
        )
    };
    let after = ready(2, 2.0);
    assert_eq!((after[3].sound, after[3].knobs), (2, [1.0; 4]));
    assert_eq!(ready(99, 0.5), before);
    assert_eq!(ready(2, f32::NAN), before);
}

#[test]
fn a_ready_made_sound_is_in_the_middle_of_its_place_in_a_list() {
    for (name, wanted) in [
        ("Grand piano", "GRD PIANO1"),
        ("Happy chord", "Major"),
        ("Sad strings", "Minor"),
        ("Dreamy chord", "Major 7"),
        ("Open chord", "Fifth"),
        ("Counting robot", "Numbers"),
    ] {
        let preset = ready_made().find(|preset| preset.name == name).unwrap();
        let list = SOUNDS[usize::from(preset.sound)].dials().next().unwrap();
        let choices = list.choices();
        let at = choices.iter().position(|one| one.name == wanted).unwrap();
        // The dial goes a little past the last one.
        let end = choices.get(at + 1).map_or(1.0 / 1.02, |next| next.from);
        let middle = f32::midpoint(choices[at].from, end);
        assert!((preset.knobs[0] - middle).abs() < 0.002, "{name} {middle}");
    }
}
