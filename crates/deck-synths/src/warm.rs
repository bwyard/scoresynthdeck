//! One wave and one below it, through the filter of a chip and a chorus. For chords.

use crate::chip::{ChipState, chip_step, chip_tuning};
use crate::chorus::{ChorusState, chorus_step, chorus_tuning};
use crate::past::Past;
use crate::source::{Place, Source, above, choice, evenly};
use crate::voice::Envelope;
use prime_osc::{AdsrParams, lfo_sine, pulse_step, saw_step};
use std::f32::consts::FRAC_1_SQRT_2;

/// How much there is of every wave.
#[derive(Clone, Copy, Debug)]
struct Wave {
    saw: f32,
    pulse: f32,
    /// How much of a turn the pulse is up, and how far that moves by itself.
    width: [f32; 2],
    below: f32,
    level: f32,
}

pub(crate) const NAMES: [&str; 5] = ["Buzzy", "Hollow", "Moving", "Full", "Deep"];

const FIRST: Wave = wave([1.0, 0.0, 0.0], [0.5, 0.0], 1.0);
const WAVES: [Wave; NAMES.len()] = [
    FIRST,
    wave([0.0, 0.6, 0.0], [0.5, 0.0], 1.0),
    wave([0.0, 0.7, 0.0], [0.68, 0.17], 0.9),
    wave([0.8, 0.5, 0.25], [0.68, 0.17], 0.78),
    wave([0.7, 0.0, 0.6], [0.5, 0.0], 0.8),
];

const fn wave([saw, pulse, below]: [f32; 3], width: [f32; 2], level: f32) -> Wave {
    Wave {
        saw,
        pulse,
        width,
        below,
        level,
    }
}

/// How often the pulse gets wider and narrower in a second.
const MOVES: f32 = 0.6;
/// The filter, in octaves above the note.
const DARKEST: f32 = 0.4;
const OCTAVES: f32 = 6.6;
/// Every note begins a little brighter, and has this many seconds to calm down.
const BLOOMS: f32 = 0.9;
const CALM: f32 = 0.5;
/// How much of the sound goes back into the filter. It whistles at 4.
const BACK: f32 = 0.8;
/// How loud the waves go into the filter. More of it is rounder. From here up a note goes in softer, or the
/// overtones that this makes would be too high for the sample rate, and come back as wrong ones.
const DRIVE: f32 = 0.5;
const DRIVES_LESS: f32 = 500.0;
/// How much louder the darkest sound is made, to be heard as well as the others.
const DARK_IS_SOFT: f32 = 0.9;

const SHORTEST_FADE: f32 = 0.05;
const LONGEST_FADE: f32 = 4.0;

pub(crate) fn envelope(place: Place) -> Envelope {
    let [_, _, _, fades] = place.knobs;
    Envelope {
        times: AdsrParams {
            attack: 0.006,
            decay: 0.8,
            sustain: 0.85,
            release: SHORTEST_FADE * (LONGEST_FADE / SHORTEST_FADE).powf(fades),
        },
        bend: 4.0,
        fading: 0.0,
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Warm {
    phase: f32,
    below: f32,
    filter: ChipState,
    chorus: ChorusState,
    kept: f32,
}

impl Source<14> for Warm {
    fn new(_: u32) -> Self {
        Self {
            phase: 0.0,
            below: 0.0,
            filter: ChipState::REST,
            chorus: ChorusState::START,
            kept: 0.0,
        }
    }

    fn settings(place: Place, rate: f32) -> [f32; 14] {
        let [kind, brightness, swirl, _] = place.knobs;
        let Wave {
            saw,
            pulse,
            width: [width, moves],
            below,
            level,
        } = choice(&WAVES, kind).unwrap_or(FIRST);
        let width = width + moves * lfo_sine((place.age * MOVES).fract());
        let opened = BLOOMS * (-place.age / CALM).exp();
        let cutoff = above(place.hz, DARKEST + OCTAVES * brightness + opened, rate);
        let [step, back, ahead] = chip_tuning(cutoff, BACK, 1.0, rate);
        let [wet, onward, soonest, latest, share] = chorus_tuning(swirl, rate);
        let drive = DRIVE * (DRIVES_LESS / place.hz).min(1.0).sqrt();
        // Before the filter, which rounds off the jump to another wave.
        let goes_in = drive * level;
        // The copies make it louder.
        let swirled = (1.0 + wet * wet).sqrt().recip();
        let heard = 1.0 + DARK_IS_SOFT * (1.0 - brightness).powi(3);
        [
            place.hz,
            goes_in * saw,
            goes_in * pulse,
            width,
            goes_in * below,
            step,
            back,
            ahead,
            heard * swirled * evenly(place.hz, [1.3, 0.4]) / drive,
            wet,
            onward,
            soonest,
            latest,
            share,
        ]
    }

    fn step(self, settings: [f32; 14], past: &Past, rate: f32) -> (f32, Self) {
        let [
            hz,
            saw,
            pulse,
            width,
            deep,
            step,
            back,
            ahead,
            level,
            wet,
            onward,
            soonest,
            latest,
            share,
        ] = settings;
        let (first, phase) = saw_step(self.phase, hz, rate);
        let second = if pulse == 0.0 {
            0.0
        } else {
            // Its middle stays in place while it gets wider, or the pitch would go up and down with it. And
            // what is up for longer than it is down is above zero.
            let phase = (self.phase + width / 2.0).fract();
            pulse_step(phase, hz, rate, width).0 - (2.0 * width - 1.0)
        };
        let (octave_below, below) = pulse_step(self.below, hz / 2.0, rate, 0.5);
        let waves = saw * first + pulse * second + deep * octave_below;
        let ([.., sound], filter) = chip_step(self.filter, waves, [step, back, ahead]);
        let (output, chorus) = chorus_step(
            self.chorus,
            sound,
            [wet, onward, soonest, latest, share],
            |far| past.read(far),
        );
        let after = Self {
            phase,
            below,
            filter,
            chorus,
            kept: output.kept,
        };
        // A voice of the deck has one side. The second copy is upside down: together they would come later by the
        // same time for ever, which takes away some notes and not others.
        let [left, right] = output.copies;
        (level * (sound + FRAC_1_SQRT_2 * (left - right)), after)
    }

    fn kept(&self, _: f32) -> f32 {
        self.kept
    }
}
