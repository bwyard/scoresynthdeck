//! Loops that are kept apart from their songs, to put them in any other one.

use crate::app::App;
use crate::app::sampler::check_room;
use crate::disk::Place;
use crate::files::{Result, Saved, look_at_loop, names, open_loop, save_loop};
use crate::recorder::Recorder;
use crate::shown::ShownSong;
use deck_core::{Order, Song};
use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, PartialEq, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct KeptLoop {
    /// The name of its file, which has the time in it.
    name: String,
    title: String,
    bars: u8,
    /// How fast its song was, in beats per minute.
    tempo: f32,
    /// Whether it was recorded with a microphone, so that its pitch goes with the speed.
    has_voice: bool,
}

impl KeptLoop {
    fn new(name: String, title: String, song: &Song) -> Self {
        Self {
            name,
            title,
            bars: song.bars,
            tempo: song.tempo,
            has_voice: song.all_layers().any(|layer| layer.take.is_some()),
        }
    }
}

/// All of them, newest first. One that can't be read is left out, so that the others can still be used.
pub fn list<'a>(place: impl Into<Place<'a>>) -> Vec<KeptLoop> {
    let place = place.into();
    let look = |name: String| {
        let (title, song) = look_at_loop(place, &name).ok()?;
        Some(KeptLoop::new(name, title, &song))
    };
    names(place, Saved::Loop)
        .into_iter()
        .filter_map(look)
        .collect()
}

impl App {
    /// Keeps a layer of the open part, or its beat when there is no layer. The song stays as it is.
    pub fn keep_loop_in<'a>(
        &self,
        place: impl Into<Place<'a>>,
        layer: Option<usize>,
    ) -> Result<KeptLoop> {
        let song = self.look(Recorder::to_save);
        let (title, kept) = song.kept(layer).ok_or("there is nothing in it yet")?;
        let name = save_loop(place, title.clone(), &kept)?;
        Ok(KeptLoop::new(name, title, &kept))
    }

    /// Puts a kept loop in the open part, as one more layer.
    pub fn put_loop_in<'a>(&self, place: impl Into<Place<'a>>, name: &str) -> Result<ShownSong> {
        let kept = open_loop(place, name)?;
        if self.look(Recorder::is_recording) {
            return Err("finish the recording first".into());
        }
        let song = self.look(|recorder| Song::clone(recorder.song()));
        check_room(&song.with_samples(&kept.samples))?;
        Ok(self.step(Order::Song, |recorder| recorder.with_kept(kept)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::tests::quiet;
    use deck_core::{Arrange, BAR, Change, Event, Take};
    use std::fs;
    use std::path::Path;

    fn step(note: Option<u8>) -> Change {
        Change::Step {
            part: 1,
            step: 0,
            note,
        }
    }

    fn take() -> Take {
        Take {
            id: 5,
            ticks: BAR,
            sample_rate: 8_000,
            sound: vec![0.25; 100].into(),
        }
    }

    /// A song with a beat and a voice, that is about to be left for another one.
    fn first() -> App {
        let app = quiet();
        app.step(Order::Song, |recorder| {
            recorder
                .edited(Change::Tempo { tempo: 90.0 })
                .edited(step(Some(33)))
                .with_take(take())
        });
        app
    }

    fn titles(folder: &Path) -> Vec<String> {
        list(folder).into_iter().map(|kept| kept.title).collect()
    }

    #[test]
    fn a_loop_goes_from_one_song_to_another_with_its_sound_and_undo_takes_it_back() -> Result<()> {
        let place = tempfile::tempdir()?;
        let folder = place.path();
        let app = first();
        let old = app.look(Recorder::to_save);
        let beat = app.keep_loop_in(folder, None)?;
        let voice = app.keep_loop_in(folder, Some(0))?;
        assert_eq!(app.look(Recorder::to_save), old);
        assert_eq!(
            (beat.title.as_str(), beat.bars, beat.has_voice),
            ("Beat", 1, false)
        );
        assert_eq!(
            (voice.title.as_str(), voice.bars, voice.has_voice),
            ("Microphone", 2, true)
        );
        assert_eq!(list(folder), [voice, beat]);

        app.begin_in(folder)?;
        let empty = app.look(Recorder::to_save);
        app.step(Order::Song, |recorder| {
            recorder
                .edited(Change::Tempo { tempo: 120.0 })
                .heard(None, Event::Sound { part: 1, sound: 9 })
        });
        for kept in list(folder) {
            app.put_loop_in(folder, &kept.name)?;
        }
        let new = app.look(Recorder::to_save);
        assert_eq!((new.tempo, new.layers.len()), (120.0, 2));
        let heard = new.layers[0].take.as_ref().map(|take| take.sound.to_vec());
        assert_eq!(heard, Some(vec![0.25; 100]));
        assert_eq!(new.layers[1].notes[0].voice, old.parts[1]);
        assert_ne!(new.parts[1], old.parts[1]);
        app.step(Order::Song, |recorder| recorder.undone().undone());
        assert_eq!(app.look(Recorder::to_save).layers, empty.layers);
        // It is no part of undo that the loops are kept.
        assert_eq!(list(folder).len(), 2);
        Ok(())
    }

    #[test]
    fn a_kept_loop_stays_when_its_song_changes_and_is_not_in_the_list_of_songs() -> Result<()> {
        let place = tempfile::tempdir()?;
        let app = first();
        app.keep_loop_in(place.path(), None)?;
        app.edit(step(None));
        assert!(app.keep_loop_in(place.path(), None).is_err());
        assert!(app.keep_loop_in(place.path(), Some(7)).is_err());
        assert_eq!(titles(place.path()), ["Beat"]);
        assert_eq!(names(place.path(), Saved::Song), [] as [String; 0]);
        Ok(())
    }

    #[test]
    fn a_loop_goes_into_the_part_that_is_open_and_never_into_a_recording() -> Result<()> {
        let place = tempfile::tempdir()?;
        let app = first();
        let kept = app.keep_loop_in(place.path(), None)?;
        app.edit(Change::Arrange { how: Arrange::Copy });
        app.step(Order::Song, Recorder::started);
        assert!(app.put_loop_in(place.path(), &kept.name).is_err());
        app.step(Order::Song, |recorder| recorder.finished(None));
        app.put_loop_in(place.path(), &kept.name)?;
        let counts = app.look(|recorder| {
            let song = recorder.song();
            (song.before[0].layers.len(), song.layers.len())
        });
        assert_eq!(counts, (1, 2));
        Ok(())
    }

    #[test]
    fn a_loop_that_is_damaged_or_gone_changes_nothing_and_leaves_the_others() -> Result<()> {
        let place = tempfile::tempdir()?;
        let folder = place.path();
        let app = first();
        let beat = app.keep_loop_in(folder, None)?;
        let voice = app.keep_loop_in(folder, Some(0))?;
        fs::write(folder.join("loop-1.json"), "{ half")?;
        fs::write(folder.join("loop-2.json"), "{\"format\":99}")?;
        fs::remove_file(folder.join("microphone-5.wav"))?;
        assert_eq!(titles(folder), ["Microphone", "Beat"]);
        let before = app.look(Recorder::to_save);
        let outside = format!("../{}", beat.name);
        let wrong = [
            "loop-1",
            "loop-2",
            "loop-3",
            "current",
            &outside,
            &voice.name,
        ];
        for name in wrong {
            assert!(app.put_loop_in(folder, name).is_err(), "{name}");
        }
        assert_eq!(app.look(Recorder::to_save), before);
        app.put_loop_in(folder, &beat.name)?;
        Ok(())
    }

    #[test]
    fn a_folder_that_can_not_be_used_is_reported_and_nothing_is_lost() -> Result<()> {
        let place = tempfile::tempdir()?;
        let file = place.path().join("file");
        fs::write(&file, "in the way")?;
        let app = first();
        let before = app.look(Recorder::to_save);
        assert!(app.keep_loop_in(&file, None).is_err());
        assert_eq!(list(&file), []);
        assert_eq!(app.look(Recorder::to_save), before);
        Ok(())
    }
}
