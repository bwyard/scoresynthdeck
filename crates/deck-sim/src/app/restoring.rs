use super::saving::{KEEP_EVERY, Kept};
use super::{App, locked};
use deck_core::Order;
use deck_files::disk::Place;
use deck_files::{CameOver, OLDER_SONGS, Older, ROOM};
use deck_recorder::Recorder;
use std::sync::Arc;
use std::thread::{park_timeout, spawn};

/// What somebody hears while the songs of an older version become one file each.
pub(super) fn coming_over(count: usize) -> String {
    if count == 1 {
        return format!("Your song becomes one file. The old one goes in the folder {OLDER_SONGS}");
    }
    format!("Your {count} songs become one file each. The old ones go in the folder {OLDER_SONGS}")
}

/// What somebody has to know after that. What is wrong comes first.
pub(super) fn came_over(over: &CameOver) -> Option<String> {
    let CameOver {
        count,
        missing,
        stays,
        without_room,
    } = over;
    let stays = stays.iter();
    let stays = stays.map(|(name, why)| format!("{name}.json stays as it is: {why}"));
    let room = match without_room {
        0 => None,
        1 => Some("A song stays as it is".to_owned()),
        count => Some(format!("{count} songs stay as they are")),
    };
    let room = room.map(|stays| {
        let most = ROOM >> 20;
        format!("{stays}, because the disk is nearly full. It needs {most} MB more than the songs")
    });
    let missing = missing.iter().map(|(name, what)| format!("{name}: {what}"));
    let done = match count {
        0 => None,
        1 => Some(format!(
            "Your song is one file now. The old one is in the folder {OLDER_SONGS}"
        )),
        count => Some(format!(
            "Your {count} songs are one file each now. The old ones are in the folder {OLDER_SONGS}"
        )),
    };
    let all = stays.chain(room).chain(missing).chain(done);
    deck_files::joined(all.map(Some))
}

impl App {
    /// Brings back the song of the last time, and keeps it safe from now on.
    pub fn remember(&self) {
        let Some(folder) = self.folder.clone() else {
            return;
        };
        self.bring_back(&*folder);
        let (app, place) = (self.clone(), Arc::clone(&folder));
        spawn(move || app.bring_over(&*place));
        let app = self.clone();
        let saver = spawn(move || {
            app.catch_up(&*folder);
            loop {
                park_timeout(KEEP_EVERY);
                app.keep_in(&*folder);
                app.keep_gear_in(&*folder);
            }
        });
        self.saver.get_or_init(|| saver.thread().clone());
    }

    pub(super) fn bring_back<'a>(&self, place: impl Into<Place<'a>>) {
        let place = place.into();
        let mut kept = locked(&self.kept);
        match deck_files::kept(place) {
            Ok(last) => {
                locked(&self.trouble)
                    .recording
                    .clone_from(&last.opened.news);
                let in_file = self.in_file(&last.opened);
                self.step(Order::Open, |recorder| recorder.opened(last.opened.song));
                *kept = Kept {
                    // From the file, it may not be what was written down the last time.
                    song: (in_file.is_none()).then(|| self.look(Recorder::to_save)),
                    in_file,
                    name: last.saved_as,
                    ..Kept::default()
                };
                self.take_over_current(&mut kept, place);
                return;
            }
            // It also fails when there is no song yet.
            Err(problem) if deck_files::has_kept(place) => {
                let aside = deck_files::set_aside(place);
                kept.is_in_the_way = aside.is_err();
                let whereabouts = aside.map_or_default(|name| format!(". It is now {name}"));
                locked(&self.trouble).opening = Some(format!(
                    "The last song could not be opened: {problem}{whereabouts}"
                ));
            }
            Err(_) => {}
        }
        kept.song = Some(self.look(Recorder::to_save));
    }

    /// The song of an older version is written down as this one does it. Only then the old file moves.
    fn take_over_current(&self, kept: &mut Kept, place: Place) {
        if !deck_files::has_only_current(place) {
            return;
        }
        let song = kept.song.take();
        if self.write(kept, place).is_ok() {
            // It stays where it is when this fails, and comes over later.
            let _ = deck_files::put_current_away(place);
        } else {
            kept.song = song;
        }
    }

    /// The app may have stopped before the file of a song in the list had everything.
    pub(super) fn catch_up<'a>(&self, place: impl Into<Place<'a>>) {
        let mut kept = locked(&self.kept);
        if kept.name.is_none() {
            return;
        }
        if let Err(problem) = self.put_away(&mut kept, place.into()) {
            self.say_after_the_start(format!("Not saved: {problem}"));
        }
        self.say(kept.beside.take());
    }

    /// Makes one file of every song of an older version, one after the other. Somebody can go on meanwhile.
    pub(super) fn bring_over<'a>(&self, place: impl Into<Place<'a>>) {
        let place = place.into();
        deck_files::tidy(place);
        let Older { ready, unreadable } = deck_files::older_songs(place);
        let mut over = CameOver::default();
        if !ready.is_empty() {
            locked(&self.trouble).older = Some(coming_over(ready.len()));
            over = deck_files::bring_all_over(place, &ready);
        }
        over.stays.extend(unreadable);
        locked(&self.trouble).older = None;
        if let Some(text) = came_over(&over) {
            self.say_after_the_start(text);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::pretend::record_note;
    use super::*;
    use deck_core::{Change, Event};

    #[test]
    fn the_song_and_its_sounds_are_there_again_after_a_restart() {
        let place = tempfile::tempdir().unwrap();
        let app = App::quiet();
        app.bring_back(place.path());
        app.keep_in(place.path());
        assert!(deck_files::kept(place.path()).is_err());
        app.step(Order::Song, |recorder| {
            recorder
                .edited(Change::Bars { bars: 4 })
                .heard(None, Event::Sound { part: 0, sound: 7 })
        });
        app.keep_in(place.path());

        let later = App::quiet();
        later.bring_back(place.path());
        let song = later.look(Recorder::to_save);
        assert_eq!((song.bars, song.parts[0].sound), (4, 7));
        assert!(matches!(later.wires.orders.pop(), Some(Order::Open(_))));
    }

    #[test]
    fn a_damaged_song_is_not_written_over_by_the_next_one() {
        let place = tempfile::tempdir().unwrap();
        let damaged = "{\"tempo\":100.0, half a song";
        std::fs::write(place.path().join("current.json"), damaged).unwrap();
        let app = App::quiet();
        app.bring_back(place.path());
        app.step(Order::Song, |recorder| {
            recorder.edited(Change::Bars { bars: 4 })
        });
        app.keep_in(place.path());
        assert_eq!(deck_files::kept(place.path()).unwrap().opened.song.bars, 4);
        let texts: Vec<String> = std::fs::read_dir(place.path())
            .unwrap()
            .map(|file| std::fs::read_to_string(file.unwrap().path()).unwrap())
            .collect();
        assert_eq!(texts.len(), 2);
        assert!(texts.iter().any(|text| text == damaged));
    }

    /// It is written every two seconds, and what was only begun is not worth more.
    #[test]
    fn a_song_that_is_not_in_the_list_has_nothing_to_catch_up_with() {
        let place = tempfile::tempdir().unwrap();
        let app = App::quiet_in(place.path());
        app.bring_back(place.path());
        record_note(&app);
        app.catch_up(place.path());
        assert!(deck_files::kept(place.path()).is_err());
    }
}
