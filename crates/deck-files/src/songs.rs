//! Songs and kept loops: written, listed and opened again.

use crate::disk::Place;
use crate::recordings::{take_sounds, write_takes};
use crate::samples;
use crate::saved::{
    Head, MOST_NOTES, Result, Saved, check, free_name, new_name, notes_file, read_with_head,
    write_text,
};
use deck_core::{Layer, Rig, Sample, Song, Take};
use serde::Serialize;

/// The song that is being made. It is not in the list of saved songs.
pub(crate) const CURRENT: &str = "current";

/// Goes up with every change to the file that an older app would lose. The first versions wrote no number.
pub(crate) const FORMAT: u32 = 10;

/// A song in which every effect is one ready one.
const WAITING: u32 = 9;

/// The same, and no layer keeps a sound for its first note.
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
struct Page<'a> {
    #[serde(flatten)]
    head: Head,
    #[serde(flatten)]
    song: &'a Song,
}

/// The oldest format that keeps everything in this song.
fn format_of(song: &Song) -> u32 {
    if song.rigs.iter().any(Rig::needs_its_row) {
        FORMAT
    } else if song.has_waiting_sounds() {
        WAITING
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
    let song = &song.without_unused_rigs();
    let head = Head {
        format: format_of(song),
        ..head
    };
    let text = serde_json::to_string(&Page { head, song })?;
    if text.len() as u64 > MOST_NOTES {
        return Err(format!("the song is larger than {} MB", MOST_NOTES >> 20).into());
    }
    write_text(place, name, &text)
}

/// A song without what the microphone heard and without its samples, which are in other files.
fn read_notes(place: Place, name: &str) -> Result<(Head, Song)> {
    let (head, song): (Head, Song) = read_with_head(place, name, FORMAT)?;
    if !song.is_sound() {
        return Err("the file is damaged".into());
    }
    Ok((head, song))
}

/// The samples in `known` are not read again.
fn with_sounds(place: Place, song: Song, known: &[Sample]) -> Song {
    let sounds = take_sounds(place, &song);
    let song = song.with_all_layers(|layer| Layer {
        take: layer.take.map(|take| Take {
            sound: sounds.get(&take.id).cloned().unwrap_or_default(),
            ..take
        }),
        ..layer
    });
    samples::bring_beside(place, song, known)
}

fn read(place: Place, name: &str, known: &[Sample]) -> Result<(Song, Option<String>)> {
    let (head, song) = read_notes(place, name)?;
    let saved_as = head.saved_as.filter(|name| Saved::Song.has(name));
    Ok((with_sounds(place, song, known), saved_as))
}

pub(crate) fn belonging_to(saved_as: Option<&str>) -> Head {
    Head {
        saved_as: saved_as.map(str::to_owned),
        ..Head::default()
    }
}

/// Keeps the song that is being made, for the next start, and also where it is saved.
pub fn keep<'a>(place: impl Into<Place<'a>>, song: &Song, saved_as: Option<&str>) -> Result<()> {
    let place = place.into();
    place.make()?;
    write_takes(place, song)?;
    write_notes(place, CURRENT, song, belonging_to(saved_as))?;
    saved_as.map_or(Ok(()), |name| save(place, name, song))
}

/// Moves a song that can't be read out of the way of the next one, so that it is not lost. Gives its new name.
pub fn set_aside<'a>(place: impl Into<Place<'a>>) -> Result<String> {
    let place = place.into();
    let begin = format!("{CURRENT}-damaged-");
    let aside = notes_file(&free_name(place, &begin)?);
    place.rename(&notes_file(CURRENT), &aside)?;
    Ok(aside)
}

/// Whether there is a song of the last time, also when it can't be read. What nobody can look at may be there.
pub fn has_kept<'a>(place: impl Into<Place<'a>>) -> bool {
    place.into().has(&notes_file(CURRENT)).unwrap_or(true)
}

/// The song that was being made the last time, and where it is saved.
pub fn kept<'a>(place: impl Into<Place<'a>>) -> Result<(Song, Option<String>)> {
    read(place.into(), CURRENT, &[])
}

/// Puts a song in the list of saved ones.
pub fn save<'a>(place: impl Into<Place<'a>>, name: &str, song: &Song) -> Result<()> {
    let place = place.into();
    place.make()?;
    write_takes(place, song)?;
    write_notes(place, name, song, Head::default())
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

#[cfg(any(test, feature = "pretend"))]
pub fn open<'a>(place: impl Into<Place<'a>>, name: &str) -> Result<Song> {
    open_beside(place.into(), name, &[])
}

/// Opens a song while another one is still there. Samples that both have are in the memory once.
pub fn open_beside(place: Place, name: &str, known: &[Sample]) -> Result<Song> {
    check(place, Saved::Song, name)?;
    Ok(read(place, name, known)?.0)
}

/// A saved song without what the microphone heard and without its samples.
pub fn look_at_song(place: Place, name: &str) -> Result<Song> {
    check(place, Saved::Song, name)?;
    Ok(read_notes(place, name)?.1)
}
