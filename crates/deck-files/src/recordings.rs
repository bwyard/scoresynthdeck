//! What the microphone heard. Each recording has a file of its own beside the songs, and never changes.

use crate::disk::Place;
use crate::saved::{Result, alone};
use crate::wav::write_wav;
use deck_core::{Layer, Song, Take};
use std::collections::BTreeMap;
use std::io::{Cursor, ErrorKind, Seek, Write};
use std::sync::{Arc, Mutex};

const TAKE_BITS: u16 = 32;

/// The longest round of the loop is 48 seconds, which is 74 MB from the best microphone.
pub(crate) const MOST_SOUND: u64 = 128 << 20;

/// The song is saved by hand and by itself, maybe at the same moment.
static WRITING_TAKES: Mutex<()> = Mutex::new(());

fn file_name(id: u64) -> String {
    format!("microphone-{id}.wav")
}

/// The file of a recording beside the songs, if it is there and whole.
pub(crate) fn file_beside(place: Place, id: u64) -> Option<Vec<u8>> {
    let file = place.read_up_to(&file_name(id), MOST_SOUND).ok()?;
    sound_in(&file).map(|_| file)
}

/// Writes what the microphone heard, unless that was done before. A recording never changes.
pub(crate) fn write_takes(place: Place, song: &Song) -> Result<()> {
    let _alone = alone(&WRITING_TAKES);
    let mut takes = song.takes().filter(|take| !take.sound.is_empty());
    takes.try_for_each(|take| write_take(place, take))
}

fn write_take(place: Place, take: &Take) -> Result<()> {
    let file = file_name(take.id);
    if place.has(&file)? {
        return Ok(());
    }
    let new = format!("microphone-{}.new", take.id);
    place.write(&file, &new, |file| Ok(write_sound(file, take)?))
}

fn write_sound(file: impl Write + Seek, take: &Take) -> hound::Result<()> {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: take.sample_rate,
        bits_per_sample: TAKE_BITS,
        sample_format: hound::SampleFormat::Float,
    };
    write_wav(file, spec, take.sound.iter().copied())
}

/// The file that a take is kept in.
pub(crate) fn file_of(take: &Take) -> Result<Vec<u8>> {
    let mut file = Cursor::new(Vec::new());
    write_sound(&mut file, take)?;
    Ok(file.into_inner())
}

/// The sound in the file of a take, unless it is damaged.
pub(crate) fn sound_in(file: &[u8]) -> Option<Vec<f32>> {
    let file = hound::WavReader::new(file).ok()?;
    let sound: Vec<f32> = file.into_samples().collect::<hound::Result<_>>().ok()?;
    let is_whole = !sound.is_empty() && sound.iter().all(|x| x.is_finite());
    is_whole.then_some(sound)
}

/// What a take sounds like, or why it is silent.
fn take_sound(place: Place, take: &Take) -> std::result::Result<Vec<f32>, String> {
    let file = place.read_up_to(&file_name(take.id), MOST_SOUND);
    let file = file.map_err(|error| match error.kind() {
        ErrorKind::NotFound => "its file is gone".into(),
        _ => error.to_string(),
    })?;
    sound_in(&file).ok_or_else(|| "its file is damaged".into())
}

/// The sound of every take, by its number. Only one that the song has without its sound is read, and once. Without its
/// file a take is silent, so that the rest of the song still opens.
pub(crate) fn take_sounds(place: Place, song: &Song) -> BTreeMap<u64, Arc<[f32]>> {
    let read = |take: &Take| {
        if take.sound.is_empty() {
            take_sound(place, take).unwrap_or_default().into()
        } else {
            Arc::clone(&take.sound)
        }
    };
    let takes = by_number(song.takes()).into_iter();
    takes.map(|(id, take)| (id, read(take))).collect()
}

/// Each once, also when it is in more than one part. One with its sound goes before one that is silent.
pub(crate) fn by_number<'a>(takes: impl Iterator<Item = &'a Take>) -> BTreeMap<u64, &'a Take> {
    takes.fold(BTreeMap::new(), |mut known, take| {
        let one = known.entry(take.id).or_insert(take);
        if one.sound.is_empty() {
            *one = take;
        }
        known
    })
}

/// How many recordings of an open song are silent, and why.
pub(crate) fn silent(place: Place, song: &Song) -> Option<String> {
    let empty = song.takes().filter(|take| take.sound.is_empty());
    let problems = by_number(empty)
        .into_values()
        .filter_map(|take| take_sound(place, take).err());
    in_words(&problems.collect::<Vec<_>>())
}

/// With the reason of each.
pub(crate) fn in_words(problems: &[String]) -> Option<String> {
    let why = problems.first()?;
    Some(match problems.len() {
        1 => format!("A recording in this song is silent: {why}"),
        count => format!("{count} recordings in this song are silent: {why}"),
    })
}

/// Whether the file of every recording in it is there, and is one.
pub fn has_recordings(place: Place, song: &Song) -> bool {
    song.takes().all(|take| has_recording(place, take.id))
}

pub(crate) fn has_recording(place: Place, id: u64) -> bool {
    /// Enough to see what kind of file it is, and how long.
    const HEAD: u64 = 4_096;
    let head = place.begin_of(&file_name(id), HEAD).unwrap_or_default();
    hound::WavReader::new(&head[..]).is_ok_and(|file| file.duration() > 0)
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
