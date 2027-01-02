//! The instrument: sounds, notes and songs.
//!
//! Nothing here knows about a screen, a sound card or an operating system, so the same code can run
//! in the PC window and on the device.

mod alike;
mod alone;
mod chop;
mod deck;
mod easy;
mod effects;
mod ending;
mod extra;
mod family;
mod first_loop;
mod fm;
mod grid;
mod hands;
mod hits;
mod kept;
mod leaving;
mod limiter;
mod line;
mod lists;
mod loudest;
mod mix;
mod mixer;
mod model;
mod movement;
mod notes;
mod only_here;
mod own;
mod plaits;
mod player;
mod presets;
mod pull;
mod racks;
mod ready;
mod repeats;
mod rig;
mod ringing;
mod row;
mod sample;
mod sampler;
mod samples;
mod score;
mod score_more;
mod score_sounds;
mod section_name;
mod sections;
mod shape;
mod song;
mod sounds;
mod span;
mod split;
mod stems;
mod strand;
mod strip;
mod sweep;
mod swing;
mod synth;
mod table;
mod take;
mod tapping;
mod theremin;
mod toggle;
mod used;
mod way;
mod wheels;
mod when;
mod words;

pub use alike::named_in;
pub use chop::{MOST_PIECES, hits};
pub use deck::{Alone, Deck, Heard, Helper, Order, Passed, SongHalf};
pub use deck_sounds::{Choice, Dial, KNOBS};
pub use easy::{Arpeggio, Chord, Easy, Pace, Scale, Strum};
pub use effects::{EffectDial, Effects};
pub use ending::{Ending, EndingKind};
pub use extra::{Extra, Special};
pub use first_loop::LONGEST;
pub use grid::{Grid, NoteLength};
pub use hits::Hit;
pub use line::{Line, Point};
pub use loudest::loudest;
pub use mix::{LOUDEST, Level, Levels, Mix, MixDial, Output, Route, SoundGroup, Source, Speakers};
pub use mixer::{Mixer, MixerDial, Solo};
pub use movement::{Movement, MovementDial};
pub use notes::NoteChange;
pub use player::{Led, render, render_sides};
pub use presets::{
    Family, GROUPS, Group, Placed, Preset, SWITCHES, Starts, Switch, name_of, switch_of,
};
pub use pull::{Ahead, HowFar, Pull, with_once};
pub use ready::{BEATS, READY, Ready, Slider, SliderTurn, What};
pub use rig::{
    BoxDial, BoxKind, BoxSpec, MOST_POINTS, RIGS, Rig, RigCause, RigChange, RigEvery, RigFrom,
    RigShape, RigTarget, RigUnit, SavedRig, Sent, box_specs, points,
};
pub use sample::{
    Cut, END, MOST_FRAMES, MOST_FRAMES_IN_A_SONG, Play, SAMPLE, START, Sample, Wave, range_of,
};
pub use samples::sample_of;
pub use section_name::{OwnName, SectionName};
pub use sections::{Arrange, Place, Section};
pub use shape::{Shape, ShapeDial};
pub use song::{BAR, BEAT, Change, Layer, Note, STEP, STEPS, Song};
pub use sounds::{SOUNDS, Sound, sound_at};
pub use span::{Clip, Span, SpanChange, Track};
pub use split::Together;
pub use stems::Stem;
pub use strip::{Strip, StripDial, Through};
pub use sweep::{Sweep, SweepDial, SweepName, SweepPoint, Turn, Whose};
pub use swing::Swing;
pub use synth::{BLOCK, Event, KEYS, PADS, PARTS, Part, Synth, changed, first_parts};
pub use take::Take;
pub use tapping::{PUSH, Taps, pushed};
pub use when::When;
pub use words::chooses_word;
