use crate::ladder::{LadderState, ladder_step, tuned};
use crate::past::Past;
use crate::source::{Place, Source, above};
use crate::waves::{blend, blend_step};
use prime_osc::pulse_step;

/// How far the outer two are from the note, in octaves.
const WIDEST: f32 = 14.0 / 1200.0;
const SIDES: f32 = 0.8;
const BELOW: f32 = 0.6;
/// The filter, in octaves above the note.
const OCTAVES: f32 = 7.0;
/// Every note opens it for a moment.
const OPENS: f32 = 1.2;
const OPEN_SECONDS: f32 = 0.18;
/// An edge makes the rest quieter. This is how much of that is given back.
const GIVEN_BACK: f32 = 1.6;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Big {
    middle: f32,
    higher: f32,
    lower: f32,
    below: f32,
    ladder: LadderState,
}

impl Source<10> for Big {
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

    fn settings(place: Place, rate: f32) -> [f32; 10] {
        let [wave, body, brightness, edge] = place.knobs;
        let [triangle, saw, pulse] = blend(wave);
        let opened = OPENS * (-place.age / OPEN_SECONDS).exp();
        let cutoff = above(place.hz, OCTAVES * brightness + opened, rate);
        let [step, back] = if cfg!(feature = "ladder") { [cutoff, 0.975 * edge] } else { tuned(cutoff, edge, rate) };
        // Waves that are not in step add up by their squares.
        let all = 1.0 + (2.0 * SIDES * SIDES + BELOW * BELOW) * body * body;
        let wide = (WIDEST * body).exp2();
        let level = 1.0 + GIVEN_BACK * edge;
        [
            place.hz,
            wide,
            body,
            1.0 / all.sqrt(),
            triangle,
            saw,
            pulse,
            step,
            back,
            level,
        ]
    }

    fn step(self, settings: [f32; 10], _: &Past, rate: f32) -> (f32, Self) {
        let [
            hz,
            wide,
            body,
            quieter,
            triangle,
            saw,
            pulse,
            step,
            back,
            level,
        ] = settings;
        let shape = [triangle, saw, pulse];
        let (centre, middle) = blend_step(self.middle, hz, rate, shape);
        let (above, higher) = blend_step(self.higher, hz * wide, rate, shape);
        let (under, lower) = blend_step(self.lower, hz / wide, rate, shape);
        let (deep, below) = pulse_step(self.below, hz / 2.0, rate, 0.5);
        let waves = centre + body * (SIDES * (above + under) + BELOW * deep);
        let (sound, ladder) = if cfg!(feature = "ladder") {
            let state = prime_signal::LadderState { stages: self.ladder.0 };
            let (out, after) = prime_signal::ladder_step(state, quieter * waves, step, back, rate);
            (out.low_24, LadderState(after.stages))
        } else {
            ladder_step(self.ladder, quieter * waves, [step, back])
        };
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
