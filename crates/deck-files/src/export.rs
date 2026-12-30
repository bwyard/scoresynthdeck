//! A song as a sound file.

use crate::disk::{NewFile, Place};
use crate::saved::Result;
use crate::wav::{LOUDEST, WAV, write_wav};
use deck_core::{Song, render, render_sides};
use std::sync::Arc;

/// How often a loop is played in the sound file. A song with parts is played once.
const TIMES: u16 = 4;

/// All of a sound file is in memory while it is made. An hour would take 700 MB, and twice that when left
/// and right differ.
const MOST_MINUTES: f64 = 30.0;

/// Whether its sound file would not get too long.
pub fn check_length(song: &Song) -> Result<()> {
    if song.minutes(TIMES) > MOST_MINUTES {
        return Err(format!("longer than {MOST_MINUTES} minutes. The song itself is kept").into());
    }
    Ok(())
}

/// What a sound file of this song has in it. With sides it has two numbers for every moment.
pub fn sound_of(song: Song, has_sides: bool) -> Vec<f32> {
    let make = if has_sides { render_sides } else { render };
    make(&Arc::new(song), WAV.sample_rate, TIMES)
}

pub fn write_sound(file: &mut dyn NewFile, has_sides: bool, sound: &[f32]) -> Result<()> {
    let channels = if has_sides { 2 } else { 1 };
    let sound = sound.iter().map(|x| (x * LOUDEST) as i32);
    Ok(write_wav(file, hound::WavSpec { channels, ..WAV }, sound)?)
}

/// Makes the sound file of a saved song. The one from before stays until the new one is whole. It has two
/// channels when something comes from only one side.
pub fn save_sound<'a>(place: impl Into<Place<'a>>, name: &str, song: Song) -> Result<()> {
    check_length(&song)?;
    let has_sides = song.has_sides();
    let sound = sound_of(song, has_sides);
    let file = format!("{name}.wav");
    let new = format!("{file}.new");
    place
        .into()
        .write(&file, &new, |file| write_sound(file, has_sides, &sound))
}
