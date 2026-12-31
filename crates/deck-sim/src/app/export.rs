use super::news::Window;
use super::{App, locked};
use crate::apart::{self, ExportedApart};
use deck_core::Song;
use std::path::Path;
use std::sync::atomic::Ordering;

/// What goes on with the sound files of the layers. The last one still has to end before new ones begin.
const IDLE: u8 = 0;

const MAKING: u8 = 1;

const UNWANTED: u8 = 2;

impl App {
    pub fn export_in(&self, folder: &Path) -> Result<String, String> {
        let _alone = locked(&self.exporting);
        let (name, song) = self.save_in(folder)?;
        deck_files::save_sound(folder, &name, song).map_err(|error| error.to_string())?;
        Ok(name)
    }

    /// The song whose layers are exported apart: all of it, or only the part that is open.
    pub fn song_apart(&self, whole: bool) -> Song {
        let song = self.look(|recorder| recorder.to_save_at(self.wires.position()));
        if whole { song } else { song.only_open() }
    }

    /// Saves the song, and then a sound file for each of its layers.
    pub fn export_apart_in(
        &self,
        folder: &Path,
        whole: bool,
        window: &impl Window,
    ) -> Result<ExportedApart, String> {
        self.check_not_live()?;
        if !self.go_apart(IDLE, MAKING) {
            return Err("the last ones are not ready yet".into());
        }
        let song = self.song_apart(whole);
        let saved = self.save_in(folder).and_then(|(name, _)| {
            apart::export(folder, &name, &song, |at, of| {
                window.tell("apart", (at, of));
                self.apart.load(Ordering::Relaxed) == MAKING
            })
            .map_err(|error| error.to_string())
        });
        self.apart.store(IDLE, Ordering::Relaxed);
        saved
    }

    pub fn stop_apart(&self) {
        self.go_apart(MAKING, UNWANTED);
    }

    fn go_apart(&self, from: u8, to: u8) -> bool {
        let order = Ordering::Relaxed;
        self.apart.compare_exchange(from, to, order, order).is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::super::pretend::window::Notebook;
    use super::super::pretend::with_beat;
    use super::*;
    use deck_core::Change;
    use serde::Serialize;
    use serde_json::json;
    use std::path::PathBuf;
    use std::sync::Barrier;
    use std::thread;

    /// Says something else to the app while the files are made.
    #[derive(Clone)]
    struct Impatient(App, PathBuf, fn(&App, &Path));

    impl Window for Impatient {
        fn tell(&self, _: &str, _: impl Serialize + Clone) {
            (self.2)(&self.0, &self.1);
        }
    }

    #[test]
    fn the_files_of_the_layers_can_be_stopped_and_are_never_made_twice_at_once() {
        let place = tempfile::tempdir().unwrap();
        let app = App::quiet();
        let step = Change::Step {
            part: 1,
            step: 0,
            note: Some(33),
        };
        assert!(
            app.export_apart_in(place.path(), true, &Notebook::default())
                .is_err()
        );
        app.edit(step).unwrap();
        let ask = |then| Impatient(app.clone(), place.path().to_owned(), then);
        let again = ask(|app, place| {
            let other = app.export_apart_in(place, true, &Notebook::default());
            assert_eq!(other.unwrap_err(), "the last ones are not ready yet");
        });
        assert!(app.export_apart_in(place.path(), true, &again).is_ok());
        let stopped = ask(|app, place| {
            app.stop_apart();
            // Also when it is asked for again right away.
            assert!(
                app.export_apart_in(place, true, &Notebook::default())
                    .is_err()
            );
        });
        assert!(app.export_apart_in(place.path(), true, &stopped).is_err());
        // To stop what is over does nothing to the next one.
        app.stop_apart();
        let window = Notebook::default();
        assert!(app.export_apart_in(place.path(), false, &window).is_ok());
        assert_eq!(window.told(), [("apart".to_owned(), json!([1, 1]))]);
    }

    #[test]
    fn exports_at_the_same_moment_all_end_in_a_whole_sound_file() {
        let place = tempfile::tempdir().unwrap();
        let app = App::quiet();
        with_beat(&app);
        let name = app.export_in(place.path()).unwrap();
        let file = place.path().join(format!("{name}.wav"));
        let whole = std::fs::read(&file).unwrap();
        for _ in 0..10 {
            let start = Barrier::new(4);
            let export = || {
                start.wait();
                app.export_in(place.path())
            };
            let made: Vec<_> = thread::scope(|scope| {
                let all: Vec<_> = (0..4).map(|_| scope.spawn(export)).collect();
                all.into_iter().map(|one| one.join().unwrap()).collect()
            });
            assert!(made.iter().all(|one| *one == Ok(name.clone())), "{made:?}");
            assert!(std::fs::read(&file).unwrap() == whole);
        }
    }
}
