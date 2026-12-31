use crate::disk::Place;
use crate::older::{bring_over, free_room};
use crate::recordings::{file_beside, has_recording, in_words, silent};
use crate::samples::{self, Search, one_or_more};
use crate::saved::{Result, Saved, alone, check, new_name, notes_file, song_file};
use crate::song_file::{
    FrontPage, NO_ROOM, Opened, Silent, SongFile, Sound, needed, tidy_one, write_new, write_over,
};
use crate::songs::{read_notes, with_sounds};
use deck_core::{Sample, Song};
use std::collections::BTreeMap;
use std::error::Error;
use std::sync::Mutex;

/// A name is only free until somebody writes a song there.
pub(crate) static NAMING: Mutex<()> = Mutex::new(());

/// Nobody can give a song a name yet.
pub(crate) const NO_NAME: &str = "";

#[derive(Clone, Debug)]
pub struct OpenedSong {
    pub song: Song,
    /// What somebody has to know about its sounds.
    pub news: Option<String>,
    /// What its file still lacks, for whoever saves it.
    pub missing: Option<String>,
    /// Its file has everything that is in it now.
    pub is_saved: bool,
}

/// Where a song went, and what its file still lacks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedSong {
    pub name: String,
    /// Why it has a new file, when the one it had stays as it is.
    pub beside: Option<String>,
    pub missing: Option<String>,
}

impl OpenedSong {
    /// Its sounds are in files beside it.
    pub(crate) fn beside(place: Place, song: Song, is_saved: bool) -> Self {
        let news = [samples::news(&song.samples), silent(place, &song)];
        Self {
            news: joined(news),
            missing: None,
            is_saved,
            song,
        }
    }
}

pub fn joined(news: impl IntoIterator<Item = Option<String>>) -> Option<String> {
    let news: Vec<_> = news.into_iter().flatten().collect();
    (!news.is_empty()).then(|| news.join(". "))
}

/// A sentence that begins with the names of these sounds.
fn told(sounds: &[(Sound, Option<String>)], one: &str, more: &str) -> Option<String> {
    let samples = sounds.iter().filter_map(|(_, name)| name.clone());
    let recordings = sounds
        .iter()
        .filter(|(sound, _)| matches!(sound, Sound::Recording(_)));
    let recordings = match (recordings.count(), sounds.len()) {
        (0, _) => None,
        (1, 1) => Some("A recording".to_owned()),
        (1, _) => Some("a recording".to_owned()),
        (count, _) => Some(format!("{count} recordings")),
    };
    let names: Vec<_> = samples.chain(recordings).collect();
    let (names, _) = one_or_more(&names, "", "");
    let rest = if sounds.len() == 1 { one } else { more };
    (!sounds.is_empty()).then(|| format!("{names} {rest}"))
}

fn without_room(sounds: &[(Sound, Option<String>)]) -> Option<String> {
    told(
        sounds,
        "is silent, because there is no room for it in the memory",
        "are silent, because there is no room for them in the memory",
    )
}

fn missing_text(
    gone: &[(Sound, Option<String>)],
    damaged: &[(Sound, Option<String>)],
) -> Option<String> {
    joined([
        told(
            gone,
            "is still missing in this file",
            "are still missing in this file",
        ),
        told(
            damaged,
            "is still damaged in this file",
            "are still damaged in this file",
        ),
    ])
}

pub(crate) fn missing_on(page: &FrontPage) -> Option<String> {
    let damaged = page.sounds.iter().filter(|it| it.is_damaged);
    let damaged: Vec<_> = damaged.map(|it| (it.sound, it.name.clone())).collect();
    let gone = page.missing.iter();
    let gone: Vec<_> = gone.map(|it| (it.sound, it.name.clone())).collect();
    missing_text(&gone, &damaged)
}

fn is_heard(song: &Song, sound: Sound) -> bool {
    match sound {
        Sound::Recording(id) => (song.takes()).any(|it| it.id == id && !it.sound.is_empty()),
        Sound::Sample(id) => (song.samples.iter()).any(|it| it.id == id && !it.is_missing()),
    }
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

fn loses_lines(file: &mut SongFile) -> bool {
    file.notes().is_ok_and(|notes| notes.has_unknown)
}

/// Its samples get a file beside the songs too. What is being made, loops and kits only look there.
fn keep_along(place: Place, file: &mut SongFile, song: &Song) {
    let heard = song.samples.iter().filter(|it| !it.is_missing());
    let new = samples::without_file(place, heard.map(|it| it.id));
    for sample in song.samples.iter().filter(|it| new.contains(&it.id)) {
        if let Ok(sound) = file.sound(Sound::Sample(sample.id)) {
            // Without room for it the song still plays, and its own file has it.
            let _ = samples::keep_hidden(place, &sample.name, &sound);
        }
    }
}

/// The same for a song that was opened in a show, where nothing is copied while it plays.
pub fn keep_samples(place: Place, name: &str, song: &Song) {
    let mut lost = samples::without_file(place, song.samples.iter().map(|it| it.id)).into_iter();
    if lost.next().is_some()
        && let Ok(mut file) = SongFile::open(place, &song_file(name))
    {
        keep_along(place, &mut file, song);
    }
}

pub(crate) fn opened_from(
    place: Place,
    file: &mut SongFile,
    known: &[Sample],
) -> Result<OpenedSong> {
    let Opened { song, silent, .. } = file.song_beside(known)?;
    let (too_much, lost): (Vec<_>, Vec<_>) = silent.into_iter().partition(|it| it.why == NO_ROOM);
    let song = if lost.is_empty() {
        song
    } else {
        let beside = with_sounds(place, song.clone(), &song.samples);
        beside.with_samples(&song.samples)
    };
    let (found, lost): (Vec<Silent>, Vec<_>) =
        lost.into_iter().partition(|it| is_heard(&song, it.sound));
    let named = |of: &[Silent], is: fn(&Sound) -> bool| -> Vec<_> {
        let of = of.iter().filter(|it| is(&it.sound));
        of.map(|it| (it.sound, it.name.clone())).collect()
    };
    let is_sample = |sound: &Sound| matches!(sound, Sound::Sample(_));
    let is_recording = |sound: &Sound| matches!(sound, Sound::Recording(_));
    let problems = lost.iter().filter(|it| is_recording(&it.sound));
    let problems: Vec<_> = problems.map(|it| it.why.clone()).collect();
    let is_told = |it: &&Sample| {
        !too_much
            .iter()
            .any(|much| much.sound == Sound::Sample(it.id))
    };
    let samples: Vec<_> = song.samples.iter().filter(is_told).cloned().collect();
    let unknown = loses_lines(file).then(|| {
        "It has something in it that this version does not know. What you change becomes a song beside it".to_owned()
    });
    let is_saved = found.is_empty();
    Ok(OpenedSong {
        news: joined([
            samples::news(&samples),
            in_words(&problems),
            told(
                &named(&found, is_sample),
                "was not in this song. It came from your samples, and is in the song from now on",
                "were not in this song. They came from your samples, and are in the song from now on",
            ),
            told(
                &named(&found, is_recording),
                "was not in this song. It was still beside your songs, and is in the song from now on",
                "were not in this song. They were still beside your songs, and are in the song from now on",
            ),
            without_room(&named(&too_much, |_| true)),
            unknown,
        ]),
        missing: {
            let (gone, damaged): (Vec<_>, Vec<_>) =
                (named(&lost, |_| true).into_iter()).partition(|(sound, _)| !file.has(*sound));
            missing_text(&gone, &damaged)
        },
        is_saved,
        song,
    })
}

/// Reads a saved song in either form.
fn read<T>(
    place: Place,
    name: &str,
    file: impl FnOnce(&mut SongFile) -> Result<T>,
    older: impl FnOnce(Song) -> T,
) -> Result<T> {
    check(place, Saved::Song, name)?;
    let one_file = song_file(name);
    if !place.has(&one_file)? {
        match read_notes(place, name) {
            Ok((_, song)) => return Ok(older(song)),
            // It may have come over a moment ago.
            Err(_) if place.has(&one_file)? => {}
            Err(problem) => return Err(problem),
        }
    }
    file(&mut SongFile::open(place, &one_file)?)
}

/// Opens a song while another one is still there. Samples that both have are in the memory once.
pub fn open_beside(place: Place, name: &str, known: &[Sample]) -> Result<OpenedSong> {
    let opened = open_for_show(place, name, known)?;
    keep_samples(place, name, &opened.song);
    Ok(opened)
}

/// The same, but nothing is written meanwhile.
pub fn open_for_show(place: Place, name: &str, known: &[Sample]) -> Result<OpenedSong> {
    let older = |song| OpenedSong::beside(place, with_sounds(place, song, known), true);
    read(place, name, |file| opened_from(place, file, known), older)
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

#[cfg(any(test, feature = "pretend"))]
pub fn open<'a>(place: impl Into<Place<'a>>, name: &str) -> Result<Song> {
    Ok(open_beside(place.into(), name, &[])?.song)
}

/// A saved song without what the microphone heard and without its samples.
pub fn look_at_song(place: Place, name: &str) -> Result<Song> {
    read(place, name, |file| Ok(file.notes()?.song), |song| song)
}

/// What is not there of a saved song. It reads no sound unless it has to look for it.
pub(crate) fn first_missing(place: Place, search: &Search, name: &str) -> Result<Option<String>> {
    let mut too_much = None;
    let look = |file: &mut SongFile| {
        let song = file.notes()?.song;
        let inside = needed(&song)?.into_iter().filter(|sound| file.has(*sound));
        let inside: Vec<Sound> = inside.collect();
        too_much = file.first_without_room(&inside);
        Ok((song, inside))
    };
    let (song, inside) = read(place, name, look, |song| (song, Vec::new()))?;
    let name_of = |id| {
        let sample = song.samples.iter().find(|it| it.id == id);
        sample.map(|it| it.name.clone())
    };
    let is_gone = |sound: &Sound| {
        !inside.contains(sound)
            && match *sound {
                Sound::Recording(id) => !has_recording(place, id),
                Sound::Sample(id) => !search.has(id),
            }
    };
    let gone = needed(&song)?.into_iter().find(is_gone);
    let gone = gone.map(|sound| match sound {
        Sound::Recording(_) => "a recording in it is gone".to_owned(),
        Sound::Sample(id) => samples::is_missing(name_of(id).as_deref().unwrap_or("A sample")),
    });
    let too_much = too_much.and_then(|sound| {
        let name = match sound {
            Sound::Recording(_) => None,
            Sound::Sample(id) => name_of(id),
        };
        without_room(&[(sound, name)])
    });
    Ok(gone.or(too_much))
}

/// The file of a sound beside the songs.
pub(crate) fn sound_beside(place: Place, search: &Search, sound: Sound) -> Option<Vec<u8>> {
    match sound {
        Sound::Recording(id) => file_beside(place, id),
        Sound::Sample(id) => search.file(id),
    }
}

/// A sample that another program changed is another one from now on.
pub(crate) fn with_new_numbers(
    search: &Search,
    song: Song,
    is_wanted: impl Fn(&Sample) -> bool,
) -> Song {
    let samples = song.samples.iter().filter(|it| is_wanted(it));
    let new: BTreeMap<_, _> = samples
        .filter_map(|it| Some((it.id, search.new_number(it.id)?)))
        .collect();
    if new.is_empty() {
        return song;
    }
    song.with_sample_numbers(&new)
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
