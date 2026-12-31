mod front_page;
mod reading;
#[cfg(test)]
mod tests;
mod writing;

pub use front_page::{FrontPage, Kind, Listed, PartName, Summary, Turn};
pub use reading::{Opened, Silent, SongFile};
pub use writing::write;

use crate::recordings::MOST_SOUND;
use crate::samples::clean;
use crate::sound_file::ENDINGS;
use crate::wav;
use deck_core::Song;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Only for people. A file is known by `MIMETYPE`, so this can change with the name of the app.
pub const ENDING: &str = "synthdeck";
/// It is in every file, so it may never change, and does not name the app.
const MIMETYPE: &str = "application/x-music-box+zip";

/// Goes up with every change to what is in a file.
pub const FORMAT: u32 = 1;

const TYPE: &str = "mimetype";
const ABOUT: &str = "about.json";
const NOTES: &str = "song.json";
const README: &str = "read me.txt";
const README_TEXT: &str = "\
This file is a piece of music, with every sound that it needs.
It is a zip file. Give a copy of it the ending .zip, and any computer can open it.
song.json has the notes and the settings, and about.json says what is in here.
The folder recordings has what the microphone heard.
The folder samples has the sound files that the music is played with.
";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(tag = "kind", content = "id", rename_all = "camelCase")]
pub enum Sound {
    Recording(u64),
    Sample(u64),
}

impl Sound {
    /// Every name that it can have in the file.
    fn paths(self) -> Vec<String> {
        match self {
            Self::Recording(_) => vec![self.path("wav")],
            Self::Sample(_) => ENDINGS.iter().map(|ending| self.path(ending)).collect(),
        }
    }

    fn path(self, ending: &str) -> String {
        match self {
            Self::Recording(id) => format!("recordings/{id}.{ending}"),
            Self::Sample(id) => format!("samples/{id}.{ending}"),
        }
    }

    fn most(self) -> u64 {
        match self {
            Self::Recording(_) => MOST_SOUND,
            Self::Sample(_) => wav::MOST_BYTES,
        }
    }

    fn name_in(self, song: &Song) -> Option<String> {
        let Self::Sample(id) = self else {
            return None;
        };
        let sample = song.samples.iter().find(|sample| sample.id == id)?;
        Some(sample.name.clone())
    }
}

/// Every sound that has to be in the file of this song.
fn needed(song: &Song) -> BTreeSet<Sound> {
    let recordings = song.takes().map(|take| Sound::Recording(take.id));
    let samples = song.sample_ids().into_iter().map(Sound::Sample);
    recordings.chain(samples).collect()
}

/// What the file of something with this name is called.
pub fn file_name(name: &str) -> String {
    let name = clean(name);
    let name = if name.is_empty() { "Song" } else { &name };
    format!("{name}.{ENDING}")
}
