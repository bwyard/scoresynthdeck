//! How a sound starts, how it fades after the key is let go, and what is filtered out of it.

use crate::synth::BLOCK;
use prime_signal::{SvfState, low_pass, svf_step};
use serde::{Deserialize, Serialize};

const LONGEST_ATTACK: f32 = 2.0;
const LONGEST_RELEASE: f32 = 4.0;
/// Shorter than these is a click.
const SHORTEST_ATTACK: f32 = 0.002;
const SHORTEST_RELEASE: f32 = 0.03;
/// Here a sound fades as it does by itself.
const OWN_RELEASE: f32 = 0.5;
/// A fade is over at a thousandth, 60 dB down. This is its natural logarithm.
const FADE: f32 = 6.9;
const FADED: f32 = 1e-3;

/// How many times longer than by itself an FM sound has to last before it is held on.
const CLEARLY_LONGER: f32 = 1.1;

const LOWEST_CUTOFF: f32 = 60.0;
const HIGHEST_CUTOFF: f32 = 20_000.0;
/// Neither lifts nor lowers what is at the cutoff.
const FLAT: f32 = std::f32::consts::FRAC_1_SQRT_2;
const MOST_RESONANCE: f32 = 3.0;
/// How quickly the filter follows its dials.
const FILTER_SECONDS: f32 = 0.01;
/// How quickly a voice that is taken over leaves its old loudness.
const SEAM_SECONDS: f32 = 0.003;
const NOTHING: f32 = 1e-4;

/// What is done to the sound of a part. Every value goes from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(default)]
pub struct Shape {
    /// From at once, at 0, to two seconds.
    pub attack: f32,
    /// In the middle a sound fades as it does by itself. Below that it is shorter, above it longer.
    pub release: f32,
    /// From 60 Hz to open.
    pub cutoff: f32,
    /// How much the filter lifts what is at its cutoff.
    pub resonance: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum ShapeDial {
    Attack,
    Release,
    Cutoff,
    Resonance,
}

impl Default for Shape {
    fn default() -> Self {
        Self::PLAIN
    }
}

impl Shape {
    /// Changes nothing.
    pub const PLAIN: Self = Self {
        attack: 0.0,
        release: OWN_RELEASE,
        cutoff: 1.0,
        resonance: 0.0,
    };

    /// Every value in its range, or nothing when one of them is no number.
    pub(crate) fn in_range(self) -> Option<Self> {
        let is_whole = self.values().iter().all(|x| x.is_finite());
        is_whole.then(|| Self {
            attack: self.attack.clamp(0.0, 1.0),
            release: self.release.clamp(0.0, 1.0),
            cutoff: self.cutoff.clamp(0.0, 1.0),
            resonance: self.resonance.clamp(0.0, 1.0),
        })
    }

    #[must_use]
    pub(crate) fn with(self, dial: ShapeDial, value: f32) -> Self {
        if !value.is_finite() {
            return self;
        }
        let value = value.clamp(0.0, 1.0);
        match dial {
            ShapeDial::Attack => Self {
                attack: value,
                ..self
            },
            ShapeDial::Release => Self {
                release: value,
                ..self
            },
            ShapeDial::Cutoff => Self {
                cutoff: value,
                ..self
            },
            ShapeDial::Resonance => Self {
                resonance: value,
                ..self
            },
        }
    }

    pub(crate) fn values(&self) -> [f32; 4] {
        [self.attack, self.release, self.cutoff, self.resonance]
    }

    pub(crate) fn lasts_longer(self) -> bool {
        self.release > OWN_RELEASE
    }

    fn filters(self) -> bool {
        self.cutoff < 1.0 || self.resonance > 0.0
    }

    fn attack_seconds(self) -> f32 {
        (LONGEST_ATTACK * self.attack * self.attack).max(SHORTEST_ATTACK)
    }

    /// How long the key seems to be held on after it is let go.
    fn longer_seconds(self) -> f32 {
        let above = ((self.release - OWN_RELEASE) / (1.0 - OWN_RELEASE)).max(0.0);
        LONGEST_RELEASE * above * above
    }

    /// How soon the sound is cut off. Never, from the middle on.
    fn shorter_seconds(self) -> f32 {
        let below = (self.release / OWN_RELEASE).min(1.0);
        SHORTEST_RELEASE + LONGEST_RELEASE * below.powi(3) / (1.0 - below)
    }
}

/// What is left of a fade of this length after a block.
fn left(block_seconds: f32, fade_seconds: f32) -> f32 {
    (-FADE * block_seconds / fade_seconds).exp()
}

/// Starts and ends without a corner, so that it is not heard as a click.
fn smooth(x: f32) -> f32 {
    x * x * (3.0 - 2.0 * x)
}

/// From one value to another in the course of a block. Exact when they are the same.
pub(crate) fn glide(from: f32, to: f32) -> impl Iterator<Item = f32> {
    (1_u8..=BLOCK as u8).map(move |at| from + (to - from) * f32::from(at) / BLOCK as f32)
}

#[derive(Clone, Copy, Debug)]
struct Filter {
    state: SvfState,
    cutoff: f32,
    resonance: f32,
    /// How much of the filter is heard. It fades in and out when it is turned on during a note.
    wet: f32,
}

impl Filter {
    fn new(shape: Shape, wet: f32) -> Self {
        Self {
            state: SvfState::REST,
            cutoff: shape.cutoff,
            resonance: shape.resonance,
            wet,
        }
    }

    fn following(self, shape: Shape, block_seconds: f32) -> Self {
        let follow = |now, wanted| low_pass(now, wanted, FILTER_SECONDS, block_seconds);
        Self {
            cutoff: follow(self.cutoff, shape.cutoff),
            resonance: follow(self.resonance, shape.resonance),
            wet: follow(self.wet, f32::from(u8::from(shape.filters()))),
            ..self
        }
    }

    fn apply(&mut self, sound: &mut [f32; BLOCK], wet_before: f32, sample_rate: f32) {
        let hz = LOWEST_CUTOFF * (HIGHEST_CUTOFF / LOWEST_CUTOFF).powf(self.cutoff);
        let q = FLAT * (MOST_RESONANCE / FLAT).powf(self.resonance);
        let quieter = 1.0 / peak(q).sqrt();
        for (x, wet) in sound.iter_mut().zip(glide(wet_before, self.wet)) {
            let (out, state) = svf_step(self.state, *x, hz, q, sample_rate);
            self.state = state;
            *x += (out.low * quieter - *x) * wet;
        }
    }
}

/// How much a filter lifts the loudest thing it lifts.
fn peak(q: f32) -> f32 {
    q / (1.0 - 1.0 / (4.0 * q * q)).sqrt()
}

/// Shapes one voice.
#[derive(Debug)]
pub(crate) struct Shaper {
    /// Set until the first block of a note.
    begins: bool,
    /// Whether the voice still played something else when the note began.
    taken_over: bool,
    /// How far the attack is.
    rise: f32,
    /// How much the key is still held, for a sound that lasts longer.
    lasting: f32,
    /// What is left of a sound that is cut short.
    cut: f32,
    seam: f32,
    gain: f32,
    filter: Option<Filter>,
}

impl Shaper {
    pub fn new() -> Self {
        Self {
            begins: false,
            taken_over: false,
            rise: 1.0,
            lasting: 0.0,
            cut: 1.0,
            seam: 0.0,
            gain: 1.0,
            filter: None,
        }
    }

    pub fn begin(&mut self, taken_over: bool) {
        self.begins = true;
        self.taken_over = taken_over;
        self.lasting = 1.0;
        self.cut = 1.0;
    }

    /// Follows the key. `rings` is how long an FM sound is heard after it. Holding one of those on
    /// means that it plays at full strength, so it has to be faded here.
    pub fn follow(&mut self, held: bool, shape: Shape, rings: Option<f32>, block_seconds: f32) {
        if self.begins {
            self.start(shape);
        }
        if held {
            return;
        }
        if shape.release < OWN_RELEASE {
            self.cut *= left(block_seconds, shape.shorter_seconds());
        }
        let longer = shape.longer_seconds();
        // What rings for long would end sooner if it was faded.
        let is_longer = longer > rings.map_or(0.0, |rings| rings * CLEARLY_LONGER);
        let lasting = if is_longer {
            self.lasting * left(block_seconds, longer)
        } else {
            0.0
        };
        if rings.is_some() && lasting > 0.0 {
            self.cut *= left(block_seconds, longer);
        }
        self.lasting = if lasting > FADED { lasting } else { 0.0 };
    }

    fn start(&mut self, shape: Shape) {
        self.begins = false;
        self.rise = if shape.attack > 0.0 { 0.0 } else { 1.0 };
        if self.taken_over {
            self.seam = self.gain - self.rise;
        } else {
            self.seam = 0.0;
            self.gain = self.rise;
            self.filter = shape.filters().then(|| Filter::new(shape, 1.0));
        }
    }

    pub fn lasting(&self) -> f32 {
        self.lasting
    }

    pub fn is_cut_off(&self) -> bool {
        self.cut < NOTHING
    }

    pub fn filtered(
        &mut self,
        mut sound: [f32; BLOCK],
        shape: Shape,
        block_seconds: f32,
    ) -> [f32; BLOCK] {
        let before = self
            .filter
            .or_else(|| shape.filters().then(|| Filter::new(Shape::default(), 0.0)));
        self.filter = before.and_then(|before| {
            let mut filter = before.following(shape, block_seconds);
            filter.apply(&mut sound, before.wet, BLOCK as f32 / block_seconds);
            (shape.filters() || filter.wet > NOTHING).then_some(filter)
        });
        sound
    }

    /// The loudness of every sample of the next block.
    pub fn gains(&mut self, shape: Shape, block_seconds: f32) -> impl Iterator<Item = f32> {
        self.rise = (self.rise + block_seconds / shape.attack_seconds()).min(1.0);
        self.seam = if self.seam.abs() > NOTHING {
            low_pass(self.seam, 0.0, SEAM_SECONDS, block_seconds)
        } else {
            0.0
        };
        let before = self.gain;
        self.gain = smooth(self.rise) * self.cut + self.seam;
        glide(before, self.gain)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BLOCK_SECONDS: f32 = BLOCK as f32 / 48_000.0;

    fn bits(sound: [f32; BLOCK]) -> [u32; BLOCK] {
        sound.map(f32::to_bits)
    }

    #[test]
    fn the_first_shape_leaves_every_sample_as_it_is() {
        let shape = Shape::default();
        let mut shaper = Shaper::new();
        for (block, taken_over) in [false, true, false].into_iter().enumerate() {
            shaper.begin(taken_over);
            for time in 0..100_u8 {
                let sound = std::array::from_fn(|at| {
                    (f32::from(time) * 7.3 + at as f32 * 1.7 + block as f32).sin()
                });
                let held = time < 50;
                shaper.follow(held, shape, Some(0.1), BLOCK_SECONDS);
                assert_eq!(
                    bits(shaper.filtered(sound, shape, BLOCK_SECONDS)),
                    bits(sound)
                );
                assert!(
                    shaper
                        .gains(shape, BLOCK_SECONDS)
                        .all(|gain| gain.to_bits() == 1.0_f32.to_bits())
                );
                assert!(!shaper.is_cut_off());
                assert_eq!(shaper.lasting(), f32::from(u8::from(held)));
            }
        }
    }

    #[test]
    fn times_go_up_with_their_dials() {
        let at = |dial, value| Shape::default().with(dial, value);
        let steps = || (0_u8..=20).map(|at| f32::from(at) / 20.0);
        let goes_up = |times: Vec<f32>| times.is_sorted();
        assert!(goes_up(
            steps()
                .map(|x| at(ShapeDial::Attack, x).attack_seconds())
                .collect()
        ));
        assert!(goes_up(
            steps()
                .map(|x| at(ShapeDial::Release, x).longer_seconds())
                .collect()
        ));
        assert!(goes_up(
            steps()
                .map(|x| at(ShapeDial::Release, x).shorter_seconds())
                .collect()
        ));
        assert_eq!(at(ShapeDial::Attack, 1.0).attack_seconds(), 2.0);
        assert_eq!(at(ShapeDial::Release, 1.0).longer_seconds(), 4.0);
        assert_eq!(
            at(ShapeDial::Release, 0.0).shorter_seconds(),
            SHORTEST_RELEASE
        );
    }
}
