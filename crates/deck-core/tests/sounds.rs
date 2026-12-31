//! Measures whether the sounds do what the words on their dials say.
#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::cast_precision_loss
)]

mod later_noise;

use deck_core::{
    BLOCK, Event, GROUPS, Group, KEYS, Part, Preset, SOUNDS, Shape, Sound, Synth, first_parts,
    loudest, name_of,
};
use later_noise::after_notes;

const RATE: u32 = 48_000;
const SECOND: usize = 48_000;
/// Every note of noise or of a plucked string is a little different, so more than one is played.
const TIMES: usize = 6;
/// Made of noise or of clashing tones, so they have no note to measure.
const NO_NOTE: [&str; 46] = [
    "Swarm",
    "Wind",
    "Rain",
    "Bells",
    "Kick",
    "Snare",
    "Hi-hat",
    "Robot voice",
    "Machine snare",
    "Clap",
    "Machine hat",
    "Open machine hat",
    "Crash cymbal",
    "Ride cymbal",
    "Rim shot",
    "Shaker",
    "Tambourine",
    "Clanging lead",
    "Drifting saws",
    "Noise",
    "Tuned rain",
    "Gusty wind",
    "Deep snare",
    "Crisp snare",
    "Dusty clap",
    "Wooden rim",
    "Dry maracas",
    "Buzzing cymbal",
    "Tin hat",
    "Open tin hat",
    "Whispering hat",
    "Maraca",
    "Cabasa",
    "Shekere",
    "Jingle ring",
    "Sleigh bells",
    "Bamboo chimes",
    "Angklung",
    "Sandpaper",
    "Drinks can",
    "Breaking sticks",
    "Step in snow",
    "Step on gravel",
    "Coin in a mug",
    // These two slide and tremble too much for this. `more_sounds.rs` measures them more exactly.
    "Singing saw",
    "Referee whistle",
];
/// Too short to measure as it comes.
const SHORT: [&str; 4] = ["Conga", "Tall conga", "Claves", "Round kick"];
/// Over before its key is let go here. Another test measures how it fades.
const DIES_AWAY: [&str; 4] = ["Donk", "Stab", "Quick synth", "Short pluck"];
/// Their brightness does less than that of the others. The first three are thin metal, with nothing low in it that would
/// be left when they are dark. The last one is nearly a single low wave, with little above it to make brighter or darker.
const BRIGHT_ALREADY: [&str; 4] = [
    "Buzzing cymbal",
    "Tin hat",
    "Open tin hat",
    "Barking electric piano",
];
/// The first one that Score makes. Before it are those of Plaits.
const SCORE: u8 = 24;
/// The first one of the second lot, whose knobs are measured in `more_sounds.rs`.
const SECOND_LOT: u8 = 55;

fn turned(sound: u8, dials: &[(u8, f32)]) -> impl Iterator<Item = Event> {
    let knobs = dials.iter().map(|(knob, value)| Event::Knob {
        part: KEYS,
        knob: *knob,
        value: *value,
    });
    let chosen = [Event::Sound { part: KEYS, sound }];
    chosen.into_iter().chain(knobs)
}

fn play(sound: u8, note: u8, dials: &[(u8, f32)]) -> Vec<f32> {
    heard(turned(sound, dials), note)
}

fn ready(preset: &Preset, note: u8) -> Vec<f32> {
    ready_after(0, preset, note)
}

/// With the noise that it has after this many other notes.
fn ready_after(before: usize, preset: &Preset, note: u8) -> Vec<f32> {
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
    heard_for(3, after_notes(before).chain([chosen]), note)
}

fn chosen(sound: u8, dials: &[(u8, f32)]) -> Synth {
    let mut synth = Synth::new(RATE, first_parts());
    synth.apply(Event::Sound { part: KEYS, sound });
    for (knob, value) in dials {
        synth.apply(Event::Knob {
            part: KEYS,
            knob: *knob,
            value: *value,
        });
    }
    synth
}

fn listen(synth: &mut Synth, seconds: f32) -> Vec<f32> {
    let blocks = (0..(seconds * RATE as f32) as usize / BLOCK).flat_map(|_| {
        let mut mix = [0.0; BLOCK];
        synth.render(&mut mix);
        mix
    });
    blocks.collect()
}

fn press_for(synth: &mut Synth, note: u8, velocity: f32, seconds: f32) -> Vec<f32> {
    synth.apply(Event::NoteOn {
        part: KEYS,
        note,
        velocity,
    });
    listen(synth, seconds)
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
    GROUPS.iter().flat_map(Group::presets)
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
        .map(|before| measure(&heard(after_notes(before).chain(turned(sound, dials)), 60)))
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

/// A song has the number of a sound and not its name, so this list may only get longer.
const NAMES: [&str; 120] = [
    "FM basses",
    "FM keys",
    "FM pads",
    "Simple FM",
    "Classic synth",
    "Two waves",
    "Swarm",
    "Strings",
    "Chords",
    "Organ",
    "Wavetable",
    "Terrain",
    "Phase",
    "Folded wave",
    "Game chip",
    "Robot voice",
    "Grains",
    "Wind",
    "Rain",
    "Plucked string",
    "Bells",
    "Kick",
    "Snare",
    "Hi-hat",
    "Supersaw",
    "Growling bass",
    "Booming bass",
    "Donk",
    "Hoover",
    "Screaming lead",
    "House piano",
    "Six waves",
    "Bowed string",
    "Blown pipe",
    "Machine kick",
    "Booming kick",
    "Distorted kick",
    "Machine snare",
    "Clap",
    "Cowbell",
    "Machine hat",
    "Open machine hat",
    "Crash cymbal",
    "Ride cymbal",
    "Round tom",
    "Conga",
    "Rim shot",
    "Shaker",
    "Tambourine",
    "Big mono",
    "Warm poly",
    "Pocket chip",
    "Little mono",
    "Royal poly",
    "BeepBox FM",
    "Stab",
    "Wobble bass",
    "Acid bass",
    "Rubbery acid",
    "Drifting saws",
    "Filter synth",
    "Moving waves",
    "Drifting pad",
    "Crunching kick",
    "Round kick",
    "Deep snare",
    "Crisp snare",
    "Dusty clap",
    "Humming tom",
    "Tall conga",
    "Wooden rim",
    "Claves",
    "Dry maracas",
    "Buzzing cymbal",
    "Tin hat",
    "Open tin hat",
    "Whispering hat",
    "Plain synth",
    "Quick synth",
    "Clanging lead",
    "Growling lead",
    "Folding wave",
    "Singing saw",
    "Noise",
    "Old strings",
    "Round guitar",
    "Bright guitar",
    "Soft bass guitar",
    "Plucked keys",
    "Hollow string",
    "Short pluck",
    "Warm electric piano",
    "Barking electric piano",
    "Drawbar organ",
    "Struck bar",
    "Proud trumpet",
    "Round trombone",
    "Dark horn",
    "Mellow horn",
    "Buzzing reed",
    "Tuned rain",
    "Gusty wind",
    "Buzzing sitar",
    "Mandolin",
    "Referee whistle",
    "Empty bottle",
    "Saxophone",
    "Maraca",
    "Cabasa",
    "Shekere",
    "Jingle ring",
    "Sleigh bells",
    "Bamboo chimes",
    "Angklung",
    "Sandpaper",
    "Drinks can",
    "Breaking sticks",
    "Step in snow",
    "Step on gravel",
    "Coin in a mug",
];

#[test]
fn every_sound_keeps_its_number() {
    assert_eq!(SOUNDS.map(|sound| sound.name), NAMES);
}

/// A sound without one could not be found among the others.
#[test]
fn every_sound_of_score_and_of_our_own_is_among_the_ready_made_ones() {
    for (number, sound) in sounds().skip(usize::from(SCORE)) {
        assert!(
            ready_made().any(|preset| preset.sound == number),
            "{}",
            sound.name
        );
    }
}

#[test]
fn a_key_plays_its_own_note() {
    let mut bad = vec![];
    for (number, sound) in sounds().filter(|(_, sound)| !NO_NOTE.contains(&sound.name)) {
        // Other chords have notes of their own, and waves that are apart have more than one.
        let octaves: Vec<_> = ["Chord", "Spread"]
            .iter()
            .flat_map(|name| dials(sound, name))
            .map(|dial| (dial, 0.0))
            .collect();
        let long = dials(sound, "Length").into_iter().map(|dial| (dial, 1.0));
        let turned: Vec<_> = octaves
            .into_iter()
            .chain(long.filter(|_| SHORT.contains(&sound.name)))
            .collect();
        for note in [48_u8, 60, 67] {
            let hz = 440.0 * ((f32::from(note) - 69.0) / 12.0).exp2();
            let played = play(number, note, &turned);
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
            let measured = !DIES_AWAY.contains(&sound.name) || name != "Fades out";
            for dial in dials(sound, name).into_iter().filter(|_| measured) {
                let [low, high] =
                    [0.1, 0.9].map(|value| average(number, &[(dial, value)], measure));
                let is_less = name == "Brightness" && BRIGHT_ALREADY.contains(&sound.name);
                let least = if is_less { 1.1 } else { least };
                if high < low * least {
                    bad.push(format!("{} {name}: {low:.2} to {high:.2}", sound.name));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// How a sound begins, before its body is heard.
/// All of them, so that a new one can't stop in the middle of the keys and play its last octave again.
#[test]
fn whatever_has_a_clear_note_still_has_the_right_one_on_high_keys() {
    let mut bad = vec![];
    let mut count = 0;
    for (number, sound) in
        sounds().filter(|(_, sound)| !NO_NOTE.contains(&sound.name) && !SHORT.contains(&sound.name))
    {
        let clear = |note: u8| {
            let hz = 440.0 * ((f32::from(note) - 69.0) / 12.0).exp2();
            repeats(&play(number, note, &[])[SECOND / 20..], hz)
        };
        if clear(60) < 0.9 {
            continue;
        }
        count += 1;
        for note in [84, 96] {
            let clear = clear(note);
            if clear < 0.8 {
                bad.push(format!("{} {note} {clear:.2}", sound.name));
            }
        }
    }
    assert!(count > 50, "{count}");
    assert!(bad.is_empty(), "{count} {bad:#?}");
}

fn first_brightness(sound: &[f32]) -> f32 {
    brightness(&sound[..SECOND / 200])
}

/// How much of a middle C is not like the wave two before it: other tones, and noise.
fn unevenness(sound: &[f32]) -> f32 {
    1.0 - repeats(&sound[SECOND / 4..], 261.626 / 2.0)
}

fn below_the_note(sound: &[f32]) -> f32 {
    1.0 / brightness(&sound[SECOND / 4..])
}

/// What the words on the knobs of Score mean, and how much more of it there is at the end at least.
#[test]
fn every_other_knob_of_score_does_what_its_words_say() {
    type Meaning = (&'static str, u8, fn(&[f32]) -> f32, f32);
    let meanings: [Meaning; 11] = [
        ("Spread", 60, unevenness, 1.01),
        ("Edge", 60, brightness, 1.5),
        ("Low end", 60, below_the_note, 1.2),
        ("Grit", 33, brightness, 1.2),
        ("Drop", 60, first_brightness, 1.2),
        ("Swoop", 60, first_brightness, 1.3),
        ("Scream", 60, brightness, 2.0),
        ("Air", 60, unevenness, 2.0),
        ("Click", 33, first_brightness, 1.2),
        ("Body", 60, below_the_note, 5.0),
        ("Bell", 60, below_the_note, 1.1),
    ];
    let measured_elsewhere = [
        "Brightness",
        "Length",
        "Fades out",
        "Touch",
        "Bow",
        "Kind",
        "Size",
        // In the tests of deck-synths, and in own.rs.
        "Sound",
        "Settles",
        "Waves",
        "Wave",
        "Swirl",
        "Thick",
        "Sweep",
        "Punch",
        "Squelch",
        "Apart",
        "Glide",
    ];
    let mut bad = vec![];
    let first = sounds().take(usize::from(SECOND_LOT));
    for (number, sound) in first.skip(usize::from(SCORE)) {
        for (knob, dial) in (0..).zip(sound.dials()) {
            let Some((name, note, measure, least)) =
                meanings.iter().find(|(name, ..)| *name == dial.name)
            else {
                assert!(measured_elsewhere.contains(&dial.name), "{}", dial.name);
                continue;
            };
            let [low, high] =
                [0.0, 1.0].map(|value| measure(&play(number, *note, &[(knob, value)])));
            if high < low * least {
                bad.push(format!("{} {name}: {low} to {high}", sound.name));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn a_bow_near_the_bridge_is_brighter() {
    let (bowed, _) = sounds()
        .find(|(_, one)| one.name == "Bowed string")
        .unwrap();
    for size in [0.12, 0.37, 0.61, 0.86] {
        let [near, far] =
            [0.0, 1.0].map(|place| brightness(&play(bowed, 60, &[(0, size), (1, place)])));
        assert!(near > far * 1.2, "{size}: {near} {far}");
    }
}

#[test]
fn with_a_lively_touch_a_hard_key_is_brighter() {
    for (number, sound) in sounds().filter(|(_, sound)| !dials(sound, "Touch").is_empty()) {
        let touch = dials(sound, "Touch")[0];
        let brighter = |value: f32| {
            let [soft, hard] = [0.3, 1.0].map(|velocity| {
                let mut synth = chosen(number, &[(touch, value)]);
                brightness(&press_for(&mut synth, 60, velocity, 1.0))
            });
            hard / soft
        };
        let [even, lively] = [0.0, 1.0].map(brighter);
        assert!(lively > even * 1.3, "{} {even} {lively}", sound.name);
    }
}

/// Every kind and size in a list of Score, not only the first.
#[test]
fn every_choice_of_score_sounds_different_and_gets_brighter() {
    for (number, sound) in sounds().skip(usize::from(SCORE)) {
        let list = sound.dials().next().map_or(vec![], |dial| dial.choices());
        let heard: Vec<_> = list
            .iter()
            .map(|choice| play(number, 60, &[(0, choice.from + 0.01)]))
            .collect();
        let differ = |at: usize| heard[at + 1..].iter().all(|other| *other != heard[at]);
        assert!((0..heard.len()).all(differ), "{}", sound.name);
        // Some of its 91 have only one wave or hardly bend it. The tests of deck-synths measure each of them.
        if sound.name == "BeepBox FM" {
            continue;
        }
        for choice in &list {
            for dial in dials(sound, "Brightness") {
                let [dark, bright] = [0.1, 0.9].map(|value| {
                    brightness(&play(number, 60, &[(0, choice.from + 0.01), (dial, value)]))
                });
                assert!(bright > dark * 1.2, "{} {}", sound.name, choice.name);
            }
        }
    }
}

#[test]
fn a_held_sound_of_score_fades_as_slowly_as_the_dial_says() {
    for (number, sound) in sounds().skip(usize::from(SCORE)) {
        for fade in dials(sound, "Fades out") {
            let after = |value: f32| {
                let long = dials(sound, "Length").into_iter().map(|dial| (dial, 1.0));
                let turned: Vec<_> = long.chain([(fade, value)]).collect();
                let mut synth = chosen(number, &turned);
                press_for(&mut synth, 60, 0.8, 0.1);
                synth.apply(Event::AllOff);
                length(&listen(&mut synth, 6.0))
            };
            let [quickly, slowly] = [0.0, 1.0].map(after);
            assert!(quickly < 0.1, "{} {quickly}", sound.name);
            assert!(slowly > quickly + 0.5, "{} {slowly}", sound.name);
        }
    }
}

/// The deck softens what is above 1, and with many keys at once this is what it gets.
#[test]
fn score_stays_within_its_level_at_every_corner_of_its_knobs_and_ends() {
    let mut bad = vec![];
    for (number, sound) in sounds().skip(usize::from(SCORE)) {
        for corner in 0..8_u8 {
            let turned = [0, 1, 2].map(|knob| (knob, f32::from(corner >> knob & 1)));
            let quickly = [(3, 0.0)];
            let turned: Vec<_> = turned.into_iter().chain(quickly).collect();
            for note in [0, 33, 60, 84, 127] {
                // Above the last key of a piano little is left of it but the hammer, and that is louder.
                let most = if note > 108 { 5.0 } else { 2.5 };
                let mut synth = chosen(number, &turned);
                let held = press_for(&mut synth, note, 1.0, 0.5);
                synth.apply(Event::AllOff);
                let after = listen(&mut synth, 6.0);
                let mut whole = held.iter().chain(&after);
                let is_fine = whole.all(|x| x.abs() < most);
                if !is_fine || !synth.is_silent() {
                    bad.push(format!("{} {corner} {note}", sound.name));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// When all voices are taken a new note gets the place of an old one, and other sounds can be picked during a note.
#[test]
fn a_sound_that_takes_the_place_of_another_does_not_click() {
    let numbers = ["Organ", "Supersaw", "Blown pipe"]
        .map(|name| sounds().find(|(_, sound)| sound.name == name).unwrap().0);
    let roughest = |sound: &[f32]| {
        let steps = sound.windows(3).map(|x| (x[2] - 2.0 * x[1] + x[0]).abs());
        steps.fold(0.0, f32::max)
    };
    for before in numbers {
        for after in numbers.into_iter().filter(|after| *after != before) {
            let dark = Shape {
                cutoff: 0.4,
                ..Shape::PLAIN
            };
            let pick = |sound: u8| Event::Ready {
                part: KEYS,
                sound,
                knobs: SOUNDS[usize::from(sound)].knobs,
                shape: dark,
            };
            let mut synth = Synth::new(RATE, first_parts());
            synth.apply(pick(before));
            let first = press_for(&mut synth, 60, 0.8, 0.5);
            synth.apply(pick(after));
            let then = listen(&mut synth, 0.5);
            let usual = roughest(&first[SECOND / 10..]).max(roughest(&then[SECOND / 10..]));
            let seam: Vec<f32> = first[first.len() - 2..]
                .iter()
                .chain(&then[..SECOND / 10])
                .copied()
                .collect();
            assert!(roughest(&seam) < usual.max(0.02) * 2.0, "{before} {after}");
        }
    }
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
            let loudest = loudest(&sound);
            // The deck softens short peaks above 1. High drops of rain can be higher still.
            let most = if note == 60 { 2.5 } else { 8.0 };
            if !(0.05..most).contains(&loudest) {
                bad.push(format!("{} {note} {loudest}", preset.name));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// The engines behind these get far quieter up there by themselves.
#[test]
fn the_highest_keys_are_about_as_loud_as_the_middle_ones() {
    const NEAR: f32 = 12.0;
    const LIFTED: [&str; 11] = [
        "Singing robot",
        "Deep robot",
        "Squeaky robot",
        "Counting robot",
        "String machine",
        "Happy strings",
        "Cool chord",
        "Sad chord",
        "Glass wave",
        "Music box",
        "Wooden bar",
    ];
    let lifted: Vec<_> = ready_made()
        .filter(|preset| LIFTED.contains(&preset.name))
        .collect();
    assert_eq!(lifted.len(), LIFTED.len());
    let mut bad = vec![];
    for preset in lifted {
        // The middle one of three keys: a single one can hit a peak of the sound.
        let level = |note: u8| {
            let mut near = [note - 2, note - 1, note].map(|note| loudness(&ready(preset, note)));
            near.sort_by(f32::total_cmp);
            near[1]
        };
        let middle = level(72);
        for note in [84, 90, 96, 102, 108] {
            let change = level(note) - middle;
            if change.abs() > NEAR {
                bad.push(format!("{} {note} {change:.1}", preset.name));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn a_plucked_string_is_about_as_loud_on_high_keys_with_every_knob() {
    let (number, _) = sounds()
        .find(|(_, sound)| sound.name == "Plucked string")
        .unwrap();
    let places = [0.1, 0.5, 0.9];
    let level = |note| {
        let each = places
            .iter()
            .flat_map(|a| places.map(|b| [(0, *a), (1, b)]));
        let sum: f32 = each
            .map(|dials| loudness(&play(number, note, &dials)[..SECOND / 4]))
            .sum();
        sum / 9.0
    };
    let middle = level(60);
    for note in [84, 90, 96, 102] {
        let change = level(note) - middle;
        assert!(change.abs() < 4.0, "{note}: {change:.1}");
    }
}

/// Its tones are up to 24 times higher than the key, so on a high key they can be out of reach.
#[test]
fn every_key_of_the_organ_is_heard_however_bright_it_is() {
    let (organ, _) = sounds().find(|(_, sound)| sound.name == "Organ").unwrap();
    for bright in [0.0, 0.3, 0.6, 1.0] {
        let level = |note: u8| loudness(&play(organ, note, &[(1, bright)]));
        let middle = level(60);
        for note in [84, 96, 102, 108] {
            let change = level(note) - middle;
            assert!(change > -20.0, "{bright} {note}: {change}");
        }
    }
}

/// Going from one to the next must not be a shock, and not sound broken.
#[test]
fn ready_made_sounds_are_about_as_loud_as_each_other() {
    const NEAR: f32 = 17.0;
    let level = |preset: &Preset| {
        let all = (0..TIMES).map(|before| loudness(&ready_after(before, preset, 60)));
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

/// These are up to a fifth of a semitone off in the banks they come from. The waves of "Growling bass" are apart. The
/// last five have a filter that moves or a wave that bends another, which looks like that to this simple measure.
const A_LITTLE_OFF: [&str; 12] = [
    "Synth clavinet",
    "Big church organ",
    "Deep bass",
    "Old film",
    "Old synth",
    "Texture",
    "Growling bass",
    "Wobble bass",
    "Rubbery acid",
    "Deep rubber",
    "Clanging lead",
    "Nervous saw",
];
/// Their waves drift so far apart, or they slide so far into their note, that they have no steady pitch.
const DRIFTS: [&str; 4] = ["Planets", "Drifting saws", "Restless crowd", "Singing saw"];

#[test]
fn a_ready_made_sound_is_in_tune() {
    let mut bad = vec![];
    for preset in GROUPS
        .iter()
        .filter(|group| !NOT_ONE_NOTE.contains(&group.name))
        .flat_map(Group::presets)
        .filter(|preset| !METAL.contains(&preset.name))
    {
        let played = ready(preset, 60);
        let hz = 440.0 * (-9.0_f32 / 12.0).exp2();
        let best = [1.0, 2.0, 4.0]
            .map(|down| repeats(&played[SECOND / 10..], hz / down))
            .into_iter()
            .fold(0.0, f32::max);
        let drifts = DRIFTS.contains(&preset.name);
        if best < if drifts { 0.5 } else { 0.8 } {
            bad.push(format!("{} {best:.2}", preset.name));
        }
        let most = if A_LITTLE_OFF.contains(&preset.name) {
            22
        } else {
            10
        };
        let cents = usual_cents_off(preset, hz);
        if !drifts && cents.abs() > most {
            bad.push(format!("{} {cents} cents", preset.name));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// The middle of a few plays, because every note of a plucked string begins with other noise. One play in
/// twenty of the muted string seems far off, which with five plays was sometimes the middle one.
fn usual_cents_off(preset: &Preset, hz: f32) -> i16 {
    let mut all: [i16; 9] = std::array::from_fn(|before| {
        cents_off(&ready_after(before, preset, 60)[SECOND / 10..], hz)
    });
    all.sort_unstable();
    all[4]
}

/// A name that is gone would leave out nothing, and nobody would see it.
#[test]
fn what_is_left_out_is_still_there() {
    let synths = SOUNDS.map(|sound| sound.name);
    assert!(
        NO_NOTE
            .iter()
            .chain(&SHORT)
            .chain(&DIES_AWAY)
            .chain(&BRIGHT_ALREADY)
            .all(|name| synths.contains(name))
    );
    let groups = GROUPS.map(|group| group.name);
    assert!(NOT_ONE_NOTE.iter().all(|name| groups.contains(name)));
    let ready: Vec<_> = ready_made().map(|preset| preset.name).collect();
    for name in METAL.iter().chain(&A_LITTLE_OFF).chain(&DRIFTS) {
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
        let synth = &SOUNDS[usize::from(preset.sound)];
        let last = synth.dials().count() - 1;
        let turn = &mut turned.knobs[last.min(1)];
        *turn = (*turn - 0.5).abs() / 2.0 + 0.11;
        assert_eq!(name_of(&turned), synth.name);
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
    assert_eq!(ready(200, 0.5), before);
    assert_eq!(ready(2, f32::NAN), before);
}

/// The knob says the same as the list of sounds.
#[test]
fn an_fm_sound_has_one_name_everywhere() {
    let named = |preset: &Preset| {
        let list = SOUNDS[usize::from(preset.sound)].dials().next().unwrap();
        let choices = list.choices();
        let before = choices.iter().rev().find(|one| one.from <= preset.knobs[0]);
        before.map(|one| one.name)
    };
    let all: Vec<_> = ready_made().filter(|preset| preset.sound < 3).collect();
    assert!(all.len() > 50);
    for preset in all {
        assert_eq!(named(preset), Some(preset.name));
    }
}

#[test]
fn a_ready_made_sound_is_in_the_middle_of_its_place_in_a_list() {
    for (name, wanted) in [
        ("Grand piano", "Grand piano"),
        ("Happy chord", "Major"),
        ("Sad strings", "Minor"),
        ("Dreamy chord", "Major 7"),
        ("Open chord", "Fifth"),
        ("Counting robot", "Numbers"),
        ("Soft bell", "Bell"),
        ("Cello", "Cello"),
        ("Clarinet", "Clarinet"),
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
