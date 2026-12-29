//! Hold to repeat: a key or pad that is held plays again by itself.
//!
//! The first hit is the hand's own, so it comes at once. All others are on the beat of the song, or, while that
//! is stopped, on a beat that begins with the first press. One that would come right after the hit before it is
//! left out.

use crate::grid::Grid;
use crate::hands::Moment;
use crate::synth::Event;

/// More than ten fingers with a chord each, and all pads. What does not fit plays only once.
const MOST: usize = 64;
/// How much of its time a hit is silent before the next one, so that every sound begins anew.
const GAP: f64 = 0.2;

#[derive(Clone, Copy, Debug)]
struct Held {
    part: u8,
    note: u8,
    velocity: f32,
    /// Ticks since it was hit last.
    since: f64,
    is_sounding: bool,
}

impl Held {
    /// Ticks from this moment until it plays again.
    fn left(&self, from: f64, every: f64) -> f64 {
        let left = (from / every).ceil() * every - from;
        if self.since + left < every / 2.0 {
            left + every
        } else {
            left
        }
    }

    fn on(&self) -> Event {
        Event::NoteOn {
            part: self.part,
            note: self.note,
            velocity: self.velocity,
        }
    }

    fn off(&self) -> Event {
        Event::NoteOff {
            part: self.part,
            note: self.note,
        }
    }

    /// Plays what comes in this piece of time.
    fn pass(&mut self, (from, until): (f64, f64), every: f64, tell: &mut impl FnMut(Event, f64)) {
        let left = self.left(from, every);
        let is_due = left < until - from;
        let ends = left - every * GAP;
        if self.is_sounding && (is_due || ends <= 0.0) {
            tell(self.off(), from + ends.max(0.0));
            self.is_sounding = false;
        }
        if is_due {
            tell(self.on(), from + left);
            self.is_sounding = true;
            self.since = -left;
        }
        self.since += until - from;
    }
}

#[derive(Debug)]
pub(crate) struct Repeats {
    grid: Option<Grid>,
    held: [Option<Held>; MOST],
    /// Where the beat is, in ticks.
    at: f64,
    /// What begins now of this part is only heard once.
    ignored: Option<u8>,
}

impl Default for Repeats {
    fn default() -> Self {
        Self {
            grid: None,
            held: [None; MOST],
            at: 0.0,
            ignored: None,
        }
    }
}

impl Repeats {
    /// Also for what is held already, unless it goes on without a hand.
    pub fn set(&mut self, grid: Option<Grid>, goes_on: impl Fn(u8, u8) -> bool) {
        if !self.is_on() {
            self.forget(|held| goes_on(held.part, held.note));
        }
        self.grid = grid;
    }

    pub fn ignore(&mut self, part: Option<u8>) {
        self.ignored = part;
    }

    pub fn is_on(&self) -> bool {
        self.grid.is_some()
    }

    fn forget(&mut self, is_gone: impl Fn(&Held) -> bool) {
        for place in &mut self.held {
            if place.as_ref().is_some_and(&is_gone) {
                *place = None;
            }
        }
    }

    /// Follows what a hand plays.
    pub fn follow(&mut self, event: Event) {
        match event {
            Event::NoteOn {
                part,
                note,
                velocity,
            } => {
                self.forget(|held| (held.part, held.note) == (part, note));
                if self.ignored == Some(part) {
                    return;
                }
                if self.held.iter().all(Option::is_none) {
                    self.at = 0.0;
                }
                if let Some(free) = self.held.iter_mut().find(|place| place.is_none()) {
                    *free = Some(Held {
                        part,
                        note,
                        velocity,
                        since: 0.0,
                        is_sounding: true,
                    });
                }
            }
            Event::NoteOff { part, note } => {
                self.forget(|held| (held.part, held.note) == (part, note));
            }
            Event::AllOff => self.clear(),
            _ => {}
        }
    }

    pub fn clear(&mut self) {
        self.held = [None; MOST];
    }

    /// Another note is on this pad now, so nobody lets go of the old one any more.
    pub fn leave(&mut self, part: u8, tell: &mut impl FnMut(Event)) {
        let is_on = self.is_on();
        for place in &mut self.held {
            let left = place.take_if(|held| held.part == part);
            if let Some(held) = left.filter(|_| is_on) {
                tell(held.off());
            }
        }
    }

    /// Plays what comes in this piece of time, and says where in the song it is.
    pub fn pass(&mut self, moment: Moment, tell: &mut impl FnMut(Event, f64)) {
        let from = match moment.now {
            // The end of the last piece can be a hair away from the begin of this one.
            Some(now) if (now - self.at).abs() > moment.ticks / 2.0 => now,
            _ => self.at,
        };
        let until = moment.now.unwrap_or(from) + moment.ticks;
        self.at = until;
        let Some(grid) = self.grid else {
            return;
        };
        for held in self.held.iter_mut().flatten() {
            held.pass((from, until), grid.ticks() as f64, tell);
        }
    }
}
