//! A recording that plays like a sound, and how a part plays it.

use crate::synth::KNOBS;
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;
use std::fmt;
use std::sync::Arc;

/// The number of the sound that plays a sample. The numbers of all others go up from 0.
pub const SAMPLE: u8 = u8::MAX;
/// Five minutes at 48 kHz.
pub const MOST_FRAMES: usize = 14_400_000;
/// For all samples of a song together.
pub const MOST_FRAMES_IN_A_SONG: usize = 2 * MOST_FRAMES;

/// Higher keys than these can reach play a sample very dull.
const MOST_LEVELS: usize = 9;
const SHORTEST_LEVEL: usize = 64;
/// How far the softening looks to each side. Every second one is zero.
const REACH: usize = 71;
const STOPS: f64 = 9.0;

/// How the end of a sample and the end of a key are played.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum Play {
    /// To its end, however short the key was pressed.
    #[default]
    Once,
    /// Until the key is let go, or to its end.
    Held,
    /// Round and round until the key is let go.
    Round,
    /// Round and round until the same key or pad is hit again.
    Toggle,
}

impl Play {
    pub(crate) fn goes_round(self) -> bool {
        matches!(self, Self::Round | Self::Toggle)
    }
}

/// Which sample a part plays, and how. From where to where is on its knobs.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
pub struct Cut {
    /// Worked out from the file, so the same file always has the same one. Below 2^53, for the window.
    #[cfg_attr(feature = "types", ts(type = "number"))]
    pub id: u64,
    /// The key that plays it as it was recorded.
    pub root: u8,
    /// Between two keys: from a note lower to a note higher.
    #[serde(default)]
    pub fine: f32,
    #[serde(default)]
    pub play: Play,
    #[serde(default)]
    pub backwards: bool,
    /// Which piece of the sample it is, counted from 1. All of it is 0.
    #[serde(default)]
    pub piece: u8,
}

impl Cut {
    pub(crate) fn is_sound(&self) -> bool {
        self.root < crate::easy::NOTES && (-1.0..=1.0).contains(&self.fine)
    }
}

/// The four knobs of a sample.
pub const START: usize = 0;
pub const END: usize = 1;
pub(crate) const RETURN: usize = 2;
pub(crate) const WHOLE: [f32; KNOBS] = [0.0, 1.0, 0.0, 0.2];

/// The first frame a sample plays and the one after its last. There is always something between them.
pub fn range_of(knobs: [f32; KNOBS], frames: usize) -> (usize, usize) {
    let [start, end, ..] = knobs;
    let at = |place: f32| (f64::from(place) * frames as f64).round() as usize;
    let start = at(start).min(frames.saturating_sub(SHORTEST));
    (start, at(end).clamp((start + SHORTEST).min(frames), frames))
}

/// Frames. A shorter one would be a click.
const SHORTEST: usize = 16;

/// Sound for one ear, and the same at half its rate, a quarter and so on. High keys use those, so that what gets
/// too high to hear is gone before it can turn into a false tone.
#[derive(Clone, Default, PartialEq)]
pub struct Wave {
    rate: u32,
    levels: Vec<Vec<f32>>,
}

impl fmt::Debug for Wave {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Wave")
            .field("rate", &self.rate)
            .field("frames", &self.frames())
            .finish_non_exhaustive()
    }
}

impl Wave {
    /// Takes a while for a long one, and memory. Never do this while sound is worked out.
    pub fn new(rate: u32, sound: Vec<f32>) -> Self {
        let filter = half_filter();
        let next = |level: &Vec<f32>| {
            let is_long = level.len() / 2 >= SHORTEST_LEVEL;
            is_long.then(|| halved(level, &filter))
        };
        let levels = std::iter::successors(Some(sound), next)
            .take(MOST_LEVELS)
            .collect();
        Self {
            rate: rate.max(1),
            levels,
        }
    }

    pub fn rate(&self) -> u32 {
        self.rate
    }

    pub fn sound(&self) -> &[f32] {
        self.levels.first().map_or(&[], Vec::as_slice)
    }

    pub fn frames(&self) -> usize {
        self.sound().len()
    }

    pub fn seconds(&self) -> f32 {
        self.frames() as f32 / self.rate.max(1) as f32
    }

    pub(crate) fn levels(&self) -> &[Vec<f32>] {
        &self.levels
    }

    /// The lowest and the highest in each of so many equal parts, to draw it.
    pub fn outline(&self, from: f32, to: f32, parts: usize) -> Vec<(f32, f32)> {
        let frames = self.frames();
        let nearest = |at: f32| ((f64::from(at) * frames as f64) as usize).min(frames);
        let (from, to) = (nearest(from), nearest(to).max(nearest(from)));
        let edge = |at: usize| from + (to - from) * at / parts.max(1);
        let least = |at: usize| (edge(at), edge(at + 1).max(edge(at) + 1).min(frames));
        (0..parts)
            .map(|at| {
                let (begin, end) = least(at);
                let piece = self.sound().get(begin..end).unwrap_or_default();
                piece.iter().fold((0.0_f32, 0.0_f32), |(low, high), x| {
                    (low.min(*x), high.max(*x))
                })
            })
            .collect()
    }
}

/// How quickly a window goes to nothing at its ends.
pub(crate) fn window(place: f64, stops: f64) -> f64 {
    let bessel = |x: f64| {
        let step = |(sum, term): (f64, f64), at: u8| {
            let term = term * (x / (2.0 * f64::from(at))).powi(2);
            (sum + term, term)
        };
        (1..40).fold((1.0, 1.0), step).0
    };
    let inside = (1.0 - place * place).max(0.0).sqrt();
    bessel(stops * inside) / bessel(stops)
}

pub(crate) fn sinc(x: f64) -> f64 {
    if x.abs() < 1e-9 {
        1.0
    } else {
        (PI * x).sin() / (PI * x)
    }
}

/// How much of the odd neighbours goes in, from near to far. The even ones are zero.
fn half_filter() -> Vec<f32> {
    let odd = |at: usize| {
        let far = (2 * at + 1) as f64;
        0.5 * sinc(far / 2.0) * window(far / (REACH + 1) as f64, STOPS)
    };
    let count = REACH.div_ceil(2);
    let sum: f64 = (0..count).map(odd).sum();
    (0..count).map(|at| (odd(at) * 0.25 / sum) as f32).collect()
}

fn halved(sound: &[f32], filter: &[f32]) -> Vec<f32> {
    let sample = |at: Option<usize>| at.and_then(|at| sound.get(at)).copied().unwrap_or(0.0);
    let smoothed = |middle: usize| {
        let inside = middle
            .checked_sub(REACH)
            .and_then(|from| sound.get(from..=middle + REACH));
        let sides: f32 = match inside {
            Some(near) => {
                let (left, right) = near.split_at(REACH);
                let left = left.iter().rev().step_by(2);
                let right = right.iter().skip(1).step_by(2);
                left.zip(right)
                    .zip(filter)
                    .map(|((a, b), share)| (a + b) * share)
                    .sum()
            }
            None => (0..)
                .zip(filter)
                .map(|(at, share)| {
                    let far = 2 * at + 1;
                    (sample(middle.checked_sub(far)) + sample(Some(middle + far))) * share
                })
                .sum(),
        };
        sample(Some(middle)) * 0.5 + sides
    };
    (0..sound.len()).step_by(2).map(smoothed).collect()
}

/// A sample of a song. Its file is kept beside the songs. Without that it is silent, but stays in the song.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Sample {
    pub id: u64,
    pub name: String,
    #[serde(skip)]
    pub wave: Arc<Wave>,
    /// Its file is not as it was when it came into the song.
    #[serde(skip)]
    pub is_changed: bool,
}

impl PartialEq for Sample {
    fn eq(&self, other: &Self) -> bool {
        (self.id, &self.name) == (other.id, &other.name)
    }
}

impl Sample {
    pub fn is_missing(&self) -> bool {
        self.wave.frames() == 0
    }
}
