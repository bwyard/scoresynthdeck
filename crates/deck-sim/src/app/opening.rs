use super::saving::{InFile, Kept};
use super::{App, locked};
use deck_core::{Order, Sample, Song};
use deck_files::OpenedSong;
use deck_files::disk::Place;
use deck_recorder::Recorder;

impl App {
    /// Goes on with a saved song. The one that was being made is saved first, and stays when that fails.
    pub fn open_in<'a>(&self, place: impl Into<Place<'a>>, name: &str) -> Result<(), String> {
        let place = place.into();
        self.open_with(place, name, |known| {
            deck_files::open_beside(place, name, known)
        })
    }

    /// With what reads the song. It gets the samples that need not be read again.
    pub(super) fn open_with(
        &self,
        place: Place,
        name: &str,
        read: impl Fn(&[Sample]) -> deck_files::Result<OpenedSong>,
    ) -> Result<(), String> {
        let read = |known: &[Sample]| read(known).map_err(|error| error.to_string());
        self.check_leaving()?;
        let mut kept = locked(&self.kept);
        self.put_away(&mut kept, place)?;
        let mut opened = read(&[])?;
        // Reading can take seconds, and what was changed meanwhile belongs to the old song.
        let before = kept.song.clone();
        self.put_away(&mut kept, place)?;
        if kept.name.as_deref() == Some(name) && kept.song != before {
            opened = read(&opened.song.samples)?;
        }
        let in_file = self.in_file(&opened);
        self.go_on_with(opened.song);
        locked(&self.trouble).recording = opened.news;
        self.say(kept.beside.take());
        *kept = Kept {
            name: Some(name.to_owned()),
            in_file,
            is_in_the_way: kept.is_in_the_way,
            ..Kept::default()
        };
        Ok(())
    }

    /// Begins another song with the same sounds and speed. The old one is saved first, and stays when
    /// that fails. Gives the name of the old one, if there was anything in it.
    pub fn begin_in<'a>(&self, place: impl Into<Place<'a>>) -> Result<Option<String>, String> {
        self.check_leaving()?;
        let mut kept = locked(&self.kept);
        let old = self.put_away(&mut kept, place.into())?;
        self.go_on_by(Recorder::begun);
        self.say(kept.beside.take());
        *kept = Kept {
            is_in_the_way: kept.is_in_the_way,
            ..Kept::default()
        };
        Ok(old)
    }

    /// What the song will be when it is opened, as it is compared later.
    pub(super) fn in_file(&self, opened: &OpenedSong) -> Option<InFile> {
        let to_save = |now: &Recorder| now.clone().opened(opened.song.clone()).to_save();
        opened.is_saved.then(|| InFile {
            song: self.look(to_save),
            missing: opened.missing.clone(),
        })
    }

    pub(super) fn go_on_with(&self, song: Song) {
        self.go_on_by(|recorder| recorder.opened(song));
    }

    /// What the microphone was recording belonged to the old song.
    fn go_on_by(&self, step: impl FnOnce(Recorder) -> Recorder) {
        let mut listening = locked(&self.listening);
        *listening = None;
        locked(&self.trouble).recording = None;
        self.solo(None);
        self.step(Order::Open, step);
        let mut keeper = locked(&self.keeper);
        if keeper.is_live() {
            // The show goes on with this one.
            keeper.begin_live();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::pretend::{with_bars, with_beat};
    use super::*;
    use deck_files::Saved;
    use std::sync::atomic::{AtomicBool, Ordering};

    #[test]
    fn another_song_never_replaces_one_that_was_not_saved() {
        let place = tempfile::tempdir().unwrap();
        let app = App::quiet();
        with_beat(&app);
        with_bars(&app, 4);
        let first = app.begin_in(place.path()).unwrap().unwrap();
        assert!(app.look(|recorder| recorder.song().is_empty() && !recorder.can_undo()));
        with_beat(&app);
        with_bars(&app, 8);
        app.open_in(place.path(), &first).unwrap();
        assert_eq!(app.look(|recorder| recorder.song().bars), 4);
        let songs = deck_files::names(place.path(), Saved::Song);
        let bars = songs
            .iter()
            .map(|name| deck_files::open(place.path(), name).unwrap().bars);
        assert_eq!(bars.collect::<Vec<_>>(), [8, 4]);
    }

    #[test]
    fn what_is_changed_while_a_song_opens_is_not_lost() {
        let place = tempfile::tempdir().unwrap();
        let app = App::quiet();
        let open = |name: &str| {
            let is_first = AtomicBool::new(true);
            let read = |known: &[Sample]| {
                let song = deck_files::open_beside(place.path().into(), name, known);
                if is_first.swap(false, Ordering::Relaxed) {
                    with_bars(&app, 8);
                }
                song
            };
            app.open_with(place.path().into(), name, read).unwrap();
        };
        let bars = |name: &str| deck_files::open(place.path(), name).unwrap().bars;
        with_beat(&app);
        with_bars(&app, 4);
        let first = app.begin_in(place.path()).unwrap().unwrap();
        with_beat(&app);
        let (second, _) = app.save_in(place.path()).unwrap();
        open(&first);
        assert_eq!((bars(&first), bars(&second)), (4, 8));
        assert_eq!(app.look(|recorder| recorder.song().bars), 4);
        // The same song again, as it is by then.
        open(&first);
        assert_eq!(bars(&first), 8);
        assert_eq!(app.look(|recorder| recorder.song().bars), 8);
    }

    #[test]
    fn a_new_song_does_not_empty_the_saved_one_and_an_empty_one_is_not_kept() {
        let place = tempfile::tempdir().unwrap();
        let app = App::quiet();
        assert_eq!(app.begin_in(place.path()).unwrap(), None);
        assert!(app.save_in(place.path()).is_err());
        assert_eq!(
            deck_files::names(place.path(), Saved::Song),
            Vec::<String>::new()
        );
        with_beat(&app);
        let (name, song) = app.save_in(place.path()).unwrap();
        app.begin_in(place.path()).unwrap();
        app.keep_in(place.path());
        assert_eq!(deck_files::open(place.path(), &name).unwrap(), song);
        assert_eq!(deck_files::names(place.path(), Saved::Song), [name]);
    }

    #[test]
    fn a_song_that_can_not_be_put_away_or_opened_leaves_everything_as_it_is() {
        let place = tempfile::tempdir().unwrap();
        let folder = place.path().join("songs");
        let app = App::quiet();
        with_beat(&app);
        let song = app.look(Recorder::to_save);
        std::fs::write(&folder, "in the way").unwrap();
        assert!(app.begin_in(&folder).is_err());
        assert!(app.open_in(&folder, "song-1").is_err());
        assert_eq!(app.look(Recorder::to_save), song);
        std::fs::remove_file(&folder).unwrap();
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(folder.join("song-1.json"), "{ half").unwrap();
        assert!(app.open_in(&folder, "song-1").is_err());
        assert_eq!(app.look(Recorder::to_save), song);
        with_bars(&app, 8);
        app.keep_in(&folder);
        let text = std::fs::read_to_string(folder.join("song-1.json")).unwrap();
        assert_eq!(text, "{ half");
        assert_eq!(deck_files::names(&folder, Saved::Song).len(), 2);
    }
}
