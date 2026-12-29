//! Effects as boxes with cables between them. A cable may close a loop, and slow movements turn the settings.
//!
//! A [`Patch`] says what there is. It is a plain value without memory of its own. A [`Chain`] plays it, one stereo frame at
//! a time. All boxes come from a [`Shelf`] that takes its memory in `new`, so nothing allocates while it plays.

#![cfg_attr(test, allow(clippy::float_cmp))]

mod chain;
mod module;
mod mover;
mod patch;
mod shelf;
mod unit;

pub use chain::{Chain, ChainOf, Held, Hit, Host, Now};
pub use module::{Dial, LevelSettings, Module, Range, SvfKind, SvfSettings};
pub use mover::{Cause, Clock, Every, Mover, Shape, Target};
pub use patch::{BOXES, CABLES, Cable, End, Id, LOOPS, MOVERS, Patch, PatchOf, Refused};
/// The settings of the boxes come from here.
pub use score_effects as effects;
pub use shelf::{Shelf, Stock};

/// Left and right.
pub type Frame = score_effects::Frame;

/// Movements and changes of the patch are looked at when the time of the song, in samples, is a multiple of this.
pub const TICK: u64 = 16;

/// Two sounds at once.
#[must_use]
pub fn plus([a, b]: Frame, [c, d]: Frame) -> Frame {
    [a + c, b + d]
}

fn times(frame: Frame, level: f32) -> Frame {
    frame.map(|x| x * level)
}

fn peak([left, right]: Frame) -> f32 {
    left.abs().max(right.abs())
}
