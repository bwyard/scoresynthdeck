use super::{App, locked};
use deck_core::Song;
use deck_files::SavedSong;
use deck_files::disk::Place;
use std::thread::Thread;
use std::time::Duration;

pub(super) const KEEP_EVERY: Duration = Duration::from_secs(2);

/// The song as it was last written down.
#[derive(Default)]
pub(super) struct Kept {
    /// Nothing when it has to be written again.
    pub(super) song: Option<Song>,
    /// Its name in the list of saved songs. From then on it saves itself.
    pub(super) name: Option<String>,
    pub(super) in_file: Option<InFile>,
    /// Why it has a new file, until somebody was told.
    pub(super) beside: Option<String>,
    /// The song of the last time can't be read, and is still where the next one goes.
    pub(super) is_in_the_way: bool,
}

/// The song as it is in its file in the list. While somebody plays, that is behind.
pub(super) struct InFile {
    pub(super) song: Song,
    /// Which sounds the file lacks.
    pub(super) missing: Option<String>,
}

/// Two songs are also equal when a sound is only there in one of them.
pub(super) fn is_same(one: &Song, other: &Song) -> bool {
    let samples = |song: &Song| -> Vec<_> {
        let samples = song.samples.iter();
        samples.map(|it| (it.is_missing(), it.is_changed)).collect()
    };
    let takes = |song: &Song| -> Vec<_> { song.takes().map(|it| it.sound.is_empty()).collect() };
    one == other && samples(one) == samples(other) && takes(one) == takes(other)
}

impl App {
    /// Has the song written down now, and not only when it is time again. Nobody waits for it.
    pub(super) fn keep_soon(&self) {
        self.saver.get().into_iter().for_each(Thread::unpark);
    }

    /// Writes the song, the volume and the jobs down before the app closes.
    pub fn keep(&self) {
        self.beat.end();
        if let Ok(folder) = self.folder() {
            if let Err(problem) = self.keep_recording(folder.into()) {
                eprintln!("{problem}");
            }
            if let Err(problem) = self.close_in(folder) {
                eprintln!("{problem}");
            }
            if let Err(problem) = self.keep_live_changes(folder.into()) {
                eprintln!("{problem}");
            }
            if let Err(problem) = self.keep_show_changes(folder.into()) {
                eprintln!("{problem}");
            }
            self.keep_gear_in(folder);
        }
    }

    /// The song is written down, and its file has everything too if it is in the list.
    pub(super) fn close_in<'a>(&self, place: impl Into<Place<'a>>) -> Result<(), String> {
        let (mut kept, place) = (locked(&self.kept), place.into());
        if kept.name.is_some() {
            return self.put_away(&mut kept, place).map(drop);
        }
        self.write(&mut kept, place)
    }

    pub(super) fn keep_in<'a>(&self, place: impl Into<Place<'a>>) {
        // When it can't be written now, the next time tries again.
        let _ = self.write(&mut locked(&self.kept), place.into());
    }

    /// Writes the song down when it changed, and lets everybody know when that did not work.
    pub(super) fn write(&self, kept: &mut Kept, place: Place) -> Result<(), String> {
        let song = locked(&self.keeper).to_keep(self.wires.position());
        if kept.song.as_ref() == Some(&song) {
            // It is again as it was written.
            locked(&self.trouble).song = None;
            return Ok(());
        }
        let is_saved = (kept.in_file.as_ref()).is_some_and(|file| is_same(&file.song, &song));
        let written = make_way(kept, place)
            .and_then(|()| deck_files::keep(place, &song, kept.name.as_deref(), is_saved))
            .map_err(|error| error.to_string());
        let problem = written.as_ref().err();
        locked(&self.trouble).song = problem.map(|error| format!("Not saved: {error}"));
        written?;
        let mut trouble = locked(&self.trouble);
        trouble.opening = None;
        if kept.song.is_some() {
            // Somebody changed the song, so they have seen this.
            trouble.recording = None;
        }
        kept.song = Some(song);
        Ok(())
    }

    /// Puts the song that is being made in the list of saved ones, where it keeps itself from now on.
    /// Gives its name, or nothing when there is no song yet.
    pub(super) fn put_away(&self, kept: &mut Kept, place: Place) -> Result<Option<String>, String> {
        if kept.name.is_none() && locked(&self.keeper).to_keep(None).is_empty() {
            return Ok(None);
        }
        // Without room for the file, the song is at least written down.
        self.write(kept, place)?;
        let song = kept.song.clone().unwrap_or_default();
        if (kept.in_file.as_ref()).is_some_and(|file| is_same(&file.song, &song)) {
            return Ok(kept.name.clone());
        }
        let saved = match &kept.name {
            Some(name) => deck_files::save(place, name, &song),
            None => deck_files::save_beside(place, None, &song),
        };
        let SavedSong {
            name,
            beside,
            missing,
        } = saved.map_err(|error| error.to_string())?;
        // From now on that is its file, also when the rest goes wrong.
        kept.name = Some(name.clone());
        kept.beside = beside.or(kept.beside.take());
        deck_files::keep(place, &song, Some(&name), true).map_err(|error| error.to_string())?;
        kept.in_file = Some(InFile { song, missing });
        Ok(kept.name.clone())
    }

    /// What the file of the song lacks since it was saved.
    pub fn missing_in_file(&self) -> Option<String> {
        locked(&self.kept).in_file.as_ref()?.missing.clone()
    }

    /// Saves the song, and gives its name and the song for its sound file.
    pub fn save_in<'a>(&self, place: impl Into<Place<'a>>) -> Result<(String, Song), String> {
        self.check_not_live()?;
        let mut kept = locked(&self.kept);
        let song = self.look(|recorder| recorder.to_save_at(self.wires.position()));
        if song.is_empty() {
            return Err("there is nothing in the song yet".into());
        }
        let name = self.put_away(&mut kept, place.into())?;
        self.say(kept.beside.take());
        name.map(|name| (name, song))
            .ok_or_else(|| "there is nothing in the song yet".into())
    }
}

/// Moves a song that can't be read out of the way before another one takes its place.
fn make_way(kept: &mut Kept, place: Place) -> Result<(), Box<dyn std::error::Error>> {
    if kept.is_in_the_way && deck_files::has_kept(place) {
        deck_files::set_aside(place)?;
    }
    kept.is_in_the_way = false;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::pretend::{heard_by, record_note, with_bars, with_beat};
    use super::*;
    use deck_core::{Change, Order};
    use deck_files::Saved;
    use deck_recorder::Recorder;
    use std::path::Path;
    use std::sync::mpsc::channel;
    use std::thread::{sleep, spawn};
    use std::time::Instant;

    fn wait_until_written(place: &Path, song: &Song) {
        let begin = Instant::now();
        while deck_files::kept(place).map_or(true, |kept| kept.opened.song != *song) {
            assert!(begin.elapsed() < 3 * KEEP_EVERY, "it is never written");
            sleep(Duration::from_millis(5));
        }
    }

    impl App {
        /// What is in the file after the song was written down.
        fn keep_and_look(&self, place: &Path) -> Song {
            self.keep_in(place);
            deck_files::kept(place).unwrap().opened.song
        }
    }

    /// How long it takes until the song is written down that this makes. The first time that it is written by
    /// itself is after `KEEP_EVERY`.
    fn written_after(make: impl FnOnce(&App)) -> Duration {
        let place = tempfile::tempdir().unwrap();
        let app = App::quiet_in(place.path());
        let begin = Instant::now();
        app.remember();
        make(&app);
        let song = app.look(Recorder::to_save);
        assert!(!song.is_empty());
        wait_until_written(place.path(), &song);
        begin.elapsed()
    }

    #[test]
    fn what_was_recorded_is_written_down_as_soon_as_it_ends() {
        let time = written_after(|app| {
            record_note(app);
            app.finish();
        });
        assert!(time < KEEP_EVERY, "it took {time:?}");
    }

    #[test]
    fn a_round_from_the_microphone_is_written_down_as_soon_as_it_ends() {
        let time = written_after(|app| {
            heard_by(app, 0.5);
        });
        assert!(time < KEEP_EVERY, "it took {time:?}");
    }

    /// A slow disk holds the writing up for as long as it takes.
    #[test]
    fn a_recording_ends_without_waiting_for_the_disk() {
        let place = tempfile::tempdir().unwrap();
        let app = App::quiet_in(place.path());
        app.remember();
        record_note(&app);
        let writing = locked(&app.kept);
        let (done, is_done) = channel();
        let ending = app.clone();
        spawn(move || {
            ending.finish();
            done.send(()).unwrap();
        });
        let ended = is_done.recv_timeout(Duration::from_secs(10));
        assert!(ended.is_ok(), "it waits for the disk");
        // The one that writes comes to it now, and has to wait. After that it writes all of it.
        sleep(Duration::from_millis(50));
        assert!(deck_files::kept(place.path()).is_err());
        drop(writing);
        wait_until_written(place.path(), &app.look(Recorder::to_save));
    }

    #[test]
    fn what_was_recorded_while_somebody_plays_live_is_not_written_down() {
        let place = tempfile::tempdir().unwrap();
        let app = App::quiet_in(place.path());
        app.step(Order::Song, |recorder| {
            recorder.edited(Change::Step {
                part: 1,
                step: 0,
                note: Some(33),
            })
        });
        app.begin_live_in(place.path()).unwrap();
        let before = app.keep_and_look(place.path());
        record_note(&app);
        app.finish();
        assert_ne!(app.look(Recorder::to_save).layers, []);
        assert_eq!(app.keep_and_look(place.path()), before);
    }

    #[test]
    fn a_song_that_could_not_be_written_is_tried_again() {
        let place = tempfile::tempdir().unwrap();
        let folder = place.path().join("songs");
        std::fs::write(&folder, "in the way").unwrap();
        let app = App::quiet();
        app.step(Order::Song, |recorder| {
            recorder.edited(Change::Bars { bars: 4 })
        });
        app.keep_in(&folder);
        assert!(deck_files::kept(&folder).is_err());
        std::fs::remove_file(&folder).unwrap();
        app.keep_in(&folder);
        assert_eq!(deck_files::kept(&folder).unwrap().opened.song.bars, 4);
    }

    #[test]
    fn a_saved_song_keeps_later_changes_by_itself_also_after_a_restart() {
        let place = tempfile::tempdir().unwrap();
        let app = App::quiet();
        with_beat(&app);
        let (name, _) = app.save_in(place.path()).unwrap();
        with_bars(&app, 4);
        app.keep_in(place.path());
        // Only the small file is written while somebody plays.
        assert_eq!(deck_files::open(place.path(), &name).unwrap().bars, 2);

        let later = App::quiet();
        later.bring_back(place.path());
        later.catch_up(place.path());
        assert_eq!(deck_files::open(place.path(), &name).unwrap().bars, 4);
        with_bars(&later, 8);
        later.close_in(place.path()).unwrap();
        assert_eq!(deck_files::open(place.path(), &name).unwrap().bars, 8);
        assert_eq!(later.save_in(place.path()).unwrap().0, name);
        assert_eq!(deck_files::names(place.path(), Saved::Song), [name]);
    }
}
