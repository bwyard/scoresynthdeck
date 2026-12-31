use crate::disk::Place;
use crate::notes::{read_notes, write_notes};
use crate::recordings::write_takes;
use crate::samples;
use crate::saved::{Head, Result, Saved, check, new_name};
use crate::sounds_beside::with_sounds;
use deck_core::{Song, Take};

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
