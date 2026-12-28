//! Which sounds belong together, how loud each group is, and which speaker they come from.

use crate::shape::glide;
use crate::strip::Strip;
use crate::synth::{BLOCK, KEYS};
use crate::when::When;
use prime_signal::low_pass;
use serde::{Deserialize, Serialize};

/// What the left and the right speaker play at one moment.
pub(crate) type Frame = [f32; 2];
pub(crate) const SILENCE: Frame = [0.0; 2];

/// How quickly a gain follows its slider. A jump would crackle.
const FOLLOW_SECONDS: f32 = 0.01;
/// So near to where it goes that nobody hears the rest, about 80 dB down.
const ARRIVED: f32 = 1e-4;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum SoundGroup {
    One,
    #[default]
    Two,
}

/// Where a sound comes from. More speakers can be added here later.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum Speakers {
    Left,
    #[default]
    Both,
    Right,
}

impl Speakers {
    /// From -1 for left to 1 for right.
    pub(crate) fn side(self) -> f32 {
        match self {
            Self::Left => -1.0,
            Self::Both => 0.0,
            Self::Right => 1.0,
        }
    }
}

/// How loud a sound is on both sides that is this far to the left or right. In the middle it is at full on both,
/// so it is never silent.
fn sides(side: f32) -> Frame {
    let side = side.clamp(-1.0, 1.0);
    [(1.0 - side).min(1.0), (1.0 + side).min(1.0)]
}

/// Where a sound goes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(default)]
pub struct Output {
    pub group: SoundGroup,
    pub speakers: Speakers,
}

/// Whether nobody changed it, so that a song does not have to say it.
pub(crate) fn is_first<T: Default + PartialEq>(it: &T) -> bool {
    *it == T::default()
}

/// Twice as loud, which is about 6 dB more. A soft voice can need that.
pub(crate) const LOUDEST: f32 = 2.0;

/// As loud as it was made.
pub(crate) fn as_made() -> f32 {
    1.0
}

// Only a reference can be asked whether to write it.
#[allow(clippy::trivially_copy_pass_by_ref)]
pub(crate) fn is_as_made(volume: &f32) -> bool {
    volume.to_bits() == as_made().to_bits()
}

pub(crate) fn is_volume(volume: f32) -> bool {
    (0.0..=LOUDEST).contains(&volume)
}

/// Whether the beat of a part is heard, and how loud it is.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(default)]
pub struct Level {
    pub muted: bool,
    /// From 0 to 2. At 1 it is as loud as it was made.
    pub volume: f32,
    /// In which bars it is heard while it is on.
    pub when: When,
}

impl Default for Level {
    fn default() -> Self {
        Self {
            muted: false,
            volume: as_made(),
            when: When::default(),
        }
    }
}

/// Where a sound goes, and how loud it is there beside the sliders of the groups.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Route {
    pub output: Output,
    pub volume: f32,
    /// What the mixer does to it.
    pub strip: Strip,
}

impl Route {
    fn sides(self) -> Frame {
        sides(self.output.speakers.side() + self.strip.side())
    }

    /// With the strip of a pad or of the keys. Their own place goes before the one of Groups, which is for all of
    /// them.
    #[must_use]
    pub(crate) fn of_part(self, strip: Strip) -> Self {
        let mut route = self.of_sound(strip);
        if strip.is_placed() {
            route.output.speakers = Speakers::Both;
        }
        route
    }

    /// With the strip of the sound itself.
    #[must_use]
    pub(crate) fn of_sound(self, strip: Strip) -> Self {
        Self {
            strip: self.strip.and(strip),
            ..self
        }
    }
}

impl Default for Route {
    fn default() -> Self {
        Self::from(Output::default())
    }
}

impl From<Output> for Route {
    fn from(output: Output) -> Self {
        Self {
            output,
            volume: as_made(),
            strip: Strip::default(),
        }
    }
}

/// The three sliders. Each goes from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(default)]
pub struct Levels {
    /// At 0 only the first group is heard, at 1 only the second, and both are at full in the middle.
    pub fade: f32,
    pub one: f32,
    pub two: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum MixDial {
    Fade,
    One,
    Two,
}

impl Default for Levels {
    /// Changes nothing.
    fn default() -> Self {
        Self {
            fade: 0.5,
            one: 1.0,
            two: 1.0,
        }
    }
}

impl Levels {
    #[must_use]
    pub(crate) fn with(mut self, dial: MixDial, value: f32) -> Self {
        if value.is_finite() {
            let place = match dial {
                MixDial::Fade => &mut self.fade,
                MixDial::One => &mut self.one,
                MixDial::Two => &mut self.two,
            };
            *place = value.clamp(0.0, 1.0);
        }
        self
    }

    /// Like the slider between two record players: up to the middle, a group stays at full.
    fn of(self, group: SoundGroup) -> f32 {
        let (volume, open) = match group {
            SoundGroup::One => (self.one, 1.0 - self.fade),
            SoundGroup::Two => (self.two, self.fade),
        };
        volume * (open * 2.0).min(1.0)
    }

    /// How loud a sound is on both sides.
    pub(crate) fn gains(self, route: Route) -> Frame {
        let group = self.of(route.output.group);
        route.sides().map(|side| side * group * route.volume)
    }

    fn is_sound(self) -> bool {
        [self.fade, self.one, self.two]
            .iter()
            .all(|x| (0.0..=1.0).contains(x))
    }
}

/// The sliders of a song, and where everything goes that is not a layer.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(default)]
pub struct Mix {
    pub levels: Levels,
    /// The pads, by hand and in the beat.
    pub beat: Output,
    pub keys: Output,
    pub theremin: Output,
}

impl Default for Mix {
    fn default() -> Self {
        Self {
            levels: Levels::default(),
            beat: Output {
                group: SoundGroup::One,
                speakers: Speakers::Both,
            },
            keys: Output::default(),
            theremin: Output::default(),
        }
    }
}

impl Mix {
    /// Where a part goes that is played by hand.
    pub fn played(&self, part: u8) -> Output {
        if part == KEYS { self.keys } else { self.beat }
    }

    pub(crate) fn is_sound(&self) -> bool {
        self.levels.is_sound()
    }
}

/// Something that makes sound and has a place in the mix.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Source {
    Beat,
    Keys,
    Theremin,
    Layer { layer: usize },
}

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

    fn levels(fade: f32, one: f32, two: f32) -> Levels {
        Levels { fade, one, two }
    }

    #[test]
    fn the_fade_goes_from_one_group_to_the_other_with_both_at_full_in_the_middle() {
        for (fade, wanted) in [
            (0.0, [1.0, 0.0]),
            (0.25, [1.0, 0.5]),
            (0.5, [1.0, 1.0]),
            (0.75, [0.5, 1.0]),
            (1.0, [0.0, 1.0]),
        ] {
            let levels = levels(fade, 1.0, 1.0);
            let heard = [SoundGroup::One, SoundGroup::Two].map(|group| levels.of(group));
            assert_eq!(heard, wanted, "{fade}");
        }
    }

    #[test]
    fn a_volume_is_for_its_own_group_and_goes_together_with_the_fade() {
        let levels = levels(0.75, 0.5, 0.25);
        assert_eq!(levels.of(SoundGroup::One), 0.25);
        assert_eq!(levels.of(SoundGroup::Two), 0.25);
    }

    #[test]
    fn a_sound_comes_from_its_own_speaker() {
        let gains = |speakers| {
            let group = SoundGroup::One;
            levels(0.5, 0.5, 1.0).gains(Output { group, speakers }.into())
        };
        assert_eq!(gains(Speakers::Left), [0.5, 0.0]);
        assert_eq!(gains(Speakers::Both), [0.5, 0.5]);
        assert_eq!(gains(Speakers::Right), [0.0, 0.5]);
    }

    #[test]
    fn a_slider_stays_between_its_ends_and_nonsense_changes_nothing() {
        let first = Levels::default();
        assert_eq!(first.with(MixDial::Fade, 7.0), levels(1.0, 1.0, 1.0));
        assert_eq!(first.with(MixDial::One, -1.0), levels(0.5, 0.0, 1.0));
        assert_eq!(first.with(MixDial::Two, 0.3), levels(0.5, 1.0, 0.3));
        assert_eq!(first.with(MixDial::Two, f32::NAN), first);
        let with = |levels| Mix {
            levels,
            ..Mix::default()
        };
        assert!(with(first).is_sound());
        for broken in [levels(1.1, 1.0, 1.0), levels(0.5, f32::NAN, 1.0)] {
            assert!(!with(broken).is_sound());
        }
    }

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
