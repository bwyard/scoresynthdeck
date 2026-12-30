//! Things that are shaken, after STK's `Shakers` by Perry R. Cook with Gary P. Scavone. A shake gives energy,
//! which fades. As long as there is any, pieces hit each other by chance, and every hit makes the thing ring.
//! One model plays them all: a [`Kind`] is only numbers, most of them from STK.
//!
//! Different here: one key is one shake, it rings on when the energy is gone, and the key and a knob make the
//! whole thing smaller or larger.

use crate::hands::{MIDDLE_C, Note};
use crate::line::Lines;
use crate::parts::{Ring, Turning, by_ratio, left, noise};
use crate::voice::{Model, Stepped};
use deck_sounds::Knobs;
use prime_random::{prng_next, prng_range_usize};

const MOST_TONES: usize = 7;
/// Below this nothing hits anything any more.
const LEAST_ENERGY: f32 = 0.001;
/// With this many pieces something hits in every one of STK's samples.
const MOST_PIECES: f32 = 1024.0;
const FEWEST_PIECES: f32 = 1.1;
/// How long the energy lasts after the key is let go.
const STOPPED_SECONDS: f32 = 0.05;

/// One tone it rings at.
#[derive(Clone, Copy, Debug)]
struct Tone {
    hz: f32,
    radius: f32,
    loud: f32,
}

const fn tone(hz: f32, radius: f32, loud: f32) -> Tone {
    Tone { hz, radius, loud }
}

/// What is taken out of the sound at the end.
#[derive(Clone, Copy, Debug)]
enum Thin {
    Low,
    LowAndVeryHigh,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Kind {
    tones: &'static [Tone],
    pieces: f32,
    /// How much of the energy is left after each of STK's samples.
    energy_left: f32,
    /// The same for the hits.
    hits_left: f32,
    /// Chosen so that all kinds are about as loud.
    loud: f32,
    /// How far each hit moves the tones, as a part of them.
    wander: f32,
    /// This many tones from the first stay where they are.
    fixed: usize,
    /// Each hit rings only one of the tones.
    one_each: bool,
    thin: Thin,
}

const PLAIN: Kind = Kind {
    tones: &[],
    pieces: 1.0,
    energy_left: 0.999,
    hits_left: 0.95,
    loud: 1.0,
    wander: 0.0,
    fixed: 0,
    one_each: false,
    thin: Thin::LowAndVeryHigh,
};

pub(crate) const MARACA: Kind = Kind {
    tones: &[tone(3_200.0, 0.96, 1.0)],
    pieces: 25.0,
    loud: 0.4,
    thin: Thin::Low,
    ..PLAIN
};
pub(crate) const CABASA: Kind = Kind {
    tones: &[tone(3_000.0, 0.7, 1.0)],
    pieces: 512.0,
    loud: 1.1,
    energy_left: 0.997,
    hits_left: 0.96,
    thin: Thin::Low,
    ..PLAIN
};
pub(crate) const SHEKERE: Kind = Kind {
    tones: &[tone(5_500.0, 0.6, 1.0)],
    pieces: 64.0,
    loud: 0.32,
    hits_left: 0.96,
    ..PLAIN
};
pub(crate) const TAMBOURINE: Kind = Kind {
    tones: &[
        tone(2_300.0, 0.96, 0.1),
        tone(5_600.0, 0.99, 0.8),
        tone(8_100.0, 0.99, 1.0),
    ],
    pieces: 32.0,
    loud: 0.2,
    energy_left: 0.9985,
    wander: 0.05,
    fixed: 1,
    ..PLAIN
};
pub(crate) const SLEIGH_BELLS: Kind = Kind {
    tones: &[
        tone(2_500.0, 0.99, 1.0),
        tone(5_300.0, 0.99, 1.0),
        tone(6_500.0, 0.99, 1.0),
        tone(8_300.0, 0.99, 0.5),
        tone(9_800.0, 0.99, 0.3),
    ],
    pieces: 32.0,
    loud: 0.1,
    energy_left: 0.9994,
    hits_left: 0.97,
    wander: 0.03,
    ..PLAIN
};
pub(crate) const BAMBOO: Kind = Kind {
    tones: &[
        tone(2_800.0, 0.995, 1.0),
        tone(2_240.0, 0.995, 1.0),
        tone(3_360.0, 0.995, 1.0),
    ],
    pieces: 1.2,
    loud: 0.07,
    energy_left: 0.9999,
    hits_left: 0.9,
    wander: 0.2,
    ..PLAIN
};
pub(crate) const ANGKLUNG: Kind = Kind {
    tones: &[
        tone(1_046.6, 0.996, 1.0),
        tone(1_174.8, 0.996, 1.0),
        tone(1_397.0, 0.996, 1.0),
        tone(1_568.0, 0.996, 1.0),
        tone(1_760.0, 0.996, 1.0),
        tone(2_093.3, 0.996, 1.0),
        tone(2_350.0, 0.996, 1.0),
    ],
    pieces: 1.2,
    loud: 0.25,
    energy_left: 0.9999,
    one_each: true,
    ..PLAIN
};
pub(crate) const SANDPAPER: Kind = Kind {
    tones: &[tone(4_500.0, 0.6, 1.0)],
    pieces: 128.0,
    loud: 1.0,
    hits_left: 0.999,
    ..PLAIN
};
pub(crate) const CAN: Kind = Kind {
    tones: &[
        tone(370.0, 0.99, 1.0),
        tone(1_025.0, 0.992, 1.8),
        tone(1_424.0, 0.992, 1.8),
        tone(2_149.0, 0.992, 1.8),
        tone(3_596.0, 0.992, 1.8),
    ],
    pieces: 48.0,
    loud: 0.05,
    hits_left: 0.97,
    ..PLAIN
};
pub(crate) const STICKS: Kind = Kind {
    tones: &[tone(5_500.0, 0.6, 1.0)],
    pieces: 2.0,
    loud: 0.6,
    energy_left: 0.998,
    hits_left: 0.96,
    ..PLAIN
};
pub(crate) const SNOW: Kind = Kind {
    tones: &[tone(800.0, 0.95, 1.0)],
    pieces: 7.0,
    loud: 0.36,
    energy_left: 0.998_06,
    thin: Thin::Low,
    ..PLAIN
};
pub(crate) const GRAVEL: Kind = Kind {
    tones: &[tone(6_460.0, 0.932, 1.0)],
    pieces: 23.0,
    loud: 0.36,
    energy_left: 0.9965,
    hits_left: 0.98,
    wander: 0.11,
    ..PLAIN
};
/// The mug first, then the coin: a quarter dollar.
pub(crate) const COIN: Kind = Kind {
    tones: &[
        tone(2_123.0, 0.997, 1.0),
        tone(4_518.0, 0.997, 0.8),
        tone(8_856.0, 0.997, 0.6),
        tone(10_753.0, 0.997, 0.4),
        tone(1_708.0, 0.9995, 1.0),
        tone(8_863.0, 0.9995, 0.8),
        tone(9_045.0, 0.9995, 0.5),
    ],
    pieces: 3.0,
    loud: 0.12,
    energy_left: 0.9995,
    hits_left: 0.97,
    ..PLAIN
};

impl Kind {
    /// How much louder it gets because hits come before the last ones are over. `often` is how many come in
    /// each of STK's samples.
    fn crowd(&self, often: f32) -> f32 {
        let rings = |tone: &Tone| often / (1.0 - tone.radius);
        let together = self.tones.iter().map(rings).fold(0.0, f32::max);
        (1.0 + often / (1.0 - self.hits_left)) * (1.0 + together).sqrt()
    }
}

#[derive(Clone, Copy, Debug)]
struct Ringing {
    ring: Ring,
    now: Turning,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Shaker {
    kind: &'static Kind,
    tones: [Ringing; MOST_TONES],
    energy: f32,
    /// How loud the hits are together.
    hits: f32,
    /// Nothing has hit yet. The first hit comes at once, or some shakes would be silent.
    is_new: bool,
    seed: u32,
    before: [f32; 2],
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Settings {
    chance: f32,
    loud: f32,
    energy_left: f32,
    stopped_left: f32,
    hits_left: f32,
    /// How much higher everything rings than in STK.
    higher: f32,
    stk_samples: f32,
    dt: f32,
}

impl Shaker {
    pub fn new(kind: &'static Kind, note: &Note) -> Self {
        let silent = Ringing {
            ring: Ring::SILENT,
            now: [0.0; 2],
        };
        Self {
            kind,
            tones: [silent; MOST_TONES],
            energy: note.velocity,
            hits: 0.0,
            is_new: true,
            seed: note.seed,
            before: [0.0; 2],
        }
    }

    /// Something hits, each time in another place, so the tones can move a little.
    fn hit(self, now: &Settings) -> Self {
        let mut tones = self.tones;
        let mut seed = self.seed;
        for (place, (ringing, tone)) in tones.iter_mut().zip(self.kind.tones).enumerate() {
            let (aside, next) = noise(seed);
            seed = next;
            let is_fixed = place < self.kind.fixed;
            let wander = if is_fixed { 0.0 } else { self.kind.wander };
            let hz = tone.hz * now.higher * (1.0 + wander * aside);
            ringing.ring = Ring::new(hz, tone.radius.powf(now.stk_samples), now.dt);
        }
        Self {
            tones,
            seed,
            hits: self.hits + self.energy,
            is_new: false,
            ..self
        }
    }

    /// Which of the tones this hit rings, or nothing when it is all of them.
    fn choosing(self) -> (Self, Option<usize>) {
        if !self.kind.one_each {
            return (self, None);
        }
        let (place, seed) = prng_range_usize(self.seed, self.kind.tones.len());
        (Self { seed, ..self }, Some(place))
    }

    fn ringing(self, push: f32, only: Option<usize>) -> (Self, f32) {
        let mut tones = self.tones;
        let mut sound = 0.0;
        for (place, (ringing, tone)) in tones.iter_mut().zip(self.kind.tones).enumerate() {
            let is_hit = only.is_none_or(|only| only == place);
            let push = if is_hit {
                push * tone.loud * ringing.ring.hit()
            } else {
                0.0
            };
            ringing.now = ringing.ring.step(ringing.now, push);
            // The other half of the circle starts from nothing, so a hit is no click.
            let [_, heard] = ringing.now;
            sound += heard;
        }
        (Self { tones, ..self }, sound)
    }

    fn thinned(self, sound: f32) -> (Self, f32) {
        let [last, before] = self.before;
        let thin = match self.kind.thin {
            Thin::Low => sound - last,
            Thin::LowAndVeryHigh => sound - before,
        };
        let next = Self {
            before: [sound, last],
            ..self
        };
        (next, thin)
    }
}

impl Model for Shaker {
    type Settings = Settings;

    fn settings(&self, note: &Note, [pieces, size, length, _]: Knobs) -> Settings {
        let kind = self.kind;
        let pieces = (kind.pieces * by_ratio(0.1, 5.0, pieces)).clamp(FEWEST_PIECES, MOST_PIECES);
        let longer = by_ratio(0.2, 5.0, length);
        let stk_samples = note.stk_samples();
        Settings {
            chance: pieces / MOST_PIECES * stk_samples,
            loud: kind.loud / kind.crowd(pieces / MOST_PIECES),
            energy_left: kind.energy_left.powf(stk_samples / longer),
            stopped_left: left(STOPPED_SECONDS, note.dt()),
            hits_left: kind.hits_left.powf(stk_samples),
            higher: (note.hz / MIDDLE_C * by_ratio(2.0, 0.5, size)).clamp(0.25, 3.0),
            stk_samples,
            dt: note.dt(),
        }
    }

    fn step(self, _: &Lines, now: &Settings, held: bool) -> Stepped<Self> {
        let (chance, seed) = prng_next(self.seed);
        let kept = if held {
            now.energy_left
        } else {
            now.stopped_left
        };
        let fading = Self {
            seed,
            energy: self.energy * kept,
            hits: self.hits * now.hits_left,
            ..self
        };
        let (rung, sound) = if fading.is_driven() && (self.is_new || chance < now.chance) {
            let (hit, only) = fading.hit(now).choosing();
            hit.ringing(hit.hits * now.loud, only)
        } else {
            fading.ringing(0.0, Some(MOST_TONES))
        };
        let (model, sound) = rung.thinned(sound);
        Stepped {
            model,
            sound,
            into: [0.0; 2],
        }
    }

    fn is_driven(&self) -> bool {
        self.energy > LEAST_ENERGY
    }
}
