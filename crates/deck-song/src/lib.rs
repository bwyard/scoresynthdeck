//! The song as data, and what can be changed in it.
//!
//! It makes no sound, and knows no screen, no disk, no MIDI, no clock and no operating system.

mod easy;
mod grid;
mod line;
mod parts;
mod section_name;
mod swing;
mod take;
mod time;
mod when;

pub use easy::{Arpeggio, Chord, Easy, NOTES, Notes, Pace, Scale, Strum};
pub use grid::{Grid, NoteLength};
pub use line::{Line, Point};
pub use parts::{KEYS, PADS, PARTS};
pub use section_name::{OwnName, SectionName};
pub use swing::Swing;
pub use take::{CutOff, Take, Window};
pub use time::{BAR, BEAT, MAX_BARS, STEP, STEPS};
pub use when::When;
