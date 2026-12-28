//! Patches that nobody would make: whatever is in them, they stay bounded and end.
#![allow(clippy::cast_precision_loss, clippy::indexing_slicing)]

use prime_random::prng_next;
use score_cables::{
    Cause, Chain, Clock, Dial, End, Every, Frame, Held, Hit, Host, Id, LevelSettings, Module,
    Mover, Now, Patch, Shape, Shelf, Stock, SvfKind, SvfSettings, Target,
};
use score_effects::{
    ChorusSettings, Curve, DistortionSettings, EchoSettings, FlangerSettings, GrainsSettings,
    PhaserSettings, ResonatorSettings, ReverbSettings, RotarySettings,
};

const RATE: f32 = 48_000.0;
const SECOND: u64 = 48_000;
/// Twice full level, and what rounding adds.
/// Seconds. A hall of 30 seconds that is made much louder behind it takes that long until nothing at all is left.
const LONGEST: u64 = 180;
const LOUDEST: f32 = 2.000_1;

const DIALS: [Dial; 24] = [
    Dial::Amount,
    Dial::Time,
    Dial::Repeats,
    Dial::Length,
    Dial::Brightness,
    Dial::Size,
    Dial::Wait,
    Dial::Density,
    Dial::Pitch,
    Dial::Scatter,
    Dial::Spread,
    Dial::Structure,
    Dial::Position,
    Dial::Boost,
    Dial::Speed,
    Dial::Rate,
    Dial::Depth,
    Dial::Voices,
    Dial::Stages,
    Dial::Feedback,
    Dial::Drive,
    Dial::Ring,
    Dial::Level,
    Dial::Place,
];

struct Dice(u32);

impl Dice {
    fn part(&mut self) -> f32 {
        let (x, next) = prng_next(self.0);
        self.0 = next;
        x
    }

    fn of(&mut self, count: usize) -> usize {
        ((self.part() * count as f32) as usize).min(count - 1)
    }

    fn module(&mut self) -> Module {
        let curve = [Curve::Soft, Curve::Hard, Curve::Fold, Curve::Warm][self.of(4)];
        let kind = [SvfKind::Low, SvfKind::Band, SvfKind::High][self.of(3)];
        let module = [
            Module::Echo(EchoSettings::default()),
            Module::Reverb(ReverbSettings::default()),
            Module::Grains(GrainsSettings::default()),
            Module::Resonator(ResonatorSettings::default()),
            Module::Rotary(RotarySettings::default()),
            Module::Chorus(ChorusSettings::default()),
            Module::Flanger(FlangerSettings::default()),
            Module::Phaser(PhaserSettings::default()),
            Module::Distortion(DistortionSettings {
                curve,
                ..DistortionSettings::default()
            }),
            Module::Svf(SvfSettings {
                kind,
                ..SvfSettings::default()
            }),
            Module::Level(LevelSettings::default()),
        ][self.of(11)];
        DIALS.into_iter().fold(module, |module, dial| {
            let to = self.value(module, dial);
            to.map_or(module, |to| module.with(dial, to))
        })
    }

    /// Often at an end.
    fn value(&mut self, module: Module, dial: Dial) -> Option<f32> {
        let range = module.range(dial)?;
        let part = (self.part() * 1.6 - 0.3).clamp(0.0, 1.0);
        Some(range.least + (range.most - range.least) * part)
    }

    fn end(&mut self, ids: &[Id], other: End) -> End {
        match self.of(ids.len() + 1) {
            0 => other,
            at => End::Box(ids[at - 1]),
        }
    }

    fn patch(&mut self) -> Patch {
        let mut patch = Patch::default();
        for _ in 0..=self.of(12) {
            let module = self.module();
            patch = patch.put(module).map_or(patch, |(patch, _)| patch);
        }
        let ids: Vec<Id> = patch.boxes().map(|(id, _)| id).collect();
        for _ in 0..30 {
            let (from, to) = (self.end(&ids, End::In), self.end(&ids, End::Out));
            patch = patch.join(from, to, self.part() * 1.3).unwrap_or(patch);
        }
        for _ in 0..8 {
            let every = match self.of(2) {
                0 => Every::Seconds(f64::from(self.part())),
                _ => Every::Beats(f64::from(self.part()) * 4.0),
            };
            let [up, stay, down] = [self.part(), self.part(), self.part()].map(|x| x * 0.2);
            let cause = [
                Cause::Wave {
                    shape: [Shape::Smooth, Shape::Zigzag, Shape::Jump][self.of(3)],
                    every,
                },
                Cause::Chance {
                    every,
                    seed: 7,
                    is_jumping: self.part() < 0.5,
                },
                Cause::Hit {
                    from: 0,
                    up,
                    stay,
                    down,
                },
                Cause::Hit {
                    from: 1,
                    up,
                    stay,
                    down,
                },
                Cause::Loudness { up, down },
            ][self.of(5)];
            let to = if self.of(3) == 0 {
                let at = self.of(patch.cables().count().max(1));
                let cable = patch.cables().nth(at);
                let [from, to] = cable.map_or([End::In, End::Out], |own| [own.from, own.to]);
                Target::Cable(from, to)
            } else {
                Target::Dial(ids[self.of(ids.len())], DIALS[self.of(DIALS.len())])
            };
            let mover = Mover {
                cause,
                to,
                toward: self.part() * 100.0,
            };
            patch = patch.moving(mover).unwrap_or(patch);
        }
        patch
    }
}

fn shelf() -> Shelf {
    let stock = Stock {
        resonators: 3,
        modes: 16,
        ..Stock::default()
    };
    Shelf::new(stock, RATE)
}

const NOTE: Hit = Hit { from: 0, hard: 0.9 };
const KICK: Hit = Hit { from: 1, hard: 1.0 };

fn at(sample: u64, held: Held) -> Now<'static> {
    let hits: &[Hit] = match (sample.is_multiple_of(9_001), sample.is_multiple_of(22_000)) {
        (true, true) => &[NOTE, KICK],
        (true, false) => &[NOTE],
        (false, true) => &[KICK],
        (false, false) => &[],
    };
    Now {
        sample,
        clock: Clock {
            beat: 0.0,
            at: 0,
            beats_per_second: 2.2,
        },
        hits,
        held,
    }
}

/// A loud buzz with gaps in it.
fn buzz(sample: u64) -> Frame {
    let on = (sample / 6_000).is_multiple_of(2);
    let x = (sample % 217) as f32 / 108.0 - 1.0;
    if on { [x, -0.7 * x] } else { [0.0; 2] }
}

#[test]
fn wild_patches_change_while_they_play_and_then_end() {
    let mut shelf = shelf();
    for seed in 1..=40 {
        let (mut dice, mut chain) = (Dice(seed * 7_919), Chain::new(RATE, Host::default()));
        let mut patch = dice.patch();
        let mut held = Held::default();
        for n in 0..4 * SECOND {
            if n.is_multiple_of(20_011) {
                patch = if dice.part() < 0.5 {
                    dice.patch()
                } else {
                    let gone = patch.boxes().nth(dice.of(4)).map(|(id, _)| id);
                    gone.map_or(patch, |id| patch.remove(id))
                };
                held = Held {
                    throw: dice.part() < 0.3,
                    freeze: dice.part() < 0.3,
                };
            }
            // Somebody jumps in the song.
            let sample = if n > 3 * SECOND { n * 3 } else { n };
            let [a, b] = chain.step(buzz(n), &patch, &at(sample, held), &mut shelf);
            assert!(
                a.abs() <= LOUDEST && b.abs() <= LOUDEST,
                "{seed} at {n}: {a} {b}"
            );
        }
        let quiet = (0..LONGEST * SECOND).find(|n| {
            chain.step([0.0; 2], &patch, &at(*n, Held::default()), &mut shelf);
            chain.is_silent()
        });
        assert!(quiet.is_some(), "{seed} never ends: {patch:#?}");
        // All boxes go back.
        for n in 0..32 {
            chain.step(
                [0.0; 2],
                &Patch::default(),
                &at(n, Held::default()),
                &mut shelf,
            );
        }
    }
}

/// Four loops with all that makes them loud, for a minute.
#[test]
fn the_worst_loops_stay_bounded_for_a_minute_and_end() {
    let ring = Module::Svf(SvfSettings {
        kind: SvfKind::Low,
        pitch: 300.0,
        ring: 8.0,
    });
    let crush = |curve| {
        Module::Distortion(DistortionSettings {
            amount: 1.0,
            drive: 1.0,
            curve,
        })
    };
    let echo = Module::Echo(EchoSettings {
        amount: 1.0,
        time: 0.2,
        repeats: 0.95,
    });
    let hall = Module::Reverb(ReverbSettings {
        amount: 1.0,
        length: 30.0,
        brightness: 1.0,
        size: 0.0,
        wait: 0.0,
    });
    let up = Module::Grains(GrainsSettings {
        amount: 1.0,
        pitch: 12.0,
        ..GrainsSettings::default()
    });
    let loud = Module::Level(LevelSettings {
        level: 4.0,
        place: 0.0,
    });
    let sets = [
        [echo, ring, crush(Curve::Soft), loud],
        [hall, up, loud, crush(Curve::Hard)],
        [ring, ring, ring, loud],
        [hall, echo, crush(Curve::Warm), loud],
    ];
    let mut shelf = shelf();
    for set in sets {
        let mut patch = Patch::default();
        for module in set {
            patch = patch.put(module).unwrap().0;
        }
        let ids: Vec<End> = patch.boxes().map(|(id, _)| End::Box(id)).collect();
        for two in ids.windows(2) {
            patch = patch.join(two[0], two[1], 1.0).unwrap();
        }
        for id in &ids {
            patch = patch.join(ids[3], *id, 1.0).unwrap();
        }
        patch = patch
            .join(End::In, ids[0], 1.0)
            .and_then(|patch| patch.join(ids[3], End::Out, 1.0))
            .unwrap();
        let mut chain = Chain::new(RATE, Host::default());
        let mut energy = 0.0_f64;
        for n in 0..60 * SECOND {
            let [a, b] = chain.step(buzz(n), &patch, &at(n, Held::default()), &mut shelf);
            assert!(a.abs() <= LOUDEST && b.abs() <= LOUDEST, "{n}: {a} {b}");
            energy += f64::from(a * a);
        }
        assert!(energy > 1.0);
        let quiet = (0..LONGEST * SECOND).find(|n| {
            chain.step([0.0; 2], &patch, &at(*n, Held::default()), &mut shelf);
            chain.is_silent()
        });
        assert!(quiet.is_some(), "{set:?} never ends");
        for n in 0..32 {
            chain.step(
                [0.0; 2],
                &Patch::default(),
                &at(n, Held::default()),
                &mut shelf,
            );
        }
    }
}
