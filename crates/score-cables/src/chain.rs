use crate::mover::{Heard, Memory};
use crate::patch::{BOXES, CABLES, MOVERS};
use crate::unit::Unit;
use crate::{Cable, Clock, End, Frame, Id, Module, Patch, Shelf, TICK, peak, plus, times};
use prime_signal::{high_pass, low_pass};
use score_effects::{Limiter, LimiterSettings};

const SILENCE: Frame = [0.0; 2];
/// A cable or a box comes and goes in this time.
const FADE_SECONDS: f32 = 0.02;
/// Settings that have no glide of their own go two thirds of the way in this time.
const GLIDE_SECONDS: f32 = 0.005;
/// What is below 20 Hz leaves a loop.
const OFFSET_SECONDS: f32 = 0.008;
/// How long loops go on without a new sound, and how long it then takes until they are gone.
const PATIENCE_SECONDS: f32 = 10.0;
const TIRED_SECONDS: f32 = 5.0;
/// Longer than any box can be silent and then sound again.
const SLEEP_SECONDS: f32 = 5.0;
const QUIET: f32 = 1e-4;
const NOTHING: f32 = 1e-6;
/// The loudest that a chain gets, where 1 is full level. Many notes together can be more than 1.
const LOUDEST: f32 = 2.0;
/// Both the cables that come and those that go.
const LINES: usize = 2 * CABLES;
const IN: usize = BOXES;
const OUT: usize = BOXES + 1;
const PLACES: usize = BOXES + 2;

const CEILING: LimiterSettings = LimiterSettings {
    amount: 1.0,
    ceiling: 0.0,
    release: 0.1,
};

/// Buttons that somebody holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Held {
    /// All that comes in goes to the boxes at full level.
    pub throw: bool,
    /// Nothing new goes to the boxes, loops go around at full level, and grains play on from what they have heard.
    pub freeze: bool,
}

/// What is so at one frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Now {
    /// Samples since the song began. It can jump.
    pub sample: u64,
    pub clock: Clock,
    /// How hard a note was hit that begins in this frame, from 0 to 1.
    pub note: Option<f32>,
    pub kick: Option<f32>,
    pub held: Held,
}

/// A level on its way, in a straight line.
#[derive(Clone, Copy, Debug)]
struct Fade {
    now: f32,
    to: f32,
}

impl Fade {
    fn step(&mut self, pace: f32) -> f32 {
        self.now += (self.to - self.now).clamp(-pace, pace);
        self.now
    }

    fn is_gone(self) -> bool {
        self.now == 0.0 && self.to == 0.0
    }
}

#[derive(Debug)]
struct Seat {
    unit: Unit,
    /// As the patch has it.
    module: Module,
    /// What the movers make of it.
    moved: Module,
    level: Fade,
}

#[derive(Clone, Debug)]
struct Wire {
    cable: Cable,
    level: Fade,
    is_loop: bool,
    offset: Frame,
    limiter: Limiter,
}

impl Wire {
    /// Without what is too low to be heard, and never above full level.
    fn guarded(&mut self, sound: Frame, rate: f32) -> Frame {
        let mut clean = SILENCE;
        for ((out, x), offset) in clean.iter_mut().zip(sound).zip(&mut self.offset) {
            (*out, *offset) = high_pass(*offset, x, OFFSET_SECONDS, 1.0 / rate);
        }
        self.limiter.step(clean, CEILING)
    }
}

/// Plays a [`Patch`].
#[derive(Debug)]
pub struct Chain {
    rate: f32,
    /// How far a fade goes in one frame, and a glide in one tick.
    pace: f32,
    part: f32,
    /// What it plays, or is on its way to.
    patch: Patch,
    /// Every box at its [`Id`].
    seats: [Option<Seat>; BOXES],
    order: [Option<Id>; BOXES],
    /// Loops first, and then in the order of the boxes they come from.
    wires: [Option<Wire>; LINES],
    /// What each box gave last.
    last: [Frame; PLACES],
    movers: [Memory; MOVERS],
    wet: Fade,
    loops: Fade,
    fresh: Wire,
    limiter: Limiter,
    heard: Heard,
    /// Frames since it was made, and when a sound last came in and was last in it.
    age: u64,
    fed: u64,
    awake: u64,
    is_asleep: bool,
    /// The next frame, if the song goes on.
    next: u64,
    /// Where it would be if nobody had gone to another place in the song. It keeps to that until it is quiet.
    before: Option<u64>,
}

fn place(end: End) -> usize {
    match end {
        End::In => IN,
        End::Box(Id(id)) => usize::from(id),
        End::Out => OUT,
    }
}

fn get(all: &[Frame; PLACES], at: usize) -> Frame {
    all.get(at).copied().unwrap_or(SILENCE)
}

fn mix_in(all: &mut [Frame; PLACES], at: usize, sound: Frame) {
    if let Some(own) = all.get_mut(at) {
        *own = plus(*own, sound);
    }
}

impl Chain {
    /// Silent, with an empty patch. It takes no memory of its own.
    #[must_use]
    pub fn new(sample_rate: f32) -> Self {
        let still = Fade { now: 1.0, to: 1.0 };
        Self {
            rate: sample_rate,
            pace: 1.0 / (FADE_SECONDS * sample_rate),
            part: low_pass(0.0, 1.0, GLIDE_SECONDS, TICK as f32 / sample_rate),
            patch: Patch::default(),
            seats: std::array::from_fn(|_| None),
            order: [None; BOXES],
            wires: std::array::from_fn(|_| None),
            last: [SILENCE; PLACES],
            movers: [Memory::default(); MOVERS],
            wet: still,
            loops: still,
            fresh: Wire {
                cable: Cable {
                    from: End::In,
                    to: End::Out,
                    level: 0.0,
                },
                level: Fade { now: 0.0, to: 0.0 },
                is_loop: false,
                offset: SILENCE,
                limiter: Limiter::new(CEILING, sample_rate),
            },
            limiter: Limiter::new(CEILING, sample_rate),
            heard: Heard::default(),
            age: 0,
            fed: 0,
            awake: 0,
            is_asleep: true,
            next: 0,
            before: None,
        }
    }

    /// Whether nothing is in it any more. It takes hardly any work then.
    #[must_use]
    pub fn is_silent(&self) -> bool {
        self.is_asleep
    }

    /// Whether it has arrived at this patch, so that nothing is left to do while it is silent.
    #[must_use]
    pub fn is_wearing(&self, patch: &Patch) -> bool {
        let is_gone = |seat: &Seat| seat.level.to == 0.0;
        self.patch == *patch && !self.seats.iter().flatten().any(is_gone)
    }

    /// Forgets all sound that is in it. While something is heard, that clicks.
    pub fn silence(&mut self) {
        for seat in self.seats.iter_mut().flatten() {
            seat.unit.silence();
        }
        for wire in self.wires.iter_mut().flatten() {
            wire.offset = SILENCE;
            wire.limiter.silence();
        }
        self.last = [SILENCE; PLACES];
        self.limiter.silence();
        self.is_asleep = true;
    }

    /// The next frame. The patch is looked at once in a [`TICK`], and what changed fades in and out.
    pub fn step(&mut self, input: Frame, patch: &Patch, now: &Now, store: &mut Shelf) -> Frame {
        self.age += 1;
        self.jumped(now.sample);
        let loud = peak(input);
        self.heard.peak = self.heard.peak.max(loud);
        if loud > QUIET || now.held.freeze {
            self.fed = self.age;
        }
        if loud > 0.0 {
            self.awake = self.age;
        }
        if now.note.is_some() || now.kick.is_some() {
            for (memory, mover) in self.movers.iter_mut().zip(self.patch.movers()) {
                memory.hit(mover.cause, now, self.rate.into());
            }
        }
        let wakes = self.is_asleep && loud > 0.0;
        if wakes || now.sample.is_multiple_of(TICK) {
            self.tick(patch, now, store, wakes);
        }
        if self.is_asleep {
            return SILENCE;
        }
        let sample = self.before.unwrap_or(now.sample);
        self.sound(input, sample as f64 / f64::from(self.rate))
    }

    /// What moves would click if it was suddenly at another place in its turn.
    fn jumped(&mut self, sample: u64) {
        let goes_on = sample == self.next;
        self.before = match self.before {
            _ if self.is_asleep || self.wet.now == 0.0 => None,
            Some(before) => Some(before + 1),
            None => (!goes_on).then_some(self.next),
        };
        self.next = sample + 1;
    }

    fn sound(&mut self, input: Frame, seconds: f64) -> Frame {
        let (rate, pace) = (self.rate, self.pace);
        let mut sums = [SILENCE; PLACES];
        let mut wires = self.wires.iter_mut().flatten().peekable();
        let loops = self.loops.step(pace);
        while let Some(wire) = wires.next_if(|wire| wire.is_loop) {
            let level = wire.level.step(pace) * loops;
            let sound = times(get(&self.last, place(wire.cable.from)), level);
            mix_in(&mut sums, place(wire.cable.to), wire.guarded(sound, rate));
        }
        let mut send = |from: usize, sound: Frame, sums: &mut [Frame; PLACES]| {
            while let Some(wire) = wires.next_if(|wire| place(wire.cable.from) == from) {
                let level = wire.level.step(pace);
                mix_in(sums, place(wire.cable.to), times(sound, level));
            }
        };
        send(IN, input, &mut sums);
        for id in self.order.iter().flatten() {
            let at = usize::from(id.0);
            let Some(Some(seat)) = self.seats.get_mut(at) else {
                continue;
            };
            let sound = seat.unit.step(get(&sums, at), seat.moved, seconds, rate);
            let sound = times(sound, seat.level.step(pace));
            if let Some(own) = self.last.get_mut(at) {
                *own = sound;
            }
            send(at, sound, &mut sums);
        }
        let wet = self.wet.step(2.0 * pace) / LOUDEST;
        times(
            self.limiter.step(times(get(&sums, OUT), wet), CEILING),
            LOUDEST,
        )
    }

    fn tick(&mut self, patch: &Patch, now: &Now, store: &mut Shelf, wakes: bool) {
        let inside = self.last.iter().take(BOXES).copied().map(peak);
        if inside.fold(0.0, f32::max) > NOTHING {
            self.awake = self.age;
        }
        let gone = |since: u64| (self.age - since) as f32 / self.rate;
        if gone(self.awake) > SLEEP_SECONDS && !self.is_asleep {
            self.silence();
        }
        self.tire();
        self.wear(patch, store);
        self.hold(now.held);
        if wakes || !self.is_asleep {
            self.turn(now, wakes);
            self.is_asleep = false;
        }
        self.heard = Heard::default();
    }

    /// Lets loops end by themselves when nothing new came in for a while.
    fn tire(&mut self) {
        let hungry = (self.age - self.fed) as f32 / self.rate;
        self.loops.to = if hungry < PATIENCE_SECONDS {
            1.0
        } else {
            let slow = TICK as f32 / (TIRED_SECONDS * self.rate);
            (self.loops.now - slow).max(0.0)
        };
    }

    fn hold(&mut self, held: Held) {
        if !(held.throw || held.freeze) {
            return;
        }
        for wire in self.wires.iter_mut().flatten() {
            let is_wanted = wire.level.to > 0.0;
            if wire.is_loop && held.freeze && is_wanted {
                wire.level.to = 1.0;
            } else if wire.cable.from == End::In && wire.cable.to != End::Out && is_wanted {
                wire.level.to = if held.freeze { 0.0 } else { 1.0 };
            }
        }
    }

    /// What the movers make of every box.
    fn turn(&mut self, now: &Now, jumps: bool) {
        for seat in self.seats.iter_mut().flatten() {
            seat.moved = seat.module;
            if let Module::Grains(settings) = &mut seat.moved {
                settings.freeze |= now.held.freeze;
            }
        }
        for (memory, mover) in self.movers.iter_mut().zip(self.patch.movers()) {
            let part = memory.value(mover.cause, now, self.heard, self.rate.into());
            if let Some(Some(seat)) = self.seats.get_mut(usize::from(mover.to.0)) {
                seat.moved = seat.moved.moved(mover.dial, mover.toward, part);
            }
        }
        for seat in self.seats.iter_mut().flatten() {
            if jumps {
                seat.unit.jump_to(seat.moved);
            } else {
                seat.unit.tick(seat.moved, self.part);
            }
        }
    }

    /// Goes toward another patch. What is gone fades out before anything takes its place.
    fn wear(&mut self, patch: &Patch, store: &mut Shelf) {
        if self.patch != *patch {
            if !self.patch.movers().eq(patch.movers()) {
                self.movers = [Memory::default(); MOVERS];
            }
            self.patch = *patch;
        }
        self.leave(store);
        // A cable that would arrive earlier or later than now can't stay heard while that changes.
        let turns = self.wires.iter().flatten().any(|wire| {
            let wanted = self.patch.closes_loop(wire.cable);
            !wire.level.is_gone() && wanted.is_some_and(|is_loop| is_loop != wire.is_loop)
        });
        let jumps = self.before.is_some();
        self.wet.to = if turns || jumps { 0.0 } else { 1.0 };
        if turns && self.wet.now > 0.0 && !self.is_asleep {
            return;
        }
        self.come(store);
    }

    fn leave(&mut self, store: &mut Shelf) {
        for (at, place) in self.seats.iter_mut().enumerate() {
            let Some(seat) = place else { continue };
            let wanted = self
                .patch
                .boxes()
                .find(|(id, module)| usize::from(id.0) == at && module.is_same_kind(&seat.module));
            if let Some((_, module)) = wanted {
                seat.module = module;
                seat.level.to = 1.0;
                continue;
            }
            seat.level.to = 0.0;
            if seat.level.now == 0.0 || self.is_asleep {
                if let Some(seat) = place.take() {
                    store.give_back(seat.unit);
                }
                if let Some(last) = self.last.get_mut(at) {
                    *last = SILENCE;
                }
            }
        }
        for place in &mut self.wires {
            let Some(wire) = place else { continue };
            let wanted = self.patch.cables().find(|cable| cable.is_same(wire.cable));
            wire.level.to = wanted.map_or(0.0, |cable| cable.level);
            if wanted.is_none() && (wire.level.now == 0.0 || self.is_asleep) {
                *place = None;
            }
        }
    }

    fn come(&mut self, store: &mut Shelf) {
        let first = f32::from(u8::from(self.is_asleep));
        for (id, module) in self.patch.boxes() {
            if let Some(place @ None) = self.seats.get_mut(usize::from(id.0)) {
                *place = store.take(module).map(|unit| Seat {
                    unit,
                    module,
                    moved: module,
                    level: Fade {
                        now: first,
                        to: 1.0,
                    },
                });
            }
        }
        for cable in self.patch.cables() {
            let mut wires = self.wires.iter().flatten();
            if wires.any(|wire| wire.cable.is_same(cable)) {
                continue;
            }
            if let Some(place) = self.wires.iter_mut().find(|place| place.is_none()) {
                *place = Some(Wire {
                    cable,
                    level: Fade {
                        now: first * cable.level,
                        to: cable.level,
                    },
                    ..self.fresh.clone()
                });
            }
        }
        self.sort();
    }

    /// Boxes that are leaving stay where they were among those that stay.
    fn sort(&mut self) {
        let mut order = [None; BOXES];
        let mut places = order.iter_mut();
        let mut put = |id: Id| {
            if let Some(place) = places.next() {
                *place = Some(id);
            }
        };
        let leaves = |id: &&Id| {
            let has = matches!(self.seats.get(usize::from(id.0)), Some(Some(_)));
            has && self.patch.rank(**id).is_none()
        };
        let old = || self.order.iter().flatten();
        old().take_while(leaves).for_each(|id| put(*id));
        for (id, _) in self.patch.boxes() {
            put(id);
            let behind = old().skip_while(|own| **own != id).skip(1);
            behind.take_while(leaves).for_each(|id| put(*id));
        }
        self.order = order;
        let rank = |id: Id| order.iter().position(|own| *own == Some(id));
        for wire in self.wires.iter_mut().flatten() {
            wire.is_loop = match (wire.cable.from, wire.cable.to) {
                (End::Box(from), End::Box(to)) => rank(from) >= rank(to),
                _ => false,
            };
        }
        self.wires.sort_unstable_by_key(|wire| {
            wire.as_ref()
                .map_or((3, 0, 0), |Wire { cable, is_loop, .. }| {
                    let (from, to) = (place(cable.from), place(cable.to));
                    match cable.from {
                        _ if *is_loop => (0, from, to),
                        End::Box(id) => (2, rank(id).unwrap_or(BOXES), to),
                        _ => (1, 0, to),
                    }
                })
        });
    }
}
