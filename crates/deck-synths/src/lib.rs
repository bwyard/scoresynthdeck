//! Ten synth voices of our own.
//!
//! ```
//! use deck_synths::{BLOCK, Kind, Note, Voice};
//!
//! let note = Note { hz: 220.0, velocity: 0.8, glide: 0.0, seed: 1 };
//! let mut sound = [0.0; BLOCK];
//! let voice = Voice::new(48_000.0)
//!     .play(Kind::BigMono, note)
//!     .render(Kind::BigMono.sound().knobs, &mut sound);
//! assert!(sound.iter().any(|x| *x != 0.0));
//! assert!(!voice.is_over());
//! ```
//!
//! The same note, knobs, seed and sample rate always give the same samples on one computer. Every part is
//! a step from one state to the next, and a sound is all those steps after each other.
//!
//! [`Voice::new`] is the only thing here that takes memory. Make every voice before the sound starts,
//! and use it again for each note.

pub mod beepbox;
mod between;
mod big;
mod chip;
mod chorus;
mod comb;
mod ladder;
mod little;
mod lowbit;
mod past;
mod pocket;
mod ring;
mod royal;
mod slide;
mod sounds;
mod source;
mod sync;
mod toy;
mod voice;
mod warm;
mod waves;

pub use slide::{GLIDE, Slide, glide_seconds};
pub use sounds::{Dial, KINDS, Kind, Sound, Touch};
pub use voice::{Note, Voice};

/// How many samples it takes a voice to look at its knobs again.
pub const BLOCK: usize = 12;
/// A sound can use fewer. The rest does nothing.
pub const KNOBS: usize = 4;
