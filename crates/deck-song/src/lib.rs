//! The song as data, and what can be changed in it.
//!
//! It makes no sound, and knows no screen, no disk, no MIDI, no clock and no operating system.

mod easy;
mod effects;
mod ending;
mod extra;
mod grid;
mod hits;
mod line;
mod mix;
mod mixer;
mod movement;
mod parts;
mod pull;
mod section_name;
mod shape;
mod strip;
mod swing;
mod take;
mod time;
mod when;

pub use easy::{Arpeggio, Chord, Easy, NOTES, Notes, Pace, Scale, Strum};
pub use effects::{EffectDial, Effects};
pub use ending::{Closing, Ending, EndingKind};
pub use extra::{Extra, Moment, Special};
pub use grid::{Grid, NoteLength};
pub use hits::{Hit, is_in_beat};
pub use line::{Line, Point};
pub use mix::{
    Level, Levels, MOST_VOLUME, Mix, MixDial, Output, Route, SoundGroup, Source, Speakers, as_made,
    is_as_made, is_first, is_volume,
};
pub use mixer::{Mixer, MixerDial, Solo, is_pad};
pub use movement::{Movement, MovementDial, SPEEDS};
pub use parts::{KEYS, PADS, PARTS};
pub use pull::{HowFar, Pull};
pub use section_name::{OwnName, SectionName};
pub use shape::{Shape, ShapeDial};
pub use strip::{RIGS, Strip, StripDial, Through};
pub use swing::Swing;
pub use take::{CutOff, Take, Window};
pub use time::{BAR, BEAT, MAX_BARS, STEP, STEPS};
pub use when::When;
