//! What each button, knob, pad and pedal does.
//!
//! No screen, no MIDI port and no sound: whoever uses it says what was touched, and asks what that was for.

mod action;
mod grip;
mod handle;
mod jobs;
mod shown;
mod wheel;

pub use action::{Command, Does};
pub use handle::{Assigned, Handle, HandleKind, Touch, Usual};
pub use jobs::{Jobs, USUAL_BEND};
pub use shown::Midi;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
