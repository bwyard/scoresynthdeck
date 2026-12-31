use crate::disk::Place;
use crate::saved::{Head, MOST_NOTES, Result, read_with_head, write_text};
use deck_core::Song;
use serde::Serialize;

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
