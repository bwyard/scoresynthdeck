#![doc = include_str!("../README.md")]

mod bytes;
mod follow;
mod lead;
mod speed;
mod stamps;

pub use bytes::{Bytes, LAST_POSITION, Message, Reader, read, to_bytes};
pub use follow::{Follow, LOST_AFTER, Place, State};
pub use lead::{Lead, Timed};
pub use speed::ticks_to_bpm;
pub use stamps::Stamps;

pub const TICKS_PER_BEAT: f64 = 24.0;
/// The song position counts sixteenth notes, four in a beat.
const STEPS_PER_BEAT: f64 = 4.0;
const TICKS_PER_STEP: i64 = 6;
