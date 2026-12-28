use crate::{FilterKind, FilterSettings, Frame, LevelSettings, Module, TICK, times};
use prime_signal::{SvfState, svf_step};
use score_effects::{Chorus, Distortion, Echo, Flanger, Grains, Phaser, Resonator, Reverb, Rotary};

/// A value that goes to the next one in a straight line, over one tick.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Line {
    now: f32,
    step: f32,
}

impl Line {
    fn at(now: f32) -> Self {
        Self { now, step: 0.0 }
    }

    /// Where it is after this tick: some part of the way.
    fn head_for(&mut self, wanted: f32, part: f32) {
        self.step = (wanted - self.now) * part / TICK as f32;
    }

    fn next(&mut self) -> f32 {
        self.now += self.step;
        self.now
    }
}

/// A box at work.
#[derive(Debug)]
pub(crate) enum Unit {
    Echo(Box<Echo>),
    Reverb(Box<Reverb>),
    Grains(Box<Grains>),
    Resonator(Box<Resonator>),
    Rotary(Box<Rotary>),
    Chorus(Box<Chorus>),
    Flanger(Box<Flanger>),
    Phaser(Box<Phaser>),
    Distortion(Box<Distortion>),
    Filter {
        states: [SvfState; 2],
        /// In octaves above 1 Hz.
        pitch: Line,
        ring: Line,
    },
    /// What the left gives to the left and to the right, and then what the right gives to them.
    Level {
        gains: [Line; 4],
    },
}

/// All of the sound can go to one side.
fn gains(LevelSettings { level, place }: LevelSettings) -> [f32; 4] {
    let [to_left, to_right] = [(-place).max(0.0), place.max(0.0)];
    // Two sides that are alike add up. This keeps their power.
    let level = level / (1.0 + place.abs()).sqrt();
    [1.0 - to_right, to_right, to_left, 1.0 - to_left].map(|gain| gain * level)
}

impl Unit {
    pub fn filter(settings: FilterSettings) -> Self {
        Self::Filter {
            states: [SvfState::REST; 2],
            pitch: Line::at(settings.pitch.max(1.0).log2()),
            ring: Line::at(settings.ring),
        }
    }

    pub fn level(settings: LevelSettings) -> Self {
        Self::Level {
            gains: gains(settings).map(Line::at),
        }
    }

    pub fn silence(&mut self) {
        match self {
            Self::Echo(own) => own.silence(),
            Self::Reverb(own) => own.silence(),
            Self::Grains(own) => own.silence(),
            Self::Resonator(own) => own.silence(),
            Self::Rotary(own) => own.silence(),
            Self::Chorus(own) => own.silence(),
            Self::Flanger(own) => own.silence(),
            Self::Phaser(own) => own.silence(),
            Self::Distortion(own) => own.silence(),
            Self::Filter { states, .. } => *states = [SvfState::REST; 2],
            Self::Level { .. } => {}
        }
    }

    pub fn jump_to(&mut self, module: Module) {
        match (self, module) {
            (Self::Echo(own), Module::Echo(to)) => own.jump_to(to),
            (Self::Reverb(own), Module::Reverb(to)) => own.jump_to(to),
            (Self::Grains(own), Module::Grains(to)) => own.jump_to(to),
            (Self::Resonator(own), Module::Resonator(to)) => own.jump_to(to),
            (Self::Rotary(own), Module::Rotary(to)) => own.jump_to(to),
            (Self::Chorus(own), Module::Chorus(to)) => own.jump_to(to),
            (Self::Flanger(own), Module::Flanger(to)) => own.jump_to(to),
            (Self::Phaser(own), Module::Phaser(to)) => own.jump_to(to),
            (Self::Distortion(own), Module::Distortion(to)) => own.jump_to(to),
            (Self::Filter { pitch, ring, .. }, Module::Filter(to)) => {
                *pitch = Line::at(to.pitch.max(1.0).log2());
                *ring = Line::at(to.ring);
            }
            (Self::Level { gains: own }, Module::Level(to)) => *own = gains(to).map(Line::at),
            _ => {}
        }
    }

    /// For what has no glide of its own. `part` is how much of the way it goes in one tick.
    pub fn tick(&mut self, module: Module, part: f32) {
        match (self, module) {
            (Self::Filter { pitch, ring, .. }, Module::Filter(to)) => {
                pitch.head_for(to.pitch.max(1.0).log2(), part);
                ring.head_for(to.ring, part);
            }
            (Self::Level { gains: own }, Module::Level(to)) => {
                for (own, to) in own.iter_mut().zip(gains(to)) {
                    own.head_for(to, part);
                }
            }
            _ => {}
        }
    }

    pub fn step(&mut self, input: Frame, module: Module, seconds: f64, rate: f32) -> Frame {
        match (self, module) {
            (Self::Echo(own), Module::Echo(to)) => own.step(input, to),
            (Self::Reverb(own), Module::Reverb(to)) => own.step(input, to),
            (Self::Grains(own), Module::Grains(to)) => own.step(input, to),
            (Self::Resonator(own), Module::Resonator(to)) => own.step(input, to),
            (Self::Rotary(own), Module::Rotary(to)) => own.step_at(input, to, seconds),
            (Self::Chorus(own), Module::Chorus(to)) => own.step_at(input, to, seconds),
            (Self::Flanger(own), Module::Flanger(to)) => own.step_at(input, to, seconds),
            (Self::Phaser(own), Module::Phaser(to)) => own.step_at(input, to, seconds),
            (Self::Distortion(own), Module::Distortion(to)) => own.step(input, to),
            (
                Self::Filter {
                    states,
                    pitch,
                    ring,
                },
                Module::Filter(to),
            ) => {
                let (hertz, ring) = (pitch.next().exp2(), ring.next());
                let [left, right] = input;
                let [a, b] = states;
                [(a, left), (b, right)].map(|(state, x)| {
                    let (out, next) = svf_step(*state, x, hertz, ring, rate);
                    *state = next;
                    match to.kind {
                        FilterKind::Low => out.low,
                        FilterKind::Band => out.band / ring,
                        FilterKind::High => out.high,
                    }
                })
            }
            (Self::Level { gains }, _) => {
                let [left, to_right, to_left, right] = gains.each_mut().map(Line::next);
                let [a, b] = input;
                [a * left + b * to_left, a * to_right + b * right]
            }
            _ => times(input, 0.0),
        }
    }
}
