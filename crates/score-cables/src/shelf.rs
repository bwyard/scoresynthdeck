use crate::unit::Unit;
use crate::{Module, PatchOf};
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

impl Stock {
    /// Exactly what this patch needs. `modes` is for each resonator.
    #[must_use]
    pub fn of<const BOXES: usize, const CABLES: usize, const MOVERS: usize, const LOOPS: usize>(
        patch: &PatchOf<BOXES, CABLES, MOVERS, LOOPS>,
        modes: usize,
    ) -> Self {
        let mut stock = Self {
            echoes: 0,
            reverbs: 0,
            grains: 0,
            resonators: 0,
            modes,
            rotaries: 0,
            choruses: 0,
            flangers: 0,
            phasers: 0,
            distortions: 0,
        };
        for (_, module) in patch.boxes() {
            let count = match module {
                Module::Echo(_) => &mut stock.echoes,
                Module::Reverb(_) => &mut stock.reverbs,
                Module::Grains(_) => &mut stock.grains,
                Module::Resonator(_) => &mut stock.resonators,
                Module::Rotary(_) => &mut stock.rotaries,
                Module::Chorus(_) => &mut stock.choruses,
                Module::Flanger(_) => &mut stock.flangers,
                Module::Phaser(_) => &mut stock.phasers,
                Module::Distortion(_) => &mut stock.distortions,
                Module::Svf(_) | Module::Level(_) => continue,
            };
            *count += 1;
        }
        stock
    }
}

/// Boxes that wait to be used. It takes all memory in `new`. After that, boxes only move out and in again.
///
/// One can serve all chains for ever. Or a host makes one for each new patch, away from the sound thread, with
/// [`Stock::of`], and gives it to `step` in the place of the one before. The boxes that stay in the patch keep their sound,
/// only new ones are taken from it, and those that leave go to it. The shelf before can be thrown away then, elsewhere.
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

/// Room for boxes that another shelf had.
const ROOM: usize = 16;

#[allow(clippy::vec_box, reason = "as above")]
fn many<T>(count: usize, new: impl Fn() -> T) -> Vec<Box<T>> {
    let mut all = Vec::with_capacity(count + ROOM);
    all.extend((0..count).map(|_| Box::new(new())));
    all
}

/// Without room for it the box is gone. That never happens to a shelf that is the only one, or that serves one chain.
#[allow(clippy::vec_box, reason = "as above")]
fn keep<T>(all: &mut Vec<Box<T>>, own: Box<T>) {
    debug_assert!(all.len() < all.capacity(), "no room for a box");
    if all.len() < all.capacity() {
        all.push(own);
    }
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
            Module::Svf(settings) => Unit::svf(settings),
            Module::Level(settings) => Unit::level(settings),
        };
        unit.silence();
        unit.jump_to(module);
        Some(unit)
    }

    pub(crate) fn give_back(&mut self, unit: Unit) {
        match unit {
            Unit::Echo(own) => keep(&mut self.echoes, own),
            Unit::Reverb(own) => keep(&mut self.reverbs, own),
            Unit::Grains(own) => keep(&mut self.grains, own),
            Unit::Resonator(own) => keep(&mut self.resonators, own),
            Unit::Rotary(own) => keep(&mut self.rotaries, own),
            Unit::Chorus(own) => keep(&mut self.choruses, own),
            Unit::Flanger(own) => keep(&mut self.flangers, own),
            Unit::Phaser(own) => keep(&mut self.phasers, own),
            Unit::Distortion(own) => keep(&mut self.distortions, own),
            Unit::Svf { .. } | Unit::Level { .. } => {}
        }
    }
}
