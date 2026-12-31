//! What the window gets to see.

mod song;
mod sounds;
mod touched;

pub use song::ShownSong;
pub use sounds::{groups, rack, sampler, sounds, switches};
pub use touched::{Touch, Touched};

use deck_core::{PARTS, Part};
use serde::Serialize;
use sounds::{ShownGroup, ShownRack, ShownSound, ShownSwitch};
use ts_rs::TS;

#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct Everything {
    pub sounds: Vec<ShownSound>,
    /// What the knobs do for a sample. It is not one of the sounds, because there are none until somebody opens one.
    pub sampler: Option<ShownSound>,
    pub groups: Vec<ShownGroup>,
    /// What the page for effects made of boxes can offer.
    pub rack: ShownRack,
    pub switches: Vec<ShownSwitch>,
    #[ts(as = "Vec<Part>")]
    pub parts: [Part; PARTS],
    pub song: ShownSong,
    pub problem: Option<String>,
    /// Why the song or the settings can't be kept now, or the last song could not be opened.
    pub trouble: Option<String>,
    /// How loud everything is, from 0 to 1. It belongs to this computer or deck, and not to the song.
    pub volume: f32,
    /// Whether this is the screen of the deck itself, which has real keys, pads and knobs.
    pub device: bool,
    pub stage: Stage,
}

/// How the deck is while somebody plays for others.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct Stage {
    /// What is changed now sounds, but it is not saved.
    pub is_live: bool,
    /// Nothing can be taken away or replaced.
    pub is_locked: bool,
}

/// A song in the list of the show.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct ShowSong {
    pub name: String,
    /// What is wrong with it.
    pub wrong: Option<String>,
    /// It can't be played, so the show leaves it out.
    pub is_out: bool,
}

/// Where Save put the song, and what its file still lacks, in words.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct SavedNow {
    pub name: String,
    pub missing: Option<String>,
}

/// The songs of a show, and how far it is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct Show {
    pub songs: Vec<ShowSong>,
    /// The next song begins by itself where one ends.
    pub by_itself: bool,
    /// Which song of the list plays now. Nothing while there is no show.
    pub at: Option<usize>,
    /// The one that comes after it. After the last one there is none.
    pub next: Option<usize>,
    /// Whether that is all there already.
    pub is_ready: bool,
    /// It begins at the next bar.
    pub is_waiting: bool,
    /// Why the list can't be read or kept.
    pub problem: Option<String>,
}

/// How far somebody is with tapping the speed.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Tapped {
    pub count: usize,
    /// Nothing until there are enough taps.
    pub tempo: Option<f32>,
}

/// The song and its sounds after both could change in one step.
#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct Dressed {
    #[ts(as = "Vec<Part>")]
    pub parts: [Part; PARTS],
    pub song: ShownSong,
}

/// A sample in the list of those that somebody kept.
#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct OwnSample {
    #[ts(type = "number")]
    pub id: u64,
    pub name: String,
}

/// Why a recording ended by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub enum OverBecause {
    Full,
    Lost,
}

/// How a recording for a pad goes.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct SoFar {
    pub seconds: f32,
    /// The loudest since the last time, from 0 to 1.
    pub loudness: f32,
    pub over: Option<OverBecause>,
}

/// A recording that is in the list now.
#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct Recorded {
    pub part: u8,
    pub name: String,
    pub dressed: Dressed,
    /// Why nothing plays it yet. It is in the list all the same.
    pub problem: Option<String>,
}

/// A file that is only tried.
#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct Tried {
    pub seconds: f32,
    pub outline: Vec<(f32, f32)>,
}
