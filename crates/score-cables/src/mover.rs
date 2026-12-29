use crate::{Dial, End, Hit, Id, Now, TICK};
use prime_interp::smoothstep;
use prime_osc::{lfo_cosine, lfo_triangle};
use prime_random::prng_next;
use prime_signal::{low_pass_coefficient, low_pass_step};

/// Where the song is. Another one is needed only when the tempo changes, so a beat never depends on how the sound was cut
/// into blocks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clock {
    /// The beat at the sample `at`.
    pub beat: f64,
    pub at: u64,
    pub beats_per_second: f64,
}

/// How long one round takes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Every {
    Seconds(f64),
    Beats(f64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Smooth,
    Zigzag,
    Jump,
}

/// What a movement follows. Each gives a value from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cause {
    /// From 0 to 1 and back in every round. Follows from the time alone.
    Wave { shape: Shape, every: Every },
    /// Another random value in every round. Follows from the time and the seed alone.
    Chance {
        every: Every,
        seed: u32,
        is_jumping: bool,
    },
    /// Up, stays, and down again, in seconds since the last hit with this number. Follows from the time, and from when
    /// the hit was. A host says what its numbers are: a note of the sound itself, the kick, any other track.
    Hit {
        from: u16,
        up: f32,
        stay: f32,
        down: f32,
    },
    /// How loud the sound is that comes in. **Keeps state from tick to tick.**
    Loudness { up: f32, down: f32 },
}

/// What a movement turns: any setting of any box, or how much goes through any cable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Dial(Id, Dial),
    Cable(End, End),
}

impl Target {
    pub(crate) fn touches(self, id: Id) -> bool {
        match self {
            Self::Dial(own, _) => own == id,
            Self::Cable(from, to) => [from, to].contains(&End::Box(id)),
        }
    }
}

/// Turns something from where it stands toward another value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mover {
    pub cause: Cause,
    pub to: Target,
    /// Where it is while the cause is at 1. At 0 it is where the patch has it.
    pub toward: f32,
}

/// Samples from one moment to another, which can be earlier when somebody went back in the song.
fn since(from: u64, to: u64) -> f64 {
    if to >= from {
        (to - from) as f64
    } else {
        -((from - to) as f64)
    }
}

impl Clock {
    fn beat(&self, sample: u64, rate: f64) -> f64 {
        self.beat + since(self.at, sample) / rate * self.beats_per_second
    }
}

impl Cause {
    /// With a time that is not a number it would never arrive anywhere.
    pub(crate) fn is_broken(self) -> bool {
        let has_nan = |times: &[f32]| times.iter().any(|time| time.is_nan());
        match self {
            Self::Wave { .. } | Self::Chance { .. } => false,
            Self::Hit { up, stay, down, .. } => has_nan(&[up, stay, down]),
            Self::Loudness { up, down } => has_nan(&[up, down]),
        }
    }
}

/// The last hit: when it was, how hard, and where the level was then.
#[derive(Clone, Copy, Debug)]
struct Last {
    at: u64,
    hard: f32,
    from: f32,
}

impl Last {
    fn level(&self, [up, stay, down]: [f32; 3], sample: u64, rate: f64) -> f32 {
        let seconds = (since(self.at, sample) / rate) as f32;
        if seconds < up {
            return self.from + (self.hard - self.from) * seconds / up;
        }
        let gone = seconds - up - stay;
        if gone <= 0.0 {
            self.hard
        } else if gone >= down {
            0.0
        } else {
            let left = 1.0 - gone / down;
            self.hard * left * left
        }
    }
}

/// What a mover remembers.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Memory {
    hit: Option<Last>,
    loudness: f32,
    /// How far the loudness goes in one tick, up and down.
    paces: [f32; 2],
}

/// What came in since the last tick.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Heard {
    pub peak: f32,
}

impl Memory {
    pub fn new(cause: Cause, rate: f64) -> Self {
        let paces = match cause {
            Cause::Loudness { up, down } => {
                [up, down].map(|seconds| low_pass_coefficient(seconds, (TICK as f64 / rate) as f32))
            }
            _ => [0.0; 2],
        };
        Self {
            paces,
            ..Self::default()
        }
    }

    /// A hit that is still to come, because somebody went back in the song, is over.
    fn last(&mut self, sample: u64) -> Option<Last> {
        self.hit = self.hit.filter(|hit| hit.at <= sample);
        self.hit
    }

    pub fn hit(&mut self, cause: Cause, now: &Now<'_>, rate: f64) {
        let Cause::Hit {
            from: own,
            up,
            stay,
            down,
        } = cause
        else {
            return;
        };
        let times = [up, stay, down];
        if let Some(&Hit { hard, .. }) = now.hits.iter().find(|hit| hit.from == own) {
            let last = self.last(now.sample);
            let from = last.map_or(0.0, |hit| hit.level(times, now.sample, rate));
            self.hit = Some(Last {
                at: now.sample,
                hard: hard.clamp(0.0, 1.0),
                from,
            });
        }
    }

    /// From 0 to 1.
    pub fn value(&mut self, cause: Cause, now: &Now<'_>, heard: Heard, rate: f64) -> f32 {
        let sample = now.sample;
        let round = |every: Every| {
            let rounds = match every {
                Every::Seconds(seconds) => sample as f64 / rate / seconds.max(1e-3),
                Every::Beats(beats) => now.clock.beat(sample, rate) / beats.max(1e-3),
            };
            (rounds.floor() as i64 as u32, rounds.rem_euclid(1.0) as f32)
        };
        match cause {
            Cause::Wave { shape, every } => wave(shape, round(every).1),
            Cause::Chance {
                every,
                seed,
                is_jumping,
            } => {
                let (round, phase) = round(every);
                let [from, to] = [round, round.wrapping_add(1)].map(|round| chance(seed, round));
                let part = if is_jumping { 0.0 } else { phase };
                from + (to - from) * smoothstep(0.0, 1.0, part)
            }
            Cause::Hit { up, stay, down, .. } => self
                .last(sample)
                .map_or(0.0, |hit| hit.level([up, stay, down], sample, rate)),
            Cause::Loudness { .. } => {
                let wanted = heard.peak.min(1.0);
                let [up, down] = self.paces;
                let pace = if wanted > self.loudness { up } else { down };
                self.loudness = low_pass_step(self.loudness, wanted, pace);
                self.loudness
            }
        }
    }
}

/// From 0 up to 1 and back.
fn wave(shape: Shape, phase: f32) -> f32 {
    match shape {
        Shape::Smooth => f32::midpoint(1.0, -lfo_cosine(phase)),
        Shape::Zigzag => f32::midpoint(1.0, lfo_triangle((phase + 0.75).fract())),
        Shape::Jump => {
            if phase < 0.5 {
                0.0
            } else {
                1.0
            }
        }
    }
}

fn chance(seed: u32, round: u32) -> f32 {
    let (_, mixed) = prng_next(seed.wrapping_mul(0x9E37_79B9));
    prng_next(mixed ^ round.wrapping_mul(0x85EB_CA6B)).0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wave_begins_at_0_and_is_at_1_halfway() {
        for shape in [Shape::Smooth, Shape::Zigzag] {
            for (phase, wanted) in [(0.0, 0.0), (0.25, 0.5), (0.5, 1.0), (0.75, 0.5)] {
                let found = wave(shape, phase);
                assert!((found - wanted).abs() < 1e-5, "{shape:?} {phase} {found}");
            }
        }
    }
}
