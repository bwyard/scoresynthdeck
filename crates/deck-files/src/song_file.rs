mod front_page;
mod measured;
mod memory;
mod notes;
mod reading;
#[cfg(test)]
pub(crate) mod tests;
mod until_it_fails;
mod writing;

pub use front_page::{FrontPage, Kind, Listed, PartName, Summary, Turn};
pub(crate) use memory::NO_ROOM;
pub use reading::{Opened, Silent, SongFile};
pub(crate) use writing::tidy_one;
pub use writing::{write_new, write_over};

use crate::disk::Place;
use crate::recordings::{MOST_SOUND, sound_in};
use crate::samples::{clean, number};
use crate::saved::Result;
use crate::sound_file::ENDINGS;
use crate::wav;
use deck_core::Song;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Only for people. A file is known by `MIMETYPE`, so this can change with the name of the app.
pub const ENDING: &str = "synthdeck";
/// It is in every file, so it may never change, and does not name the app.
const MIMETYPE: &str = "application/x-music-box+zip";

/// Goes up with every change to what is in a file, also when `crate::notes::FORMAT` does.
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
const RECORDINGS: &str = "recordings";
const SAMPLES: &str = "samples";

const MOST_PIECES: usize = 2_000;

#[derive(Clone, Copy)]
struct Limits {
    /// Of a whole file. More needs another kind of zip, and does not fit on every card.
    file: u64,
    /// In bytes, for the samples of a song and for what gets larger when it is unpacked. The app itself never makes a
    /// song with more, and its recordings are as large in the memory as they are in the file.
    memory: u64,
}

const USUAL: Limits = Limits {
    file: 2 << 30,
    memory: 512 << 20,
};

impl Limits {
    fn check(self, bytes: u64, pieces: usize) -> Result<()> {
        if bytes > self.file {
            return Err(format!("it is larger than {} GB", USUAL.file >> 30).into());
        }
        if pieces > MOST_PIECES {
            return Err(format!("it has more than {MOST_PIECES} files in it").into());
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(tag = "kind", content = "id", rename_all = "camelCase")]
pub enum Sound {
    Recording(u64),
    Sample(u64),
}

impl Sound {
    /// Every name that it can have in the file. Some programs for Windows turn the line between folder and file around.
    fn paths(self) -> Vec<String> {
        let right = match self {
            Self::Recording(_) => vec![self.path("wav")],
            Self::Sample(_) => ENDINGS.iter().map(|ending| self.path(ending)).collect(),
        };
        let turned: Vec<_> = right.iter().map(|path| path.replace('/', "\\")).collect();
        [right, turned].concat()
    }

    fn path(self, ending: &str) -> String {
        match self {
            Self::Recording(id) => format!("{RECORDINGS}/{id}.{ending}"),
            Self::Sample(id) => format!("{SAMPLES}/{id}.{ending}"),
        }
    }

    /// The sound that has this name in a file.
    fn at(path: &str) -> Option<Self> {
        let (folder, file) = path.split_once(['/', '\\'])?;
        let id = file.split_once('.')?.0.parse().ok()?;
        let sound = match folder {
            RECORDINGS => Self::Recording(id),
            SAMPLES => Self::Sample(id),
            _ => return None,
        };
        sound.paths().iter().any(|it| it == path).then_some(sound)
    }

    fn most(self) -> u64 {
        match self {
            Self::Recording(_) => MOST_SOUND,
            Self::Sample(_) => wav::MOST_BYTES,
        }
    }

    pub(crate) fn is_whole(self, file: &[u8]) -> bool {
        file.len() as u64 <= self.most()
            && match self {
                Self::Recording(_) => sound_in(file).is_some(),
                Self::Sample(id) => number(file) == id,
            }
    }
}

/// Every sound that has to be in the file of this song.
pub(crate) fn needed(song: &Song) -> Result<BTreeSet<Sound>> {
    let recordings = song.takes().map(|take| Sound::Recording(take.id));
    let samples = song.sample_ids().into_iter().map(Sound::Sample);
    let needed: BTreeSet<_> = recordings.chain(samples).collect();
    if needed.len() > MOST_PIECES {
        return Err(format!("it has more than {MOST_PIECES} sounds").into());
    }
    Ok(needed)
}

/// What the file of a new song is called. No other file in the folder has that name, also not with other capitals.
pub fn free_name<'a>(place: impl Into<Place<'a>>, name: &str) -> Result<String> {
    let there = place.into().names().into_iter();
    let there: BTreeSet<_> = there.map(|file| file.to_lowercase()).collect();
    let name = clean(name);
    let name = if name.is_empty() { "Song" } else { &name };
    let more = (2..u32::MAX).map(|at| format!("{name} {at}.{ENDING}"));
    let mut names = std::iter::once(format!("{name}.{ENDING}")).chain(more);
    let free = names.find(|file| !there.contains(&file.to_lowercase()));
    free.ok_or_else(|| "no name is free".into())
}
