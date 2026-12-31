//! Songs and kept loops: written, listed and opened again.

use crate::disk::Place;
use crate::recordings::{take_sounds, write_takes};
use crate::samples;
use crate::saved::{
    Head, MOST_NOTES, Result, Saved, check, free_name, new_name, notes_file, read_with_head,
    song_file, write_text,
};
use crate::saved_songs::{OpenedSong, opened_from};
use crate::song_file::SongFile;
use deck_core::{Layer, Sample, Song, Take};
use serde::Serialize;
use std::collections::BTreeMap;
use std::sync::Arc;

/// The song that is being made. It is not in the list of saved songs.
pub(crate) const WORKING: &str = "working";
/// The same from a version before one file for each song. Such a version may still run, and writes it again.
pub(crate) const CURRENT: &str = "current";

/// Goes up with every change to the file that an older app would lose. The first versions wrote no number.
pub(crate) const FORMAT: u32 = 9;

/// A song in which no layer keeps a sound for its first note.
const RIGS: u32 = 8;

/// A song without the second lot of sounds of Score and without effects made of boxes, in which nobody typed the name of
/// a part and no knob turns by itself.
const CHANCE: u32 = 7;

/// A song in which every note always plays, with the pitch it was made with.
const MIXER: u32 = 6;

/// A song in which the mixer does nothing, every note of the beat is on one of the 16 steps, and no layers belong
/// together.
const SAMPLES: u32 = 5;

/// A song without samples, and without pads that stop others. It can have new synths, which an older app does not
/// have either.
///
/// Loops with a length of their own and our own synths share this number, so they have to be released together:
/// a version with only one of them would open a song with the other, and call it damaged.
const LEVELS: u32 = 4;

/// A song without anything that came after the groups of sounds.
const GROUPS: u32 = 3;

/// A song whose groups of sounds are as they begin, which the versions before the groups can open too.
const FIRST_MIX: u32 = 2;

/// The same with only one loop, which the versions before the parts can open too.
const ONE_LOOP: u32 = 1;

#[derive(Serialize)]
struct Page<'a, H> {
    #[serde(flatten)]
    head: H,
    #[serde(flatten)]
    song: &'a Song,
}

/// The oldest format that keeps everything in this song.
fn format_of(song: &Song) -> u32 {
    if song.has_waiting_sounds() {
        FORMAT
    } else if song.has_second_lot()
        || song.has_own_names()
        || song.has_sweeps()
        || !song.has_no_rigs()
    {
        RIGS
    } else if song.has_extras() {
        CHANCE
    } else if !song.has_first_mixer() || song.has_hits_between() || song.has_layers_together() {
        MIXER
    } else if !song.has_no_samples() {
        SAMPLES
    } else if !song.has_first_levels()
        || !song.has_first_sounds()
        || song.has_only_here()
        || song.has_rounds()
        || song.has_endings()
        || song.has_swing()
    {
        LEVELS
    } else if !song.has_first_mix() {
        GROUPS
    } else if song.is_arranged() {
        FIRST_MIX
    } else {
        ONE_LOOP
    }
}

pub(crate) fn write_notes(place: Place, name: &str, song: &Song, head: Head) -> Result<()> {
    let head = Head {
        format: format_of(song),
        ..head
    };
    write_text(place, name, &text_of(head, song)?)
}

pub(crate) fn text_of(head: impl Serialize, song: &Song) -> Result<String> {
    let text = serde_json::to_string(&Page { head, song })?;
    if text.len() as u64 > MOST_NOTES {
        return Err(format!("the song is larger than {} MB", MOST_NOTES >> 20).into());
    }
    Ok(text)
}

/// A song without what the microphone heard and without its samples, which are in other files.
pub(crate) fn read_notes(place: Place, name: &str) -> Result<(Head, Song)> {
    let (head, song): (Head, Song) = read_with_head(place, name, FORMAT)?;
    if !song.is_sound() {
        return Err("the file is damaged".into());
    }
    Ok((head, song))
}

/// The samples in `known` are not read again.
pub(crate) fn with_sounds(place: Place, song: Song, known: &[Sample]) -> Song {
    let sounds = take_sounds(place, &song);
    samples::bring_beside(place, with_takes(song, &sounds), known)
}

pub(crate) fn with_takes(song: Song, sounds: &BTreeMap<u64, Arc<[f32]>>) -> Song {
    song.with_all_layers(|layer| Layer {
        take: layer.take.map(|take| Take {
            sound: sounds.get(&take.id).cloned().unwrap_or_default(),
            ..take
        }),
        ..layer
    })
}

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

/// Puts a loop in the list of kept ones, and gives the name of its file.
pub fn save_loop<'a>(place: impl Into<Place<'a>>, title: String, song: &Song) -> Result<String> {
    let place = place.into();
    place.make()?;
    let name = new_name(place, Saved::Loop)?;
    write_takes(place, song)?;
    let head = Head {
        title: Some(title),
        ..Head::default()
    };
    write_notes(place, &name, song, head)?;
    Ok(name)
}

/// What a kept loop is called, and the loop without what the microphone heard.
pub fn look_at_loop<'a>(place: impl Into<Place<'a>>, name: &str) -> Result<(String, Song)> {
    let (head, song) = read_notes(place.into(), name)?;
    Ok((head.title.unwrap_or_default(), song))
}

pub fn open_loop<'a>(place: impl Into<Place<'a>>, name: &str) -> Result<Song> {
    let place = place.into();
    check(place, Saved::Loop, name)?;
    let song = with_sounds(place, look_at_loop(place, name)?.1, &[]);
    let is_gone = |take: &Take| take.sound.is_empty();
    if song.takes().any(is_gone) {
        return Err("its recording is gone".into());
    }
    if let Some(sample) = song.samples.iter().find(|sample| sample.is_missing()) {
        let name = &sample.name;
        return Err(samples::is_missing(name).into());
    }
    Ok(song)
}
