use crate::disk::Place;
use crate::older::{bring_over, free_room};
use crate::opening::loses_lines;
use crate::samples;
use crate::saved::{Result, Saved, alone, new_name, notes_file, song_file};
use crate::sentences::missing_on;
use crate::song_file::{SongFile, Sound, tidy_one, write_new, write_over};
use crate::sounds_beside::{sound_beside, with_new_numbers};
use deck_core::Song;
use std::error::Error;
use std::sync::Mutex;

/// A name is only free until somebody writes a song there.
pub(crate) static NAMING: Mutex<()> = Mutex::new(());

/// Nobody can give a song a name yet.
pub(crate) const NO_NAME: &str = "";

/// Where a song went, and what its file still lacks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedSong {
    pub name: String,
    /// Why it has a new file, when the one it had stays as it is.
    pub beside: Option<String>,
    pub missing: Option<String>,
}

/// Why a saved song has to stay as it is, although it was changed.
fn why_it_stays(place: Place, file: &str) -> Result<Option<String>> {
    if !place.has(file)? {
        return Ok(None);
    }
    let loses = || {
        let mut old = SongFile::open(place, file)?;
        old.check_replaceable()?;
        Ok(loses_lines(&mut old))
    };
    // A disk that fails once is no reason for a second song.
    let why = match loses().or_else(|_: Box<dyn Error>| loses()) {
        Ok(false) => return Ok(None),
        Ok(true) => "it has something in it that this version does not know".to_owned(),
        Err(problem) => problem.to_string(),
    };
    Ok(Some(format!("{file} stays as it is: {why}")))
}

/// Writes a saved song with all its sounds again. It goes beside the one that is there when that would lose something.
pub fn save<'a>(place: impl Into<Place<'a>>, name: &str, song: &Song) -> Result<SavedSong> {
    let place = place.into();
    place.make()?;
    let is_older = !place.has(&song_file(name))? && place.has(&notes_file(name))?;
    let in_the_way = is_older.then(|| bring_over(place, name).err()).flatten();
    let stays = match in_the_way {
        Some(problem) => Some(format!("{name}.json stays as it is: {problem}")),
        None => why_it_stays(place, &song_file(name))?,
    };
    let Some(stays) = stays else {
        return write(place, Some(name), name, song);
    };
    Ok(SavedSong {
        beside: Some(format!("{stays}. The song goes on in a new file")),
        ..save_beside(place, Some(name), song)?
    })
}

/// Puts a song in the list. What it has without its sound comes from the saved one that it was made from.
pub fn save_beside(place: Place, from: Option<&str>, song: &Song) -> Result<SavedSong> {
    place.make()?;
    let _alone = alone(&NAMING);
    write(place, from, &new_name(place, Saved::Song)?, song)
}

fn write(place: Place, from: Option<&str>, name: &str, song: &Song) -> Result<SavedSong> {
    let mut old = from.and_then(|from| SongFile::open(place, &song_file(from)).ok());
    let page = samples::searching(place, |search| {
        let song = with_new_numbers(search, song.clone(), |it| it.is_changed);
        let mut sound = |sound: Sound| {
            let inside = old.as_mut().and_then(|old| old.sound(sound).ok());
            let inside = inside.filter(|file| sound.is_whole(file));
            inside.or_else(|| sound_beside(place, search, sound))
        };
        let file = song_file(name);
        if from == Some(name) {
            write_over(place, &file, NO_NAME, &song, &mut sound)
        } else {
            write_new(place, &file, NO_NAME, &song, &mut sound)
        }
    })?;
    Ok(SavedSong {
        name: name.to_owned(),
        beside: None,
        missing: missing_on(&page),
    })
}

/// Puts away what a power cut left. A song that was whole but had no name yet comes in the list.
pub fn tidy<'a>(place: impl Into<Place<'a>>) {
    let place = place.into();
    free_room(place);
    let ending = format!("{}.new", song_file(""));
    let left = place.names().into_iter().filter(|file| {
        let name = file.strip_suffix(&ending);
        name.is_some_and(|name| Saved::Song.has(name))
    });
    for new in left {
        let _alone = alone(&NAMING);
        // What can't be put away now is there the next time.
        let _ = tidy_one(place, &new, || {
            Ok(song_file(&new_name(place, Saved::Song)?))
        });
    }
}
