//! The only thing here that changes in place, for whoever fills blocks of sound.

use crate::hands::{Hands, Note, safe_rate};
use crate::instruments::Instrument;
use crate::line::{Lines, lines};
use crate::voice::Voice;
use deck_sounds::{KNOBS, Knobs};

/// Plays one note at a time. All its memory is set aside by [`new`](Self::new).
#[derive(Clone, Debug)]
pub struct Player {
    voice: Option<Voice>,
    /// The memory, until the first note takes it.
    resting: Option<Lines>,
    hands: Hands,
    sample_rate: f32,
}

impl Player {
    pub fn new(sample_rate: f32) -> Self {
        let sample_rate = safe_rate(sample_rate);
        Self {
            voice: None,
            resting: Some(lines(sample_rate)),
            hands: Hands {
                knobs: [0.5; KNOBS],
                held: false,
            },
            sample_rate,
        }
    }

    /// Starts a note at once, at the sample rate of the player. A note that still sounds is cut off, which
    /// clicks.
    pub fn start(&mut self, instrument: &Instrument, note: Note, knobs: Knobs) {
        let used = self.voice.take().map(Voice::into_lines);
        let Some(lines) = used.or_else(|| self.resting.take()) else {
            return;
        };
        let note = Note {
            sample_rate: self.sample_rate,
            ..note
        };
        self.hands = Hands { knobs, held: true };
        self.voice = Some(Voice::start(instrument, note, knobs, lines));
    }

    /// Turns the knobs. The sound follows in a few hundredths of a second.
    pub fn turn(&mut self, knobs: Knobs) {
        self.hands.knobs = knobs;
    }

    pub fn release(&mut self) {
        self.hands.held = false;
    }

    pub fn is_over(&self) -> bool {
        self.voice.as_ref().is_none_or(Voice::is_over)
    }

    /// Replaces what is in `block` with the next samples.
    pub fn fill(&mut self, block: &mut [f32]) {
        block.fill(0.0);
        let hands = self.hands;
        self.voice = self.voice.take().map(|voice| {
            block.iter_mut().fold(voice, |voice, place| {
                let (next, sound) = voice.step(hands);
                *place = sound;
                next
            })
        });
    }
}
