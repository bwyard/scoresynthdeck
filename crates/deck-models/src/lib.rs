//! Models of real instruments, rewritten in Rust after the
//! [Synthesis ToolKit](https://github.com/thestk/stk) by Perry R. Cook and Gary P. Scavone. Their licence is
//! in `LICENSE-STK`. Every model says in its own file what is different here.
//!
//! Sound is a pure function of time. [`Voice::step`] takes a voice and what the hands do, and gives the voice
//! one sample later with that sample. A note is that step done over and over, from [`Voice::start`]. The same
//! note, hands and seed give the same samples, bit for bit. [`Player`] is the only thing that changes in
//! place, for whoever fills blocks of sound.
//!
//! The app plays them in `deck-core`.

mod bottle;
mod hands;
mod instruments;
mod line;
mod mandolin;
mod parts;
mod player;
mod saxophone;
mod shakers;
mod sitar;
mod string;
mod voice;
mod whistle;

pub use deck_sounds::{Dial, KNOBS, Knobs, Sound};
pub use hands::{Hands, Note};
pub use instruments::{INSTRUMENTS, Instrument};
pub use line::{Lines, lines};
pub use player::Player;
pub use voice::Voice;
