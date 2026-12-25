//! The instrument: sounds, notes and recordings.
//!
//! Nothing here knows about a screen, a sound card or an operating system, so the same code can run
//! in the PC window and on the device.

mod deck;
mod sounds;
mod synth;
mod take;

pub use deck::{Deck, Heard, Order};
pub use sounds::{SOUNDS, Sound};
pub use synth::{BLOCK, Event, KEYS, KNOBS, PADS, PARTS, Part, Synth, changed, first_parts};
pub use take::{Take, Timed, render};
