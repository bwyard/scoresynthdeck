//! What is heard when a place in the order of a song ends.

use crate::shape::glide;
use crate::song::Song;
use crate::synth::BLOCK;
use deck_song::{Closing, Ending, EndingKind, is_first};
use std::f32::consts::PI;

/// How long it takes to go silent, and to come back when that is changed. A jump would click.
const CLOSE_SECONDS: f32 = 0.005;
/// How fast the noise is, from its beginning to its end, in hertz.
const LOWEST: f32 = 250.0;
const HIGHEST: f32 = 7_000.0;
const LOUDEST: f32 = 0.35;
/// How much of the noise around its pitch is left in it.
const WIDTH: f32 = 0.6;
const SILENT: f32 = 1e-5;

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
    use deck_song::BEAT;

    const RATE: u32 = 48_000;

    fn ending(kind: EndingKind, beats: u8) -> Ending {
        Ending { kind, beats }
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
