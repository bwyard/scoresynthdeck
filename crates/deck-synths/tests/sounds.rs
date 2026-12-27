//! Pitch, knobs and loudness.

#![allow(
    clippy::disallowed_macros,
    reason = "it tells what it found when a test fails"
)]
#![allow(clippy::indexing_slicing)]

mod ear;

use deck_synths::{KINDS, KNOBS, Kind, Note, Voice};
use ear::{
    RATE, beside, cents_off, go_on, height, hz_of, later, loudest, loudness, note, pick, pitch,
    plain, played, samples, tone, with,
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
fn waves_beside_each_other_stay_in_tune() {
    let kind = Kind::BigMono;
    for waves in 0..6 {
        for key in [36, 60, 84] {
            let knobs = with(kind, &[(0, pick(waves, 6))]);
            let sound = played(kind, hz_of(key), knobs, RATE, 30.0);
            let off = cents_off(&sound, hz_of(key), RATE);
            assert!(off.abs() < 2.0, "{waves} {key}: {off} cents");
        }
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
fn the_knobs_of_big_mono_do_what_their_words_say() {
    check((Kind::BigMono, 1), &[], 3.0, high);
    let single = [(0, pick(3, 6))];
    // A hard note begins brighter than it goes on, and gets quieter.
    check((Kind::BigMono, 2), &single, 1.5, |x| {
        height(&x[2000..6000]) / high(x)
    });
    check((Kind::BigMono, 2), &single, 1.3, |x| {
        loudness(&x[2000..6000]) / loudness(later(x))
    });
}

#[test]
fn the_knobs_of_warm_poly_do_what_their_words_say() {
    check((Kind::WarmPoly, 1), &[], 3.0, high);
    // The copies go in and out of step with the sound itself.
    check((Kind::WarmPoly, 2), &[], 5.0, |x| {
        let thirds: Vec<_> = later(x)
            .chunks(4800)
            .map(|part| tone(part, 660.0, RATE).0)
            .collect();
        let most = thirds.iter().copied().fold(0.0, f64::max);
        let least = thirds.iter().copied().fold(f64::MAX, f64::min);
        (most / least - 1.0) as f32 + 0.01
    });
}

#[test]
fn a_note_of_warm_poly_fades_as_slowly_as_its_knob_says() {
    let kind = Kind::WarmPoly;
    for (fades, least, most) in [(0.0, 0.02, 0.1), (0.5, 0.2, 0.6), (1.0, 2.0, 4.5)] {
        let knobs = with(kind, &[(3, fades)]);
        let (_, voice) = go_on(Voice::new(RATE).play(kind, note(220.0)), knobs, 24_000);
        let (after, _) = go_on(voice.release(), knobs, samples(5.0, RATE));
        let last = after.iter().rposition(|x| x.abs() > 1e-3).unwrap();
        let seconds = last as f32 / RATE;
        assert!((least..most).contains(&seconds), "{fades}: {seconds}");
    }
}

#[test]
fn the_knobs_of_pocket_chip_do_what_their_words_say() {
    let kind = Kind::PocketChip;
    let round = (0, pick(3, 9));
    // Two that are apart go in and out of step.
    check((kind, 1), &[round], 5.0, |x| {
        let parts = later(x).chunks(4800).map(loudness).collect::<Vec<_>>();
        let least = parts.iter().copied().fold(f32::MAX, f32::min);
        loudest(&parts) / least - 0.95
    });
    let pitch_at = |swept: f32| {
        pitch(later(&played(
            kind,
            220.0,
            with(kind, &[round, (2, swept)]),
            RATE,
            2.0,
        )))
    };
    assert!(pitch_at(0.2) < 150.0 && pitch_at(0.8) > 320.0);
    for still in [0.49, 0.5, 0.51] {
        assert!((pitch_at(still) / 220.0 - 1.0).abs() < 0.001);
    }
    let seconds = |length: f32| {
        let sound = played(kind, 220.0, with(kind, &[round, (3, length)]), RATE, 5.0);
        sound.iter().rposition(|x| x.abs() > 1e-3).unwrap() as f32 / RATE
    };
    assert!((0.05..0.07).contains(&seconds(0.0)));
    assert!((2.5..3.1).contains(&seconds(0.94)));
    assert!(seconds(1.0) > 4.9);
}

/// The short noise repeats once in a turn, as long as there is room for its shifts.
#[test]
fn the_metal_of_pocket_chip_has_the_pitch_of_its_key() {
    let kind = Kind::PocketChip;
    for key in [36, 60, 72, 84, 96] {
        let sound = played(kind, hz_of(key), with(kind, &[(0, pick(8, 9))]), RATE, 1.5);
        let off = cents_off(&sound[samples(0.5, RATE)..], hz_of(key), RATE);
        assert!(off.abs() < 2.0, "{key}: {off}");
    }
}

#[test]
fn every_choice_of_waves_sounds_different() {
    for kind in [Kind::BigMono, Kind::WarmPoly, Kind::PocketChip] {
        let count = kind.sound().dials[0].choices.len() as u8;
        let with_wave = |at| with(kind, &[(0, pick(at, count))]);
        let all: Vec<_> = (0..count)
            .map(|at| played(kind, 110.0, with_wave(at), RATE, 0.5))
            .collect();
        for (at, one) in all.iter().enumerate() {
            let differs = all[at + 1..].iter().all(|other| other != one);
            assert!(differs, "{kind:?} {at}");
        }
    }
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
        (Kind::BigMono, [pick(3, 6), 1.0, 0.0, 0.0]),
        (Kind::BigMono, [pick(3, 6), 0.6, 1.0, 0.0]),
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
