//! Pitch, knobs and loudness.

#![allow(
    clippy::disallowed_macros,
    reason = "it tells what it found when a test fails"
)]
#![allow(clippy::indexing_slicing)]

mod ear;

use deck_synths::{KINDS, KNOBS, Kind, Note, Voice};
use ear::{
    RATE, beside, cents_off, go_on, height, hz_of, later, loudest, loudness, note, plain, played,
    samples, tone, with,
};

#[test]
fn every_key_plays_its_own_pitch() {
    for kind in KINDS {
        for rate in [44_100.0, RATE] {
            for key in (24..=108).step_by(7) {
                let hz = hz_of(key);
                let sound = played(kind, hz, plain(kind), rate, 1.3);
                let off = cents_off(&sound[samples(0.3, rate)..], hz, rate);
                assert!(off.abs() < 1.0, "{kind:?} {key} at {rate}: {off} cents");
            }
        }
    }
}

#[test]
fn a_thick_body_stays_in_tune() {
    let kind = Kind::BigAnalog;
    for key in [36, 60, 84] {
        let sound = played(kind, hz_of(key), with(kind, &[(1, 1.0)]), RATE, 8.0);
        let off = cents_off(&sound, hz_of(key), RATE);
        assert!(off.abs() < 3.0, "{key}: {off} cents");
    }
}

/// What a knob does to a sound when it goes all the way from low to high.
fn ends(
    (kind, knob): (Kind, usize),
    others: &[(usize, f32)],
    measure: impl Fn(&[f32]) -> f32,
) -> [f32; 2] {
    [0.0, 1.0].map(|value| {
        let mut knobs = with(kind, others);
        knobs[knob] = value;
        measure(&played(kind, 220.0, knobs, RATE, 1.0))
    })
}

/// How much there is of an overtone, compared to the note itself.
fn overtone(sound: &[f32], times: f64) -> f32 {
    let of = |times: f64| tone(later(sound), 220.0 * times, RATE).0;
    (of(times) / of(1.0)) as f32
}

fn check(
    knob: (Kind, usize),
    others: &[(usize, f32)],
    least: f32,
    measure: impl Fn(&[f32]) -> f32,
) {
    let sound = knob.0.sound();
    let [low, high] = ends(knob, others, measure);
    let name = sound.dials[knob.1].name;
    println!("{} {name}: {low} to {high}", sound.name);
    assert!(high > low * least, "{} {name}: {low} to {high}", sound.name);
}

fn high(sound: &[f32]) -> f32 {
    height(later(sound))
}

#[test]
fn the_knobs_of_ring_do_what_their_words_say() {
    let endless = [(3, 1.0)];
    check((Kind::Ring, 0), &endless, 3.0, high);
    let sum = 1.0 + 0.75_f64.exp2();
    check((Kind::Ring, 1), &[(3, 1.0), (2, 0.0)], 10.0, |x| {
        overtone(x, sum)
    });
    check((Kind::Ring, 2), &endless, 1.3, high);
    check((Kind::Ring, 3), &[], 100.0, |x| loudness(later(x)) + 1e-6);
}

#[test]
fn the_knobs_of_comb_do_what_their_words_say() {
    check((Kind::Comb, 0), &[(2, 0.0)], 5.0, |x| {
        overtone(x, 3.0) / overtone(x, 2.0)
    });
    check((Kind::Comb, 1), &[], 2.0, high);
    check((Kind::Comb, 2), &[], 5.0, |x| {
        beside(later(x), 220.0) as f32
    });
}

#[test]
fn the_knobs_of_big_analog_do_what_their_words_say() {
    check((Kind::BigAnalog, 0), &[(2, 1.0)], 2.0, high);
    check((Kind::BigAnalog, 1), &[], 5.0, |x| overtone(x, 0.5) + 1e-3);
    check((Kind::BigAnalog, 2), &[], 3.0, high);
    // With the filter five octaves above the note.
    check(
        (Kind::BigAnalog, 3),
        &[(1, 0.0), (2, 5.0 / 7.0)],
        2.0,
        |x| overtone(x, 32.0),
    );
}

#[test]
fn a_thick_body_moves_and_a_thin_one_does_not() {
    let kind = Kind::BigAnalog;
    let [thin, thick] = [0.0, 1.0].map(|body| {
        let sound = played(kind, 220.0, with(kind, &[(1, body)]), RATE, 3.0);
        let parts: Vec<f32> = later(&sound).chunks(4800).map(loudness).collect();
        let quietest = parts.iter().copied().fold(f32::INFINITY, f32::min);
        loudest(&parts) / quietest
    });
    assert!(thin < 1.02, "{thin}");
    assert!(thick > 1.2, "{thick}");
}

#[test]
fn the_knobs_of_sync_lead_do_what_their_words_say() {
    check((Kind::SyncLead, 0), &[(1, 0.0)], 2.0, high);
    check((Kind::SyncLead, 1), &[], 1.3, |x| {
        height(&x[1000..4000]) / high(x)
    });
    check((Kind::SyncLead, 2), &[], 3.0, high);
}

#[test]
fn the_knobs_of_toy_do_what_their_words_say() {
    let round = [(0, 0.0), (1, 0.0), (2, 0.0)];
    for knob in 0..3 {
        check((Kind::Toy, knob), &round, 1.2, high);
    }
}

#[test]
fn high_notes_have_no_false_notes_in_them() {
    let cases = [
        (Kind::Comb, [0.7, 1.0, 0.0, 0.0]),
        (Kind::BigAnalog, [0.5, 0.0, 1.0, 0.0]),
        (Kind::BigAnalog, [1.0, 0.0, 1.0, 1.0]),
        (Kind::SyncLead, [0.7, 0.0, 1.0, 0.0]),
        (Kind::Toy, [0.0, 1.0, 1.0, 0.0]),
        (Kind::Toy, [1.0, 0.0, 0.0, 0.0]),
        // Its second wave is an octave above the note, so that everything belongs to the note.
        (Kind::Ring, [0.6, 1.0, 0.0, 1.0]),
        (Kind::Ring, [0.6, 1.0, 1.0, 1.0]),
    ];
    for hz in [1047.0, 2093.0, 4187.0] {
        for (kind, knobs) in cases {
            let sound = played(kind, hz, knobs, RATE, 1.5);
            let level = 10.0 * beside(&sound[samples(0.5, RATE)..], hz).log10();
            println!("{kind:?} {knobs:?} at {hz} Hz: {level:.0} dB");
            assert!(level < -25.0, "{kind:?} {knobs:?} at {hz} Hz: {level} dB");
        }
    }
}

#[test]
fn sounds_are_about_as_loud_as_each_other() {
    for kind in KINDS {
        for key in [36, 60, 84] {
            let sound = played(kind, hz_of(key), kind.sound().knobs, RATE, 0.5);
            let level = loudness(&sound[2000..12_000]);
            println!("{kind:?} {key}: {level}, at most {}", loudest(&sound));
            assert!((0.1..0.3).contains(&level), "{kind:?} {key}: {level}");
        }
    }
}

#[test]
fn no_place_of_the_knobs_is_silent() {
    for kind in KINDS {
        for places in 0_u8..81 {
            let knobs = [1, 3, 9, 27].map(|part| f32::from(places / part % 3) / 2.0);
            let level = loudness(&played(kind, 220.0, knobs, RATE, 0.1));
            assert!((0.03..0.6).contains(&level), "{kind:?} {knobs:?}: {level}");
        }
    }
}

#[test]
fn a_softer_touch_is_quieter() {
    let loud = |kind: Kind, velocity: f32| {
        let voice = Voice::new(RATE).play(
            kind,
            Note {
                velocity,
                ..note(220.0)
            },
        );
        loudness(&go_on(voice, [0.5; KNOBS], 9000).0)
    };
    for kind in KINDS {
        let share = loud(kind, 0.5) / loud(kind, 1.0);
        assert!((share - 0.5).abs() < 0.01, "{kind:?}: {share}");
    }
}
