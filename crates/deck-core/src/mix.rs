//! How loud each sound comes from the two speakers, from one block to the next.

use crate::shape::glide;
use crate::synth::BLOCK;
use deck_song::{Levels, Route, SoundGroup};
use prime_signal::low_pass;

/// What the left and the right speaker play at one moment.
pub(crate) type Frame = [f32; 2];
pub(crate) const SILENCE: Frame = [0.0; 2];

/// How quickly a gain follows its slider. A jump would crackle.
const FOLLOW_SECONDS: f32 = 0.01;
/// So near to where it goes that nobody hears the rest, about 80 dB down.
const ARRIVED: f32 = 1e-4;

/// The gain of one sound on both sides. It glides, except to where it begins.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Gain(Option<Frame>);

impl Gain {
    /// The gain of every frame of the next block.
    pub fn next(
        &mut self,
        wanted: Frame,
        block_seconds: f32,
    ) -> impl Iterator<Item = Frame> + use<> {
        let before = self.0.unwrap_or(wanted);
        let step = |now: f32, wanted: f32| {
            if (wanted - now).abs() < ARRIVED {
                wanted
            } else {
                low_pass(now, wanted, FOLLOW_SECONDS, block_seconds)
            }
        };
        let after = [step(before[0], wanted[0]), step(before[1], wanted[1])];
        self.0 = Some(after);
        glide(before[0], after[0])
            .zip(glide(before[1], after[1]))
            .map(|(left, right)| [left, right])
    }

    /// The gain of every frame of the next block, or nothing when it is and stays at zero.
    pub fn next_or_rest(
        &mut self,
        wanted: Frame,
        block_seconds: f32,
    ) -> Option<impl Iterator<Item = Frame> + use<>> {
        if wanted == SILENCE && self.0.unwrap_or(SILENCE) == SILENCE {
            self.0 = Some(SILENCE);
            return None;
        }
        Some(self.next(wanted, block_seconds))
    }

    /// The next sound begins right at its own gain.
    pub fn restart(&mut self) {
        self.0 = None;
    }
}

/// How loud both groups are, for recordings. They have no gain of their own that could glide.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct GroupGains {
    one: Gain,
    two: Gain,
}

impl GroupGains {
    /// How loud a sound is in every frame of the next block.
    pub fn next(
        &mut self,
        levels: Levels,
        block_seconds: f32,
    ) -> impl Fn(Route, usize) -> Frame + use<> {
        let frames = |gain: &mut Gain, group| {
            let mut frames = [SILENCE; BLOCK];
            let next = gain.next([levels.of(group); 2], block_seconds);
            frames
                .iter_mut()
                .zip(next)
                .for_each(|(frame, gain)| *frame = gain);
            frames
        };
        let one = frames(&mut self.one, SoundGroup::One);
        let two = frames(&mut self.two, SoundGroup::Two);
        move |route: Route, frame| {
            let gains = match route.output.group {
                SoundGroup::One => one,
                SoundGroup::Two => two,
            };
            let [gain, _] = gains.get(frame).copied().unwrap_or(SILENCE);
            route.sides().map(|side| side * gain * route.volume)
        }
    }
}

/// Adds a sound to both sides.
pub(crate) fn add(
    mix: &mut [Frame; BLOCK],
    sound: impl IntoIterator<Item = f32>,
    gains: impl Iterator<Item = Frame>,
) {
    for ((out, x), gain) in mix.iter_mut().zip(sound).zip(gains) {
        out[0] += x * gain[0];
        out[1] += x * gain[1];
    }
}

pub(crate) fn middle([left, right]: Frame) -> f32 {
    f32::midpoint(left, right)
}

#[cfg(test)]
mod tests {
    use super::*;

    const BLOCK_SECONDS: f32 = BLOCK as f32 / 48_000.0;

    #[test]
    fn a_gain_begins_where_it_should_and_then_glides_and_arrives() {
        let mut gain = Gain::default();
        let mut next = |wanted| gain.next(wanted, BLOCK_SECONDS).collect::<Vec<_>>();
        assert_eq!(next([1.0, 0.5]), [[1.0, 0.5]; BLOCK]);
        let path: Vec<Frame> = (0..400).flat_map(|_| next([0.0, 0.5])).collect();
        assert!(path.iter().all(|now| (now[1] - 0.5).abs() < f32::EPSILON));
        assert!(
            path.windows(2)
                .all(|two| (0.0..0.003).contains(&(two[0][0] - two[1][0])))
        );
        // After a hundredth of a second about a third is left.
        assert!((path[480][0] - 0.37).abs() < 0.02, "{}", path[480][0]);
        assert_eq!(path.last(), Some(&[0.0, 0.5]));
        gain.restart();
        assert_eq!(gain.next([1.0; 2], BLOCK_SECONDS).next(), Some([1.0; 2]));
    }
}
