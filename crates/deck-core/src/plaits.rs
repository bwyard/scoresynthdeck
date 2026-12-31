//! Plays the engines of Plaits, each with what is odd about it.

use crate::family::{Ask, LIFTED};
use crate::fm::Rings;
use crate::synth::{BLOCK, Part};
use deck_sounds::{Dial, KNOBS};
use mi_plaits_dsp::utils::random;
use mi_plaits_dsp::voice::{Modulations, Patch, Voice};
use prime_osc::note_to_freq;
use prime_random::prng_next;
use std::fmt;

/// Falls in drops, so it is quiet between them.
pub(crate) const RAIN: usize = 18;
/// The six-operator FM.
pub(crate) const FM_ENGINES: std::ops::RangeInclusive<usize> = 2..=4;
const STRING_MACHINE: usize = 6;
const ROBOT: usize = 15;
const STRING: usize = 19;
pub(crate) const GAME_CHIP: usize = 7;
const ORGAN: usize = 12;
const WAVETABLE: usize = 13;
const CHORDS: usize = 14;
const NOISE: usize = 17;
const BELLS: usize = 20;
/// Up to here the first knob of the robot lets it sing. After it, it says words.
const ROBOT_SINGS: f32 = 1.0 / 3.0;
/// The last dial of the chords goes from one kind of tone to another here, with a thump.
const CHORDS_CHANGE: (usize, f32, f32) = (2, 0.46, 0.58);

/// One of the 24 engines, by its number, and what its first knobs do.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Plaits {
    pub number: usize,
    pub dials: &'static [Dial; 3],
}

impl Plaits {
    /// Some engines are far quieter or louder than the others.
    pub fn level(self) -> f32 {
        match self.number {
            ROBOT => 2.0,
            STRING => 1.8,
            STRING_MACHINE => 1.5,
            RAIN => 0.7,
            _ => 1.0,
        }
    }

    /// Decibels to add at the `LIFTED` keys, measured over all their knobs. No knob makes a high key much louder than a middle one.
    pub fn lift(self, knobs: [f32; KNOBS]) -> [f32; LIFTED.len()] {
        match self.number {
            ROBOT if knobs[0] <= ROBOT_SINGS => [0.0, 0.0, 1.0, 2.0, 5.0, 6.0],
            ROBOT => [0.0, 0.0, 0.0, 0.0, 5.0, 10.0],
            STRING_MACHINE => [0.0, 1.0, 2.0, 4.0, 7.0, 10.0],
            WAVETABLE => [0.0, 1.0, 2.0, 3.0, 4.0, 6.0],
            CHORDS => [0.0, 0.0, 1.0, 2.0, 4.0, 7.0],
            NOISE => [0.0, 1.0, 2.0, 4.0, 5.0, 6.0],
            BELLS => [0.0, 1.0, 3.0, 6.0, 8.0, 9.0],
            STRING => [-1.0, -5.0, -6.0, -7.0, -7.0, 0.0],
            _ => [0.0; LIFTED.len()],
        }
    }

    /// How far a knob that is at `value` can move by itself.
    pub fn moving_range(self, knob: usize, value: f32) -> (f32, f32) {
        let (changing, below, above) = CHORDS_CHANGE;
        if self.number != CHORDS || knob != changing {
            return (0.0, 1.0);
        }
        if value < f32::midpoint(below, above) {
            (0.0, below)
        } else {
            (above, 1.0)
        }
    }

    pub fn ring_seconds(self, part: &Part, note: u8, rings: &Rings) -> Option<f32> {
        rings.seconds(self.number, part, note)
    }
}

/// One voice of Plaits.
pub(crate) struct PlaitsBody {
    voice: Box<Voice<'static>>,
    /// Nothing was played with it since it was made or cleared.
    is_new: bool,
    /// Whether the trigger was on in the last block. It stays on when a held voice goes quiet.
    triggered: bool,
    /// Where its own row of random numbers is. Plaits has only one for all voices of a thread, so it is put there before
    /// every block and taken back after it.
    noise: u32,
}

impl fmt::Debug for PlaitsBody {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PlaitsBody")
            .field("triggered", &self.triggered)
            .finish_non_exhaustive()
    }
}

impl PlaitsBody {
    pub fn new(rate: f32) -> Self {
        let mut voice = Box::new(Voice::new(BLOCK, rate));
        voice.init();
        // The engine that is chosen first is not loaded otherwise.
        voice.reload_resources();
        Self {
            voice,
            is_new: true,
            triggered: false,
            noise: 0,
        }
    }

    /// Makes it as good as new.
    pub fn clear(&mut self) {
        if self.is_new {
            return;
        }
        self.voice.init();
        self.voice.reload_resources();
        self.is_new = true;
        self.triggered = false;
        self.noise = 0;
    }

    pub fn is_triggered(&self) -> bool {
        self.triggered
    }

    pub fn block(&mut self, engine: Plaits, ask: &Ask) -> [f32; BLOCK] {
        let modulations = modulations(engine, ask);
        self.triggered = modulations.trigger > 0.0;
        self.is_new = false;
        if ask.begins {
            self.noise = prng_next(ask.seed).0.to_bits();
        }
        random::seed(self.noise);
        let mut out = [0.0; BLOCK];
        self.voice.render(
            &patch(f32::from(ask.note) + ask.notes, ask.part, engine.number),
            &modulations,
            &mut out,
            &mut [0.0; BLOCK],
        );
        self.noise = random::get_word();
        out
    }
}

fn modulations(engine: Plaits, ask: &Ask) -> Modulations {
    let on = ask.lasting > 0.0 && !ask.restarts;
    let lasting = if ask.sound.fades { 1.0 } else { ask.lasting };
    Modulations {
        trigger: f32::from(u8::from(on)),
        level: ask.velocity * lasting,
        // With a trigger the game chip plays the next note of a chord, and not the key.
        trigger_patched: engine.number != GAME_CHIP,
        level_patched: true,
        ..Modulations::default()
    }
}

/// The brightness of the organ, as far as this key can have it. It chooses which of 24 overtones is the loudest,
/// and one that is too high to hear would leave a high key silent.
fn organ_brightness(brightness: f32, note: f32) -> f32 {
    const HIGHEST: f32 = 12_000.0;
    const OVERTONES: f32 = 23.0;
    brightness.min(((HIGHEST / note_to_freq(note) - 1.0) / OVERTONES).max(0.0))
}

pub(crate) fn patch(note: f32, part: Part, engine: usize) -> Patch {
    let [harmonics, timbre, morph, decay] = part.knobs;
    let timbre = if engine == ORGAN {
        organ_brightness(timbre, note)
    } else {
        timbre
    };
    Patch {
        note,
        harmonics,
        timbre,
        morph,
        decay,
        engine,
        ..Patch::default()
    }
}
