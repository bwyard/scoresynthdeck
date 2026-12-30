//! A saxophone, after STK's `Saxofony` by Perry R. Cook and Gary P. Scavone: a reed that blows on a string
//! somewhere between its ends. Near one end it sounds like a saxophone, in the middle like a clarinet.
//!
//! Different here: the breath leans a little to the rhythm of the note, and the reed stays in the part of the
//! tube where that is enough to keep the note from starting or turning into an overtone.

use crate::hands::Note;
use crate::line::Lines;
use crate::parts::{OneZero, between, noise, reed};
use crate::voice::{Model, Stepped};
use deck_sounds::Knobs;
use prime_osc::{AdsrParams, AdsrStage, AdsrState, adsr_step, lfo_sine, osc_step};

const BREATH: AdsrParams = AdsrParams {
    attack: 0.02,
    decay: 0.01,
    sustain: 1.0,
    release: 0.06,
};
/// What comes back from the open end.
const BACK: f32 = 0.95;
const OPENING: f32 = 0.7;
/// How much of the noise of the breath is heard beside the tube.
const BESIDE: f32 = 0.25;
const WAVER_HZ: f32 = 5.735;
/// How much the breath starts in the rhythm of the note. Without it, high notes often start as an overtone.
const TONGUE: f32 = 2.0;
/// How much it goes on doing that. It keeps a note from jumping up an octave when Tone is turned.
const STEADY: f32 = 0.25;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Saxophone {
    breath: AdsrState,
    waver: f32,
    tongue: f32,
    seed: u32,
    last: f32,
    loud: f32,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Settings {
    delays: [f32; 2],
    hz: f32,
    pressure: f32,
    stiffness: f32,
    hiss: f32,
    waver: f32,
    sample_rate: f32,
}

impl Saxophone {
    pub fn new(note: &Note) -> Self {
        Self {
            breath: AdsrState::IDLE,
            waver: 0.0,
            tongue: 0.0,
            seed: note.seed,
            last: 0.0,
            loud: note.velocity,
        }
    }
}

impl Model for Saxophone {
    type Settings = Settings;

    fn settings(&self, note: &Note, [breath, air, place, waver]: Knobs) -> Settings {
        let (_, later) = OneZero::SOFT.at(note.hz, note.dt());
        let round = note.sample_rate / note.hz - later;
        let place = between(0.35, 0.5, place);
        let pressure = between(0.5, 0.9, breath);
        Settings {
            delays: [(1.0 - place) * round, place * round],
            hz: note.hz,
            pressure,
            stiffness: between(0.2, 0.23, breath) / pressure,
            hiss: 0.2 * air,
            waver: 0.12 * waver,
            sample_rate: note.sample_rate,
        }
    }

    fn step(self, [far, near]: &Lines, now: &Settings, held: bool) -> Stepped<Self> {
        let (rise, breath) = adsr_step(self.breath, &BREATH, held, 1.0 / now.sample_rate);
        let (wave, waver) = osc_step(self.waver, WAVER_HZ, now.sample_rate, lfo_sine);
        let wavering = 1.0 + now.waver * wave;
        let (hiss, seed) = noise(self.seed);
        let (push, tongue) = osc_step(self.tongue, now.hz, now.sample_rate, lfo_sine);
        let tonguing = if held { TONGUE * (1.0 - rise) } else { 0.0 };
        let lean = (tonguing + STEADY) * push;
        let pressure = now.pressure * rise * (1.0 + now.hiss * hiss) * (wavering + lean);

        let [far_delay, near_delay] = now.delays;
        let arriving = far.read(far_delay);
        let back = -BACK * OneZero::SOFT.apply(arriving, self.last);
        let sound = back - near.read(near_delay);
        let difference = pressure - sound;
        let blown = pressure - difference * reed(difference, OPENING, now.stiffness);
        Stepped {
            model: Self {
                breath,
                waver,
                tongue,
                seed,
                last: arriving,
                ..self
            },
            sound: self.loud * wavering * (0.45 * sound + BESIDE * now.hiss * hiss * pressure),
            into: [blown - back, back],
        }
    }

    fn is_driven(&self) -> bool {
        self.breath.stage != AdsrStage::Done
    }
}
