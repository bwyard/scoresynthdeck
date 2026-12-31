use super::{App, locked};
use crate::gear::{self, Chosen, Gear, Kind};
use deck_core::Order;
use deck_files::disk::Place;
use std::sync::atomic::Ordering;

impl App {
    pub fn gear(&self) -> Gear {
        let Chosen {
            speaker,
            microphone,
            ..
        } = locked(&self.chosen).clone();
        Gear {
            speakers: gear::all(Kind::Speaker),
            microphones: gear::all(Kind::Microphone),
            speaker,
            microphone,
            problem: self.problem(),
        }
    }

    /// Remembers what was chosen. It works until the app closes, also when it can't be written.
    pub(super) fn remember_gear(&self, change: impl FnOnce(&mut Chosen)) {
        change(&mut locked(&self.chosen));
        self.gear_changed.store(true, Ordering::Relaxed);
        if let Ok(folder) = self.folder() {
            self.keep_gear_in(folder);
        }
    }

    pub fn volume(&self) -> f32 {
        locked(&self.chosen).volume
    }

    /// How loud everything is. A slider says this many times a second, so it is written down later.
    pub fn set_volume(&self, volume: f32) {
        if !volume.is_finite() {
            return;
        }
        let volume = volume.clamp(0.0, 1.0);
        locked(&self.chosen).volume = volume;
        self.wires.order(Order::Volume(volume));
        self.gear_changed.store(true, Ordering::Relaxed);
    }

    /// When they can't be written now, the next time tries again.
    pub(super) fn keep_gear_in<'a>(&self, place: impl Into<Place<'a>>) {
        let mut is_in_the_way = locked(&self.settings);
        if !self.gear_changed.swap(false, Ordering::Relaxed) {
            return;
        }
        // A copy, because every note that is played may ask for the volume meanwhile.
        let chosen = locked(&self.chosen).clone();
        let problem = write_gear(&mut is_in_the_way, place.into(), &chosen).err();
        self.gear_changed
            .fetch_or(problem.is_some(), Ordering::Relaxed);
        locked(&self.trouble).settings = problem.map(|error| format!("Settings not kept: {error}"));
    }
}

/// The same for the settings.
fn write_gear(
    is_in_the_way: &mut bool,
    place: Place,
    chosen: &Chosen,
) -> Result<(), Box<dyn std::error::Error>> {
    if *is_in_the_way {
        gear::set_aside(place)?;
    }
    *is_in_the_way = false;
    gear::write(place, chosen)
}

#[cfg(test)]
mod tests {
    use super::super::pretend::with_beat;
    use super::*;
    use deck_recorder::Recorder;
    use std::sync::{Arc, Mutex};

    #[test]
    fn the_volume_is_for_every_song_and_never_in_undo() {
        let place = tempfile::tempdir().unwrap();
        let app = App::quiet();
        with_beat(&app);
        let song = app.look(Recorder::to_save);
        while app.wires.orders.pop().is_some() {}
        for (asked, volume) in [(0.25, 0.25), (7.0, 1.0), (-1.0, 0.0), (0.5, 0.5)] {
            app.set_volume(asked);
            assert_eq!(app.volume(), volume);
            let order = app.wires.orders.pop();
            assert!(
                matches!(order, Some(Order::Volume(told)) if told.to_bits() == volume.to_bits())
            );
        }
        app.set_volume(f32::NAN);
        assert_eq!(app.volume(), 0.5);
        assert!(app.wires.orders.is_empty());
        assert_eq!(app.look(Recorder::to_save), song);

        app.step(Order::Song, Recorder::undone);
        assert!(app.look(|recorder| recorder.song().is_empty()));
        app.begin_in(place.path()).unwrap();
        assert_eq!(app.volume(), 0.5);
    }

    #[test]
    fn the_volume_is_written_down_once_after_it_moved() {
        let place = tempfile::tempdir().unwrap();
        let app = App::quiet();
        app.keep_gear_in(place.path());
        assert!(std::fs::read_dir(place.path()).unwrap().next().is_none());
        app.set_volume(0.3);
        app.keep_gear_in(place.path());
        assert_eq!(gear::read(place.path()).volume, 0.3);
        gear::write(place.path(), &Chosen::default()).unwrap();
        app.keep_gear_in(place.path());
        assert_eq!(gear::read(place.path()).volume, 1.0);
    }

    #[test]
    fn settings_that_can_not_be_read_are_kept_beside_the_next_ones() {
        let place = tempfile::tempdir().unwrap();
        let damaged = r#"{"volume":0.4,"beat":{"way":"dances"}}"#;
        std::fs::write(place.path().join("settings.json"), damaged).unwrap();
        let (chosen, problem) = gear::read_or_soft(place.path());
        let app = App {
            chosen: Arc::new(Mutex::new(chosen)),
            settings: Arc::new(Mutex::new(problem.is_some())),
            ..App::quiet()
        };
        for volume in [0.3, 0.2] {
            app.set_volume(volume);
            app.keep_gear_in(place.path());
            assert_eq!(gear::read(place.path()).volume, volume);
        }
        let aside = std::fs::read_to_string(place.path().join("settings-damaged-1.json"));
        assert_eq!(aside.unwrap(), damaged);
        assert_eq!(std::fs::read_dir(place.path()).unwrap().count(), 2);
    }
}
