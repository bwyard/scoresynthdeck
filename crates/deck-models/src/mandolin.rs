//! A mandolin, after STK's `Mandolin` and `Twang` by Perry R. Cook and Gary P. Scavone: two strings that are
//! almost in tune, heard from both ends, so that some tones are missing depending on where they are plucked.
//!
//! Different here: STK plucks with recordings of a real body. This has no recordings. A short click of noise
//! plucks the strings, and they shake a body of five tones, which were chosen and not measured.

use crate::hands::Note;
use crate::line::Lines;
use crate::parts::{OneZero, Ring, Turning, between, by_ratio, noise};
use crate::string::{Loss, Tuning, Vibration};
use crate::voice::{Model, Stepped};
use deck_sounds::Knobs;
use prime_osc::{AdsrParams, AdsrStage, AdsrState, adsr_step};
use std::f32::consts::PI;

const PICK: AdsrParams = AdsrParams {
    attack: 0.0005,
    decay: 0.008,
    sustain: 0.0,
    release: 0.008,
};
/// The furthest each string is from the note, in cents, one below it and one above.
const FURTHEST_APART: f32 = 14.0;
/// STK takes the middle of two samples, and then high notes are over at once.
const STEEL: OneZero = OneZero {
    now: 0.88,
    before: 0.12,
};
/// This note rings as long as the knob says, and higher ones shorter.
const MIDDLE_HZ: f32 = 440.0;
/// Leaves room for the loudest pluck.
const STRENGTH: f32 = 0.5;
/// How much of the strings is heard without the body.
const BARE: f32 = 0.45;

/// One tone of the wooden body.
#[derive(Clone, Copy, Debug)]
struct Tone {
    hz: f32,
    /// How wide it is in Hz. A narrow one rings longer.
    band: f32,
    loud: f32,
}

const fn tone(hz: f32, band: f32, loud: f32) -> Tone {
    Tone { hz, band, loud }
}

const TONES: usize = 5;
/// The air inside first, then the wood.
const BODY: [Tone; TONES] = [
    tone(210.0, 25.0, 0.7),
    tone(430.0, 35.0, 0.9),
    tone(720.0, 50.0, 0.7),
    tone(1_250.0, 90.0, 0.6),
    tone(2_700.0, 200.0, 0.8),
];

#[derive(Clone, Copy, Debug)]
pub(crate) struct Mandolin {
    strings: [Vibration; 2],
    pick: AdsrState,
    seed: u32,
    strength: f32,
    body: [Turning; TONES],
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Settings {
    tunings: [Tuning; 2],
    /// How much later the other end is heard, in samples.
    other_end: f32,
    louder: f32,
    body: [(Ring, f32); TONES],
    dt: f32,
}

fn body(size: f32, dt: f32) -> [(Ring, f32); TONES] {
    let higher = by_ratio(1.7, 0.6, size);
    BODY.map(|tone| {
        let ring = Ring::new(tone.hz * higher, Ring::radius(tone.band, dt), dt);
        (ring, tone.loud * ring.even())
    })
}

impl Mandolin {
    pub fn new(note: &Note) -> Self {
        // Noise adds up over the rounds it lasts.
        let rounds = 1.0 + PICK.decay * note.hz;
        Self {
            strings: [Vibration::STILL; 2],
            pick: AdsrState::IDLE,
            seed: note.seed,
            strength: STRENGTH * note.velocity / rounds.sqrt(),
            body: [[0.0; 2]; TONES],
        }
    }

    /// The strings shake every tone of the body.
    fn shaken(self, strings: f32, now: &Settings) -> (Self, f32) {
        let mut body = self.body;
        let mut wood = 0.0;
        for (turning, (ring, loud)) in body.iter_mut().zip(now.body) {
            *turning = ring.step(*turning, loud * strings);
            let [sound, _] = *turning;
            wood += sound;
        }
        (Self { body, ..self }, wood)
    }
}

impl Model for Mandolin {
    type Settings = Settings;

    fn settings(&self, note: &Note, [place, apart, size, length]: Knobs) -> Settings {
        let loss = Loss {
            filter: STEEL,
            seconds: by_ratio(0.3, 5.0, length) * (MIDDLE_HZ / note.hz).sqrt(),
        };
        let away = (apart * FURTHEST_APART / 1_200.0).exp2();
        let place = between(0.06, 0.45, place);
        Settings {
            tunings: [note.hz / away, note.hz * away].map(|hz| Tuning::new(note, hz, loss)),
            other_end: place * note.sample_rate / note.hz,
            louder: 1.0 / (PI * place).sin().sqrt(),
            body: body(size, note.dt()),
            dt: note.dt(),
        }
    }

    fn step(self, [low, high]: &Lines, now: &Settings, held: bool) -> Stepped<Self> {
        let [low_string, high_string] = self.strings;
        let [low_tuning, high_tuning] = &now.tunings;
        let one = low_string.step(low, low_tuning, held);
        let two = high_string.step(high, high_tuning, held);
        let later = low.read(low_tuning.delay + now.other_end)
            + high.read(high_tuning.delay + now.other_end);
        let strings = 0.5 * now.louder * (one.sound + two.sound - later);

        let (loud, pick) = adsr_step(self.pick, &PICK, true, now.dt);
        let (hiss, seed) = noise(self.seed);
        let push = self.strength * loud * hiss;
        let next = Self {
            strings: [one.string, two.string],
            pick,
            seed,
            ..self
        };
        let (model, wood) = next.shaken(strings, now);
        Stepped {
            model,
            sound: BARE * strings + wood,
            into: [one.back + push, two.back + push],
        }
    }

    fn is_driven(&self) -> bool {
        self.pick.stage != AdsrStage::Sustain
    }
}
