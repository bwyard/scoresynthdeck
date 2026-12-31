use super::{FOLDER, Search};
use crate::disk::Place;
use crate::sentences::one_or_more;
use deck_core::{MOST_FRAMES_IN_A_SONG, Sample, Song};
use std::sync::Arc;

/// Gives a song its sound for every sample, as far as it is there and fits.
pub fn bring(place: Place, song: Song) -> Song {
    bring_beside(place, song, &[])
}

/// The same, but what another song has already is not read again.
pub fn bring_beside(place: Place, song: Song, known: &[Sample]) -> Song {
    if song.samples.is_empty() {
        return song;
    }
    place.with_folder(FOLDER, |place| {
        let search = Search::new(place);
        let mut room = MOST_FRAMES_IN_A_SONG;
        let known = |id| {
            let mut whole = known.iter().filter(|it| !it.is_missing() && !it.is_changed);
            let sample = whole.find(|it| it.id == id)?;
            Some((Arc::clone(&sample.wave), false))
        };
        let read = |id| {
            let (wave, is_changed) = search.find(id)?;
            Some((Arc::new(wave), is_changed))
        };
        let samples = song.samples.iter().map(|sample| {
            let found = known(sample.id)
                .or_else(|| read(sample.id))
                .filter(|(wave, _)| wave.frames() <= room);
            let (wave, is_changed) = found.unwrap_or_default();
            room -= wave.frames();
            Sample {
                wave,
                is_changed,
                ..sample.clone()
            }
        });
        Song {
            samples: samples.collect(),
            ..song.clone()
        }
    })
}

/// Why something can't be used that needs a sample.
pub fn is_missing(name: &str) -> String {
    format!("{name} is missing. Open the same file again first")
}

/// The same for the first sample of a song whose file is not there. It reads no sound unless it has to look for it.
pub fn first_missing(search: &Search, song: &Song) -> Option<String> {
    let gone = song.samples.iter().find(|sample| !search.has(sample.id));
    gone.map(|sample| is_missing(&sample.name))
}

/// What somebody has to know about the samples of a song that was opened.
pub fn news(samples: &[Sample]) -> Option<String> {
    let of = |is: fn(&Sample) -> bool| -> Vec<&str> {
        let samples = samples.iter().filter(|sample| is(sample));
        samples.map(|sample| sample.name.as_str()).collect()
    };
    let missing = of(Sample::is_missing);
    let changed = of(|sample| sample.is_changed);
    let missing = (!missing.is_empty()).then(|| {
        let (names, are) = one_or_more(
            &missing,
            "is missing. Its notes stay, without sound. Open the same file again and it is back",
            "are missing. Their notes stay, without sound. Open the same files again and they are back",
        );
        format!("{names} {are}")
    });
    let changed = (!changed.is_empty()).then(|| {
        let (names, plays) = one_or_more(&changed, "It plays as it is", "They play as they are");
        format!("Changed by another program: {names}. {plays} now")
    });
    let news: Vec<String> = missing.into_iter().chain(changed).collect();
    (!news.is_empty()).then(|| news.join(". "))
}
