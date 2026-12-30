//! What a knob does, in plain words, and what it picks from.
//!
//! Data only: it makes no sound and knows no screen.

mod dial;
mod place;

pub use dial::{Choice, Dial, between, picks, picks_unevenly};
pub use place::{middle_of, place_of};

/// How many knobs a sound has. It can use fewer, and then the rest does nothing.
pub const KNOBS: usize = 4;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
