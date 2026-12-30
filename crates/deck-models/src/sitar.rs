//! A sitar, after STK's `Sitar` by Perry R. Cook and Gary P. Scavone: a plucked string that starts a little out
//! of tune and slides to its note, and that loses its low tones before its high ones.
//!
//! Different here: how far it slides and how long it rings have a knob, a note rings equally long at every
//! sample rate, the string rattles on its bridge, and the pluck does not push it to one side, where it would stay.

use crate::hands::Note;
use crate::line::Lines;
use crate::parts::{OneZero, between, by_ratio, follow, left, noise, share};
use crate::string::{Loss, Tuning, Vibration};
use crate::voice::{Model, Stepped};
use deck_sounds::Knobs;
use prime_osc::{AdsrParams, AdsrStage, AdsrState, adsr_step};
use std::f32::consts::TAU;

const PLUCK: AdsrParams = AdsrParams {
    attack: 0.001,
    decay: 0.04,
    sustain: 0.0,
    release: 0.04,
};
/// Leaves room for the loudest pluck.
const STRENGTH: f32 = 0.42;
/// Everything in the pluck that is slower than this part of the note is left out. It would push the string aside, and
/// there it would stay.
const SLOWEST: f32 = 0.25;
const SLIDE_SECONDS: f32 = 0.25;
/// The furthest it starts from its note, as a part of it.
const FURTHEST_SLIDE: f32 = 0.08;
/// This note rings as long as the knob says, and higher ones shorter.
const MIDDLE_HZ: f32 = 220.0;
/// The string touches the bridge only where it swings far. This is how fast it forgets how far that was.
const SWING_SECONDS: f32 = 0.4;
const RATTLE_SECONDS: f32 = 1e-4;
const RATTLE: f32 = 2.5;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Sitar {
    string: Vibration,
    pluck: AdsrState,
    /// What the pluck pushes to one side.
    leaning: f32,
    seed: u32,
    strength: f32,
    /// How far out of tune this pluck is, from -1 to 1.
    aside: f32,
    /// From 1 at the start to 0 when it has reached its note.
    slide: f32,
    swing: f32,
    contact: f32,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Settings {
    tuning: Tuning,
    leaning: f32,
    slide: f32,
    slide_step: f32,
    buzz: f32,
    swing: f32,
    rattle: f32,
    dt: f32,
}

impl Sitar {
    pub fn new(note: &Note) -> Self {
        let (aside, seed) = noise(note.seed);
        // Noise adds up over the rounds it lasts.
        let rounds = 1.0 + PLUCK.decay * note.hz;
        Self {
            string: Vibration::STILL,
            pluck: AdsrState::IDLE,
            leaning: 0.0,
            seed,
            strength: STRENGTH * note.velocity / rounds.sqrt(),
            aside,
            slide: 1.0,
            swing: 0.0,
            contact: 0.0,
        }
    }

    /// The tips of the wave hit the bridge, and that sounds sharp.
    fn rattling(self, sound: f32, now: &Settings) -> (Self, f32) {
        let swing = sound.abs().max(self.swing * now.swing);
        let hit = (sound - swing * between(1.0, 0.3, now.buzz)).max(0.0);
        let contact = follow(self.contact, hit, now.rattle);
        let next = Self {
            swing,
            contact,
            ..self
        };
        (next, sound + RATTLE * now.buzz * (hit - contact))
    }
}

/// STK's filter, which takes more from the low tones. Half of the loss is for all tones alike.
fn losing_low(seconds: f32, round: f32) -> OneZero {
    let low = left(seconds * 2.0, round);
    let zero = (1.0 - low) / (1.0 + low);
    OneZero {
        now: 1.0 / (1.0 + zero),
        before: -zero / (1.0 + zero),
    }
}

impl Model for Sitar {
    type Settings = Settings;

    fn settings(&self, note: &Note, [buzz, slide, length, _]: Knobs) -> Settings {
        let seconds = by_ratio(0.6, 9.0, length) * (MIDDLE_HZ / note.hz).sqrt();
        let loss = Loss {
            filter: losing_low(seconds, 1.0 / note.hz),
            seconds,
        };
        Settings {
            tuning: Tuning::new(note, note.hz, loss),
            leaning: share(1.0 / (TAU * SLOWEST * note.hz), note.dt()),
            slide: slide * FURTHEST_SLIDE,
            slide_step: note.dt() / SLIDE_SECONDS,
            buzz,
            swing: left(SWING_SECONDS, note.dt()),
            rattle: share(RATTLE_SECONDS, note.dt()),
            dt: note.dt(),
        }
    }

    fn step(self, [line, _]: &Lines, now: &Settings, held: bool) -> Stepped<Self> {
        let away = 1.0 + now.slide * self.aside * self.slide * self.slide;
        let tuning = now.tuning.stretched(away);
        let vibrated = self.string.step(line, &tuning, held);
        let (loud, pluck) = adsr_step(self.pluck, &PLUCK, true, now.dt);
        let (hiss, seed) = noise(self.seed);
        let push = self.strength * loud * hiss;
        let leaning = follow(self.leaning, push, now.leaning);
        let next = Self {
            string: vibrated.string,
            pluck,
            leaning,
            seed,
            slide: (self.slide - now.slide_step).max(0.0),
            ..self
        };
        let (model, sound) = next.rattling(vibrated.sound, now);
        Stepped {
            model,
            sound,
            into: [vibrated.back + push - leaning, 0.0],
        }
    }

    fn is_driven(&self) -> bool {
        self.pluck.stage != AdsrStage::Sustain
    }
}
