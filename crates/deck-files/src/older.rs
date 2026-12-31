use crate::disk::Place;
use crate::notes::read_notes;
use crate::samples::{self, Search};
use crate::saved::{Head, Result, Saved, alone, first_free, new_name, notes_file, song_file};
use crate::saving::{NAMING, NO_NAME};
use crate::sentences::missing_on;
use crate::song_file::{SongFile, needed, write_new};
use crate::sounds_beside::{sound_beside, with_new_numbers};
use crate::working::{CURRENT, WORKING};
use deck_core::Song;
use std::error::Error;
use std::io::ErrorKind;

pub const FOLDER: &str = "Older songs";
/// So much stays free for what somebody records meanwhile. The longest sample is 115 MB.
pub const ROOM: u64 = 200 << 20;
const RESERVED: &str = "room for recordings.new";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Older {
    /// From new to old.
    pub ready: Vec<String>,
    /// With the reason of each.
    pub unreadable: Vec<(String, String)>,
}

/// What became of the songs of an older version.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CameOver {
    pub count: usize,
    /// Those that are not as they were, with what their new file lacks.
    pub missing: Vec<(String, String)>,
    /// With the reason of each.
    pub stays: Vec<(String, String)>,
    /// How many the disk had no room for.
    pub without_room: usize,
}

/// What did not come over yet. The song that an older version was making is one of them, once this one has its own.
pub fn older_songs<'a>(place: impl Into<Place<'a>>) -> Older {
    let place = place.into();
    let files = place.names();
    let is_there = |name: &str| files.contains(&notes_file(name));
    let names = files.iter().filter_map(|file| file.strip_suffix(".json"));
    let mut names: Vec<_> = names.filter(|name| Saved::Song.has(name)).collect();
    names.sort_unstable_by(|one, other| other.cmp(one));
    names.extend((is_there(CURRENT) && is_there(WORKING)).then_some(CURRENT));
    let add = |mut all: Older, name: &str| {
        match read_notes(place, name) {
            Ok(_) => all.ready.push(name.to_owned()),
            Err(problem) => {
                all.unreadable.push((name.to_owned(), problem.to_string()));
            }
        }
        all
    };
    names.into_iter().fold(Older::default(), add)
}

fn is_full(problem: &(dyn Error + 'static)) -> bool {
    let kind = problem
        .downcast_ref::<std::io::Error>()
        .map(std::io::Error::kind);
    matches!(
        kind,
        Some(ErrorKind::StorageFull | ErrorKind::QuotaExceeded)
    ) || problem.source().is_some_and(is_full)
}

/// Makes one file of each of these songs, one after the other, until the disk has no more room than `ROOM`.
pub fn bring_all_over<'a>(place: impl Into<Place<'a>>, names: &[String]) -> CameOver {
    let place = place.into();
    let mut all = CameOver::default();
    let mut room = (place.take_room(RESERVED, ROOM)).map_err(Into::into);
    for (at, name) in names.iter().enumerate() {
        let came = std::mem::replace(&mut room, Ok(())).and_then(|()| bring_over(place, name));
        match came {
            Ok(missing) => {
                all.count += 1;
                all.missing.extend(missing.map(|it| (name.clone(), it)));
            }
            Err(problem) if is_full(&*problem) => {
                all.without_room = names.len() - at;
                break;
            }
            Err(problem) => all.stays.push((name.clone(), problem.to_string())),
        }
    }
    free_room(place);
    all
}

/// A power cut can leave it there.
pub(crate) fn free_room(place: Place) {
    let _ = place.remove(RESERVED);
}

/// Makes one file of an older song, and only then moves the older one to a folder of its own. When another song has that
/// name already, both stay in the list. Gives what the new file lacks.
pub fn bring_over<'a>(place: impl Into<Place<'a>>, name: &str) -> Result<Option<String>> {
    let _alone = alone(&NAMING);
    let place = place.into();
    if !place.has(&notes_file(name))? {
        // Whoever saved it meanwhile did this first.
        return Ok(None);
    }
    let (head, song) = read_notes(place, name)?;
    let missing = samples::searching(place, |search| {
        let song = with_new_numbers(search, song.with_needed_samples(), |_| true);
        let to = if name == CURRENT {
            name_for_current(place, &head, &song)?
        } else {
            name_for(place, name, &song)?
        };
        to.map_or(Ok(None), |to| write(place, search, &to, &song))
    })?;
    put_away(place, name)?;
    Ok(missing)
}

fn has_same(place: Place, name: &str, song: &Song) -> bool {
    let file = SongFile::open(place, &song_file(name));
    file.and_then(|mut file| file.notes())
        .is_ok_and(|notes| notes.song == *song)
}

/// Nothing when it is there already.
fn name_for(place: Place, name: &str, song: &Song) -> Result<Option<String>> {
    let begin = Saved::Song.start();
    let at = name.strip_prefix(begin).and_then(|at| at.parse().ok());
    let after = at.into_iter().flat_map(|at: u64| (at..u64::MAX).skip(1));
    let after = after.map(|at| format!("{begin}{at}"));
    let look = |it: String| -> Result<Option<Option<String>>> {
        let is_free =
            !place.has(&song_file(&it))? && (it == name || !place.has(&notes_file(&it))?);
        Ok(if is_free {
            Some(Some(it))
        } else {
            has_same(place, &it, song).then_some(None)
        })
    };
    let found = std::iter::once(name.to_owned())
        .chain(after)
        .find_map(|it| look(it).transpose());
    found.unwrap_or_else(|| Ok(Some(new_name(place, Saved::Song)?)))
}

fn name_for_current(place: Place, head: &Head, song: &Song) -> Result<Option<String>> {
    let is_working = || read_notes(place, WORKING).is_ok_and(|(_, it)| it == *song);
    let is_saved = || {
        let name = head.saved_as.as_deref();
        name.is_some_and(|name| Saved::Song.has(name) && has_same(place, name, song))
    };
    if song.is_empty() || is_working() || is_saved() {
        return Ok(None);
    }
    new_name(place, Saved::Song).map(Some)
}

/// It gets its name when it was compared with the old one, so that no half song is ever in the list.
fn write(place: Place, search: &Search, name: &str, song: &Song) -> Result<Option<String>> {
    let beside = format!("{name}.coming");
    if place.has(&beside)? {
        place.remove(&beside)?;
    }
    let page = write_new(place, &beside, NO_NAME, song, |sound| {
        sound_beside(place, search, sound)
    })?;
    let compared = compare(place, search, &beside, song);
    if compared.is_err() {
        let _ = place.remove(&beside);
    }
    compared?;
    place.rename(&beside, &song_file(name))?;
    Ok(missing_on(&page))
}

pub(crate) fn compare(place: Place, search: &Search, file: &str, song: &Song) -> Result<()> {
    let mut file = SongFile::open(place, file)?;
    let mut is_same = file.notes()?.song == *song;
    for sound in needed(song)? {
        is_same &= file.sound(sound).ok() == sound_beside(place, search, sound);
    }
    let problem = || "the new file is not the same".into();
    is_same.then_some(()).ok_or_else(problem)
}

/// Its recordings and samples stay where they are.
pub(crate) fn put_away(place: Place, name: &str) -> Result<()> {
    let away = place.with_folder(FOLDER, |place| -> Result<String> {
        place.make()?;
        let more = (2..u32::MAX).map(|at| format!("{name} {at}"));
        first_free(place, std::iter::once(name.to_owned()).chain(more))
    })?;
    let to = format!("{FOLDER}/{}", notes_file(&away));
    Ok(place.rename(&notes_file(name), &to)?)
}

/// The song that this version goes on with was still that of an older one.
pub fn put_current_away<'a>(place: impl Into<Place<'a>>) -> Result<()> {
    put_away(place.into(), CURRENT)
}

/// As a version before one file for each song did it.
#[cfg(any(test, feature = "pretend"))]
pub fn save_as_before<'a>(place: impl Into<Place<'a>>, name: &str, song: &Song) -> Result<()> {
    let place = place.into();
    place.make()?;
    crate::recordings::write_takes(place, song)?;
    crate::notes::write_notes(place, name, song, Head::default())
}
