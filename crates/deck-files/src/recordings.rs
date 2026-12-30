//! What the microphone heard. Each recording has a file of its own beside the songs, and never changes.

use crate::disk::Place;
use crate::export::write_wav;
use crate::saved::Result;
use deck_core::{Song, Take};
use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::sync::{Arc, Mutex, PoisonError};

const TAKE_BITS: u16 = 32;

/// The longest round of the loop is 48 seconds, which is 74 MB from the best microphone.
pub(crate) const MOST_SOUND: u64 = 128 << 20;

/// The song is saved by hand and by itself, maybe at the same moment.
static WRITING_TAKES: Mutex<()> = Mutex::new(());

fn take_file(take: &Take) -> String {
    format!("microphone-{}.wav", take.id)
}

/// Writes what the microphone heard, unless that was done before. A recording never changes.
pub(crate) fn write_takes(place: Place, song: &Song) -> Result<()> {
    let _alone = WRITING_TAKES.lock().unwrap_or_else(PoisonError::into_inner);
    let takes = song.all_layers().filter_map(|layer| layer.take.as_ref());
    for take in takes.filter(|take| !take.sound.is_empty()) {
        let file = take_file(take);
        if place.has(&file)? {
            continue;
        }
        let new = format!("microphone-{}.new", take.id);
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: take.sample_rate,
            bits_per_sample: TAKE_BITS,
            sample_format: hound::SampleFormat::Float,
        };
        place.write(&file, &new, |file| {
            write_wav(file, spec, take.sound.iter().copied())
        })?;
    }
    Ok(())
}

fn sound_in(file: &[u8]) -> std::result::Result<Vec<f32>, hound::Error> {
    hound::WavReader::new(file)?.into_samples().collect()
}

/// What a take sounds like, or why it is silent.
fn take_sound(place: Place, take: &Take) -> std::result::Result<Vec<f32>, String> {
    let file = place.read_up_to(&take_file(take), MOST_SOUND);
    let file = file.map_err(|error| match error.kind() {
        ErrorKind::NotFound => "its file is gone".into(),
        _ => error.to_string(),
    })?;
    sound_in(&file)
        .ok()
        .filter(|sound| !sound.is_empty() && sound.iter().all(|x| x.is_finite()))
        .ok_or_else(|| "its file is damaged".into())
}

/// The sound of every take, by its number. A copied part has the same ones, which are read once. Without
/// its file a take is silent, so that the rest of the song still opens.
pub(crate) fn take_sounds(place: Place, song: &Song) -> BTreeMap<u64, Arc<[f32]>> {
    let takes = song.all_layers().filter_map(|layer| layer.take.as_ref());
    let takes: BTreeMap<_, _> = takes.map(|take| (take.id, take)).collect();
    let read = |take| take_sound(place, take).unwrap_or_default().into();
    takes
        .into_iter()
        .map(|(id, take)| (id, read(take)))
        .collect()
}

/// How many recordings of an open song are silent, and why.
pub fn silent<'a>(place: impl Into<Place<'a>>, song: &Song) -> Option<String> {
    let place = place.into();
    let takes = song.all_layers().filter_map(|layer| layer.take.as_ref());
    let empty = takes.filter(|take| take.sound.is_empty());
    let empty: BTreeMap<_, _> = empty.map(|take| (take.id, take)).collect();
    let problems = empty
        .into_values()
        .filter_map(|take| take_sound(place, take).err());
    let problems: Vec<_> = problems.collect();
    let why = problems.first()?;
    Some(match problems.len() {
        1 => format!("A recording in this song is silent: {why}"),
        count => format!("{count} recordings in this song are silent: {why}"),
    })
}

/// Whether the file of every recording in it is there, and is one.
pub fn has_recordings(place: Place, song: &Song) -> bool {
    /// Enough to see what kind of file it is, and how long.
    const HEAD: u64 = 4_096;
    let mut takes = song.all_layers().filter_map(|layer| layer.take.as_ref());
    takes.all(|take| {
        let head = place.begin_of(&take_file(take), HEAD).unwrap_or_default();
        hound::WavReader::new(&head[..]).is_ok_and(|file| file.duration() > 0)
    })
}
