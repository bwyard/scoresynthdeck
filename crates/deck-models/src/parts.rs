//! Small pure steps that more than one model is made of.

use prime_random::prng_next;
use prime_signal::low_pass;
use std::f32::consts::{PI, TAU};

/// How much of the way something goes in one step, when it takes `seconds` to get about there. This is Prime's
/// low-pass worked out once, because its exponential is too slow for every sample.
pub(crate) fn share(seconds: f32, dt: f32) -> f32 {
    low_pass(0.0, 1.0, seconds, dt)
}

/// One step of a one-pole low-pass, with a ready [`share`].
pub(crate) fn follow(now: f32, wanted: f32, share: f32) -> f32 {
    now + share * (wanted - now)
}

/// White noise from -1 to 1, and the next seed.
pub(crate) fn noise(seed: u32) -> (f32, u32) {
    let (x, seed) = prng_next(seed);
    (2.0 * x - 1.0, seed)
}

/// From one number to another with a knob.
pub(crate) fn between(low: f32, high: f32, knob: f32) -> f32 {
    low + (high - low) * knob
}

/// The same in equal ratios, for times and pitches.
pub(crate) fn by_ratio(low: f32, high: f32, knob: f32) -> f32 {
    low * (high / low).powf(knob)
}

/// What is left after `step` seconds, when a sound is 60 dB down after `seconds`.
pub(crate) fn left(seconds: f32, step: f32) -> f32 {
    10.0_f32.powf(-3.0 * step / seconds)
}

/// Leaves everything below the knee alone, and bends what is louder so that it never gets to 1.
pub(crate) fn soft_limit(x: f32, knee: f32) -> f32 {
    let over = (x.abs() - knee).max(0.0) / (1.0 - knee);
    let kept = x.abs().min(knee);
    (kept + (1.0 - knee) * over / (1.0 + over)).copysign(x)
}

/// A reed as in STK's `ReedTable`: how much of the air it sends back. At 1 it is shut.
pub(crate) fn reed(pressure: f32, opening: f32, stiffness: f32) -> f32 {
    (opening + stiffness * pressure).clamp(-1.0, 1.0)
}

/// Air blown over an edge as in STK's `JetTable`.
pub(crate) fn jet(pressure: f32) -> f32 {
    (pressure * (pressure * pressure - 1.0)).clamp(-1.0, 1.0)
}

/// A filter of this sample and the one before it, for the loss in a loop.
#[derive(Clone, Copy, Debug)]
pub(crate) struct OneZero {
    pub now: f32,
    pub before: f32,
}

impl OneZero {
    /// The middle of two samples. It takes away the highest tones.
    pub const SOFT: Self = Self {
        now: 0.5,
        before: 0.5,
    };

    pub fn apply(self, x: f32, last: f32) -> f32 {
        self.now * x + self.before * last
    }

    /// How strong a tone comes out, and how many samples later.
    pub fn at(self, hz: f32, dt: f32) -> (f32, f32) {
        let turn = TAU * hz * dt;
        let re = self.now + self.before * turn.cos();
        let im = self.before * turn.sin();
        (re.hypot(im), im.atan2(re) / turn)
    }
}

/// Where something that rings is on its way round: the first number is what is heard of it.
pub(crate) type Turning = [f32; 2];

/// Something that rings at one pitch. STK has this as two poles in a `BiQuad`. Here it goes round a circle that
/// shrinks, so that it gets no louder when its pitch moves, and low notes are as exact as high ones.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Ring {
    along: f32,
    across: f32,
}

impl Ring {
    pub const SILENT: Self = Self {
        along: 0.0,
        across: 0.0,
    };

    /// `radius` below 1 is how much is left after every sample.
    pub fn new(hz: f32, radius: f32, dt: f32) -> Self {
        let (sin, cos) = (TAU * hz.min(0.45 / dt) * dt).sin_cos();
        Self {
            along: radius * cos,
            across: radius * sin,
        }
    }

    /// The radius for something that rings this many Hz wide.
    pub fn radius(band_hz: f32, dt: f32) -> f32 {
        (-PI * band_hz * dt).exp()
    }

    pub fn step(self, [heard, aside]: Turning, push: f32) -> Turning {
        [
            push + self.along * heard - self.across * aside,
            self.across * heard + self.along * aside,
        ]
    }

    /// A push times this makes its own tone as loud as it went in.
    pub fn even(self) -> f32 {
        2.0 * (1.0 - self.along.hypot(self.across))
    }

    /// How hard a hit rings it in STK, where low tones come out louder.
    pub fn hit(self) -> f32 {
        1.0 / self.across
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_one_zero_knows_its_own_delay() {
        let (strength, delay) = OneZero::SOFT.at(1_000.0, 1.0 / 48_000.0);
        assert!((delay - 0.5).abs() < 1e-3);
        assert!((strength - (PI / 48.0).cos()).abs() < 1e-4);
    }

    #[test]
    fn the_limit_leaves_soft_sound_alone_and_loud_sound_below_one() {
        assert_eq!(soft_limit(-0.5, 0.6), -0.5);
        assert!((soft_limit(0.61, 0.6) - 0.61).abs() < 1e-3);
        assert!(soft_limit(1e3, 0.6) < 1.0 && soft_limit(-1e3, 0.6) > -1.0);
    }

    #[test]
    fn a_ring_rings_at_its_own_pitch() {
        let ring = Ring::new(1_000.0, 0.9999, 1.0 / 48_000.0);
        let (_, crossings) = (0..48_000).fold(([1.0, 0.0], 0), |(two, count), _| {
            let next = ring.step(two, 0.0);
            (next, count + i32::from(next[0] > 0.0 && two[0] <= 0.0))
        });
        assert!((crossings - 1_000_i32).abs() <= 1);
    }

    #[test]
    fn a_share_goes_most_of_the_way_in_its_time() {
        let share = share(0.01, 1.0 / 48_000.0);
        let end = (0..480).fold(0.0, |x, _| follow(x, 1.0, share));
        assert!((end - 0.632).abs() < 0.01);
    }
}
