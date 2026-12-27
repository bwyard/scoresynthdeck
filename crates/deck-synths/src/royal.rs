//! Two waves for every note, near each other or an interval apart, through an open filter that leaves much of the
//! top. One of them can be made to start again with the other. For big chords that shine.

use crate::chip::{ChipState, chip_step, chip_tuning};
use crate::past::Past;
use crate::source::{Place, Source, above, choice, evenly, mix};
use crate::sync::falls;
use crate::voice::Envelope;
use crate::waves::{centred_pulse, falls_step};
use prime_osc::{AdsrParams, lfo_sine, saw_step};
use std::f32::consts::TAU;

/// What the two waves are.
#[derive(Clone, Copy, Debug)]
struct Waves {
    /// Of the first one.
    saw: f32,
    pulse: f32,
    /// How much of a turn the pulse is up, and how far that moves by itself.
    width: [f32; 2],
    /// The second one is a saw. Its pitch, as a share of the first, and how loud it is.
    second: [f32; 2],
    /// How far it is torn: how often it goes round in one turn of the note, in octaves.
    tears: f32,
    /// How much is taken away below the note.
    thin: f32,
    level: f32,
}

pub(crate) const NAMES: [&str; 7] = [
    "Shining", "Hollow", "Octave", "Fifth", "Moving", "Tearing", "Thin",
];

const STILL: [f32; 2] = [0.5, 0.0];
const MOVING: [f32; 2] = [0.66, 0.2];

const FIRST: Waves = waves([1.0, 0.0], STILL, [1.0, 1.0], [0.0, 0.0], 1.0);
const WAVES: [Waves; NAMES.len()] = [
    FIRST,
    waves([0.0, 0.7], STILL, [1.0, 0.7], [0.0, 0.0], 1.0),
    waves([1.0, 0.0], STILL, [2.0, 0.7], [0.0, 0.0], 1.15),
    waves([1.0, 0.0], STILL, [1.5, 0.7], [0.0, 0.0], 1.15),
    waves([0.0, 0.8], MOVING, [1.0, 0.7], [0.0, 0.0], 1.0),
    waves([0.8, 0.0], STILL, [1.0, 0.9], [1.4, 0.0], 1.1),
    waves([0.7, 0.4], [0.75, 0.0], [1.0, 0.8], [0.0, 0.9], 1.9),
];

const fn waves(
    [saw, pulse]: [f32; 2],
    width: [f32; 2],
    second: [f32; 2],
    [tears, thin]: [f32; 2],
    level: f32,
) -> Waves {
    Waves {
        saw,
        pulse,
        width,
        second,
        tears,
        thin,
        level,
    }
}

/// How often the pulse gets wider and narrower in a second.
const MOVES: f32 = 0.45;
/// How far the waves are from each other, in cents.
const FURTHEST: f32 = 34.0;
/// The filter, in octaves above the note.
const DARKEST: f32 = 0.3;
const OCTAVES: f32 = 6.4;
/// A hard note opens it this far.
const OPENS: f32 = 3.4;
const SLOW_FALL: f32 = 0.5;
const QUICK_FALL: f32 = 0.16;
/// With a hard note the tear goes this many octaves higher at first, and falls with the filter.
const TEARS_MORE: f32 = 1.2;
/// The fastest the torn wave goes, as a share of the sample rate.
const FASTEST: f32 = 0.08;
/// How much of the sound goes back into the filter. It whistles at 4.
const BACK: f32 = 1.4;
/// What is taken away with a thin wave is below this many times the note.
const THIN_BELOW: f32 = 3.0;
const THIN_BELOW_HZ: f32 = 2000.0;
/// How loud the waves go into the filter. From here up a note goes in softer, or the overtones that this makes
/// would be too high for the sample rate, and come back as wrong ones.
const DRIVE: f32 = 0.3;
const DRIVES_LESS: f32 = 500.0;
const DARK_IS_SOFT: f32 = 0.8;
const HARD_IS_SHORT: f32 = 0.35;

const SLOW_ATTACK: f32 = 0.025;
const QUICK_ATTACK: f32 = 0.002;
/// What stays of the loudness of a hard note while its key is held.
const STAYS: f32 = 0.6;

pub(crate) fn envelope(place: Place) -> Envelope {
    let [_, _, _, punch] = place.knobs;
    Envelope {
        times: AdsrParams {
            attack: SLOW_ATTACK * (QUICK_ATTACK / SLOW_ATTACK).powf(punch),
            decay: 0.6,
            sustain: mix(1.0, STAYS, punch),
            release: 0.18,
        },
        bend: 4.0,
        fading: 0.0,
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Royal {
    first: f32,
    second: f32,
    filter: ChipState,
    /// What is below, to be taken away.
    low: f32,
}

impl Source<13> for Royal {
    fn new(_: u32) -> Self {
        Self {
            first: 0.0,
            // Not in step, and not so far apart that they take each other away.
            second: 0.12,
            filter: ChipState::REST,
            low: 0.0,
        }
    }

    fn settings(place: Place, rate: f32) -> [f32; 13] {
        let [kind, brightness, apart, punch] = place.knobs;
        let Waves {
            saw,
            pulse,
            width: [width, moves],
            second: [share, second],
            tears,
            thin,
            level,
        } = choice(&WAVES, kind).unwrap_or(FIRST);
        let falling = (-place.age / (SLOW_FALL * (QUICK_FALL / SLOW_FALL).powf(punch))).exp();
        let cutoff = above(
            place.hz,
            DARKEST + OCTAVES * brightness + OPENS * punch * falling,
            rate,
        );
        let [step, back, ahead] = chip_tuning(cutoff, BACK, 1.0, rate);
        // Half of the way each, so that together they are in tune.
        let wide = (FURTHEST * apart * apart / 2400.0).exp2();
        let torn = if tears == 0.0 {
            1.0
        } else {
            let most = (FASTEST * rate / place.hz).max(1.0);
            (tears + TEARS_MORE * punch * falling).exp2().min(most)
        };
        let drive = DRIVE * (DRIVES_LESS / place.hz).min(1.0).sqrt();
        let goes_in = drive * level;
        let heard =
            (1.0 + DARK_IS_SOFT * (1.0 - brightness).powi(3)) * (1.0 + HARD_IS_SHORT * punch);
        [
            place.hz / wide,
            goes_in * saw,
            goes_in * pulse,
            width + moves * lfo_sine((place.age * MOVES).fract()),
            place.hz * wide * share,
            goes_in * second,
            torn,
            step,
            back,
            ahead,
            1.0 - (-TAU * (THIN_BELOW * place.hz).min(THIN_BELOW_HZ) / rate).exp(),
            thin,
            heard * evenly(place.hz, [1.0, 0.1]) / drive,
        ]
    }

    fn step(self, settings: [f32; 13], _: &Past, rate: f32) -> (f32, Self) {
        let [
            hz,
            saw,
            pulse,
            width,
            second_hz,
            loud,
            torn,
            step,
            back,
            ahead,
            follows,
            thin,
            level,
        ] = settings;
        let (sawn, first) = saw_step(self.first, hz, rate);
        let pulsed = centred_pulse([pulse, width], self.first, hz, rate);
        let (other, second) = falls_step(self.second, second_hz, rate, falls(torn));
        let waves = saw * sawn + pulsed + loud * other;
        let low = self.low + follows * (waves - self.low);
        let waves = waves - thin * low;
        // After two of its steps: 12 decibels an octave, where Warm poly takes all four.
        let ([_, sound, ..], filter) = chip_step(self.filter, waves, [step, back, ahead]);
        let after = Self {
            first,
            second,
            filter,
            low,
        };
        (level * sound, after)
    }
}
