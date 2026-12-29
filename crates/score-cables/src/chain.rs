use crate::mover::{Heard, Memory};
use crate::patch::{BOXES, CABLES, LOOPS, MOVERS};
use crate::unit::Unit;
use crate::{
    Cable, Clock, End, Frame, Id, Module, Mover, PatchOf, Shelf, TICK, Target, peak, plus, times,
};
use prime_signal::{low_pass_coefficient, low_pass_step};
use score_effects::{Limiter, LimiterSettings};

const SILENCE: Frame = [0.0; 2];
/// A cable or a box comes and goes in this time.
const FADE_SECONDS: f32 = 0.02;
/// Settings that have no glide of their own go two thirds of the way in this time.
const GLIDE_SECONDS: f32 = 0.005;
/// What is below 20 Hz leaves a loop.
const OFFSET_SECONDS: f32 = 0.008;
/// How long it takes until loops are gone that nobody feeds any more.
const TIRED_SECONDS: f32 = 5.0;
/// Longer than any box can be silent and then sound again.
const SLEEP_SECONDS: f32 = 5.0;
const QUIET: f32 = 1e-4;
const NOTHING: f32 = 1e-6;
/// A mover turns a cable this many times as fast as one that comes or goes.
const MOVED: f32 = 4.0;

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

/// Something that was hit, by its number, and how hard, from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub from: u16,
    pub hard: f32,
}

/// What is so at one frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Now<'a> {
    /// Samples since the song began. It can jump.
    pub sample: u64,
    pub clock: Clock,
    /// All that is hit in this frame.
    pub hits: &'a [Hit],
    pub held: Held,
}

/// What a host decides for a chain.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Host {
    /// The loudest that a chain gets, where 1 is full level. Many notes together can be more than 1.
    pub loudest: f32,
    /// Seconds that loops go on without a new sound. Then they fade out. With `f32::INFINITY` they never do.
    pub patience: f32,
}

impl Default for Host {
    fn default() -> Self {
        Self {
            loudest: 2.0,
            patience: 10.0,
        }
    }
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
    is_moved: bool,
    is_loop: bool,
    offset: Frame,
    limiter: Limiter,
}

impl Wire {
    fn step(&mut self, pace: f32) -> f32 {
        let pace = if self.is_moved { MOVED * pace } else { pace };
        self.level.step(pace)
    }

    /// Without what is too low to be heard, and never above full level.
    fn guarded(&mut self, sound: Frame, low: f32) -> Frame {
        let mut clean = SILENCE;
        for ((out, x), offset) in clean.iter_mut().zip(sound).zip(&mut self.offset) {
            *offset = low_pass_step(*offset, x, low);
            *out = x - *offset;
        }
        self.limiter.step(clean, CEILING)
    }
}

/// Plays a [`PatchOf`] the same sizes.
#[derive(Debug)]
pub struct ChainOf<const BOXES: usize, const CABLES: usize, const MOVERS: usize, const LOOPS: usize>
{
    rate: f32,
    host: Host,
    /// How far the slow part of a loop follows it in one frame.
    low: f32,
    /// How far a fade goes in one frame, and a glide in one tick.
    pace: f32,
    part: f32,
    /// What it plays, or is on its way to.
    patch: PatchOf<BOXES, CABLES, MOVERS, LOOPS>,
    /// Every box at its [`Id`].
    seats: [Option<Seat>; BOXES],
    order: [Option<Id>; BOXES],
    /// Loops first, and then in the order of the boxes they come from.
    /// There is room for those that come and those that go.
    wires: [[Option<Wire>; CABLES]; 2],
    /// What each box gave last.
    last: [Frame; BOXES],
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

/// A chain for a [`Patch`](crate::Patch).
pub type Chain = ChainOf<BOXES, CABLES, MOVERS, LOOPS>;

/// What came to each box in this frame, and to the end.
struct Sums<const BOXES: usize> {
    boxes: [Frame; BOXES],
    out: Frame,
}

impl<const BOXES: usize> Sums<BOXES> {
    fn add(&mut self, to: End, sound: Frame) {
        let own = match to {
            End::In => None,
            End::Box(Id(id)) => self.boxes.get_mut(usize::from(id)),
            End::Out => Some(&mut self.out),
        };
        if let Some(own) = own {
            *own = plus(*own, sound);
        }
    }
}

fn of(all: &[Frame], end: End) -> Frame {
    let End::Box(Id(id)) = end else {
        return SILENCE;
    };
    all.get(usize::from(id)).copied().unwrap_or(SILENCE)
}

/// So that they can be put in order.
fn number(end: End) -> usize {
    match end {
        End::Box(Id(id)) => id.into(),
        End::In => 256,
        End::Out => 257,
    }
}

impl<const BOXES: usize, const CABLES: usize, const MOVERS: usize, const LOOPS: usize>
    ChainOf<BOXES, CABLES, MOVERS, LOOPS>
{
    /// Silent, with an empty patch. It takes no memory of its own.
    #[must_use]
    pub fn new(sample_rate: f32, host: Host) -> Self {
        let still = Fade { now: 1.0, to: 1.0 };
        Self {
            rate: sample_rate,
            host,
            low: low_pass_coefficient(OFFSET_SECONDS, 1.0 / sample_rate),
            pace: 1.0 / (FADE_SECONDS * sample_rate),
            part: low_pass_coefficient(GLIDE_SECONDS, TICK as f32 / sample_rate),
            patch: PatchOf::default(),
            seats: std::array::from_fn(|_| None),
            order: [None; BOXES],
            wires: std::array::from_fn(|_| std::array::from_fn(|_| None)),
            last: [SILENCE; BOXES],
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
                is_moved: false,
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

    /// Whether it has arrived at this patch, so that nothing is left to do while it is silent. Not while a box is missing
    /// because the shelf had none.
    #[must_use]
    pub fn is_wearing(&self, patch: &PatchOf<BOXES, CABLES, MOVERS, LOOPS>) -> bool {
        let is_gone = |seat: &Seat| seat.level.to == 0.0;
        let is_there = |id: Id| {
            self.seats
                .get(usize::from(id.0))
                .is_some_and(Option::is_some)
        };
        self.patch == *patch
            && !self.seats.iter().flatten().any(is_gone)
            && patch.boxes().all(|(id, _)| is_there(id))
    }

    /// Forgets all sound that is in it. While something is heard, that clicks.
    pub fn silence(&mut self) {
        for seat in self.seats.iter_mut().flatten() {
            seat.unit.silence();
        }
        for wire in self.wires.as_flattened_mut().iter_mut().flatten() {
            wire.offset = SILENCE;
            wire.limiter.silence();
        }
        self.last = [SILENCE; BOXES];
        self.limiter.silence();
        self.is_asleep = true;
    }

    /// Makes it as good as new, and gives its boxes back. While something is heard, that clicks. It takes no memory.
    ///
    /// Grains go on with other random numbers than before, because they can't be set back.
    pub fn clear(&mut self, store: &mut Shelf) {
        for seat in self.seats.iter_mut().filter_map(Option::take) {
            store.give_back(seat.unit);
        }
        *self = Self::new(self.rate, self.host);
    }

    /// The next frame. The patch is looked at once in a [`TICK`], and what changed fades in and out.
    pub fn step(
        &mut self,
        input: Frame,
        patch: &PatchOf<BOXES, CABLES, MOVERS, LOOPS>,
        now: &Now<'_>,
        store: &mut Shelf,
    ) -> Frame {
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
        let wakes = self.is_asleep && loud > 0.0;
        if wakes || now.sample.is_multiple_of(TICK) {
            self.tick(patch, now, store, wakes);
        } else {
            self.hit(now);
        }
        if self.is_asleep {
            return SILENCE;
        }
        let sample = self.before.unwrap_or(now.sample);
        self.sound(input, sample as f64 / f64::from(self.rate))
    }

    fn hit(&mut self, now: &Now<'_>) {
        if now.hits.is_empty() {
            return;
        }
        for (memory, mover) in self.movers.iter_mut().zip(self.patch.mover_places()) {
            if let Some(mover) = mover {
                memory.hit(mover.cause, now, self.rate.into());
            }
        }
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
        let mut sums = Sums {
            boxes: [SILENCE; BOXES],
            out: SILENCE,
        };
        let mut wires = self
            .wires
            .as_flattened_mut()
            .iter_mut()
            .flatten()
            .peekable();
        let loops = self.loops.step(pace);
        while let Some(wire) = wires.next_if(|wire| wire.is_loop) {
            let level = wire.step(pace) * loops;
            let sound = times(of(&self.last, wire.cable.from), level);
            sums.add(wire.cable.to, wire.guarded(sound, self.low));
        }
        let mut send = |from: End, sound: Frame, sums: &mut Sums<BOXES>| {
            while let Some(wire) = wires.next_if(|wire| wire.cable.from == from) {
                let level = wire.step(pace);
                sums.add(wire.cable.to, times(sound, level));
            }
        };
        send(End::In, input, &mut sums);
        for id in self.order.iter().flatten() {
            let at = usize::from(id.0);
            let Some(Some(seat)) = self.seats.get_mut(at) else {
                continue;
            };
            let from = End::Box(*id);
            let sound = of(&sums.boxes, from);
            let sound = seat.unit.step(sound, seat.moved, seconds, rate);
            let sound = times(sound, seat.level.step(pace));
            if let Some(own) = self.last.get_mut(at) {
                *own = sound;
            }
            send(from, sound, &mut sums);
        }
        let most = self.host.loudest;
        let wet = self.wet.step(2.0 * pace) / most;
        times(self.limiter.step(times(sums.out, wet), CEILING), most)
    }

    fn tick(
        &mut self,
        patch: &PatchOf<BOXES, CABLES, MOVERS, LOOPS>,
        now: &Now<'_>,
        store: &mut Shelf,
        wakes: bool,
    ) {
        let inside = self.last.iter().copied().map(peak);
        if inside.fold(0.0, f32::max) > NOTHING {
            self.awake = self.age;
        }
        let gone = |since: u64| (self.age - since) as f32 / self.rate;
        if gone(self.awake) > SLEEP_SECONDS && !self.is_asleep {
            self.silence();
        }
        self.tire();
        self.wear(patch, store);
        self.hit(now);
        if wakes || !self.is_asleep {
            self.turn(now, wakes);
            self.is_asleep = false;
        }
        self.hold(now.held);
        self.heard = Heard::default();
    }

    /// Lets loops end by themselves when nothing new came in for a while.
    fn tire(&mut self) {
        let hungry = (self.age - self.fed) as f32 / self.rate;
        self.loops.to = if hungry < self.host.patience {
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
        for wire in self.wires.as_flattened_mut().iter_mut().flatten() {
            let is_wanted = wire.level.to > 0.0;
            if wire.is_loop && held.freeze && is_wanted {
                wire.level.to = 1.0;
            } else if wire.cable.from == End::In && wire.cable.to != End::Out && is_wanted {
                wire.level.to = if held.freeze { 0.0 } else { 1.0 };
            }
        }
    }

    /// What the movers make of every box and cable.
    fn turn(&mut self, now: &Now<'_>, jumps: bool) {
        for seat in self.seats.iter_mut().flatten() {
            seat.moved = seat.module;
            if let Module::Grains(settings) = &mut seat.moved {
                settings.freeze |= now.held.freeze;
            }
        }
        for (memory, mover) in self.movers.iter_mut().zip(self.patch.mover_places()) {
            let Some(Mover { cause, to, toward }) = mover else {
                continue;
            };
            let part = memory.value(cause, now, self.heard, self.rate.into());
            match to {
                Target::Dial(Id(id), dial) => {
                    if let Some(Some(seat)) = self.seats.get_mut(usize::from(id)) {
                        seat.moved = seat.moved.moved(dial, toward, part);
                    }
                }
                Target::Cable(from, to) => {
                    let mut wires = self.wires.as_flattened_mut().iter_mut().flatten();
                    let own = wires.find(|wire| (wire.cable.from, wire.cable.to) == (from, to));
                    if let Some(wire) = own {
                        let level = &mut wire.level;
                        level.to += (toward.clamp(0.0, 1.0) - level.to) * part;
                        // It comes like every other before it moves faster.
                        wire.is_moved |= level.now >= level.to;
                        if jumps {
                            level.now = level.to;
                        }
                    }
                }
            }
        }
        let loops = self.loops.now;
        for seat in self.seats.iter_mut().flatten() {
            // What repeats inside the box ends with the loops around it. A slow echo would go on for many minutes.
            if let Module::Echo(settings) = &mut seat.moved {
                settings.repeats *= loops;
            }
            if jumps {
                seat.unit.jump_to(seat.moved);
            } else {
                seat.unit.tick(seat.moved, self.part);
            }
        }
    }

    /// Goes toward another patch. What is gone fades out before anything takes its place.
    fn wear(&mut self, patch: &PatchOf<BOXES, CABLES, MOVERS, LOOPS>, store: &mut Shelf) {
        if self.patch != *patch {
            let causes = self
                .patch
                .mover_places()
                .into_iter()
                .zip(patch.mover_places());
            for (memory, (old, new)) in self.movers.iter_mut().zip(causes) {
                let [old, new] = [old, new].map(|mover| mover.map(|own| own.cause));
                if old != new {
                    *memory = new.map_or(Memory::default(), |cause| {
                        Memory::new(cause, self.rate.into())
                    });
                }
            }
            self.patch = *patch;
        }
        self.leave(store);
        // A cable that would arrive earlier or later than now can't stay heard while that changes.
        let turns = self.wires.as_flattened().iter().flatten().any(|wire| {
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
        for place in self.wires.as_flattened_mut() {
            let Some(wire) = place else { continue };
            let wanted = self.patch.cables().find(|cable| cable.is_same(wire.cable));
            let target = Target::Cable(wire.cable.from, wire.cable.to);
            wire.is_moved &= self.patch.movers().any(|mover| mover.to == target);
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
            let mut wires = self.wires.as_flattened().iter().flatten();
            if wires.any(|wire| wire.cable.is_same(cable)) {
                continue;
            }
            let mut places = self.wires.as_flattened_mut().iter_mut();
            if let Some(place) = places.find(|place| place.is_none()) {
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
        for wire in self.wires.as_flattened_mut().iter_mut().flatten() {
            wire.is_loop = match (wire.cable.from, wire.cable.to) {
                (End::Box(from), End::Box(to)) => rank(from) >= rank(to),
                _ => false,
            };
        }
        self.wires.as_flattened_mut().sort_unstable_by_key(|wire| {
            wire.as_ref()
                .map_or((3, 0, 0), |Wire { cable, is_loop, .. }| {
                    let (from, to) = (number(cable.from), number(cable.to));
                    match cable.from {
                        _ if *is_loop => (0, from, to),
                        End::Box(id) => (2, rank(id).unwrap_or(BOXES), to),
                        _ => (1, 0, to),
                    }
                })
        });
    }
}
