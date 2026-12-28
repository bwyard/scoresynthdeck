//! What every voice is made of: slow settings that follow the knobs, and a quick step for every sample.

use crate::past::Past;
use crate::{BLOCK, KNOBS};

pub(crate) const LOWEST_HZ: f32 = 8.0;
/// The highest pitch, as a share of the sample rate.
const HIGHEST: f32 = 0.45;

pub(crate) fn highest(rate: f32) -> f32 {
    HIGHEST * rate
}

pub(crate) fn playable(hz: f32, rate: f32) -> f32 {
    hz.clamp(LOWEST_HZ, highest(rate))
}

/// A cutoff this many octaves above the note, as far as a filter can go.
pub(crate) fn above(hz: f32, octaves: f32, rate: f32) -> f32 {
    playable(hz * octaves.exp2(), rate)
}

/// The end of a dial is reached a little early, so that the last choice is as easy to find as the others.
const STRETCH: f32 = 1.02;

/// The one of a list that a knob is at.
pub(crate) fn choice<T: Copy, const N: usize>(all: &[T; N], knob: f32) -> Option<T> {
    all.get(place_in(N, knob)).copied()
}

/// Which one that is.
pub(crate) fn place_in(count: usize, knob: f32) -> usize {
    ((knob * STRETCH * count as f32) as usize).min(count.saturating_sub(1))
}

/// An ear hears less of a low note, and more of the overtones of a high one. This makes all keys as loud as
/// each other. It takes how many decibels an octave needs, below middle C and above it.
pub(crate) fn evenly(hz: f32, [below, above]: [f32; 2]) -> f32 {
    const MIDDLE: f32 = 261.63;
    const MOST_OCTAVES: f32 = 4.0;
    let octaves = (hz / MIDDLE).log2().clamp(-MOST_OCTAVES, MOST_OCTAVES);
    let needs = if octaves < 0.0 { below } else { above };
    10_f32.powf(-needs * octaves / 20.0)
}

/// Where a note is at one moment.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Place {
    pub hz: f32,
    pub knobs: [f32; KNOBS],
    /// Seconds since the attack.
    pub age: f32,
}

/// The sound of a voice, before its loudness.
pub(crate) trait Source<const N: usize>: Copy {
    fn new(seed: u32) -> Self;

    fn settings(place: Place, rate: f32) -> [f32; N];

    /// The next sample. `past` is what this voice has [`kept`](Self::kept).
    fn step(self, settings: [f32; N], past: &Past, rate: f32) -> (f32, Self);

    /// What to remember of the sample that was just made.
    fn kept(&self, sound: f32) -> f32 {
        sound
    }
}

/// From one set of values to the next in the course of a block, so that a knob does not crackle.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Ramp<const N: usize> {
    pub from: [f32; N],
    pub to: [f32; N],
}

impl<const N: usize> Ramp<N> {
    pub fn at(&self, sample: usize) -> [f32; N] {
        let share = (sample + 1) as f32 / BLOCK as f32;
        // In a loop and not with `pairs`, because there are many of them and it is several times as fast.
        let mut now = self.from;
        for (now, to) in now.iter_mut().zip(self.to) {
            *now = mix(*now, to, share);
        }
        now
    }
}

pub(crate) fn mix(a: f32, b: f32, share: f32) -> f32 {
    a + (b - a) * share
}

pub(crate) fn pairs<const N: usize>(
    a: [f32; N],
    b: [f32; N],
    mut join: impl FnMut(f32, f32) -> f32,
) -> [f32; N] {
    let mut b = b.into_iter();
    a.map(|a| join(a, b.next().unwrap_or(a)))
}

/// A source with its settings on their way.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Moving<S, const N: usize> {
    source: S,
    ramp: Option<Ramp<N>>,
}

impl<S: Source<N>, const N: usize> Moving<S, N> {
    pub fn new(seed: u32) -> Self {
        Self {
            source: S::new(seed),
            ramp: None,
        }
    }

    /// Sets out for where the note will be after the next block.
    pub fn toward(self, from: Place, to: Place, rate: f32) -> Self {
        let from = self
            .ramp
            .map_or_else(|| S::settings(from, rate), |ramp| ramp.to);
        Self {
            ramp: Some(Ramp {
                from,
                to: S::settings(to, rate),
            }),
            ..self
        }
    }

    /// Samples of one block, from `first` on.
    pub fn play(self, first: usize, out: &mut [f32], past: &mut Past, rate: f32) -> Self {
        let Some(ramp) = self.ramp else {
            return self;
        };
        let source = (first..).zip(out).fold(self.source, |source, (at, out)| {
            let (sound, source) = source.step(ramp.at(at), past, rate);
            past.push(source.kept(sound));
            *out = sound;
            source
        });
        Self { source, ..self }
    }
}
