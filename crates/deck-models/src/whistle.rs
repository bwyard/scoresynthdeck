//! A referee's whistle, after STK's `Whistle` by Perry R. Cook: a clear tone, and a small ball, the pea, that is
//! blown round in a can. Whenever it passes the opening, the tone gets louder and lower.
//!
//! Different here: the pea bounces only when it moves towards the wall, it stays inside whatever happens,
//! it rolls slower, and the pitch is right in the middle of its trembling.

use crate::hands::Note;
use crate::line::Lines;
use crate::parts::{between, by_ratio, follow, noise};
use crate::voice::{Model, Stepped};
use deck_sounds::Knobs;
use prime_osc::{AdsrParams, AdsrStage, AdsrState, adsr_step, lfo_sine, osc_step};

const BREATH: AdsrParams = AdsrParams {
    attack: 0.025,
    decay: 0.01,
    sustain: 1.0,
    release: 0.05,
};
const CAN: f32 = 100.0;
const PEA: f32 = 30.0;
const BUMP: f32 = 5.0;
/// How far the middle of the pea can get.
const ROOM: f32 = CAN - PEA;
const GRAVITY: f32 = 20.0;
const BOUNCE: f32 = 0.97;
/// STK moves the pea this much in a sample. Then it goes round 100 times in a second, so the knob slows it down.
const TICK: f32 = 0.004;
/// How near the opening the pea is on average, measured while it is blown.
const USUALLY: f32 = 0.40;
/// How much too low the tone is while the breath is still weak.
const WEAK: f32 = 0.06;

type Place = [f32; 2];

fn plus([x, y]: Place, [dx, dy]: Place, times: f32) -> Place {
    [x + dx * times, y + dy * times]
}

fn length([x, y]: Place) -> f32 {
    x.hypot(y)
}

#[derive(Clone, Copy, Debug)]
struct Pea {
    at: Place,
    speed: Place,
}

impl Pea {
    /// From the edge of the bump at the opening.
    fn distance(self) -> f32 {
        length(plus(self.at, [0.0, CAN - BUMP], -1.0)) - BUMP
    }

    /// The breath hits it at the opening, and swirls it round everywhere.
    fn blown(self, breath: f32, [side, down]: Place, tick: f32) -> Self {
        let is_near = self.distance() < BUMP + PEA;
        let kick = if is_near {
            1_000.0 * breath * tick
        } else {
            0.0
        };
        let kicked = plus(self.speed, [2.0 * side, -1.0 - down], kick);
        let [x, y] = self.at;
        let (sin, cos) = (0.3 * length(self.at) / CAN).sin_cos();
        let around = [x * cos - y * sin, x * sin + y * cos];
        let swirled = plus(kicked, around, 1.8 * (0.9 + 0.1 * side) * breath * tick);
        Self {
            speed: plus(swirled, [0.0, -GRAVITY], tick),
            ..self
        }
    }

    fn moved(self, tick: f32) -> Self {
        let at = plus(self.at, self.speed, tick);
        let away = length(at);
        if away <= ROOM {
            return Self { at, ..self };
        }
        let [x, y] = at;
        let out = [x / away, y / away];
        let [vx, vy] = self.speed;
        let towards = (vx * x + vy * y).max(0.0) / away;
        Self {
            at: plus([0.0; 2], out, ROOM),
            speed: plus([0.0; 2], plus(self.speed, out, -2.0 * towards), BOUNCE),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Whistle {
    pea: Pea,
    near: f32,
    phase: f32,
    breath: AdsrState,
    seed: u32,
    loud: f32,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Settings {
    hz: f32,
    breath: f32,
    hiss: f32,
    pea: f32,
    tick: f32,
    smooth: f32,
    sample_rate: f32,
}

impl Whistle {
    pub fn new(note: &Note) -> Self {
        Self {
            pea: Pea {
                at: [0.0, CAN / 2.0],
                speed: [35.0, 15.0],
            },
            near: USUALLY,
            phase: 0.0,
            breath: AdsrState::IDLE,
            seed: note.seed,
            loud: note.velocity,
        }
    }
}

impl Model for Whistle {
    type Settings = Settings;

    fn settings(&self, note: &Note, [breath, air, pea, roll]: Knobs) -> Settings {
        Settings {
            hz: note.hz,
            breath: between(0.6, 1.0, breath),
            hiss: 0.3 * air,
            pea,
            tick: TICK * note.stk_samples() * by_ratio(0.15, 0.7, roll),
            smooth: 1.0 - 0.95_f32.powf(note.stk_samples()),
            sample_rate: note.sample_rate,
        }
    }

    fn step(self, _: &Lines, now: &Settings, held: bool) -> Stepped<Self> {
        let (rise, breath) = adsr_step(self.breath, &BREATH, held, 1.0 / now.sample_rate);
        let (side, seed) = noise(self.seed);
        let (down, seed) = noise(seed);
        let (hiss, seed) = noise(seed);
        let blow = rise * now.breath;

        let blown = self.pea.blown(2.0 * blow, [side, down], now.tick);
        let pea = blown.moved(now.tick);
        let near = (-0.01 * pea.distance()).exp();
        let near = follow(self.near, near, now.smooth);
        let louder = 1.0 - 0.5 * now.pea + 2.0 * now.pea * near;
        let trembling = 1.0 + 0.5 * now.pea * (USUALLY - near) + WEAK * (rise - 1.0);
        let (tone, phase) = osc_step(self.phase, now.hz * trembling, now.sample_rate, lfo_sine);
        let loud = 0.17 * self.loud * (blow * louder).powi(2);
        Stepped {
            model: Self {
                pea,
                near,
                phase,
                breath,
                seed,
                ..self
            },
            sound: loud * (tone + now.hiss * hiss),
            into: [0.0; 2],
        }
    }

    fn is_driven(&self) -> bool {
        self.breath.stage != AdsrStage::Done
    }
}
