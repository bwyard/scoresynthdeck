use crate::disk::Place;
use crate::notes::read_notes;
use crate::recordings::{has_recording, in_words, silent};
use crate::samples::{self, Search};
use crate::saved::{Result, Saved, check, song_file};
use crate::sentences::{joined, missing_text, told, without_room};
use crate::song_file::{NO_ROOM, Opened, Silent, SongFile, Sound, needed};
use crate::sounds_beside::{keep_samples, with_sounds};
use deck_core::{Sample, Song};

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

fn is_heard(song: &Song, sound: Sound) -> bool {
    match sound {
        Sound::Recording(id) => (song.takes()).any(|it| it.id == id && !it.sound.is_empty()),
        Sound::Sample(id) => (song.samples.iter()).any(|it| it.id == id && !it.is_missing()),
    }
}

pub(crate) fn loses_lines(file: &mut SongFile) -> bool {
    file.notes().is_ok_and(|notes| notes.has_unknown)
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
