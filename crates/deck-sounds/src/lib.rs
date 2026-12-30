//! What a sound says about itself: its name, what it is, and what its knobs do.
//!
//! Data only: it makes no sound and knows no screen.

mod dial;
mod place;
mod sound;

pub use dial::{Choice, Dial, between, picks, picks_unevenly};
pub use place::{middle_of, place_of};
pub use sound::{KNOBS, Knobs, Sound};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
