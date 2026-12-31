//! How a place in the order of a song ends, just before the next one begins.

use crate::mix::is_first;
use crate::shape::glide;
use crate::song::Song;
use crate::synth::BLOCK;
use deck_song::BEAT;
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

const MOST_BEATS: u8 = 64;
/// How long it takes to go silent, and to come back when that is changed. A jump would click.
const CLOSE_SECONDS: f32 = 0.005;
/// How fast the noise is, from its beginning to its end, in hertz.
const LOWEST: f32 = 250.0;
const HIGHEST: f32 = 7_000.0;
const LOUDEST: f32 = 0.35;
/// How much of the noise around its pitch is left in it.
const WIDTH: f32 = 0.6;
const SILENT: f32 = 1e-5;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum EndingKind {
    /// Nothing is heard, and what comes next begins by itself.
    Silence,
    /// Noise that gets higher and louder.
    Rise,
    /// Everything gets softer, until it is silent.
    Fade,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
pub struct Ending {
    pub kind: EndingKind,
    /// How long before the end it begins. It never takes longer than its place.
    pub beats: u8,
}

/// Where an ending is: 0 when it begins, and 1 when it is over.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Closing {
    pub kind: EndingKind,
    pub passed: f32,
}

impl Ending {
    pub(crate) fn kept(self) -> Self {
        Self {
            beats: self.beats.clamp(1, MOST_BEATS),
            ..self
        }
    }

    pub(crate) fn is_sound(self) -> bool {
        (1..=MOST_BEATS).contains(&self.beats)
    }

    /// Where it is at this moment of a place that is so long, in ticks.
    pub(crate) fn at(self, tick: f64, span: i64) -> Option<Closing> {
        let length = (i64::from(self.beats) * BEAT).min(span).max(1);
        let passed = (tick - (span - length) as f64) / length as f64;
        // A part that was made shorter goes on until its bar is over.
        (passed >= 0.0).then_some(Closing {
            kind: self.kind,
            passed: passed.min(1.0) as f32,
        })
    }
}

impl Closing {
    /// How loud everything is.
    fn openness(self) -> f32 {
        match self.kind {
            EndingKind::Silence => 0.0,
            EndingKind::Rise => 1.0,
            EndingKind::Fade => (1.0 - self.passed) * (1.0 - self.passed),
        }
    }
}

/// How far the song is open: at 1 it is as loud as ever, and at 0 it is silent.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Door {
    open: f32,
    /// How far it can go in a block.
    most: f32,
}

impl Door {
    pub fn new(sample_rate: u32) -> Self {
        Self {
            open: 1.0,
            most: BLOCK as f32 / (CLOSE_SECONDS * sample_rate as f32),
        }
    }

    /// Opens it at once, for something new, and says whether it was closed at all.
    pub fn open(&mut self) -> bool {
        std::mem::replace(&mut self.open, 1.0) < 1.0
    }

    pub fn is_closed(self) -> bool {
        self.open <= 0.0
    }

    /// How loud every frame of the next block is.
    pub fn next(&mut self, closing: Option<Closing>) -> impl Iterator<Item = f32> + use<> {
        let before = self.open;
        let wanted = closing.map_or(1.0, Closing::openness);
        self.open = wanted.clamp(before - self.most, before + self.most);
        glide(before, self.open)
    }
}

/// The noise of a rise. It is the same every time.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Riser {
    sample_rate: f32,
    noise: u32,
    low: f32,
    band: f32,
    volume: f32,
    passed: f32,
}

const FIRST_NOISE: u32 = 0x9e37_79b9;

impl Riser {
    pub fn new(sample_rate: u32) -> Self {
        Self {
            sample_rate: sample_rate as f32,
            noise: FIRST_NOISE,
            low: 0.0,
            band: 0.0,
            volume: 0.0,
            passed: 0.0,
        }
    }

    /// Makes it as good as new.
    pub fn clear(&mut self) {
        *self = Self::new(self.sample_rate as u32);
    }

    pub fn is_silent(&self) -> bool {
        self.volume < SILENT
    }

    fn white(&mut self) -> f32 {
        self.noise ^= self.noise << 13;
        self.noise ^= self.noise >> 17;
        self.noise ^= self.noise << 5;
        self.noise as f32 / u32::MAX as f32 * 2.0 - 1.0
    }

    /// The next block. Without a place in the rise it goes away.
    pub fn next(&mut self, passed: Option<f32>) -> [f32; BLOCK] {
        if passed.is_none() && self.is_silent() {
            self.clear();
            return [0.0; BLOCK];
        }
        self.passed = passed.unwrap_or(self.passed);
        let hertz = LOWEST * (HIGHEST / LOWEST).powf(self.passed);
        let speed = 2.0 * (PI * hertz.min(self.sample_rate / 6.0) / self.sample_rate).sin();
        let wanted = passed.map_or(0.0, |passed| passed * passed * LOUDEST);
        let before = self.volume;
        let most = BLOCK as f32 / (CLOSE_SECONDS * self.sample_rate);
        self.volume = wanted.clamp((before - most).max(0.0), before + most);
        let mut out = [0.0; BLOCK];
        for (out, volume) in out.iter_mut().zip(glide(before, self.volume)) {
            self.low += speed * self.band;
            let high = self.white() - self.low - WIDTH * self.band;
            self.band += speed * high;
            *out = self.band * volume;
        }
        out
    }
}

impl Song {
    /// Whether any place ends in a way of its own.
    pub fn has_endings(&self) -> bool {
        self.order.iter().any(|place| !is_first(&place.ending))
    }

    pub(crate) fn has_rise(&self) -> bool {
        let is_rise = |ending: Ending| ending.kind == EndingKind::Rise;
        self.order
            .iter()
            .any(|place| place.ending.is_some_and(is_rise))
    }

    /// The same song without the noise before a part.
    pub(crate) fn without_rises(mut self) -> Self {
        for place in &mut self.order {
            place.ending = place.ending.filter(|it| it.kind != EndingKind::Rise);
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use deck_song::BAR;

    const RATE: u32 = 48_000;

    fn ending(kind: EndingKind, beats: u8) -> Ending {
        Ending { kind, beats }
    }

    #[test]
    fn an_ending_is_only_at_the_end_and_never_longer_than_its_place() {
        let bar = ending(EndingKind::Fade, 4);
        let at = |tick: i64, span| bar.at(tick as f64, span).map(|it| it.passed);
        assert_eq!(at(0, 2 * BAR), None);
        assert_eq!(at(BAR - 1, 2 * BAR), None);
        assert_eq!(at(BAR, 2 * BAR), Some(0.0));
        assert_eq!(at(BAR + BAR / 2, 2 * BAR), Some(0.5));
        assert_eq!(at(2 * BAR, 2 * BAR), Some(1.0));
        assert_eq!(at(2 * BAR + 1, 2 * BAR), Some(1.0));
        assert_eq!(at(0, BEAT), Some(0.0));
    }

    #[test]
    fn a_door_never_jumps_but_opens_at_once_for_something_new() {
        let mut door = Door::new(RATE);
        let silence = ending(EndingKind::Silence, 1).at(0.0, BEAT);
        let closing: Vec<f32> = (0..40).flat_map(|_| door.next(silence)).collect();
        assert!(
            closing
                .windows(2)
                .all(|x| (0.0..0.01).contains(&(x[0] - x[1])))
        );
        assert_eq!(closing.last(), Some(&0.0));
        assert!(door.open());
        assert!(!door.open());
        assert!(door.next(None).all(|x| x >= 1.0));
    }

    fn hearing(riser: &mut Riser, seconds: f32) -> Vec<f32> {
        let blocks = (seconds * RATE as f32) as usize / BLOCK;
        (0..blocks)
            .flat_map(|at| riser.next(Some(at as f32 / blocks as f32)))
            .collect()
    }

    #[test]
    fn a_rise_gets_louder_and_higher_and_is_the_same_every_time() {
        let mut riser = Riser::new(RATE);
        let sound = hearing(&mut riser, 2.0);
        let quarters: Vec<&[f32]> = sound.chunks(sound.len() / 4).collect();
        let loudness = |x: &[f32]| x.iter().map(|x| x * x).sum::<f32>();
        let ups = |x: &[f32]| x.windows(2).filter(|x| x[0] < 0.0 && x[1] >= 0.0).count();
        assert!(quarters.windows(2).all(|x| loudness(x[1]) > loudness(x[0])));
        assert!(quarters.windows(2).all(|x| ups(x[1]) > ups(x[0])));
        assert!(sound.iter().all(|x| x.abs() < 1.0));
        let after: Vec<f32> = (0..200).flat_map(|_| riser.next(None)).collect();
        assert!(after[after.len() - 100..].iter().all(|x| *x == 0.0));
        assert_eq!(hearing(&mut riser, 2.0), sound);
    }

    #[test]
    fn a_rise_never_breaks_with_a_slow_sound_card() {
        for rate in [8_000, 22_050, 44_100, 192_000] {
            let mut riser = Riser::new(rate);
            let sound = hearing(&mut riser, 4.0);
            assert!(
                sound.iter().all(|x| x.is_finite() && x.abs() < 1.5),
                "{rate}"
            );
        }
    }
}
