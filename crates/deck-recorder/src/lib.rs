//! What somebody plays goes into the song, and undo takes it out again.
//!
//! No screen, no disk and no sound: whoever uses it says what was played and where the song was.

mod keeper;
mod recorder;

pub use keeper::Keeper;
pub use recorder::Recorder;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
