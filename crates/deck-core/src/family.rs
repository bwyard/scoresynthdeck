//! The families of synths, and everything that differs between them. The rest of the deck only knows a `Sound`.
//!
//! A new family is a file of its own with its body and its row for each sound, one more `Engine` with what the
//! compiler then asks for in here, and its rows at the end of `SOUNDS`.

use crate::fm::Rings;
use crate::model::{Model, ModelBody};
use crate::own::{self, OwnBody};
use crate::plaits::{Plaits, PlaitsBody, RAIN};
use crate::sample::{Play, Sample};
use crate::sampler::{self, SamplerBody};
use crate::score::{Instruments, Played, Recipe, ScoreNote};
use crate::sounds::Sound;
use crate::synth::{BLOCK, Part};
use deck_sounds::{Dial, KNOBS};
use deck_synths::Kind;

/// What makes a sound, and what its first knobs do.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Engine {
    Plaits(Plaits),
    Score(&'static Recipe),
    /// A recording, or a piece of one. Which one is in the part.
    Sample,
    /// One of our own.
    Own(Kind),
    /// A model of a real instrument.
    Model(Model),
}

/// The keys between which `lift` changes, half an octave apart.
pub(crate) const LIFTED: [f32; 6] = [78.0, 84.0, 90.0, 96.0, 102.0, 108.0];

impl Engine {
    /// Makes the sounds about as loud as each other.
    pub fn level(self) -> f32 {
        match self {
            Self::Plaits(engine) => engine.level(),
            Self::Score(recipe) => recipe.level,
            Self::Sample => sampler::LEVEL,
            Self::Own(_) => own::LEVEL,
            Self::Model(model) => model.level,
        }
    }

    /// Decibels to add at the `LIFTED` keys, for what gets far quieter or louder up there.
    pub fn lift(self, knobs: [f32; KNOBS]) -> [f32; LIFTED.len()] {
        match self {
            Self::Plaits(engine) => engine.lift(knobs),
            _ => [0.0; LIFTED.len()],
        }
    }

    /// What a knob does, without the one that fades the sound.
    pub fn dial(self, knob: usize) -> Option<Dial> {
        match self {
            Self::Plaits(engine) => engine.dials.get(knob).copied(),
            Self::Score(recipe) => recipe.knobs.get(knob).map(|knob| knob.dial),
            Self::Sample => sampler::dial(knob),
            Self::Own(kind) => kind.sound().dials.get(knob).copied(),
            Self::Model(model) => model.dial(knob),
        }
    }

    /// How far a knob that is at `value` can move by itself.
    pub fn moving_range(self, knob: usize, value: f32) -> (f32, f32) {
        match self {
            Self::Plaits(engine) => engine.moving_range(knob, value),
            _ => (0.0, 1.0),
        }
    }

    /// Whether it can be quiet for a while and go on.
    pub fn pauses(self) -> bool {
        matches!(self, Self::Plaits(Plaits { number: RAIN, .. }))
    }

    /// Seconds that it is heard after its key, when it fades by a time of its own.
    pub fn ring_seconds(self, sound: &Sound, part: &Part, note: u8, rings: &Rings) -> Option<f32> {
        match self {
            Self::Plaits(engine) => engine.ring_seconds(part, note, rings),
            Self::Sample if part.sample.is_some_and(|cut| cut.play == Play::Once) => {
                Some(f32::INFINITY)
            }
            Self::Score(_) | Self::Sample => Some(sound.fade_seconds(part.knobs)),
            Self::Own(kind) => Some(kind.fade_seconds(part.knobs)),
            Self::Model(model) => Some(model.ring_seconds(sound, part.knobs)),
        }
    }

    /// Whether a new key takes the place of the one before, instead of sounding along with it.
    pub fn is_alone(self) -> bool {
        matches!(self, Self::Own(kind) if kind.is_alone())
    }

    /// Whether a new key goes on from the note before without a start of its own.
    pub fn slides(self, knobs: [f32; KNOBS]) -> bool {
        matches!(self, Self::Own(kind) if kind.glide_seconds(knobs) > 0.0)
    }
}

/// Everything a body may know. No clock, no song and no other voice.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Ask {
    pub sound: &'static Sound,
    /// The knobs have the movement in them.
    pub part: Part,
    pub note: u8,
    /// How far its pitch is moved.
    pub notes: f32,
    pub velocity: f32,
    /// How much the key is still held.
    pub lasting: f32,
    /// The first block of a note.
    pub begins: bool,
    /// Whether it takes the place of a note of the same keys, and can slide from there.
    pub follows: bool,
    /// The block without a trigger, for a voice that is taken over.
    pub restarts: bool,
    /// For what is a little different in every note. The same one gives the same samples.
    pub seed: u32,
}

/// What all voices share.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Tools<'a> {
    pub instruments: &'a Instruments,
    pub samples: &'a [Sample],
    pub sample_rate: f32,
    pub block_seconds: f32,
}

/// A voice of every family. All are there from the start, so that nothing is made while it plays.
#[derive(Debug)]
pub(crate) struct Bodies {
    plaits: PlaitsBody,
    score: ScoreNote,
    sampler: SamplerBody,
    own: OwnBody,
    model: ModelBody,
}

impl Bodies {
    pub fn new(rate: f32) -> Self {
        Self {
            plaits: PlaitsBody::new(rate),
            score: ScoreNote::default(),
            sampler: SamplerBody::default(),
            own: OwnBody::new(rate),
            model: ModelBody::new(rate),
        }
    }

    /// Makes all of them as good as new.
    pub fn clear(&mut self) {
        self.plaits.clear();
        self.score.stop();
        self.sampler.stop();
        self.own.clear();
        self.model.stop();
    }

    /// Whether it has to be without a trigger for a block before it can start again.
    pub fn is_triggered(&self) -> bool {
        self.plaits.is_triggered()
    }

    /// Whether it has nothing more to play. Only a sample knows that, and it can be quiet before.
    pub fn is_over(&self, engine: Engine) -> Option<bool> {
        matches!(engine, Engine::Sample).then(|| !self.sampler.is_playing())
    }

    /// The bare tone, and whether it takes the place of another in a way that would click.
    pub fn block(&mut self, ask: &Ask, tools: Tools) -> ([f32; BLOCK], bool) {
        let replaces = self.stop_others(ask.sound.engine);
        match ask.sound.engine {
            Engine::Plaits(engine) => (self.plaits.block(engine, ask), replaces),
            Engine::Score(recipe) => self.by_score(recipe, ask, tools),
            Engine::Sample => self.sampler.block(ask, &tools),
            Engine::Own(kind) => self.own.block(kind, ask),
            Engine::Model(model) => self.model.block(model, ask, &tools),
        }
    }

    /// Whether another family than this one played until now.
    fn stop_others(&mut self, engine: Engine) -> bool {
        let [score, sampler, own, model] = [
            !matches!(engine, Engine::Score(_)),
            !matches!(engine, Engine::Sample),
            !matches!(engine, Engine::Own(_)),
            !matches!(engine, Engine::Model(_)),
        ];
        let any = (score && self.score.is_playing())
            || (sampler && self.sampler.is_playing())
            || (own && self.own.is_playing())
            || (model && self.model.is_playing());
        if score {
            self.score.stop();
        }
        if sampler {
            self.sampler.stop();
        }
        if own {
            self.own.stop();
        }
        if model {
            self.model.stop();
        }
        any
    }

    fn by_score(
        &mut self,
        recipe: &'static Recipe,
        ask: &Ask,
        tools: Tools,
    ) -> ([f32; BLOCK], bool) {
        let played = Played {
            sound: ask.part.sound,
            recipe,
            knobs: ask.part.knobs,
            note: ask.note,
            notes: ask.notes,
            velocity: ask.velocity,
            fade: ask.sound.fade_seconds(ask.part.knobs),
            seed: ask.seed,
        };
        let is_held = ask.lasting > 0.0;
        let begins = ask.begins || (is_held && !self.score.is_of(played.sound));
        if begins {
            self.score
                .start(tools.instruments, &played, tools.sample_rate);
        }
        let out = self.score.next(&played, is_held, tools.block_seconds);
        (out, begins)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sounds::SOUNDS;
    use crate::synth::first_parts;

    /// One that still counts as playing would bend the first samples of the next note.
    #[test]
    fn after_a_clear_nothing_plays_whichever_family_it_was() {
        let [first, ..] = first_parts();
        let tools = Tools {
            instruments: Instruments::ready(),
            samples: &[],
            sample_rate: 48_000.0,
            block_seconds: BLOCK as f32 / 48_000.0,
        };
        for (number, sound) in (0_u8..).zip(&SOUNDS) {
            let mut bodies = Bodies::new(tools.sample_rate);
            let ask = Ask {
                sound,
                part: Part {
                    sound: number,
                    knobs: sound.knobs,
                    ..first
                },
                note: 60,
                notes: 0.0,
                velocity: 0.8,
                lasting: 1.0,
                begins: true,
                follows: false,
                restarts: false,
                seed: 1,
            };
            bodies.block(&ask, tools);
            bodies.clear();
            // A recording comes next, so a note of any other family would be stopped now.
            assert!(!bodies.stop_others(Engine::Sample), "{}", sound.name);
        }
    }
}
