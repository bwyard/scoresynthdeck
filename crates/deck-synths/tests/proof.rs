//! What every synth has to show before it is among the sounds of the deck.

#![allow(clippy::indexing_slicing)]

mod ear;

use deck_synths::{KNOBS, Kind, Voice};
use ear::{
    RATE, cents_off, false_tones, go_on, heard_level, hz_of, loudest, loudness, note, pick, played,
    samples, with,
};

const CONNECTED: [Kind; 1] = [Kind::BigMono];

/// One steady tone, as bright as it gets, for every wave that has only one.
fn single(kind: Kind) -> Vec<[f32; KNOBS]> {
    match kind {
        Kind::BigMono => vec![
            [pick(3, 6), 1.0, 0.0, 0.0],
            [pick(3, 6), 0.6, 1.0, 0.0],
            [pick(3, 6), 0.3, 0.5, 0.0],
        ],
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

#[test]
fn every_octave_is_as_loud_as_the_others() {
    let mut bad = vec![];
    for kind in CONNECTED {
        let dials = kind.sound().dials;
        let choices = dials[0].choices.len().max(1) as u8;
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

/// Every knob at both ends and every choice of a list, on keys that nobody has.
#[test]
fn a_minute_at_every_corner_stays_heard_and_within_bounds() {
    for kind in CONNECTED {
        let dials = kind.sound().dials;
        let choices = dials[0].choices.len() as u8;
        let firsts: Vec<f32> = if choices == 0 {
            vec![0.0, 1.0]
        } else {
            (0..choices).map(|at| pick(at, choices)).collect()
        };
        for first in firsts {
            for corner in 0..8_u8 {
                let at = |bit: u8| f32::from(corner >> bit & 1);
                let knobs = [first, at(0), at(1), at(2)];
                for hz in [8.0, 16_000.0] {
                    let voice = Voice::new(RATE).play(kind, note(hz));
                    let mut voice = Some(voice);
                    for second in 0..60 {
                        let (sound, next) = go_on(voice.take().unwrap(), knobs, samples(1.0, RATE));
                        voice = Some(next);
                        let what = format!("{kind:?} {knobs:?} {hz} Hz, second {second}");
                        assert!(sound.iter().all(|x| x.is_finite()), "{what}");
                        assert!(loudest(&sound) < 3.0, "{what}: {}", loudest(&sound));
                        assert!(loudness(&sound) > 0.003, "{what}: {}", loudness(&sound));
                    }
                }
            }
        }
    }
}
