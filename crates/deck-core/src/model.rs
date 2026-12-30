//! Plays the models of real instruments, from `deck-models`.

use crate::family::{Ask, Engine, Tools};
use crate::shape::{glide, left};
use crate::sounds::Sound;
use crate::synth::BLOCK;
use deck_models::{INSTRUMENTS, Instrument, Note, Player};
use deck_sounds::{Dial, KNOBS};
use prime_osc::note_to_freq;
use prime_signal::delay_read;

/// Samples of the model that are kept, to read between them.
const KEPT: usize = 8;
/// As many times higher as a note can be bent, which is two octaves.
const HIGHEST: f32 = 4.0;
const MOST: usize = BLOCK * HIGHEST as usize + 1;
/// What is left of a sound that counts as gone.
const GONE: f32 = 1e-4;
/// Seconds that a model takes about to end by itself after its key.
const ENDS: f32 = 0.3;

/// A model and how loud it has to be next to the other sounds.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Model {
    instrument: &'static Instrument,
    pub level: f32,
}

const fn model(name: &'static str, instrument: &'static Instrument, level: f32) -> Sound {
    Sound {
        name,
        ..Sound::made(
            &instrument.sound,
            Engine::Model(Model { instrument, level }),
        )
    }
}

/// A song knows them by their place, so a new one goes at the end. Some have another name than in `deck-models`,
/// because a sound that was there before has it already.
pub(crate) const BY_MODELS: [Sound; 18] = {
    let [
        sitar,
        mandolin,
        whistle,
        bottle,
        saxophone,
        maraca,
        cabasa,
        shekere,
        tambourine,
        bells,
        bamboo,
        angklung,
        sandpaper,
        can,
        sticks,
        snow,
        gravel,
        coin,
    ] = &INSTRUMENTS;
    [
        model("Buzzing sitar", sitar, 3.69),
        model("Mandolin", mandolin, 8.9),
        model("Referee whistle", whistle, 1.86),
        model("Empty bottle", bottle, 0.912),
        model("Saxophone", saxophone, 1.21),
        model("Maraca", maraca, 3.9),
        model("Cabasa", cabasa, 1.64),
        model("Shekere", shekere, 2.79),
        model("Jingle ring", tambourine, 2.4),
        model("Sleigh bells", bells, 2.22),
        model("Bamboo chimes", bamboo, 2.84),
        model("Angklung", angklung, 1.85),
        model("Sandpaper", sandpaper, 1.21),
        model("Drinks can", can, 3.81),
        model("Breaking sticks", sticks, 4.5),
        model("Step in snow", snow, 5.5),
        model("Step on gravel", gravel, 5.0),
        model("Coin in a mug", coin, 3.18),
    ]
};

impl Model {
    pub fn dial(self, knob: usize) -> Option<Dial> {
        self.instrument.sound.dials.get(knob).copied()
    }

    /// One whose last knob is free gets the one that fades it.
    fn is_faded_here(self) -> bool {
        !self.instrument.sound.fades && self.instrument.sound.dials.len() < KNOBS
    }

    pub fn ring_seconds(self, sound: &Sound, knobs: [f32; KNOBS]) -> f32 {
        if self.instrument.sound.fades || self.is_faded_here() {
            sound.fade_seconds(knobs)
        } else {
            ENDS
        }
    }
}

/// One voice, which can become every model.
#[derive(Debug)]
pub(crate) struct ModelBody {
    player: Player,
    /// Which sound it plays, or nothing when another family does.
    playing: Option<u8>,
    kept: [f32; KEPT],
    newest: usize,
    /// How far behind the newest sample it reads. A model can't be bent, so it is read more quickly or slowly.
    behind: f32,
    /// What is left of it since its key was let go, when it is faded here.
    left: f32,
}

impl ModelBody {
    pub fn new(rate: f32) -> Self {
        Self {
            player: Player::new(rate),
            playing: None,
            kept: [0.0; KEPT],
            newest: 0,
            behind: 1.0,
            left: 1.0,
        }
    }

    pub fn is_playing(&self) -> bool {
        self.playing.is_some()
    }

    pub fn stop(&mut self) {
        self.playing = None;
    }

    /// The next block, and whether another note began in it.
    pub fn block(&mut self, model: Model, ask: &Ask, tools: &Tools) -> ([f32; BLOCK], bool) {
        let is_held = ask.lasting > 0.0;
        let begins = ask.begins || (is_held && self.playing != Some(ask.part.sound));
        if begins {
            let note = Note {
                hz: note_to_freq(f32::from(ask.note)),
                velocity: ask.velocity,
                seed: ask.seed,
                sample_rate: tools.sample_rate,
            };
            self.player.start(model.instrument, note, ask.part.knobs);
            self.playing = Some(ask.part.sound);
            self.kept = [0.0; KEPT];
            self.behind = 1.0;
            self.left = 1.0;
        }
        self.player.turn(ask.part.knobs);
        let before = self.left;
        if !is_held {
            if model.is_faded_here() {
                let fade = ask.sound.fade_seconds(ask.part.knobs);
                self.left *= left(tools.block_seconds, fade);
            } else {
                self.player.release();
            }
        }
        let mut out = self.read((ask.notes / 12.0).exp2().min(HIGHEST));
        for (x, faded) in out.iter_mut().zip(glide(before, self.left)) {
            *x *= faded;
        }
        if self.left < GONE {
            self.left = 0.0;
        }
        (out, begins)
    }

    /// The next block of the model, so many times as high as it plays.
    fn read(&mut self, times: f32) -> [f32; BLOCK] {
        let mut fresh = [0.0; MOST];
        let count = (0..BLOCK).fold((self.behind, 0_usize), |(behind, count), _| {
            let more = (1.0 - (behind - times)).ceil().max(0.0);
            (behind - times + more, count + more as usize)
        });
        if let Some(wanted) = fresh.get_mut(..count.1.min(MOST)) {
            self.player.fill(wanted);
        }
        let mut fresh = fresh.into_iter();
        [(); BLOCK].map(|()| {
            let more = (1.0 - (self.behind - times)).ceil().max(0.0);
            self.behind += more - times;
            for sample in fresh.by_ref().take(more as usize) {
                self.newest = (self.newest + 1) % KEPT;
                if let Some(place) = self.kept.get_mut(self.newest) {
                    *place = sample;
                }
            }
            delay_read(&self.kept, self.newest, self.behind)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn begun(instrument: &Instrument, knobs: [f32; KNOBS]) -> ModelBody {
        let mut body = ModelBody::new(48_000.0);
        let note = Note {
            hz: 220.0,
            velocity: 0.8,
            seed: 1,
            sample_rate: 48_000.0,
        };
        body.player.start(instrument, note, knobs);
        body
    }

    #[test]
    fn a_note_that_is_not_bent_is_the_model_sample_by_sample() {
        for instrument in &INSTRUMENTS {
            let (mut body, mut plain) = (
                begun(instrument, instrument.sound.knobs),
                [0.0; BLOCK * 100],
            );
            begun(instrument, instrument.sound.knobs)
                .player
                .fill(&mut plain);
            let read: Vec<f32> = (0..100).flat_map(|_| body.read(1.0)).collect();
            assert_eq!(
                read[1..],
                plain[..plain.len() - 1],
                "{}",
                instrument.sound.name
            );
        }
    }

    /// How often it goes up through zero in the last half of a second. Without air in it, because that hisses and
    /// goes through zero far more often than the note.
    fn waves(times: f32) -> usize {
        let [_, _, _, bottle, ..] = &INSTRUMENTS;
        let mut body = begun(bottle, [0.4, 0.0, 0.0, 0.5]);
        let sound: Vec<f32> = (0..4_000).flat_map(|_| body.read(times)).collect();
        let ups = sound[24_000..]
            .windows(2)
            .filter(|x| x[0] < 0.0 && x[1] >= 0.0);
        ups.count()
    }

    #[test]
    fn a_note_can_be_bent() {
        let [down, still, up] = [0.5, 1.0, 2.0].map(waves);
        assert!(still.abs_diff(110) < 3, "{still}");
        assert!(down.abs_diff(55) < 3 && up.abs_diff(220) < 5, "{down} {up}");
    }

    #[test]
    fn bending_never_asks_for_more_than_there_is_room_for() {
        let [sitar, ..] = &INSTRUMENTS;
        for times in [0.01, 0.5, 0.999, 1.001, 2.7, HIGHEST] {
            let mut body = begun(sitar, sitar.sound.knobs);
            for _ in 0..2_000 {
                assert!(body.read(times).iter().all(|x| x.is_finite()));
                assert!((1.0..2.0).contains(&body.behind), "{times}");
            }
        }
    }
}
