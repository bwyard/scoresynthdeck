//! What every synth has to show before it is among the sounds of the deck.

#![allow(
    clippy::disallowed_macros,
    reason = "it tells what it found when a test fails"
)]
#![allow(clippy::indexing_slicing)]

mod ear;

use deck_synths::{KNOBS, Kind, Voice};
use ear::{
    RATE, cents_off, false_tones, false_tones_beside, go_on, heard_level, hz_of, loudest, loudness,
    note, pick, played, samples, with,
};

const CONNECTED: [Kind; 5] = [
    Kind::BigMono,
    Kind::WarmPoly,
    Kind::PocketChip,
    Kind::LittleMono,
    Kind::RoyalPoly,
];

/// One steady tone, as bright as it gets, for every wave that has only one.
fn single(kind: Kind) -> Vec<[f32; KNOBS]> {
    match kind {
        Kind::BigMono => vec![
            [pick(3, 6), 1.0, 0.0, 0.0],
            [pick(3, 6), 0.6, 1.0, 0.0],
            [pick(3, 6), 0.3, 0.5, 0.0],
        ],
        Kind::WarmPoly => vec![
            [pick(0, 5), 1.0, 0.0, 0.5],
            [pick(1, 5), 1.0, 0.0, 0.5],
            [pick(0, 5), 0.4, 0.0, 0.5],
        ],
        Kind::PocketChip => (0..7).map(|wave| [pick(wave, 9), 0.0, 0.5, 1.0]).collect(),
        Kind::LittleMono => vec![
            [pick(0, 7), 1.0, 0.0, 0.0],
            [pick(1, 7), 1.0, 0.0, 0.0],
            [pick(0, 7), 0.6, 1.0, 0.0],
            [pick(1, 7), 0.3, 0.5, 0.0],
        ],
        // Together both waves are one. All but the one that moves.
        Kind::RoyalPoly => [0, 1, 2, 5, 6]
            .into_iter()
            .map(|wave| [pick(wave, 7), 1.0, 0.0, 0.0])
            .chain([[pick(0, 7), 0.4, 0.0, 1.0], [pick(5, 7), 0.6, 0.0, 1.0]])
            .collect(),
        _ => vec![],
    }
}

/// How loud a key is once it has begun. It is long, because waves beside each other come and go.
fn level(kind: Kind, key: u8, knobs: [f32; KNOBS]) -> f64 {
    let sound = played(kind, hz_of(key), knobs, RATE, 14.0);
    heard_level(&sound[samples(0.05, RATE)..], RATE)
}

#[test]
fn every_key_is_in_tune_also_with_the_most_edge() {
    for kind in CONNECTED {
        for knobs in single(kind) {
            for key in 24..=108 {
                let hz = hz_of(key);
                let sound = played(kind, hz, knobs, RATE, 1.5);
                let off = cents_off(&sound[samples(0.5, RATE)..], hz, RATE);
                assert!(off.abs() < 2.0, "{kind:?} {knobs:?} {key}: {off} cents");
            }
        }
    }
}

#[test]
fn what_is_no_overtone_is_60_db_softer() {
    let mut bad = vec![];
    for kind in CONNECTED {
        for knobs in single(kind) {
            for key in (36..=108).step_by(6) {
                let hz = hz_of(key);
                let sound = played(kind, hz, knobs, RATE, 2.5);
                let level = false_tones(&sound[samples(1.0, RATE)..], hz);
                println!("{kind:?} {knobs:?} {key}: {level:.0} dB");
                if level > -60.0 {
                    bad.push(format!("{kind:?} {knobs:?} {key}: {level:.0} dB"));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// A pulse that moves has tones close beside its overtones. They belong to it, and what is further away does not.
#[test]
fn waves_that_move_or_have_another_below_are_as_clean() {
    const MOVES_HZ: f32 = 10.0;
    let mut bad = vec![];
    let mut clean = |kind: Kind, (wave, rest): (u8, [f32; 3]), key: u8, below: f32, beside: f32| {
        let count = kind.sound().dials[0].choices().len() as u8;
        let [brightness, third, fourth] = rest;
        let knobs = [pick(wave, count), brightness, third, fourth];
        let sound = played(kind, hz_of(key), knobs, RATE, 2.5);
        let level = false_tones_beside(&sound[samples(1.0, RATE)..], hz_of(key) * below, beside);
        println!("{kind:?} wave {wave} {key}: {level:.0} dB");
        if level > -60.0 {
            bad.push(format!("{kind:?} wave {wave} {key}: {level:.0} dB"));
        }
    };
    for key in (72..=108).step_by(6) {
        let open = [1.0, 0.0, 0.5];
        clean(Kind::WarmPoly, (2, open), key, 1.0, MOVES_HZ);
        clean(Kind::WarmPoly, (3, open), key, 0.5, MOVES_HZ);
        clean(Kind::WarmPoly, (4, open), key, 0.5, 0.0);
        let open = [1.0, 0.0, 0.0];
        clean(Kind::LittleMono, (2, open), key, 1.0, 2.0 * MOVES_HZ);
        clean(Kind::LittleMono, (3, open), key, 0.5, 0.0);
        clean(Kind::LittleMono, (4, open), key, 0.25, 0.0);
        clean(Kind::LittleMono, (5, open), key, 0.5, 2.0 * MOVES_HZ);
        clean(Kind::RoyalPoly, (3, open), key, 0.5, 0.0);
        clean(Kind::RoyalPoly, (4, open), key, 1.0, MOVES_HZ);
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn a_pulse_that_moves_stays_in_tune() {
    for key in (24..=108).step_by(7) {
        let warm = [2, 3, 4].map(|wave| (Kind::WarmPoly, [pick(wave, 5), 0.6, 0.0, 0.5]));
        let little = [2, 3, 4, 5, 6].map(|wave| (Kind::LittleMono, [pick(wave, 7), 0.6, 0.0, 0.0]));
        let royal = (Kind::RoyalPoly, [pick(4, 7), 0.6, 0.0, 0.0]);
        for (kind, knobs) in warm.into_iter().chain(little).chain([royal]) {
            let hz = hz_of(key);
            let sound = played(kind, hz, knobs, RATE, 7.0);
            // The wave below is in tune when the note is.
            let off = cents_off(&sound[samples(0.5, RATE)..], hz, RATE);
            assert!(off.abs() < 2.0, "{kind:?} {knobs:?} {key}: {off} cents");
        }
    }
}

#[test]
fn every_octave_is_as_loud_as_the_others() {
    let mut bad = vec![];
    for kind in CONNECTED {
        let dials = kind.sound().dials;
        let choices = dials[0].choices().len().max(1) as u8;
        for choice in 0..choices {
            let knobs = with(kind, &[(0, pick(choice, choices))]);
            let all: Vec<f64> = [36, 48, 60, 72, 84, 96]
                .map(|key| level(kind, key, knobs))
                .to_vec();
            println!("{kind:?} {choice}: {all:.1?}");
            let middle = all[2];
            if all.iter().any(|x| (x - middle).abs() > 2.0) {
                bad.push(format!("{kind:?} {choice} {all:.1?}"));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

fn stays_for_a_minute(kind: Kind, knobs: [f32; KNOBS], hz: f32) {
    let mut voice = Voice::new(RATE).play(kind, note(hz));
    for second in 0..60 {
        let sound;
        (sound, voice) = go_on(voice, knobs, samples(1.0, RATE));
        let what = format!("{kind:?} {knobs:?} {hz} Hz, second {second}");
        assert!(sound.iter().all(|x| x.is_finite()), "{what}");
        assert!(loudest(&sound) < 3.0, "{what}: {}", loudest(&sound));
        // A short note is meant to be over.
        let is_over = kind == Kind::PocketChip && knobs[3] < 1.0 && second > 0;
        let level = loudness(&sound);
        assert!(is_over || level > 0.003, "{what}: {level}");
    }
}

/// Every knob at both ends and every choice of a list, on keys that nobody has. Four at a time, because
/// it is more than five hours of sound.
#[test]
fn a_minute_at_every_corner_stays_heard_and_within_bounds() {
    let mut cases = vec![];
    for kind in CONNECTED {
        let choices = kind.sound().dials[0].choices().len() as u8;
        for first in (0..choices).map(|at| pick(at, choices)) {
            for corner in 0..8_u8 {
                let at = |bit: u8| f32::from(corner >> bit & 1);
                let knobs = [first, at(0), at(1), at(2)];
                cases.extend([8.0, 16_000.0].map(|hz| (kind, knobs, hz)));
            }
        }
    }
    let share = cases.len().div_ceil(4);
    std::thread::scope(|scope| {
        for some in cases.chunks(share) {
            scope.spawn(move || {
                for (kind, knobs, hz) in some {
                    stays_for_a_minute(*kind, *knobs, *hz);
                }
            });
        }
    });
}
