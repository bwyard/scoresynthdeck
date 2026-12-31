use crate::disk::Place;
use crate::recordings::{file_beside, take_sounds, with_takes};
use crate::samples::{self, Search};
use crate::saved::song_file;
use crate::song_file::{SongFile, Sound};
use deck_core::{Sample, Song};
use std::collections::BTreeMap;

/// The samples in `known` are not read again.
pub(crate) fn with_sounds(place: Place, song: Song, known: &[Sample]) -> Song {
    let sounds = take_sounds(place, &song);
    samples::bring_beside(place, with_takes(song, &sounds), known)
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
