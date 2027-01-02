//! A bottle somebody blows across, after STK's `BlowBotl` by Perry R. Cook and Gary P. Scavone: a hollow that
//! rings at one pitch, and a stream of air that pushes it in the same rhythm.
//!
//! Different here: only the hollow itself is heard, so that it does not thump when it starts, and some of the
//! breath beside it. The air pushes harder on high notes, where being a sample late counts.

use crate::hands::Note;
use crate::line::Lines;
use crate::parts::{Ring, Turning, between, jet, noise};
use crate::voice::{Model, Stepped};
use deck_sounds::Knobs;
use prime_osc::{AdsrParams, AdsrStage, AdsrState, adsr_step, lfo_sine, osc_step};
use std::f32::consts::{PI, TAU};

const BREATH: AdsrParams = AdsrParams {
    attack: 0.04,
    decay: 0.05,
    sustain: 0.9,
    release: 0.08,
};
/// How wide the hollow rings.
const BAND_HZ: f32 = 14.0;
const WAVER_HZ: f32 = 5.925;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Bottle {
    hollow: Turning,
    breath: AdsrState,
    waver: f32,
    seed: u32,
    loud: f32,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Settings {
    hollow: Ring,
    /// How strongly the air drives the hollow.
    drive: f32,
    pressure: f32,
    rough: f32,
    airy: f32,
    waver: f32,
    sample_rate: f32,
}

/// The hollow pulls the note down, most of all a low one, and so does the sample that it hears the air late.
fn tuned(note: &Note) -> f32 {
    let from_width = BAND_HZ / (4.0 * note.hz);
    let from_sample = PI * note.hz * note.dt();
    note.hz + BAND_HZ * (from_width + from_sample)
}

impl Bottle {
    pub fn new(note: &Note) -> Self {
        Self {
            hollow: [0.0; 2],
            breath: AdsrState::IDLE,
            waver: 0.0,
            seed: note.seed,
            loud: note.velocity,
        }
    }
}

impl Model for Bottle {
    type Settings = Settings;

    fn settings(&self, note: &Note, [breath, air, waver, _]: Knobs) -> Settings {
        let radius = Ring::radius(BAND_HZ, note.dt());
        let hollow = Ring::new(tuned(note), radius, note.dt());
        // The air comes a sample late, and so pushes a high note less in its rhythm.
        let in_rhythm = (TAU * note.hz * note.dt()).cos();
        Settings {
            hollow,
            drive: hollow.even() / in_rhythm.max(0.5),
            pressure: between(1.05, 1.3, breath),
            rough: 4.0 * air,
            airy: 0.08 * air,
            waver: 0.2 * waver,
            sample_rate: note.sample_rate,
        }
    }

    fn step(self, _: &Lines, now: &Settings, held: bool) -> Stepped<Self> {
        let (rise, breath) = adsr_step(self.breath, &BREATH, held, 1.0 / now.sample_rate);
        let (wave, waver) = osc_step(self.waver, WAVER_HZ, now.sample_rate, lfo_sine);
        let (hiss, seed) = noise(self.seed);
        let wavering = 1.0 + now.waver * wave;
        let pressure = now.pressure * rise * wavering;

        let [ringing, _] = self.hollow;
        let difference = pressure - ringing;
        let rough = now.rough * hiss * pressure * (1.0 + difference);
        let push = pressure + rough - jet(difference) * difference;
        let hollow = now.hollow.step(self.hollow, now.drive * push);

        let [sound, _] = hollow;
        Stepped {
            model: Self {
                hollow,
                breath,
                waver,
                seed,
                ..self
            },
            sound: self.loud * wavering * (0.34 * sound + now.airy * hiss * pressure),
            into: [0.0; 2],
        }
    }

    fn is_driven(&self) -> bool {
        self.breath.stage != AdsrStage::Done
    }
}
