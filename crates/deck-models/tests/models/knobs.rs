//! Every knob does what its words say.

use crate::measure::{
    self, held, loudness, middle, note, peak, sharpness, tone, unlike, wobble, wobbles,
};
use deck_models::{INSTRUMENTS, Instrument, Note};

const HZ: f32 = 220.0;

/// What is measured, on two seconds of sound at [`HZ`]. It gets larger from the first word to the second.
type Measure = fn(&[f32]) -> f32;

fn lowness(sound: &[f32]) -> f32 {
    1.0 / middle(&sound[..14_400])
}

/// How much of the sound is the note itself.
fn fullness(sound: &[f32]) -> f32 {
    let settled = &sound[4_800..48_000];
    tone(settled, HZ) / loudness(settled)
}

/// How much is left after half a second.
fn lasting(sound: &[f32]) -> f32 {
    loudness(&sound[24_000..36_000]) / loudness(&sound[..12_000])
}

/// How long until nothing is heard. A shaker is over in less than half a second.
fn length(sound: &[f32]) -> f32 {
    sound.iter().rposition(|x| x.abs() > 1e-3).unwrap_or(0) as f32
}

/// How little it repeats itself after this many seconds, rounded to whole waves of its note.
fn straying(sound: &[f32], seconds: f32) -> f32 {
    let waves = (seconds * HZ).round();
    unlike(sound, (waves / HZ * measure::RATE).round() as usize) as f32
}

fn sliding(sound: &[f32]) -> f32 {
    straying(&sound[2_400..7_200], 0.03)
}

/// How much noise there is in every wave.
fn hissing(sound: &[f32]) -> f32 {
    straying(&sound[24_000..48_000], HZ.recip())
}

fn drifting(sound: &[f32]) -> f32 {
    straying(&sound[12_000..36_000], 0.1)
}

/// How weak the second tone is, which a clarinet almost does not have.
fn hollowness(sound: &[f32]) -> f32 {
    let settled = &sound[24_000..72_000];
    tone(settled, HZ) / tone(settled, 2.0 * HZ)
}

/// How even it is: many small hits instead of a few.
fn evenness(sound: &[f32]) -> f32 {
    let start = &sound[..9_600];
    loudness(start) / peak(start)
}

fn measures(instrument: &Instrument) -> Vec<Measure> {
    match instrument.sound.name {
        "Sitar" => vec![sharpness, sliding, lasting],
        "Mandolin" => vec![fullness, drifting, lowness, lasting],
        "Whistle" => vec![loudness, sharpness, wobble, wobbles],
        "Blown bottle" => vec![loudness, sharpness, wobble],
        "Saxophone" => vec![loudness, hissing, hollowness, wobble],
        _ => vec![evenness, lowness, length],
    }
}

/// The middle of what is measured for many seeds, with one knob somewhere else.
fn measured(instrument: &Instrument, knob: usize, place: f32) -> f32 {
    const SEEDS: u32 = 15;
    let mut knobs = instrument.sound.knobs;
    knobs[knob] = place;
    // What moves by itself hides the rest.
    match (instrument.sound.name, knob) {
        ("Whistle", 1) => knobs[2] = 0.0,
        ("Blown bottle", 2) => knobs[1] = 0.0,
        ("Saxophone", 1) => knobs[3] = 0.0,
        _ => {}
    }
    let measure = measures(instrument)[knob];
    let mut all: Vec<_> = (0..SEEDS)
        .map(|seed| Note { seed, ..note(HZ) })
        .map(|note| measure(&held(instrument, note, knobs, 2.0)))
        .collect();
    all.sort_by(f32::total_cmp);
    all[all.len() / 2]
}

#[test]
fn every_knob_does_what_its_words_say() {
    let wrong: Vec<_> = INSTRUMENTS
        .iter()
        .flat_map(|instrument| {
            (0..instrument.sound.dials.len()).map(move |knob| (instrument, knob))
        })
        .map(|(instrument, knob)| {
            let ends = [0.0, 1.0].map(|place| measured(instrument, knob, place));
            (
                instrument.sound.name,
                instrument.sound.dials[knob].name,
                ends,
            )
        })
        .filter(|(_, _, [low, high])| *high < 1.1 * low)
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn every_dial_has_words_and_a_measure() {
    for instrument in &INSTRUMENTS {
        assert_eq!(instrument.sound.dials.len(), measures(instrument).len());
        assert!(!instrument.sound.name.is_empty() && !instrument.sound.about.is_empty());
        for dial in instrument.sound.dials {
            assert!(!dial.name.is_empty() && dial.ends[0] != dial.ends[1]);
        }
    }
}
