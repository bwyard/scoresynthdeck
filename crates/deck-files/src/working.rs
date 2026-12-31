use crate::disk::Place;
use crate::notes::{read_notes, write_notes};
use crate::opening::{OpenedSong, opened_from};
use crate::recordings::write_takes;
use crate::saved::{Head, Result, Saved, free_name, notes_file, song_file};
use crate::song_file::SongFile;
use crate::sounds_beside::with_sounds;
use deck_core::Song;

/// The song that is being made. It is not in the list of saved songs.
pub(crate) const WORKING: &str = "working";

/// The same from a version before one file for each song. Such a version may still run, and writes it again.
pub(crate) const CURRENT: &str = "current";

/// Keeps the song that is being made, for the next start, with the saved one that it belongs to.
pub fn keep<'a>(
    place: impl Into<Place<'a>>,
    song: &Song,
    saved_as: Option<&str>,
    is_saved: bool,
) -> Result<()> {
    let place = place.into();
    place.make()?;
    write_takes(place, song)?;
    let head = Head {
        saved_as: saved_as.map(str::to_owned),
        is_saved,
        ..Head::default()
    };
    write_notes(place, WORKING, song, head)
}

fn last(place: Place) -> std::io::Result<&'static str> {
    Ok(if place.has(&notes_file(WORKING))? {
        WORKING
    } else {
        CURRENT
    })
}

/// Moves a song that can't be read out of the way of the next one, so that it is not lost. Gives its new name.
pub fn set_aside<'a>(place: impl Into<Place<'a>>) -> Result<String> {
    let place = place.into();
    let last = last(place)?;
    let aside = notes_file(&free_name(place, &format!("{last}-damaged-"))?);
    place.rename(&notes_file(last), &aside)?;
    Ok(aside)
}

/// Whether the song of the last time is still that of an older version.
pub fn has_only_current<'a>(place: impl Into<Place<'a>>) -> bool {
    let place = place.into();
    let has = |name| place.has(&notes_file(name));
    has(WORKING).is_ok_and(|has| !has) && has(CURRENT).unwrap_or(false)
}

/// Whether there is a song of the last time, also when it can't be read. What nobody can look at may be there.
pub fn has_kept<'a>(place: impl Into<Place<'a>>) -> bool {
    let place = place.into();
    let has = |name| place.has(&notes_file(name)).unwrap_or(true);
    has(WORKING) || has(CURRENT)
}

/// The song that was being made the last time.
#[derive(Clone, Debug)]
pub struct Last {
    /// It is only saved when nothing was changed after that.
    pub opened: OpenedSong,
    pub saved_as: Option<String>,
}

/// It is from the file where it is saved when that has all of it, because somebody may have put another one there.
pub fn kept<'a>(place: impl Into<Place<'a>>) -> Result<Last> {
    let place = place.into();
    let (head, song) = read_notes(place, last(place)?)?;
    let saved_as = head.saved_as.filter(|name| Saved::Song.has(name));
    let file = |name: &String| SongFile::open(place, &song_file(name)).ok();
    let mut file = saved_as.as_ref().and_then(file);
    let whole = file.as_mut().filter(|_| head.is_saved);
    if let Some(opened) = whole.and_then(|file| opened_from(place, file, &[]).ok()) {
        return Ok(Last { opened, saved_as });
    }
    // Another recording beside the songs can have the same number as one from somebody else.
    let song = match &mut file {
        Some(file) => file.fill(song),
        None => song,
    };
    let known = song.samples.clone();
    let song = with_sounds(place, song, &known);
    let opened = OpenedSong::beside(place, song, false);
    Ok(Last { opened, saved_as })
}
