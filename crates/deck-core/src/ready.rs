//! Effects that are ready to use. Each has four sliders, and each slider turns one or two things in its boxes.

use score_cables::effects::{
    ChorusSettings, Curve, DistortionSettings, EchoSettings, FlangerSettings, GrainsSettings,
    PhaserSettings, ResonatorSettings, ReverbSettings, RotarySettings,
};
use score_cables::{
    Cause, Dial, End, Every, Id, LevelSettings, Module, Mover, Patch, Shape, SvfKind, SvfSettings,
    Target,
};

use crate::rig::{KICK, OWN};

/// How far apart echoes can be, in beats.
pub const BEATS: [f32; 6] = [0.25, 1.0 / 3.0, 0.5, 0.75, 1.0, 2.0];

/// Something in the boxes that a slider can turn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum What {
    Dial(u8, Dial),
    /// How much goes through a cable.
    Cable(End, End),
    /// The time of an echo goes through [`BEATS`].
    Beats(u8),
    /// Where a mover leads, how long it rises and how long it stays there.
    Toward(u8),
    Rise(u8),
    Stay(u8),
}

/// From one value to another, while a slider goes from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SliderTurn {
    pub what: What,
    pub from: f32,
    pub to: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slider {
    pub name: &'static str,
    /// Where it is at first.
    pub first: f32,
    pub turns: &'static [SliderTurn],
}

/// An effect by its name.
#[derive(Clone, Copy, Debug)]
pub struct Ready {
    pub name: &'static str,
    pub sliders: [Slider; 4],
    boxes: fn() -> Vec<Module>,
    cables: &'static [(End, End, f32)],
    movers: &'static [Mover],
}

const IN: End = End::In;
const OUT: End = End::Out;
const A: End = End::Box(Id(0));
const B: End = End::Box(Id(1));
const C: End = End::Box(Id(2));
const D: End = End::Box(Id(3));

const fn slider(name: &'static str, first: f32, turns: &'static [SliderTurn]) -> Slider {
    Slider { name, first, turns }
}

const fn turn(what: What, from: f32, to: f32) -> SliderTurn {
    SliderTurn { what, from, to }
}

const fn amount(turns: &'static [SliderTurn]) -> Slider {
    slider("Amount", 0.4, turns)
}

const INTO: &[SliderTurn] = &[turn(What::Cable(IN, A), 0.0, 1.0)];
const TIME: Slider = slider("Time", 0.58, &[turn(What::Beats(0), 0.0, 1.0)]);

const fn mover(cause: Cause, to: u8, dial: Dial, toward: f32) -> Mover {
    Mover {
        cause,
        to: Target::Dial(Id(to), dial),
        toward,
    }
}

const fn wave(beats: f64) -> Cause {
    Cause::Wave {
        shape: Shape::Smooth,
        every: Every::Beats(beats),
    }
}

fn echo() -> Module {
    Module::Echo(EchoSettings {
        amount: 1.0,
        time: 0.375,
        repeats: 0.0,
    })
}

fn room(length: f32, size: f32, brightness: f32) -> Module {
    Module::Reverb(ReverbSettings {
        amount: 1.0,
        length,
        brightness,
        size,
        wait: 0.0,
    })
}

fn filter(kind: SvfKind, pitch: f32) -> Module {
    Module::Svf(SvfSettings {
        kind,
        pitch,
        ring: 0.7,
    })
}

fn bend(curve: Curve, amount: f32, drive: f32) -> Module {
    Module::Distortion(DistortionSettings {
        amount,
        drive,
        curve,
    })
}

fn level(level: f32, place: f32) -> Module {
    Module::Level(LevelSettings { level, place })
}

fn grains(pitch: f32) -> GrainsSettings {
    GrainsSettings {
        amount: 1.0,
        pitch,
        density: 6.0,
        ..GrainsSettings::default()
    }
}

fn body(pitch: f32, structure: f32, length: f32) -> Module {
    Module::Resonator(ResonatorSettings {
        amount: 1.0,
        pitch,
        structure,
        length,
        boost: 12.0,
        ..ResonatorSettings::default()
    })
}

const HALL: [Slider; 4] = [
    amount(INTO),
    slider(
        "Length",
        0.4,
        &[turn(What::Dial(0, Dial::Length), 1.0, 14.0)],
    ),
    slider("Octaves", 0.5, &[turn(What::Cable(B, A), 0.0, 0.7)]),
    slider(
        "Bright",
        0.5,
        &[turn(What::Dial(0, Dial::Brightness), 0.0, 1.0)],
    ),
];
const HALL_CABLES: &[(End, End, f32)] = &[
    (IN, OUT, 1.0),
    (IN, A, 0.4),
    (A, OUT, 1.0),
    (A, B, 1.0),
    (B, A, 0.35),
];

/// In the order of the list on the page.
pub const READY: [Ready; 21] = [
    Ready {
        name: "Dub echo",
        sliders: [
            amount(INTO),
            TIME,
            slider("Repeats", 0.7, &[turn(What::Cable(C, A), 0.0, 0.75)]),
            slider(
                "Dark",
                0.35,
                &[
                    turn(What::Dial(1, Dial::Pitch), 6_000.0, 300.0),
                    turn(What::Toward(0), 12_000.0, 900.0),
                ],
            ),
        ],
        boxes: || {
            vec![
                echo(),
                filter(SvfKind::Low, 2_000.0),
                bend(Curve::Warm, 0.5, 0.1),
            ]
        },
        cables: &[
            (IN, OUT, 1.0),
            (IN, A, 0.4),
            (A, B, 1.0),
            (B, C, 1.0),
            (C, A, 0.5),
            (C, OUT, 1.0),
        ],
        movers: &[mover(wave(4.0), 1, Dial::Pitch, 5_000.0)],
    },
    Ready {
        name: "Clean echo",
        sliders: [
            amount(INTO),
            TIME,
            slider(
                "Repeats",
                0.4,
                &[turn(What::Dial(0, Dial::Repeats), 0.0, 0.9)],
            ),
            slider(
                "Bright",
                1.0,
                &[turn(What::Dial(1, Dial::Pitch), 800.0, 20_000.0)],
            ),
        ],
        boxes: || vec![echo(), filter(SvfKind::Low, 20_000.0)],
        cables: &[(IN, OUT, 1.0), (IN, A, 0.4), (A, B, 1.0), (B, OUT, 1.0)],
        movers: &[],
    },
    Ready {
        name: "Wide ping-pong",
        sliders: [
            amount(INTO),
            slider(
                "Time",
                0.42,
                &[
                    turn(What::Beats(0), 0.0, 1.0),
                    turn(What::Beats(1), 0.0, 1.0),
                ],
            ),
            slider("Repeats", 0.45, &[turn(What::Cable(B, A), 0.0, 0.9)]),
            slider(
                "Wide",
                1.0,
                &[
                    turn(What::Dial(2, Dial::Place), 0.0, -1.0),
                    turn(What::Dial(3, Dial::Place), 0.0, 1.0),
                ],
            ),
        ],
        boxes: || vec![echo(), echo(), level(1.0, -1.0), level(1.0, 1.0)],
        cables: &[
            (IN, OUT, 1.0),
            (IN, A, 0.4),
            (A, B, 0.8),
            (B, A, 0.5),
            (A, C, 1.0),
            (B, D, 1.0),
            (C, OUT, 1.0),
            (D, OUT, 1.0),
        ],
        movers: &[],
    },
    Ready {
        name: "Dark tape",
        sliders: [
            amount(INTO),
            TIME,
            slider("Repeats", 0.6, &[turn(What::Cable(C, A), 0.0, 0.9)]),
            slider("Wobble", 0.4, &[turn(What::Dial(1, Dial::Depth), 0.0, 1.0)]),
        ],
        boxes: || {
            let chorus = Module::Chorus(ChorusSettings {
                amount: 0.5,
                rate: 0.6,
                depth: 0.4,
                voices: 2.0,
            });
            vec![echo(), chorus, filter(SvfKind::Low, 1_800.0)]
        },
        cables: &[
            (IN, OUT, 1.0),
            (IN, A, 0.4),
            (A, B, 1.0),
            (B, C, 1.0),
            (C, A, 0.5),
            (C, OUT, 1.0),
        ],
        movers: &[],
    },
    Ready {
        name: "Tape wobble",
        sliders: [
            slider(
                "Amount",
                1.0,
                &[turn(What::Dial(0, Dial::Amount), 0.0, 1.0)],
            ),
            slider("Speed", 0.5, &[turn(What::Dial(0, Dial::Rate), 0.1, 4.0)]),
            slider(
                "Depth",
                0.4,
                &[
                    turn(What::Dial(0, Dial::Depth), 0.0, 0.6),
                    turn(What::Toward(0), 0.1, 1.0),
                ],
            ),
            slider(
                "Dull",
                0.3,
                &[turn(What::Dial(1, Dial::Pitch), 20_000.0, 1_500.0)],
            ),
        ],
        boxes: || {
            let chorus = Module::Chorus(ChorusSettings {
                amount: 1.0,
                rate: 0.6,
                depth: 0.3,
                voices: 2.0,
            });
            vec![chorus, filter(SvfKind::Low, 9_000.0)]
        },
        cables: &[(IN, A, 1.0), (A, B, 1.0), (B, OUT, 1.0)],
        movers: &[mover(
            Cause::Chance {
                every: Every::Seconds(1.5),
                seed: 11,
                is_jumping: false,
            },
            0,
            Dial::Depth,
            0.5,
        )],
    },
    Ready {
        name: "Small room",
        sliders: [
            amount(INTO),
            slider(
                "Length",
                0.4,
                &[turn(What::Dial(0, Dial::Length), 0.2, 1.5)],
            ),
            slider(
                "Bright",
                0.6,
                &[turn(What::Dial(0, Dial::Brightness), 0.0, 1.0)],
            ),
            slider("Wait", 0.0, &[turn(What::Dial(0, Dial::Wait), 0.0, 0.1)]),
        ],
        boxes: || vec![room(0.6, 0.15, 0.6)],
        cables: &[(IN, OUT, 1.0), (IN, A, 0.4), (A, OUT, 1.0)],
        movers: &[],
    },
    Ready {
        name: "Big hall",
        sliders: [
            amount(INTO),
            slider(
                "Length",
                0.4,
                &[turn(What::Dial(0, Dial::Length), 2.0, 20.0)],
            ),
            slider(
                "Bright",
                0.4,
                &[turn(What::Dial(0, Dial::Brightness), 0.0, 1.0)],
            ),
            slider("Wait", 0.2, &[turn(What::Dial(0, Dial::Wait), 0.0, 0.2)]),
        ],
        boxes: || vec![room(5.0, 1.0, 0.4)],
        cables: &[(IN, OUT, 1.0), (IN, A, 0.4), (A, OUT, 1.0)],
        movers: &[],
    },
    Ready {
        name: "Short bright room",
        sliders: [
            amount(INTO),
            slider(
                "Length",
                0.5,
                &[turn(What::Dial(1, Dial::Length), 0.3, 2.5)],
            ),
            slider(
                "Bright",
                0.9,
                &[turn(What::Dial(1, Dial::Brightness), 0.0, 1.0)],
            ),
            slider(
                "Thin",
                0.5,
                &[turn(What::Dial(0, Dial::Pitch), 40.0, 1_200.0)],
            ),
        ],
        boxes: || vec![filter(SvfKind::High, 220.0), room(0.9, 0.05, 0.9)],
        cables: &[(IN, OUT, 1.0), (IN, A, 0.4), (A, B, 1.0), (B, OUT, 1.0)],
        movers: &[],
    },
    Ready {
        name: "Metal room",
        sliders: [
            amount(INTO),
            slider(
                "Pitch",
                0.5,
                &[turn(What::Dial(0, Dial::Pitch), 60.0, 900.0)],
            ),
            slider("Ring", 0.5, &[turn(What::Dial(0, Dial::Length), 0.1, 3.0)]),
            slider(
                "Metal",
                0.8,
                &[turn(What::Dial(0, Dial::Structure), 0.0, 1.0)],
            ),
        ],
        boxes: || vec![body(220.0, 0.8, 0.6), room(1.2, 0.1, 0.8)],
        cables: &[
            (IN, OUT, 1.0),
            (IN, A, 0.4),
            (A, B, 1.0),
            (A, OUT, 0.4),
            (B, OUT, 0.8),
        ],
        movers: &[],
    },
    Ready {
        name: "Shimmer hall",
        sliders: HALL,
        boxes: || vec![room(4.0, 0.9, 0.5), Module::Grains(grains(12.0))],
        cables: HALL_CABLES,
        movers: &[],
    },
    Ready {
        name: "Falling hall",
        sliders: HALL,
        boxes: || vec![room(4.0, 0.9, 0.5), Module::Grains(grains(-12.0))],
        cables: HALL_CABLES,
        movers: &[],
    },
    Ready {
        name: "Slow swell",
        sliders: [
            slider(
                "Amount",
                0.5,
                &[
                    turn(What::Cable(B, OUT), 0.0, 1.0),
                    turn(What::Cable(IN, OUT), 1.0, 0.5),
                ],
            ),
            slider("Rise", 0.4, &[turn(What::Rise(0), 0.05, 2.0)]),
            slider(
                "Length",
                0.4,
                &[turn(What::Dial(1, Dial::Length), 0.8, 8.0)],
            ),
            slider(
                "Bright",
                0.6,
                &[turn(What::Dial(1, Dial::Brightness), 0.0, 1.0)],
            ),
        ],
        boxes: || vec![level(0.0, 0.0), room(2.5, 0.7, 0.6)],
        cables: &[(IN, OUT, 0.5), (IN, A, 1.0), (A, B, 1.0), (B, OUT, 0.7)],
        movers: &[mover(
            Cause::Hit {
                from: OWN,
                up: 0.8,
                stay: 0.5,
                down: 1.0,
            },
            0,
            Dial::Level,
            3.0,
        )],
    },
    Ready {
        name: "Gated snare room",
        sliders: [
            amount(INTO),
            slider("Stay", 0.4, &[turn(What::Stay(0), 0.05, 0.5)]),
            slider("Size", 0.5, &[turn(What::Dial(0, Dial::Size), 0.0, 1.0)]),
            slider(
                "Bright",
                0.7,
                &[turn(What::Dial(0, Dial::Brightness), 0.0, 1.0)],
            ),
        ],
        boxes: || vec![room(3.0, 0.5, 0.7), level(0.0, 0.0)],
        cables: &[(IN, OUT, 1.0), (IN, A, 0.4), (A, B, 1.0), (B, OUT, 1.0)],
        movers: &[mover(
            Cause::Hit {
                from: OWN,
                up: 0.004,
                stay: 0.2,
                down: 0.05,
            },
            1,
            Dial::Level,
            2.0,
        )],
    },
    Ready {
        name: "Frozen pad",
        sliders: [
            amount(INTO),
            slider(
                "Length",
                0.5,
                &[turn(What::Dial(1, Dial::Length), 1.0, 15.0)],
            ),
            slider(
                "Pitch",
                0.5,
                &[turn(What::Dial(0, Dial::Pitch), -12.0, 12.0)],
            ),
            slider("Wide", 1.0, &[turn(What::Dial(0, Dial::Spread), 0.0, 1.0)]),
        ],
        boxes: || {
            let cloud = GrainsSettings {
                time: 0.5,
                size: 0.4,
                density: 12.0,
                scatter: 1.0,
                spread: 1.0,
                ..grains(0.0)
            };
            vec![Module::Grains(cloud), room(5.0, 1.0, 0.4)]
        },
        cables: &[
            (IN, OUT, 1.0),
            (IN, A, 0.4),
            (A, B, 0.6),
            (A, OUT, 0.7),
            (B, OUT, 0.8),
        ],
        movers: &[],
    },
    Ready {
        name: "Cloud",
        sliders: [
            slider(
                "Amount",
                0.4,
                &[
                    turn(What::Cable(IN, A), 0.0, 0.8),
                    turn(What::Cable(IN, B), 0.0, 0.6),
                ],
            ),
            slider(
                "Size",
                0.6,
                &[
                    turn(What::Dial(0, Dial::Size), 0.03, 0.5),
                    turn(What::Dial(1, Dial::Size), 0.03, 0.4),
                ],
            ),
            slider(
                "Chance",
                0.6,
                &[
                    turn(What::Dial(0, Dial::Scatter), 0.0, 1.0),
                    turn(What::Dial(1, Dial::Scatter), 0.0, 1.0),
                ],
            ),
            slider(
                "Late",
                0.4,
                &[
                    turn(What::Dial(0, Dial::Time), 0.03, 1.0),
                    turn(What::Dial(1, Dial::Time), 0.05, 1.5),
                ],
            ),
        ],
        boxes: || vec![Module::Grains(grains(7.0)), Module::Grains(grains(12.0))],
        cables: &[
            (IN, OUT, 1.0),
            (IN, A, 0.3),
            (IN, B, 0.25),
            (A, OUT, 1.0),
            (B, OUT, 1.0),
        ],
        movers: &[],
    },
    Ready {
        name: "Bell body",
        sliders: [
            slider(
                "Amount",
                0.5,
                &[
                    turn(What::Cable(A, OUT), 0.0, 1.0),
                    turn(What::Cable(IN, OUT), 1.0, 0.5),
                ],
            ),
            slider(
                "Pitch",
                0.5,
                &[turn(What::Dial(0, Dial::Pitch), 55.0, 1_760.0)],
            ),
            slider(
                "Length",
                0.5,
                &[turn(What::Dial(0, Dial::Length), 0.2, 8.0)],
            ),
            slider(
                "Metal",
                0.6,
                &[turn(What::Dial(0, Dial::Structure), 0.0, 1.0)],
            ),
        ],
        boxes: || vec![body(311.0, 0.6, 1.3)],
        cables: &[(IN, OUT, 0.5), (IN, A, 1.0), (A, OUT, 0.5)],
        movers: &[],
    },
    Ready {
        name: "Organ speaker",
        sliders: [
            slider(
                "Amount",
                1.0,
                &[turn(What::Dial(1, Dial::Amount), 0.0, 1.0)],
            ),
            slider("Speed", 0.0, &[turn(What::Dial(1, Dial::Speed), 0.0, 1.0)]),
            slider("Depth", 0.7, &[turn(What::Dial(1, Dial::Depth), 0.0, 1.0)]),
            slider("Dirt", 0.3, &[turn(What::Dial(0, Dial::Amount), 0.0, 1.0)]),
        ],
        boxes: || {
            let speaker = Module::Rotary(RotarySettings {
                amount: 1.0,
                speed: 0.0,
                depth: 0.7,
            });
            vec![bend(Curve::Warm, 0.3, 0.3), speaker]
        },
        cables: &[(IN, A, 1.0), (A, B, 1.0), (B, OUT, 1.0)],
        movers: &[],
    },
    Ready {
        name: "Slow swirl",
        sliders: [
            slider(
                "Amount",
                0.8,
                &[turn(What::Dial(0, Dial::Amount), 0.0, 0.5)],
            ),
            slider("Speed", 0.3, &[turn(What::Dial(0, Dial::Rate), 0.03, 4.0)]),
            slider(
                "Depth",
                0.7,
                &[
                    turn(What::Dial(0, Dial::Depth), 0.0, 0.6),
                    turn(What::Toward(0), 0.1, 1.0),
                ],
            ),
            slider(
                "Ring",
                0.4,
                &[turn(What::Dial(0, Dial::Feedback), 0.0, 0.85)],
            ),
        ],
        boxes: || {
            vec![Module::Phaser(PhaserSettings {
                amount: 0.5,
                rate: 0.12,
                depth: 0.4,
                stages: 6.0,
                feedback: 0.35,
            })]
        },
        cables: &[(IN, A, 1.0), (A, OUT, 1.0)],
        movers: &[mover(wave(8.0), 0, Dial::Depth, 0.8)],
    },
    Ready {
        name: "Jet",
        sliders: [
            slider(
                "Amount",
                0.7,
                &[turn(What::Dial(0, Dial::Amount), 0.0, 0.5)],
            ),
            slider("Speed", 0.3, &[turn(What::Dial(0, Dial::Rate), 0.03, 3.0)]),
            slider(
                "Ring",
                0.7,
                &[turn(What::Dial(0, Dial::Feedback), 0.0, 0.9)],
            ),
            slider("Echo", 0.2, &[turn(What::Cable(A, B), 0.0, 1.0)]),
        ],
        boxes: || {
            let flanger = Module::Flanger(FlangerSettings {
                amount: 0.35,
                rate: 0.12,
                depth: 0.9,
                feedback: 0.63,
            });
            vec![flanger, echo()]
        },
        cables: &[(IN, A, 1.0), (A, OUT, 1.0), (A, B, 0.2), (B, OUT, 1.0)],
        movers: &[],
    },
    Ready {
        name: "Pumping room",
        sliders: [
            amount(INTO),
            slider(
                "Length",
                0.4,
                &[turn(What::Dial(0, Dial::Length), 0.8, 8.0)],
            ),
            slider(
                "Bright",
                0.6,
                &[turn(What::Dial(0, Dial::Brightness), 0.0, 1.0)],
            ),
            slider("Pump", 0.9, &[turn(What::Toward(0), 1.0, 0.0)]),
        ],
        boxes: || vec![room(2.5, 0.7, 0.6), level(1.0, 0.0)],
        cables: &[(IN, OUT, 1.0), (IN, A, 0.4), (A, B, 1.0), (B, OUT, 1.0)],
        movers: &[mover(
            Cause::Hit {
                from: KICK,
                up: 0.005,
                stay: 0.05,
                down: 0.35,
            },
            1,
            Dial::Level,
            0.1,
        )],
    },
    Ready {
        name: "Broken radio",
        sliders: [
            slider(
                "Amount",
                0.9,
                &[
                    turn(What::Cable(C, OUT), 0.0, 1.0),
                    turn(What::Cable(IN, OUT), 1.0, 0.0),
                ],
            ),
            slider(
                "Pitch",
                0.68,
                &[turn(What::Dial(0, Dial::Pitch), 500.0, 5_000.0)],
            ),
            slider("Dirt", 0.5, &[turn(What::Dial(1, Dial::Amount), 0.0, 1.0)]),
            slider("Breaks", 0.5, &[turn(What::Toward(0), 1.6, 0.0)]),
        ],
        boxes: || {
            vec![
                filter(SvfKind::Band, 2_400.0),
                bend(Curve::Hard, 0.5, 0.5),
                level(1.6, 0.0),
            ]
        },
        cables: &[
            (IN, OUT, 0.1),
            (IN, A, 1.0),
            (A, B, 1.0),
            (B, C, 1.0),
            (C, OUT, 0.9),
        ],
        movers: &[mover(
            Cause::Chance {
                every: Every::Beats(0.25),
                seed: 5,
                is_jumping: true,
            },
            2,
            Dial::Level,
            0.5,
        )],
    },
];

impl Ready {
    /// Its boxes, before its sliders are where they are at first.
    #[must_use]
    pub fn patch(&self) -> Patch {
        let mut patch = Patch::default();
        for module in (self.boxes)() {
            patch = patch.put(module).map_or(patch, |(patch, _)| patch);
        }
        for (from, to, level) in self.cables {
            patch = patch.join(*from, *to, *level).unwrap_or(patch);
        }
        for mover in self.movers {
            patch = patch.moving(*mover).unwrap_or(patch);
        }
        patch
    }
}

impl Slider {
    /// The boxes after this slider was moved. What is not there any more stays away.
    #[must_use]
    pub fn turned(&self, patch: Patch, to: f32) -> Patch {
        let turns = self.turns.iter();
        turns.fold(patch, |patch, turn| turn.done(&patch, to.clamp(0.0, 1.0)))
    }
}

impl Slider {
    /// Whether it goes through [`BEATS`].
    #[must_use]
    pub fn is_in_beats(&self) -> bool {
        self.beats(self.first).next().is_some()
    }

    /// The echoes that keep time with the song, and at which place of [`BEATS`] they are then.
    pub(crate) fn beats(&self, to: f32) -> impl Iterator<Item = (u8, u8)> + '_ {
        self.turns.iter().filter_map(move |turn| match turn.what {
            What::Beats(id) => {
                let at = turn.from + (turn.to - turn.from) * to;
                Some((
                    id,
                    ((at * BEATS.len() as f32) as u8).min(BEATS.len() as u8 - 1),
                ))
            }
            _ => None,
        })
    }
}

impl SliderTurn {
    fn done(&self, patch: &Patch, at: f32) -> Patch {
        let line = self.from + (self.to - self.from) * at;
        let module = |id: u8| patch.boxes().find(|(own, _)| own.0 == id);
        let mover = |place: u8| patch.movers().nth(usize::from(place));
        match self.what {
            What::Dial(id, dial) => module(id).map_or(*patch, |(id, module)| {
                let to = between(module, dial, self.from, self.to, at);
                patch.set(id, module.with(dial, to))
            }),
            // The song says how long a beat is.
            What::Beats(_) => *patch,
            What::Cable(from, to) => {
                if patch.cables().any(|own| own.from == from && own.to == to) {
                    patch.join(from, to, line).unwrap_or(*patch)
                } else {
                    *patch
                }
            }
            What::Toward(place) => mover(place).map_or(*patch, |mover| {
                let toward = match mover.to {
                    Target::Dial(Id(id), dial) => module(id).map_or(line, |(_, module)| {
                        between(module, dial, self.from, self.to, at)
                    }),
                    Target::Cable(..) => line,
                };
                patch.set_mover(place.into(), Mover { toward, ..mover })
            }),
            What::Rise(place) | What::Stay(place) => mover(place).map_or(*patch, |mover| {
                let cause = match mover.cause {
                    Cause::Hit {
                        from,
                        up,
                        stay,
                        down,
                    } => {
                        let is_rise = matches!(self.what, What::Rise(_));
                        Cause::Hit {
                            from,
                            up: if is_rise { line } else { up },
                            stay: if is_rise { stay } else { line },
                            down,
                        }
                    }
                    other => other,
                };
                patch.set_mover(place.into(), Mover { cause, ..mover })
            }),
        }
    }
}

/// In octaves where the setting is one that is heard so.
fn between(module: Module, dial: Dial, from: f32, to: f32, at: f32) -> f32 {
    module
        .range(dial)
        .map_or(from, |range| range.between(from, to, at))
}

#[cfg(test)]
mod tests {
    use super::*;
    use score_cables::{Chain, Clock, Held, Hit, Host, Now, Shelf, Stock};

    const RATE: f32 = 48_000.0;

    #[test]
    fn every_ready_effect_has_all_of_its_boxes_and_every_slider_does_something() {
        for ready in &READY {
            let patch = ready.patch();
            assert_eq!(
                patch.boxes().count(),
                (ready.boxes)().len(),
                "{}",
                ready.name
            );
            assert_eq!(patch.cables().count(), ready.cables.len(), "{}", ready.name);
            assert_eq!(patch.movers().count(), ready.movers.len(), "{}", ready.name);
            for slider in &ready.sliders {
                for turn in slider.turns {
                    if matches!(turn.what, What::Beats(_)) {
                        assert_ne!(slider.beats(0.0).last(), slider.beats(1.0).last());
                        continue;
                    }
                    let ends = [0.0, 1.0].map(|to| turn.done(&patch, to));
                    assert_ne!(ends[0], ends[1], "{} {turn:?}", ready.name);
                }
            }
        }
    }

    #[test]
    fn names_are_short_and_not_twice() {
        let mut names: Vec<_> = READY.iter().map(|ready| ready.name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), READY.len());
        assert!(names.iter().all(|name| name.len() <= 18));
    }

    /// Four plucks in two seconds.
    fn plucks(n: u64) -> f32 {
        let seconds = (n % 24_000) as f32 / RATE;
        0.4 * (seconds * 220.0 * std::f32::consts::TAU).sin() * (-seconds * 8.0).exp()
    }

    #[test]
    fn at_every_end_of_every_slider_it_is_bounded_and_ends() {
        let mut shelf = Shelf::new(Stock::default(), RATE);
        for ready in &READY {
            for all in [0.0, 1.0] {
                let patch = ready
                    .sliders
                    .iter()
                    .fold(ready.patch(), |patch, slider| slider.turned(patch, all));
                let mut chain = Chain::new(RATE, Host::default());
                let mut step = |n: u64, patch: &Patch| {
                    let both = [OWN, KICK].map(|from| Hit { from, hard: 0.8 });
                    let now = Now {
                        sample: n,
                        clock: Clock {
                            beat: 0.0,
                            at: 0,
                            beats_per_second: 2.0,
                        },
                        hits: if n < 96_000 && n.is_multiple_of(24_000) {
                            &both
                        } else {
                            &[]
                        },
                        held: Held::default(),
                    };
                    let x = if n < 96_000 { plucks(n) } else { 0.0 };
                    let out = chain.step([x; 2], patch, &now, &mut shelf);
                    assert!(out.iter().all(|x| x.abs() <= 2.001), "{}", ready.name);
                    chain.is_silent()
                };
                let ends = (0..70 * 48_000).find(|n| step(*n, &patch) && *n > 96_000);
                assert!(ends.is_some(), "{} at {all}", ready.name);
                for n in 0..32 {
                    step(n + 24_001, &Patch::default());
                }
            }
        }
    }
}
