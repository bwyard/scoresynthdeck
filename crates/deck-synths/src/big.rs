//! Three waves beside each other and one below, through a filter that gets thinner as it whistles. It plays
//! one note at a time.

use crate::ladder::{LadderState, ladder_step, tuned};
use crate::past::Past;
use crate::source::{Place, Source, above, choice, evenly, mix};
use crate::voice::Envelope;
use crate::waves::blend_step;
use prime_osc::{AdsrParams, pulse_step};

/// What the waves are, and how much there is of the outer two and of the one below.
#[derive(Clone, Copy, Debug)]
struct Waves {
    /// Of a triangle, a saw and a square, each as loud as the others.
    shape: [f32; 3],
    sides: f32,
    /// How far the outer two are from the note, in cents.
    cents: f32,
    below: f32,
    level: f32,
}

pub(crate) const NAMES: [&str; 6] = ["Buzzy", "Hollow", "Round", "Single", "Deep", "Wide"];
const TRIANGLE: [f32; 3] = [1.0, 0.0, 0.0];
const SAW: [f32; 3] = [0.0, 1.0, 0.0];
/// A square has more power than the others by this much squared.
const EVEN: f32 = 0.577;
const SQUARE: [f32; 3] = [0.0, 0.0, EVEN];

const FIRST: Waves = waves(SAW, 0.8, 7.0, 0.35, 1.0);
const WAVES: [Waves; NAMES.len()] = [
    FIRST,
    waves(SQUARE, 0.7, 6.0, 0.3, 1.0),
    waves(TRIANGLE, 0.6, 4.0, 0.6, 1.08),
    waves(SAW, 0.0, 0.0, 0.0, 0.93),
    waves(SAW, 0.4, 5.0, 1.1, 1.06),
    waves(SAW, 1.0, 16.0, 0.0, 0.97),
];

const fn waves(shape: [f32; 3], sides: f32, cents: f32, below: f32, level: f32) -> Waves {
    Waves {
        shape,
        sides,
        cents,
        below,
        level,
    }
}

/// The filter, in octaves above the note.
const DARKEST: f32 = 0.6;
const OCTAVES: f32 = 6.9;
/// A hard note opens it this far, and then lets it fall to below where a soft one stays.
const OPENS: f32 = 4.4;
const FALLS_BELOW: f32 = 1.3;
const SLOW_FALL: f32 = 0.35;
const QUICK_FALL: f32 = 0.12;
const MOST_EDGE: f32 = 0.6;
/// An edge makes the rest quieter. This is how much of that is given back.
const GIVEN_BACK: f32 = 1.7;
/// How hard the waves go into the filter. More of it is rougher.
const DRIVE: f32 = 0.55;
/// How much louder the darkest and the hardest sound have to be, to be heard as well as the others.
const DARK_IS_SOFT: f32 = 0.9;
const HARD_IS_SHORT: f32 = 0.45;

const SLOW_ATTACK: f32 = 0.03;
const QUICK_ATTACK: f32 = 0.002;
const DECAY: f32 = 0.45;
/// What stays of the loudness of a hard note while its key is held.
const STAYS: f32 = 0.5;

pub(crate) fn envelope(place: Place) -> Envelope {
    let [_, _, punch, _] = place.knobs;
    Envelope {
        times: AdsrParams {
            attack: SLOW_ATTACK * (QUICK_ATTACK / SLOW_ATTACK).powf(punch),
            decay: DECAY,
            sustain: mix(1.0, STAYS, punch),
            release: 0.12,
        },
        bend: 4.0,
        fading: 0.0,
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Big {
    middle: f32,
    higher: f32,
    lower: f32,
    below: f32,
    ladder: LadderState,
}

impl Source<11> for Big {
    fn new(_: u32) -> Self {
        Self {
            middle: 0.0,
            // Not all at once, and not so far apart that they take each other away.
            higher: 0.13,
            lower: 0.92,
            below: 0.0,
            ladder: LadderState::REST,
        }
    }

    fn settings(place: Place, rate: f32) -> [f32; 11] {
        let [kind, brightness, punch, _] = place.knobs;
        let Waves {
            shape: [triangle, saw, pulse],
            sides,
            cents,
            below,
            level,
        } = choice(&WAVES, kind).unwrap_or(FIRST);
        let falls = SLOW_FALL * (QUICK_FALL / SLOW_FALL).powf(punch);
        let opened = punch * (OPENS * (-place.age / falls).exp() - FALLS_BELOW);
        let edge = MOST_EDGE * punch;
        let cutoff = above(place.hz, DARKEST + OCTAVES * brightness + opened, rate);
        let [step, back] = tuned(cutoff, edge, rate);
        // Waves that are not in step add up by their squares.
        let all = 1.0 + 2.0 * sides * sides + (below / EVEN).powi(2);
        let quieter = DRIVE / all.sqrt();
        let heard =
            (1.0 + DARK_IS_SOFT * (1.0 - brightness).powi(3)) * (1.0 + HARD_IS_SHORT * punch);
        let level =
            level * heard * evenly(place.hz, [1.0, 1.0]) * (1.0 + GIVEN_BACK * edge) / DRIVE;
        [
            place.hz,
            (cents / 1200.0).exp2(),
            sides * quieter,
            below * quieter,
            triangle,
            saw,
            pulse,
            quieter,
            step,
            back,
            level,
        ]
    }

    fn step(self, settings: [f32; 11], _: &Past, rate: f32) -> (f32, Self) {
        let [
            hz,
            wide,
            sides,
            deep,
            triangle,
            saw,
            pulse,
            centre,
            step,
            back,
            level,
        ] = settings;
        let shape = [triangle, saw, pulse];
        let outer = shape.map(|share| if sides == 0.0 { 0.0 } else { share });
        let (own, middle) = blend_step(self.middle, hz, rate, shape);
        let (above, higher) = blend_step(self.higher, hz * wide, rate, outer);
        let (under, lower) = blend_step(self.lower, hz / wide, rate, outer);
        let (octave_below, below) = pulse_step(self.below, hz / 2.0, rate, 0.5);
        let waves = centre * own + sides * (above + under) + deep * octave_below;
        let (sound, ladder) = ladder_step(self.ladder, waves, [step, back]);
        let after = Self {
            middle,
            higher,
            lower,
            below,
            ladder,
        };
        (level * sound, after)
    }
}
