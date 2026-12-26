//! A string: a delay line that feeds itself, and loses a little every time round.

use crate::hands::Note;
use crate::line::Line;
use crate::parts::{OneZero, follow, left, share};

/// How long a string rings after a finger is laid on it.
const MUTED_SECONDS: f32 = 0.15;
/// How long it takes to lay the finger down.
const FINGER_SECONDS: f32 = 0.01;
/// At 1 or more, some other tone in the loop would grow.
const MOST_KEPT: f32 = 0.9999;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Loss {
    /// It must not make any tone louder.
    pub filter: OneZero,
    /// How long it takes until the note is 60 dB down.
    pub seconds: f32,
}

/// Everything about a string that does not change from sample to sample.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Tuning {
    /// Samples in one round, without those the filter takes.
    pub delay: f32,
    filter: OneZero,
    ringing: f32,
    muted: f32,
    finger: f32,
}

impl Tuning {
    pub fn new(note: &Note, hz: f32, loss: Loss) -> Self {
        let (strength, later) = loss.filter.at(hz, note.dt());
        let round = 1.0 / hz;
        Self {
            delay: note.sample_rate * round - later,
            filter: loss.filter,
            ringing: (left(loss.seconds, round) / strength).min(MOST_KEPT),
            muted: left(MUTED_SECONDS, round),
            finger: share(FINGER_SECONDS, note.dt()),
        }
    }

    pub fn stretched(self, times: f32) -> Self {
        Self {
            delay: self.delay * times,
            ..self
        }
    }
}

/// What a string gives for one sample.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Vibrated {
    pub string: Vibration,
    pub sound: f32,
    /// What is left of it for the next round.
    pub back: f32,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Vibration {
    last: f32,
    /// From 1, free, to 0, with a finger on it.
    free: f32,
}

impl Vibration {
    pub const STILL: Self = Self {
        last: 0.0,
        free: 1.0,
    };

    pub fn step(self, line: &Line, tuning: &Tuning, held: bool) -> Vibrated {
        let sound = line.read(tuning.delay);
        let free = follow(self.free, f32::from(u8::from(held)), tuning.finger);
        let kept = tuning.ringing * (tuning.muted + (1.0 - tuning.muted) * free);
        Vibrated {
            string: Self { last: sound, free },
            sound,
            back: kept * tuning.filter.apply(sound, self.last),
        }
    }
}
