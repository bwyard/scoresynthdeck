//! Keys and pads whose sample goes round until they are hit again. For everybody else, such a key simply stays
//! down until then, so a recording and the lights are right by themselves.

use crate::deck::Order;
use crate::easy::Notes;
use crate::synth::{Event, KEYS, PARTS};

#[derive(Debug)]
pub(crate) struct Toggled {
    keys: Notes,
    /// The note that every pad goes on with.
    pads: [Option<u8>; PARTS],
}

impl Default for Toggled {
    fn default() -> Self {
        Self {
            keys: Notes::NONE,
            pads: [None; PARTS],
        }
    }
}

/// Which key or pad an order is about, and whether it goes down.
fn touched(order: &Order, note_of: impl Fn(u8) -> Option<u8>) -> Option<(u8, u8, bool)> {
    match *order {
        Order::Hit { part, velocity } => Some((part, note_of(part)?, velocity > 0.0)),
        Order::Play(Event::NoteOn {
            part,
            note,
            velocity,
        }) => Some((part, note, velocity > 0.0)),
        Order::Play(Event::NoteOff { part, note }) => Some((part, note, false)),
        _ => None,
    }
}

impl Toggled {
    pub fn goes_on(&self, part: u8, note: u8) -> bool {
        if part == KEYS {
            self.keys.has(note)
        } else {
            self.pads
                .get(usize::from(part))
                .is_some_and(Option::is_some)
        }
    }

    fn begin(&mut self, part: u8, note: u8) {
        if part == KEYS {
            self.keys = self.keys.with(Notes::of(note));
        } else if let Some(pad) = self.pads.get_mut(usize::from(part)) {
            *pad = Some(note);
        }
    }

    /// Lets go of what goes on, and gives its note.
    fn end(&mut self, part: u8, note: u8) -> u8 {
        if part == KEYS {
            self.keys = self.keys.without(Notes::of(note));
            note
        } else {
            let pad = self.pads.get_mut(usize::from(part));
            pad.and_then(Option::take).unwrap_or(note)
        }
    }

    /// What an order means. Nothing, when a key is let go that goes on.
    pub fn meant(
        &mut self,
        order: Order,
        note_of: impl Fn(u8) -> Option<u8>,
        toggles: impl Fn(u8) -> bool,
    ) -> Option<Order> {
        let Some((part, note, is_down)) = touched(&order, note_of) else {
            return Some(order);
        };
        if self.goes_on(part, note) {
            return is_down.then(|| {
                let note = self.end(part, note);
                Order::Play(Event::NoteOff { part, note })
            });
        }
        if is_down && toggles(part) {
            self.begin(part, note);
        }
        Some(order)
    }

    /// Lets go of everything that `toggles` does not hold any more.
    pub fn let_go(&mut self, toggles: impl Fn(u8) -> bool, tell: &mut impl FnMut(u8, u8)) {
        if !toggles(KEYS) {
            let keys = std::mem::replace(&mut self.keys, Notes::NONE);
            keys.each().for_each(|note| tell(KEYS, note));
        }
        for (part, pad) in (0_u8..).zip(&mut self.pads) {
            if !toggles(part)
                && let Some(note) = pad.take()
            {
                tell(part, note);
            }
        }
    }
}
