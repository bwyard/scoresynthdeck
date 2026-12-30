//! The small files in the folder: what they are of, their names, and the head that each one has.

use crate::disk::Place;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::error::Error;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// A larger file would fill the memory of a deck. No song that somebody made is near it: 80 000 notes fit in.
pub(crate) const MOST_NOTES: u64 = 32 << 20;

pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// `SYNTH_DECK_FOLDER`, or a folder in Music.
pub fn folder() -> Result<PathBuf> {
    let from = |name| std::env::var_os(name).map(PathBuf::from);
    from("SYNTH_DECK_FOLDER")
        .or_else(|| {
            let home = from("USERPROFILE").or_else(|| from("HOME"))?;
            Some(home.join("Music").join("Synth Deck"))
        })
        .ok_or_else(|| "no home folder".into())
}

/// What stands in the file next to the song.
#[derive(Debug, Default, Deserialize, Serialize)]
pub struct Head {
    #[serde(default)]
    pub format: u32,
    /// The saved song that the one being made belongs to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) saved_as: Option<String>,
    /// What a kept loop or sound is called.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// What a file is of, which is how its name begins.
#[derive(Clone, Copy, Debug)]
pub enum Saved {
    Song,
    Loop,
    Sound,
}

impl Saved {
    pub fn start(self) -> &'static str {
        match self {
            Self::Song => "song-",
            Self::Loop => "loop-",
            Self::Sound => "sound-",
        }
    }

    fn gone(self) -> &'static str {
        match self {
            Self::Song => "that song is not there any more",
            Self::Loop => "that loop is not there any more",
            Self::Sound => "that sound is not there any more",
        }
    }

    pub(crate) fn has(self, name: &str) -> bool {
        name.starts_with(self.start())
            && Path::new(name).file_name().is_some_and(|file| file == name)
    }
}

/// Whether something in a list of names can be the name of one of these.
pub fn is_name(kind: Saved, name: &str) -> bool {
    kind.has(name)
}

/// A name that nothing has yet. It is the time in seconds, or the next one that is free.
pub fn new_name<'a>(place: impl Into<Place<'a>>, kind: Saved) -> Result<String> {
    free_name(place.into(), kind.start(), Duration::as_secs)
}

pub(crate) fn free_name(place: Place, begin: &str, count: fn(&Duration) -> u64) -> Result<String> {
    let now = count(&SystemTime::now().duration_since(UNIX_EPOCH)?);
    (now..u64::MAX)
        .map(|number| format!("{begin}{number}"))
        // One that can't be looked at may be there.
        .find_map(|name| match place.has(&notes_file(&name)) {
            Ok(true) => None,
            Ok(false) => Some(Ok(name)),
            Err(error) => Some(Err(error.into())),
        })
        .unwrap_or_else(|| Err("no name is free".into()))
}

pub(crate) fn notes_file(name: &str) -> String {
    format!("{name}.json")
}

/// Writes one of the files that are listed. The one it takes the place of stays until it is whole.
pub fn write_text(place: Place, name: &str, text: &str) -> Result<()> {
    place.write(&notes_file(name), &format!("{name}.new"), |file| {
        Ok(file.write_all(text.as_bytes())?)
    })
}

pub const TOO_NEW: &str = "it was made with a newer version of Synth Deck";

/// What is in a file and in its head, unless its format is newer than this app knows.
pub fn read_page<T: DeserializeOwned>(place: Place, name: &str, newest: u32) -> Result<(Head, T)> {
    let text = String::from_utf8(place.read_up_to(&notes_file(name), MOST_NOTES)?)?;
    let head: Head = serde_json::from_str(&text)?;
    if head.format > newest {
        return Err(TOO_NEW.into());
    }
    Ok((head, serde_json::from_str(&text)?))
}

/// What the file of a loop or sound says it is called, also when the rest can't be read.
pub fn title_of(place: Place, name: &str) -> Option<String> {
    let text = place.read_up_to(&notes_file(name), MOST_NOTES).ok()?;
    serde_json::from_slice::<Head>(&text).ok()?.title
}

/// Only names from the list, so that no other file can be asked for.
pub fn check(place: Place, kind: Saved, name: &str) -> Result<()> {
    let is_there = names(place, kind).iter().any(|known| known == name);
    is_there.then_some(()).ok_or_else(|| kind.gone().into())
}

/// Takes a loop or sound out of the list for good. Its recordings and samples stay, because songs may have them too.
pub fn throw(place: Place, kind: Saved, name: &str) -> Result<()> {
    check(place, kind, name)?;
    Ok(place.remove(&notes_file(name))?)
}

/// The names of all saved ones, newest first.
pub fn names<'a>(place: impl Into<Place<'a>>, kind: Saved) -> Vec<String> {
    let mut names: Vec<String> = place
        .into()
        .names()
        .iter()
        .filter_map(|file| {
            let name = file.strip_suffix(".json")?;
            kind.has(name).then(|| name.to_owned())
        })
        .collect();
    names.sort_unstable_by(|a, b| b.cmp(a));
    names
}
