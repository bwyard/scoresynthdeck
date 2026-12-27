//! One wave with another one or two octaves below it, and one envelope for everything: the filter opens and closes
//! together with the loudness. It plays one note at a time.

use crate::ladder::{LadderState, ladder_step, tuned};
use crate::past::Past;
use crate::source::{Place, Source, above, choice, evenly};
use crate::voice::Envelope;
use crate::waves::centred_pulse;
use prime_osc::{AdsrParams, lfo_sine, pulse_step, saw_step};
use prime_random::prng_next;

/// How much there is of every wave.
#[derive(Clone, Copy, Debug)]
struct Wave {
    saw: f32,
    pulse: f32,
    /// How much of a turn the pulse is up, and how far that moves by itself.
    width: [f32; 2],
    below: f32,
    /// What the pitch of the one below is divided by, and how much of its turn it is up.
    depth: [f32; 2],
    air: f32,
    level: f32,
}

pub(crate) const NAMES: [&str; 7] = [
    "Buzzy", "Hollow", "Moving", "Deep", "Deepest", "Full", "Breathy",
];

const STILL: [f32; 2] = [0.5, 0.0];
const MOVING: [f32; 2] = [0.7, 0.19];
const OCTAVE: [f32; 2] = [2.0, 0.5];
const TWO_OCTAVES: [f32; 2] = [4.0, 0.25];

const FIRST: Wave = wave([1.0, 0.0, 0.0, 0.0], STILL, OCTAVE, 1.0);
const WAVES: [Wave; NAMES.len()] = [
    FIRST,
    wave([0.0, 0.6, 0.0, 0.0], STILL, OCTAVE, 1.0),
    wave([0.0, 0.75, 0.0, 0.0], MOVING, OCTAVE, 0.88),
    wave([0.7, 0.0, 0.55, 0.0], STILL, OCTAVE, 0.9),
    wave([0.0, 0.45, 0.5, 0.0], STILL, TWO_OCTAVES, 1.0),
    wave([0.6, 0.4, 0.4, 0.0], MOVING, OCTAVE, 0.9),
    wave([0.75, 0.0, 0.0, 0.5], STILL, OCTAVE, 1.25),
];

const fn wave(
    [saw, pulse, below, air]: [f32; 4],
    width: [f32; 2],
    depth: [f32; 2],
    level: f32,
) -> Wave {
    Wave {
        saw,
        pulse,
        width,
        below,
        depth,
        air,
        level,
    }
}

/// How often the pulse gets wider and narrower in a second.
const MOVES: f32 = 1.3;
/// The filter, in octaves above the note.
const DARKEST: f32 = 0.4;
const OCTAVES: f32 = 6.6;
/// How far the envelope opens the filter, and how much more with a full squelch.
const OPENS: f32 = 1.0;
const SQUELCHES: f32 = 3.2;
/// The more squelch, the lower it falls again.
const FALLS_BELOW: f32 = 0.6;
/// How near the filter is to whistling, at full squelch.
const MOST_EDGE: f32 = 0.88;
/// An edge makes the rest quieter. This is how much of that is given back.
const GIVEN_BACK: f32 = 0.5;
/// How loud the waves go into the filter. From here up a note goes in softer, or the overtones that this makes
/// would be too high for the sample rate, and come back as wrong ones.
const DRIVE: f32 = 0.45;
const DRIVES_LESS: f32 = 500.0;
const DARK_IS_SOFT: f32 = 0.7;

/// The one envelope.
const ATTACK: f32 = 0.005;
const DECAY: f32 = 0.42;
const STAYS: f32 = 0.6;
/// It falls quickly at first, this much sooner than later.
const BEND: f32 = 4.0;

pub(crate) const ENVELOPE: Envelope = Envelope {
    times: AdsrParams {
        attack: ATTACK,
        decay: DECAY,
        sustain: STAYS,
        release: 0.07,
    },
    bend: BEND,
    fading: 0.0,
};

#[derive(Clone, Copy, Debug)]
pub(crate) struct Little {
    phase: f32,
    below: f32,
    seed: u32,
    ladder: LadderState,
}

impl Source<11> for Little {
    fn new(seed: u32) -> Self {
        Self {
            phase: 0.0,
            below: 0.0,
            seed,
            ladder: LadderState::REST,
        }
    }

    fn settings(place: Place, rate: f32) -> [f32; 11] {
        let [kind, brightness, squelch, _] = place.knobs;
        let Wave {
            saw,
            pulse,
            width: [width, moves],
            below,
            depth: [divided, narrow],
            air,
            level,
        } = choice(&WAVES, kind).unwrap_or(FIRST);
        // The same way down as the loudness goes.
        let open = (-BEND * place.age / DECAY).exp();
        let opened = (OPENS + SQUELCHES * squelch) * open - FALLS_BELOW * squelch;
        let edge = MOST_EDGE * squelch;
        let cutoff = above(place.hz, DARKEST + OCTAVES * brightness + opened, rate);
        let [step, back] = tuned(cutoff, edge, rate);
        let drive = DRIVE * (DRIVES_LESS / place.hz).min(1.0).sqrt();
        let heard = 1.0 + DARK_IS_SOFT * (1.0 - brightness).powi(3);
        let goes_in = drive * level;
        [
            place.hz,
            goes_in * saw,
            goes_in * pulse,
            width + moves * lfo_sine((place.age * MOVES).fract()),
            goes_in * below,
            place.hz / divided,
            narrow,
            goes_in * air,
            step,
            back,
            heard * (1.0 + GIVEN_BACK * edge) * evenly(place.hz, [1.0, 1.0]) / drive,
        ]
    }

    fn step(self, settings: [f32; 11], _: &Past, rate: f32) -> (f32, Self) {
        let [
            hz,
            saw,
            pulse,
            width,
            deep,
            low_hz,
            narrow,
            air,
            step,
            back,
            level,
        ] = settings;
        let (first, phase) = saw_step(self.phase, hz, rate);
        let second = centred_pulse([pulse, width], self.phase, hz, rate);
        let (under, below) = pulse_step(self.below, low_hz, rate, narrow);
        let (noise, seed) = prng_next(self.seed);
        let waves = saw * first
            + second
            + deep * (under - (2.0 * narrow - 1.0))
            + air * (2.0 * noise - 1.0);
        let (sound, ladder) = ladder_step(self.ladder, waves, [step, back]);
        let after = Self {
            phase,
            below,
            seed,
            ladder,
        };
        (level * sound, after)
    }
}
