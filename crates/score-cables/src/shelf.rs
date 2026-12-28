use crate::Module;
use crate::unit::Unit;
use score_effects::{
    Chorus, ChorusSettings, Distortion, DistortionSettings, Echo, EchoSettings, Flanger,
    FlangerSettings, Grains, GrainsSettings, Phaser, PhaserSettings, Resonator, ResonatorSettings,
    Reverb, ReverbSettings, Rotary, RotarySettings,
};

/// Seconds that echoes and grains can look back.
const LONGEST: f32 = 4.0;
/// So that grains are the same every time.
const SEED: u32 = 1;

/// How many boxes of each kind there are for all chains together. Filters and levels need no memory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stock {
    pub echoes: usize,
    pub reverbs: usize,
    pub grains: usize,
    pub resonators: usize,
    /// From 8 to 64, for each resonator.
    pub modes: usize,
    pub rotaries: usize,
    pub choruses: usize,
    pub flangers: usize,
    pub phasers: usize,
    pub distortions: usize,
}

impl Default for Stock {
    fn default() -> Self {
        Self {
            echoes: 12,
            reverbs: 8,
            grains: 4,
            resonators: 4,
            modes: 32,
            rotaries: 8,
            choruses: 12,
            flangers: 8,
            phasers: 8,
            distortions: 16,
        }
    }
}

/// Boxes that wait to be used. It takes all memory in `new`. After that, boxes only move out and in again.
#[allow(
    clippy::vec_box,
    reason = "some are large, and a box moves without copying what is in it"
)]
#[derive(Debug)]
pub struct Shelf {
    echoes: Vec<Box<Echo>>,
    reverbs: Vec<Box<Reverb>>,
    grains: Vec<Box<Grains>>,
    resonators: Vec<Box<Resonator>>,
    rotaries: Vec<Box<Rotary>>,
    choruses: Vec<Box<Chorus>>,
    flangers: Vec<Box<Flanger>>,
    phasers: Vec<Box<Phaser>>,
    distortions: Vec<Box<Distortion>>,
}

#[allow(clippy::vec_box, reason = "as above")]
fn many<T>(count: usize, new: impl Fn() -> T) -> Vec<Box<T>> {
    (0..count).map(|_| Box::new(new())).collect()
}

impl Shelf {
    #[must_use]
    pub fn new(stock: Stock, rate: f32) -> Self {
        Self {
            echoes: many(stock.echoes, || {
                Echo::new(EchoSettings::default(), LONGEST, rate)
            }),
            reverbs: many(stock.reverbs, || {
                Reverb::new(ReverbSettings::default(), rate)
            }),
            grains: many(stock.grains, || {
                Grains::new(GrainsSettings::default(), LONGEST, SEED, rate)
            }),
            resonators: many(stock.resonators, || {
                Resonator::new(ResonatorSettings::default(), stock.modes, rate)
            }),
            rotaries: many(stock.rotaries, || {
                Rotary::new(RotarySettings::default(), rate)
            }),
            choruses: many(stock.choruses, || {
                Chorus::new(ChorusSettings::default(), rate)
            }),
            flangers: many(stock.flangers, || {
                Flanger::new(FlangerSettings::default(), rate)
            }),
            phasers: many(stock.phasers, || {
                Phaser::new(PhaserSettings::default(), rate)
            }),
            distortions: many(stock.distortions, || {
                Distortion::new(DistortionSettings::default(), rate)
            }),
        }
    }

    /// Nothing when all boxes of this kind are in use.
    pub(crate) fn take(&mut self, module: Module) -> Option<Unit> {
        let mut unit = match module {
            Module::Echo(_) => Unit::Echo(self.echoes.pop()?),
            Module::Reverb(_) => Unit::Reverb(self.reverbs.pop()?),
            Module::Grains(_) => Unit::Grains(self.grains.pop()?),
            Module::Resonator(_) => Unit::Resonator(self.resonators.pop()?),
            Module::Rotary(_) => Unit::Rotary(self.rotaries.pop()?),
            Module::Chorus(_) => Unit::Chorus(self.choruses.pop()?),
            Module::Flanger(_) => Unit::Flanger(self.flangers.pop()?),
            Module::Phaser(_) => Unit::Phaser(self.phasers.pop()?),
            Module::Distortion(_) => Unit::Distortion(self.distortions.pop()?),
            Module::Filter(settings) => Unit::filter(settings),
            Module::Level(settings) => Unit::level(settings),
        };
        unit.silence();
        unit.jump_to(module);
        Some(unit)
    }

    pub(crate) fn give_back(&mut self, unit: Unit) {
        match unit {
            Unit::Echo(own) => self.echoes.push(own),
            Unit::Reverb(own) => self.reverbs.push(own),
            Unit::Grains(own) => self.grains.push(own),
            Unit::Resonator(own) => self.resonators.push(own),
            Unit::Rotary(own) => self.rotaries.push(own),
            Unit::Chorus(own) => self.choruses.push(own),
            Unit::Flanger(own) => self.flangers.push(own),
            Unit::Phaser(own) => self.phasers.push(own),
            Unit::Distortion(own) => self.distortions.push(own),
            Unit::Filter { .. } | Unit::Level { .. } => {}
        }
    }
}
