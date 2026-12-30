//! A song as a sound file.

use crate::disk::{NewFile, Place};
use crate::saved::Result;
use deck_core::{Song, render, render_sides};
use std::io::BufWriter;
use std::sync::Arc;

/// How often a loop is played in the sound file. A song with parts is played once.
const TIMES: u16 = 4;

pub(crate) const WAV: hound::WavSpec = hound::WavSpec {
    channels: 1,
    sample_rate: 48_000,
    bits_per_sample: 24,
    sample_format: hound::SampleFormat::Int,
};

const LOUDEST: f32 = 8_388_607.0;

/// All of a sound file is in memory while it is made. An hour would take 700 MB, and twice that when left
/// and right differ.
const MOST_MINUTES: f64 = 30.0;

/// Writes sound into a file, a piece at a time.
pub(crate) fn write_wav<S: hound::Sample>(
    file: &mut dyn NewFile,
    spec: hound::WavSpec,
    sound: impl IntoIterator<Item = S>,
) -> Result<()> {
    let mut wav = hound::WavWriter::new(BufWriter::new(file), spec)?;
    sound.into_iter().try_for_each(|x| wav.write_sample(x))?;
    Ok(wav.finalize()?)
}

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
    write_wav(file, hound::WavSpec { channels, ..WAV }, sound)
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
