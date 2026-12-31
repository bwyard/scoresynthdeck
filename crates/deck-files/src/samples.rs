//! The samples that are kept beside the songs: a copy of every file that is used, and a list with their names. No file
//! is ever deleted, and one that is kept never changes.

mod in_song;
mod names;
mod search;
#[cfg(test)]
mod tests;

pub use in_song::{bring, bring_beside, first_missing, is_missing, news};
pub use names::{LONGEST_NAME, clean, number};
use names::{file_name, named, parts_of};
pub use search::{Search, searching};

use crate::disk::Place;
use crate::saved::{Result, alone, free_file};
use crate::wav;
use deck_core::{Part, Sample, sample_of};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

pub const FOLDER: &str = "samples";
const LIST: &str = "samples.json";
const NEW_LIST: &str = "samples.new";
/// Enough for tens of thousands of samples.
const MOST_LIST: u64 = 16 << 20;

/// Two windows or threads could change the list at the same moment, and one of the changes would be lost.
static WRITING: Mutex<()> = Mutex::new(());

/// A sample in the list, and how it is played when somebody picks it.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct Kept {
    pub id: u64,
    pub name: String,
    /// It was taken off the list. Songs still use it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part: Option<Part>,
    /// Where the sound is in the file, from 0 to 1, until somebody says how it is played.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub between: Option<(f32, f32)>,
}

#[derive(Debug, Default, Deserialize, Serialize)]
struct List {
    samples: Vec<Kept>,
}

/// The list as it was written, or nothing when it has to be made again.
fn written(place: Place) -> Option<List> {
    let list: List = serde_json::from_slice(&place.read_up_to(LIST, MOST_LIST).ok()?).ok()?;
    let is_sound = |kept: &Kept| (kept.part).is_none_or(|part| sample_of(&part) == Some(kept.id));
    let samples = list.samples.into_iter().map(|kept| Kept {
        part: kept.part.filter(|_| is_sound(&kept)),
        between: (kept.between).filter(|(from, to)| (0.0..*to).contains(from) && *to <= 1.0),
        ..kept
    });
    Some(List {
        samples: samples.collect(),
    })
}

/// Everything that is kept, with the files that came into the folder in another way.
fn all(place: Place) -> Vec<Kept> {
    let List { mut samples } = written(place).unwrap_or_default();
    let mut names = place.names();
    names.sort();
    for (name, id) in names.iter().filter_map(|file| parts_of(file)) {
        if !samples.iter().any(|kept| kept.id == id) {
            samples.push(Kept {
                id,
                name: name.into(),
                hidden: false,
                part: None,
                between: None,
            });
        }
    }
    samples
}

/// The samples in the list, by name.
pub fn list(place: Place) -> Vec<Kept> {
    let samples = place.with_folder(FOLDER, all);
    let mut shown: Vec<Kept> = samples.into_iter().filter(|kept| !kept.hidden).collect();
    shown.sort_by_key(|kept| kept.name.to_lowercase());
    shown
}

fn write_list(place: Place, samples: Vec<Kept>) -> Result<()> {
    let text = serde_json::to_string_pretty(&List { samples })?;
    if place.has(LIST)? && written(place).is_none() {
        place.rename(LIST, &free_file(place, "samples-damaged")?)?;
    }
    place.write(LIST, NEW_LIST, |file| Ok(file.write_all(text.as_bytes())?))
}

/// The first name like this, with a number, that no sample has. One that was taken off the list still has its name.
pub fn next_name(place: Place, begin: &str) -> String {
    let known = place.with_folder(FOLDER, all);
    let is_free = |name: &String| !known.iter().any(|kept| kept.name == *name);
    (1..u32::MAX)
        .map(|at| format!("{begin} {at}"))
        .find(is_free)
        .unwrap_or_else(|| begin.to_owned())
}

/// Keeps a copy of a file, and puts it in the list. The name it has there already stays.
pub fn keep(place: Place, name: &str, file: &[u8]) -> Result<Kept> {
    keep_copy(place, name, file, false)
}

/// The same for a sample that came along in a song. The list stays as it is.
pub(crate) fn keep_hidden(place: Place, name: &str, file: &[u8]) -> Result<Kept> {
    keep_copy(place, name, file, true)
}

fn keep_copy(place: Place, name: &str, file: &[u8], is_hidden: bool) -> Result<Kept> {
    let _alone = alone(&WRITING);
    let id = number(file);
    place.make()?;
    place.with_folder(FOLDER, |place| {
        place.make()?;
        let is_there = |known: &String| {
            parts_of(known).is_some_and(|(_, known)| known == id)
                && place
                    .read_up_to(known, wav::MOST_BYTES)
                    .is_ok_and(|bytes| bytes == file)
        };
        let is_new = !all(place).iter().any(|kept| kept.id == id);
        if !place.names().iter().any(is_there) {
            let new = file_name(name, id, file);
            place.write(&new, &format!("{id:x}.new"), |copy| copy.write_all(file))?;
        }
        with_changed(place, id, |kept| {
            if is_hidden {
                let hidden = kept.hidden || is_new;
                return Kept { hidden, ..kept };
            }
            Kept {
                name: if kept.hidden { named(name) } else { kept.name },
                hidden: false,
                ..kept
            }
        })
    })
}

/// Those that have no file under their number.
pub(crate) fn without_file(place: Place, ids: impl Iterator<Item = u64>) -> Vec<u64> {
    let files = place.names_in(FOLDER);
    let numbers = files.iter().filter_map(|file| parts_of(file));
    let known: BTreeSet<u64> = numbers.map(|(_, id)| id).collect();
    ids.filter(|id| !known.contains(id)).collect()
}

/// Changes what the list says of one sample.
pub fn change(place: Place, id: u64, change: impl Fn(Kept) -> Kept) -> Result<Kept> {
    let _alone = alone(&WRITING);
    place.with_folder(FOLDER, |place| with_changed(place, id, change))
}

/// Writes the list with one sample changed, and gives that one.
fn with_changed(place: Place, id: u64, change: impl Fn(Kept) -> Kept) -> Result<Kept> {
    let samples = all(place).into_iter();
    let samples: Vec<Kept> = samples
        .map(|kept| if kept.id == id { change(kept) } else { kept })
        .collect();
    let changed = samples.iter().find(|kept| kept.id == id).cloned();
    let changed = changed.ok_or("that sample is not there any more")?;
    write_list(place, samples)?;
    Ok(changed)
}

pub fn rename(place: Place, id: u64, name: &str) -> Result<Kept> {
    let name = named(name);
    change(place, id, |kept| Kept {
        name: name.clone(),
        ..kept
    })
}

/// One sample of the list, with its sound.
pub fn open(place: Place, id: u64) -> Result<(Kept, Sample)> {
    let kept = place.with_folder(FOLDER, all);
    let kept = kept.into_iter().find(|kept| kept.id == id);
    let kept = kept.ok_or("that sample is not there any more")?;
    let found = searching(place, |search| search.find(id));
    let (wave, is_changed) = found.ok_or("its file is not there any more")?;
    let sample = Sample {
        id,
        name: kept.name.clone(),
        wave: Arc::new(wave),
        is_changed,
    };
    Ok((kept, sample))
}
