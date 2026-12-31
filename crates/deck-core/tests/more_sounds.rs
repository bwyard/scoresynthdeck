//! The second lot of sounds of Score, and the models: in tune, as loud as the others, and their knobs do what the words say.
#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::cast_precision_loss
)]

#[path = "../../deck-synths/tests/ear/mod.rs"]
mod ear;

use deck_core::{
    BEAT, BLOCK, Change, Event, Extra, GROUPS, KEYS, KNOBS, Layer, Note, NoteChange, Part, Preset,
    SOUNDS, Song, Sound, StripDial, Synth, first_parts, render, render_sides,
};
use ear::{cents_off, height, hz_of, loudest, loudest_part, loudness, pitch, spectrum};
use std::sync::Arc;

const RATE: u32 = 48_000;
const HZ: f32 = RATE as f32;
const SECOND: usize = RATE as usize;
/// The first one of the second lot, and the first of the models, whose knobs are measured in `deck-models`.
const FIRST: u8 = 55;
const MODELS: u8 = 102;
/// These are made of noise, or of tones that belong to no key.
const NO_NOTE: [&str; 6] = [
    "Clanging lead",
    "Drifting saws",
    "Noise",
    "Tuned rain",
    "Gusty wind",
    "Humming tom",
];
/// These never stand still: a filter that opens and closes, and a shimmer that is made of small bends.
const MOVES: [&str; 2] = ["Wobble bass", "Old strings"];
/// The knobs that would move the pitch, turn the wave with a filter that closes, or bring it up late.
const STILL: [&str; 10] = [
    "Vibrato", "Spread", "Begins", "Slide", "Strings", "Waver", "Pea", "Falls", "Breath", "Air",
];
/// A few short cracks. As loud as the others for the whole of it, they would be far too loud while they last.
const CRACKS: [&str; 3] = ["Breaking sticks", "Step in snow", "Step on gravel"];

fn sounds() -> impl Iterator<Item = (u8, &'static Sound)> {
    (0..).zip(&SOUNDS).skip(usize::from(FIRST))
}

fn is_drum(sound: &Sound) -> bool {
    sound.dials().all(|dial| dial.name != "Fades out")
}

fn synth_with(sound: u8, knobs: [f32; KNOBS]) -> Synth {
    let mut synth = Synth::new(RATE, first_parts());
    synth.apply(Event::Sound { part: KEYS, sound });
    for (knob, value) in (0_u8..).zip(knobs) {
        synth.apply(Event::Knob {
            part: KEYS,
            knob,
            value,
        });
    }
    synth
}

fn listen(synth: &mut Synth, seconds: f32) -> Vec<f32> {
    let blocks = (seconds * HZ) as usize / BLOCK;
    let block = |_| {
        let mut mix = [0.0; BLOCK];
        synth.render(&mut mix);
        mix
    };
    (0..blocks).flat_map(block).collect()
}

fn press(synth: &mut Synth, note: u8, velocity: f32) {
    synth.apply(Event::NoteOn {
        part: KEYS,
        note,
        velocity,
    });
}

fn play(sound: u8, knobs: [f32; KNOBS], note: u8, seconds: f32) -> Vec<f32> {
    let mut synth = synth_with(sound, knobs);
    press(&mut synth, note, 0.8);
    listen(&mut synth, seconds)
}

/// Where its knobs are at first, with one of them somewhere else.
fn with(sound: &Sound, knob: usize, value: f32) -> [f32; KNOBS] {
    let mut knobs = sound.knobs;
    knobs[knob] = value;
    knobs
}

fn is_in_tune(cents: f64) -> bool {
    cents.abs() <= 2.0
}

/// Without what moves its pitch, and as long as it goes.
fn steady(sound: &Sound) -> [f32; KNOBS] {
    let mut knobs = sound.knobs;
    for (knob, dial) in sound.dials().enumerate() {
        if STILL.contains(&dial.name) {
            knobs[knob] = 0.0;
        }
        if dial.name == "Length" {
            knobs[knob] = 1.0;
        }
    }
    knobs
}

/// How far it is from this note, in cents.
fn cents_from(sound: u8, note: u8, hz: f32) -> f64 {
    let played = play(sound, steady(&SOUNDS[usize::from(sound)]), note, 1.0);
    cents_off(&played[SECOND / 4..SECOND * 3 / 4], hz, HZ)
}

#[test]
fn every_one_with_a_note_is_in_tune() {
    let mut bad = vec![];
    let has_note = |name| !NO_NOTE.contains(&name) && !MOVES.contains(&name);
    for (number, sound) in sounds().filter(|(_, sound)| !is_drum(sound) && has_note(sound.name)) {
        for note in [33, 48, 60, 72, 84] {
            let cents = cents_from(number, note, hz_of(note));
            if !is_in_tune(cents) {
                bad.push(format!("{} {note}: {cents:.2} cents", sound.name));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// The loudest 0.4 seconds to an ear.
fn level(preset: &Preset) -> f64 {
    let mut synth = Synth::new(RATE, first_parts());
    synth.apply(Event::Ready {
        part: KEYS,
        sound: preset.sound,
        knobs: preset.knobs,
        shape: preset.shape,
    });
    press(&mut synth, 60, 0.8);
    loudest_part(&listen(&mut synth, 1.5), HZ)
}

/// The others are measured in `own.rs`. Drums and effects are not as loud as each other, but none may be a shock.
#[test]
fn drums_and_effects_are_about_as_loud_as_those_that_were_there() {
    const NEAR: f64 = 6.0;
    let near = |name| if CRACKS.contains(&name) { 16.0 } else { NEAR };
    for name in ["Drums", "Effects"] {
        let group = GROUPS.iter().find(|group| group.name == name).unwrap();
        let levels = group.presets().map(|one| (one, level(one)));
        let (new, old): (Vec<_>, Vec<_>) = levels.partition(|(one, _)| one.sound >= FIRST);
        let mut old: Vec<f64> = old.into_iter().map(|(_, level)| level).collect();
        old.sort_by(f64::total_cmp);
        let middle = old[old.len() / 2];
        let bad: Vec<_> = new
            .iter()
            .map(|(one, level)| (one.name, level - middle))
            .filter(|(name, more)| more.abs() > near(*name))
            .collect();
        assert!(!new.is_empty() && bad.is_empty(), "{middle}: {bad:?}");
    }
}

fn is_heard(sound: &[f32]) -> bool {
    sound.iter().all(|x| x.is_finite()) && loudest(sound) >= 0.01
}

#[test]
fn every_one_is_heard_at_both_ends_of_every_knob_on_low_and_high_keys() {
    let mut bad = vec![];
    for (number, sound) in sounds() {
        for (knob, dial) in sound.dials().enumerate() {
            for value in [0.0, 1.0] {
                for note in [24, 60, 96] {
                    let played = play(number, with(sound, knob, value), note, 0.5);
                    if !is_heard(&played) {
                        let most = loudest(&played);
                        bad.push(format!(
                            "{} {} {value} {note}: {most}",
                            sound.name, dial.name
                        ));
                    }
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn twelve_hard_notes_of_any_of_them_stay_within_full_level() {
    for (number, sound) in sounds() {
        let voice = Part {
            sound: number,
            knobs: sound.knobs,
            ..first_parts()[usize::from(KEYS)]
        };
        let note = |above: u8| Note {
            at: 0,
            length: BEAT,
            part: KEYS,
            note: 48 + above,
            velocity: 1.0,
            voice,
            extra: Extra::default(),
        };
        let layer = Layer {
            notes: (0..12).map(note).collect(),
            ..Layer::default()
        };
        let song = Song {
            bars: 1,
            layers: vec![layer],
            ..Song::default()
        };
        let most = loudest(&render(&Arc::new(song), RATE, 1));
        assert!((0.05..=1.0).contains(&most), "{} {most}", sound.name);
    }
}

/// What the deck rounds one voice off at.
const LOUDEST: f32 = 2.4;
/// Those that fade while their key is held: what is hit or plucked.
const FADES: [&str; 11] = [
    "Stab",
    "Quick synth",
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
/// Their fourth knob is not for how they fade, but they go on for as long as somebody blows.
const BLOWN: [&str; 2] = ["Referee whistle", "Saxophone"];

fn fades(sound: &Sound) -> bool {
    let is_struck = is_drum(sound) && !BLOWN.contains(&sound.name);
    is_struck || FADES.contains(&sound.name)
}

#[test]
fn a_note_that_is_held_for_long_goes_on_or_fades_and_ends_after_its_key() {
    let mut bad = vec![];
    for (number, sound) in sounds() {
        let mut synth = synth_with(number, sound.knobs);
        press(&mut synth, 48, 0.8);
        let [first, rest] = [5.0, 15.0].map(|seconds| listen(&mut synth, seconds));
        // One drop of rain is louder than another, so not by the loudest moment.
        let [begins, later] = [&first, &rest].map(|sound| loudness(sound));
        let most = loudest(&first).max(loudest(&rest));
        let dies = later <= begins * 0.5;
        synth.apply(Event::AllOff);
        listen(&mut synth, 12.0);
        let is_right = later <= begins * 1.3 && dies == fades(sound) && most <= LOUDEST;
        if !is_right || !synth.is_silent() {
            bad.push(format!("{} {begins} {later} {most}", sound.name));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

fn middle_of(sound: &[f32]) -> &[f32] {
    &sound[SECOND / 4..]
}

fn darkness(sound: &[f32]) -> f32 {
    1.0 / height(middle_of(sound))
}

/// How high it is after the start of the note.
fn height_later(sound: &[f32]) -> f32 {
    height(&sound[SECOND / 20..SECOND / 3])
}

fn dark_later(sound: &[f32]) -> f32 {
    1.0 / height(&sound[SECOND..])
}

fn height_at_first(sound: &[f32]) -> f32 {
    height(&sound[..SECOND / 200])
}

/// How much of a middle C is not like the wave this many before it.
fn unlike(sound: &[f32], waves: f32) -> f32 {
    let (sound, lag) = (middle_of(sound), HZ / hz_of(60) * waves);
    let (whole, part) = (lag as usize, lag.fract());
    let (mut same, mut a2, mut b2) = (0.0, 0.0, 0.0);
    for at in 0..12_000 {
        let b = sound[at + whole] * (1.0 - part) + sound[at + whole + 1] * part;
        same += sound[at] * b;
        a2 += sound[at] * sound[at];
        b2 += b * b;
    }
    1.0 - same / (a2 * b2).sqrt().max(1e-9)
}

fn trembling(sound: &[f32]) -> f32 {
    unlike(sound, 24.0)
}

fn apart(sound: &[f32]) -> f32 {
    unlike(sound, 2.0)
}

/// The halves of an even wave are the same upside down.
fn lean(sound: &[f32]) -> f32 {
    2.0 - unlike(sound, 0.5)
}

/// How much its loudness goes up and down from one piece to the next.
fn restless(sound: &[f32], piece: usize) -> f32 {
    let levels: Vec<f32> = middle_of(sound).chunks_exact(piece).map(loudness).collect();
    let steps = levels.windows(2).map(|two| (two[1] / two[0]).ln().abs());
    steps.sum::<f32>() / levels.len() as f32
}

/// How much its brightness goes up and down.
fn opens_and_closes(sound: &[f32]) -> f32 {
    let bright: Vec<f32> = middle_of(sound)
        .as_chunks::<{ SECOND / 40 }>()
        .0
        .iter()
        .map(|piece| height(piece))
        .collect();
    let steps = bright.windows(2).map(|two| (two[1] / two[0]).ln().abs());
    steps.sum::<f32>() / bright.len() as f32
}

/// How much of it is not its lowest tone.
fn overtones(sound: &[f32]) -> f32 {
    1.0 - whistles(sound)
}

fn slowly_restless(sound: &[f32]) -> f32 {
    restless(sound, SECOND / 5)
}

/// How much of it is at one pitch.
fn whistles(sound: &[f32]) -> f32 {
    let spectrum = spectrum(&sound[SECOND / 4..SECOND / 4 + 65_536]);
    let all: f64 = spectrum.iter().map(|x| x * x).sum();
    let near = spectrum.windows(40).map(|x| x.iter().map(|x| x * x).sum());
    (near.fold(0.0, f64::max) / all) as f32
}

fn late(sound: &[f32]) -> f32 {
    loudness(&sound[..SECOND * 2]) / loudness(&sound[..SECOND / 10])
}

fn seconds(sound: &[f32]) -> f32 {
    let levels: Vec<f32> = sound.chunks(480).map(loudness).collect();
    let top = levels.iter().copied().fold(0.0, f32::max);
    levels.iter().rposition(|x| *x > top * 0.03).unwrap() as f32 / 100.0
}

/// How often the pitch goes up through its middle.
fn sways(sound: &[f32]) -> f32 {
    let (pieces, _) = middle_of(sound).as_chunks::<960>();
    let pitches: Vec<f32> = pieces.iter().map(|piece| pitch(piece)).collect();
    let middle = pitches.iter().sum::<f32>() / pitches.len() as f32;
    let ups = pitches
        .windows(2)
        .filter(|x| x[0] < middle && x[1] >= middle);
    ups.count() as f32
}

/// Their brightness does less than that of the others. `sounds.rs` says why.
const BRIGHT_ALREADY: [&str; 4] = [
    "Buzzing cymbal",
    "Tin hat",
    "Open tin hat",
    "Barking electric piano",
];

type Meaning = (&'static str, u8, fn(&[f32]) -> f32, f32);

/// What the words on their knobs mean, on which key it is heard, and how much more of it there is at the end at least.
const MEANINGS: [Meaning; 27] = [
    ("Brightness", 60, height, 1.2),
    ("Length", 60, seconds, 1.5),
    ("Spread", 60, apart, 1.01),
    ("Edge", 60, height, 1.1),
    ("Squelch", 36, overtones, 1.2),
    ("Falls", 48, height_later, 1.1),
    ("Opening", 60, height, 1.3),
    ("Closing", 60, dark_later, 1.1),
    ("Drift", 60, slowly_restless, 1.2),
    ("Wobble", 48, opens_and_closes, 1.5),
    ("Grit", 33, height, 1.2),
    ("Drop", 60, height_at_first, 1.2),
    ("Rattle", 60, height, 1.2),
    ("Lean", 60, lean, 1.2),
    ("Vibrato", 60, trembling, 1.5),
    ("Speed", 60, sways, 2.0),
    ("Begins", 60, late, 3.0),
    ("Whistle", 60, whistles, 1.5),
    ("Low end", 60, darkness, 1.1),
    ("Ring", 60, seconds, 1.3),
    ("Drops", 60, loudness, 1.3),
    ("Note", 60, whistles, 1.3),
    ("Gusts", 60, slowly_restless, 1.3),
    // These have a test in `sounds.rs`, and the last two have one below.
    ("Touch", 60, height, 0.0),
    ("Fades out", 60, seconds, 0.0),
    ("Kind", 60, seconds, 0.0),
    ("Wave", 60, seconds, 0.0),
];

#[test]
fn their_knobs_do_what_the_words_say() {
    let mut bad = vec![];
    for (number, sound) in sounds().filter(|(number, _)| *number < MODELS) {
        for (knob, dial) in sound.dials().enumerate() {
            let found = MEANINGS.iter().find(|(name, ..)| *name == dial.name);
            let (name, note, measure, least) = found.expect(dial.name);
            let [low, high] = [0.0, 1.0]
                .map(|value| measure(&play(number, with(sound, knob, value), *note, 3.0)));
            let is_less = *name == "Brightness" && BRIGHT_ALREADY.contains(&sound.name);
            let least = if is_less { 1.1 } else { *least };
            if high < low * least {
                bad.push(format!("{} {name}: {low} to {high}", sound.name));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// How much two sounds are not the same, next to the first one.
fn unlike_each_other(a: &[f32], b: &[f32]) -> f32 {
    let rest: Vec<f32> = a.iter().zip(b).map(|(a, b)| a - b).collect();
    loudness(&rest) / loudness(a)
}

#[test]
fn every_choice_of_a_list_is_another_sound() {
    for (number, sound) in sounds().filter(|(number, _)| *number < MODELS) {
        for (knob, dial) in sound.dials().enumerate() {
            let choices = match dial.name {
                "Kind" => 3_u8,
                "Wave" => 2,
                _ => continue,
            };
            // The middle of each choice.
            let heard: Vec<_> = (0..choices)
                .map(|at| (f32::from(at) + 0.5) / f32::from(choices))
                .map(|value| play(number, with(sound, knob, value), 60, 1.0))
                .collect();
            for two in heard.windows(2) {
                let more = unlike_each_other(&two[0], &two[1]);
                assert!(more > 0.3, "{} {}: {more}", sound.name, dial.name);
            }
        }
    }
}

/// How far it is on the left, and how far on the right.
fn sides(song: &Song) -> [f32; 2] {
    let sound = render_sides(&Arc::new(song.clone()), RATE, 1);
    [0, 1].map(|side| {
        let one: Vec<f32> = sound.iter().skip(side).step_by(2).copied().collect();
        loudest(&one)
    })
}

/// The keys play two notes, and the second one gets the new sound from a pad.
#[test]
fn a_note_can_have_it_as_its_own_and_it_can_be_split_off_and_mixed() {
    let [keys, pad, ..] = first_parts();
    let note = |at: i64| Note {
        at,
        length: BEAT,
        part: KEYS,
        note: 60,
        velocity: 0.8,
        voice: keys,
        extra: Extra::default(),
    };
    for (number, sound) in sounds() {
        let mut song = Song {
            bars: 1,
            layers: vec![Layer {
                notes: vec![note(0), note(BEAT * 2)],
                ..Layer::default()
            }],
            ..Song::default()
        };
        song.parts[1] = Part {
            sound: number,
            knobs: sound.knobs,
            ..pad
        };
        let how = NoteChange::Sound {
            layer: 0,
            index: 1,
            part: 1,
        };
        let own = song.changed(Change::Note { how });
        assert!(own.is_sound() && own.has_second_lot(), "{}", sound.name);
        let split = own.clone().changed(Change::Split { layer: 0 });
        assert_eq!(split.layers.len(), 2, "{}", sound.name);
        let heard = |song: &Song| render_sides(&Arc::new(song.clone()), RATE, 1);
        assert!(heard(&own) == heard(&split), "{}", sound.name);
        let is_new = |layer: &Layer| layer.notes[0].voice.sound == number;
        let layer = split.layers.iter().position(is_new).unwrap();
        let mut alone = split;
        alone.layers = vec![alone.layers.swap_remove(layer)];
        let mixed = |dial, value| {
            let turn = Change::Strip {
                layer: 0,
                dial,
                value,
            };
            alone.clone().changed(turn)
        };
        let [left, right] = sides(&mixed(StripDial::Place, 0.0));
        assert!(left > 0.02 && right < 1e-3, "{} {left} {right}", sound.name);
        // An echo makes the file longer, or fills what comes after the note.
        let [with, without] = [&mixed(StripDial::Echo, 0.8), &alone].map(heard);
        let echo = with.iter().zip(&without).map(|(a, b)| (a - b).abs());
        assert!(echo.fold(0.0, f32::max) > 1e-3, "{}", sound.name);
    }
}

/// What is measured here has to find a sound that is broken.
#[test]
fn a_broken_sound_is_noticed() {
    let trumpet = (0..)
        .zip(&SOUNDS)
        .find(|(_, sound)| sound.name == "Proud trumpet");
    let (number, sound) = trumpet.unwrap();
    let hz = hz_of(60);
    assert!(is_in_tune(cents_from(number, 60, hz)));
    for cents in [-3.0_f32, 3.0] {
        let other = hz * (cents / 1_200.0).exp2();
        assert!(!is_in_tune(cents_from(number, 60, other)), "{cents}");
    }

    let played = play(number, sound.knobs, 60, 3.0);
    assert!(is_heard(&played));
    assert!(!is_heard(&vec![0.0; SECOND]));
    let broken: Vec<f32> = played.iter().chain(&[f32::NAN]).copied().collect();
    assert!(!is_heard(&broken));

    // A knob that does nothing.
    for (name, _, measure, least) in MEANINGS.iter().filter(|(.., least)| *least > 0.0) {
        let [low, high] = [&played; 2].map(|sound| measure(sound));
        assert!(high < low * least || low <= 0.0, "{name}");
    }
    assert!(unlike_each_other(&played, &played) < 0.3);

    // A key that is never let go.
    let mut synth = synth_with(number, sound.knobs);
    press(&mut synth, 48, 0.8);
    listen(&mut synth, 12.0);
    assert!(!synth.is_silent());
}

/// All of them, so that a new one can't have a filter that stays below its high notes. What fades by itself while its
/// key is held fades sooner up there, as strings and bars do, and is left out.
#[test]
fn whatever_goes_on_while_it_is_held_is_about_as_loud_on_high_keys() {
    const NEAR: f32 = 12.0;
    let mut bad = vec![];
    let mut count = 0;
    for (number, sound) in (0..).zip(&SOUNDS) {
        let heard = |note| play(number, sound.knobs, note, 1.5);
        let middle = heard(60);
        let [begins, later] = [&middle[..SECOND / 2], &middle[SECOND..]].map(loudness);
        if later < begins * 0.5 {
            continue;
        }
        count += 1;
        for note in [72, 84, 96] {
            let change =
                20.0 * (loudness(middle_of(&heard(note))) / loudness(middle_of(&middle))).log10();
            if change.is_nan() || change.abs() > NEAR {
                bad.push(format!("{} {note} {change:.1}", sound.name));
            }
        }
    }
    assert!(count > 50, "{count}");
    assert!(bad.is_empty(), "{count} {bad:#?}");
}
