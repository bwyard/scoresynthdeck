//! What makes the deck safe to play for others: nothing changes the saved song, nothing is lost by accident,
//! and the next part comes in time.

use super::{App, Window, locked};
use crate::shown::{Dressed, Stage};
use deck_core::{Arrange, Change, Event, NoteChange, Order, RigChange, SpanChange};
use deck_files::Saved;
use deck_files::disk::Place;
use deck_recorder::Recorder;
use std::sync::atomic::Ordering;

type Answer<T> = Result<T, String>;

/// Why something is not done while the deck is locked.
pub(super) const LOCKED: &str = "it is locked. Turn the lock off in Settings, Playing live";
const RECORDING: &str = "finish the recording first";
/// Why another song can't come yet.
const CHANGED: &str =
    "you changed the song while you played live. Turn that off first in Settings, Playing live";
/// Why the song can't get its own file now.
const LIVE: &str =
    "you play live, and that is not saved. Turn it off first in Settings, Playing live";

/// Whether this takes something away that somebody made, or puts something else in its place.
fn takes_away(change: Change) -> bool {
    matches!(
        change,
        Change::Erase { .. }
            | Change::ClearLines
            | Change::RemoveLayer { .. }
            | Change::Clear
            | Change::Pull { .. }
            | Change::StripEverywhere { .. }
            | Change::Voice { knob: None, .. }
            | Change::Split { .. }
            | Change::Note {
                how: NoteChange::Remove { .. }
                    | NoteChange::Chance { .. }
                    | NoteChange::HitChance { .. }
                    | NoteChange::Sound { .. }
            }
            | Change::Notes {
                how: SpanChange::TakeAway { .. }
            }
            | Change::Rig {
                how: RigChange::Ready { .. }
                    | RigChange::Remove { .. }
                    | RigChange::TakeOut { .. }
                    | RigChange::Cut { .. }
                    | RigChange::Still { .. },
                ..
            }
            | Change::Effects {
                how: RigChange::Ready { .. }
                    | RigChange::Remove { .. }
                    | RigChange::TakeOut { .. }
                    | RigChange::Cut { .. }
                    | RigChange::Still { .. },
                ..
            }
            | Change::Arrange {
                how: Arrange::Remove { .. } | Arrange::AsElsewhere
            }
    )
}

impl App {
    pub fn stage(&self) -> Stage {
        Stage {
            is_live: locked(&self.keeper).is_live(),
            is_locked: self.is_locked.load(Ordering::Relaxed),
        }
    }

    /// It stays so after a restart, because nobody can know why the deck went off.
    pub fn lock(&self, on: bool) {
        self.is_locked.store(on, Ordering::Relaxed);
        self.remember_gear(|chosen| chosen.is_locked = on);
    }

    /// Whatever takes something away or puts something else in its place asks this first.
    pub fn check_lock(&self) -> Answer<()> {
        if self.is_locked.load(Ordering::Relaxed) {
            return Err(LOCKED.into());
        }
        Ok(())
    }

    pub fn check_change(&self, change: Change) -> Answer<()> {
        let is_cut = || match change {
            Change::Bars { bars } => self.look(|recorder| recorder.song().is_cut_by(bars)),
            _ => false,
        };
        if takes_away(change) || is_cut() {
            self.check_lock()?;
        }
        Ok(())
    }

    pub(super) fn check_recording(&self) -> Answer<()> {
        if self.is_listening() || self.look(Recorder::is_recording) {
            return Err(RECORDING.into());
        }
        Ok(())
    }

    pub fn check_not_live(&self) -> Answer<()> {
        if locked(&self.keeper).is_live() {
            return Err(LIVE.into());
        }
        Ok(())
    }

    /// Whether another song can take the place of this one now.
    pub fn check_leaving(&self) -> Answer<()> {
        self.check_lock()?;
        self.check_no_show()?;
        if locked(&self.keeper).has_live_changes() {
            return Err(CHANGED.into());
        }
        Ok(())
    }

    /// From now on nothing that is played or changed is saved. The song as it is now is saved first.
    pub fn begin_live_in<'a>(&self, place: impl Into<Place<'a>>) -> Answer<()> {
        self.check_recording()?;
        self.end_trying();
        let mut kept = locked(&self.kept);
        if locked(&self.keeper).is_live() {
            return Ok(());
        }
        self.write(&mut kept, place.into())?;
        locked(&self.keeper).begin_live();
        Ok(())
    }

    /// Goes on with what was changed since then, or with the song as it is saved.
    pub fn end_live_in<'a>(
        &self,
        place: impl Into<Place<'a>>,
        keeps: bool,
        window: &impl Window,
    ) -> Answer<Dressed> {
        self.check_lock()?;
        self.check_no_show()?;
        self.check_recording()?;
        self.wires.order(Order::Next(None));
        // Nobody writes the song down in between.
        let mut kept = locked(&self.kept);
        let before = locked(&self.keeper).end_live();
        if keeps {
            // When this fails it is tried again soon, and the window is told as for every song.
            let _ = self.write(&mut kept, place.into());
            return Ok(self.dressed());
        }
        let Some(before) = before else {
            return Ok(self.dressed());
        };
        let dressed = self.sounds_step(window, |now| now.back_to(before));
        // A knob that was turned a moment ago may still be on its way to the sound.
        for (part, to) in (0..).zip(dressed.parts) {
            self.wires.order(Order::Play(Event::Part { part, to }));
        }
        Ok(dressed)
    }

    /// The app closes while somebody plays live. What was changed is put in the list as another song.
    pub fn keep_live_changes(&self, place: Place) -> Result<(), Box<dyn std::error::Error>> {
        if !locked(&self.keeper).has_live_changes() {
            return Ok(());
        }
        let song = self.look(Recorder::to_save);
        deck_files::save(place, &deck_files::new_name(place, Saved::Song)?, &song)
    }

    /// Lets this place of the song begin at the next bar, or takes that back. When nothing plays it is there at
    /// once.
    pub fn go_on_at(&self, place: Option<usize>) -> Answer<()> {
        if place.is_some() {
            self.check_recording()?;
        }
        self.conduct(Order::Next(place));
        Ok(())
    }

    /// The place that waited has begun, so its part is the open one now.
    pub fn arrived(&self, place: usize, window: &impl Window) {
        let section = self.look(|recorder| recorder.section_at(place));
        let is_free = self.check_recording().is_ok();
        let Some(section) = section.filter(|_| is_free) else {
            self.wires.order(Order::Next(None));
            return;
        };
        let how = Arrange::Open { section };
        self.change(Order::Song, |now| now.edited(Change::Arrange { how }));
        window.tell("song", self.shown_song());
        window.tell("arrived", place);
    }
}

#[cfg(test)]
mod tests {
    use super::super::faults::{Plugs, RATE, USUAL, told};
    use super::*;
    use crate::midi::Device;
    use deck_core::loudest;
    use deck_core::{
        BAR, Extra, Grid, HowFar, KEYS, Layer, MixDial, Note, Pull, STEP, Sent, Song, When,
    };
    use proptest::prelude::*;
    use serde_json::{Value, json};
    use std::path::Path;

    /// At 240 beats in a minute.
    const BAR_FRAMES: usize = RATE as usize;

    #[derive(Clone)]
    struct Nobody;

    impl Window for Nobody {
        fn tell(&self, _: &str, _: impl serde::Serialize + Clone) {}
    }

    fn song_of(app: &App) -> Song {
        app.look(Recorder::to_save)
    }

    fn open(section: usize) -> Change {
        let how = Arrange::Open { section };
        Change::Arrange { how }
    }

    fn edit(app: &App, change: Change) {
        app.edit(change).unwrap();
    }

    /// A deck with a speaker and a saved song: two parts of one bar, each with a note at its beginning.
    fn on_stage() -> (tempfile::TempDir, Plugs, App, String) {
        let folder = tempfile::tempdir().unwrap();
        let plugs = Plugs::default();
        plugs.are(&[USUAL]);
        let app = plugs.app();
        app.first_sound();
        let [voice, ..] = song_of(&app).parts[..] else {
            panic!("no parts")
        };
        let layers = |note| {
            vec![Layer {
                notes: vec![Note {
                    at: 0,
                    length: STEP,
                    part: KEYS,
                    note,
                    velocity: 0.8,
                    voice,
                    extra: Extra::default(),
                }],
                ..Layer::default()
            }]
        };
        let first = Song {
            tempo: 240.0,
            bars: 1,
            layers: layers(40),
            ..song_of(&app)
        };
        let copy = Change::Arrange { how: Arrange::Copy };
        let song = Song {
            layers: layers(50),
            ..first.changed(copy)
        };
        app.go_on_with(song.changed(open(0)));
        let (name, _) = app.save_in(folder.path()).unwrap();
        plugs.hear(&app, 480);
        told(&app);
        (folder, plugs, app, name)
    }

    /// Every file in the folder, to the last letter.
    fn files_in(folder: &Path) -> Vec<(String, Vec<u8>)> {
        let mut files: Vec<_> = std::fs::read_dir(folder)
            .unwrap()
            .map(|file| file.unwrap())
            .map(|file| {
                let name = file.file_name().into_string().unwrap();
                (name, std::fs::read(file.path()).unwrap())
            })
            .collect();
        files.sort();
        files
    }

    fn run(app: &App) {
        app.conduct(Order::Run {
            count_in: false,
            whole: false,
        });
    }

    fn key(note: u8, is_down: bool) -> Order {
        let part = KEYS;
        Order::Play(if is_down {
            Event::NoteOn {
                part,
                note,
                velocity: 0.9,
            }
        } else {
            Event::NoteOff { part, note }
        })
    }

    /// Something that somebody does in a show.
    fn doing(kind: u8, value: f32, app: &App) {
        let on = value > 0.5;
        let part = (value * 16.0) as u8;
        match kind {
            0 => edit(
                app,
                Change::Mute {
                    layer: Some(0),
                    muted: on,
                },
            ),
            1 => edit(
                app,
                Change::Loudness {
                    layer: None,
                    volume: value * 2.0,
                },
            ),
            2 => app.wires.order(Order::Play(Event::Knob {
                part,
                knob: 1,
                value,
            })),
            3 => edit(app, open(usize::from(on))),
            4 => edit(
                app,
                Change::Tempo {
                    tempo: 100.0 + value,
                },
            ),
            5 => edit(
                app,
                Change::Mix {
                    dial: MixDial::Fade,
                    value,
                },
            ),
            6 => app
                .wires
                .order(Order::Play(Event::Sound { part, sound: 3 })),
            7 => {
                app.step(Order::Song, Recorder::started);
                app.wires.order(key(60, true));
            }
            8 => {
                app.wires.order(key(60, false));
                let now = app.wires.position();
                app.step(Order::Song, |recorder| recorder.finished(now));
            }
            9 => {
                app.undo(&Nobody);
            }
            10 => edit(
                app,
                Change::When {
                    layer: Some(0),
                    when: When::LastBar,
                },
            ),
            _ => {
                let _ = app.go_on_at(Some(usize::from(on)));
            }
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(48))]

        /// Whatever somebody does, no file changes by one letter. The app may stop at any moment, and then the song
        /// from before is there. And "back" makes it the song again, also with a knob still on its way.
        #[test]
        fn nothing_that_is_played_live_is_saved(
            all in prop::collection::vec((0_u8..12, 0.0_f32..1.0), 1..24),
        ) {
            let (folder, plugs, app, name) = on_stage();
            let before = song_of(&app);
            app.begin_live_in(folder.path()).unwrap();
            let files = files_in(folder.path());
            run(&app);
            for (kind, value) in all {
                doing(kind, value, &app);
                plugs.hear(&app, 2_400);
                app.pass_on(&Nobody);
                app.keep_in(folder.path());
                prop_assert_eq!(&files_in(folder.path()), &files);
            }
            let crashed = App::quiet();
            crashed.bring_back(folder.path());
            prop_assert_eq!(&song_of(&crashed), &before);

            app.step(Order::Song, |recorder| recorder.finished(None));
            // This one has not come back from the sound when somebody presses "back".
            app.wires.order(Order::Play(Event::Knob { part: 3, knob: 0, value: 0.123 }));
            app.end_live_in(folder.path(), false, &Nobody).unwrap();
            prop_assert_eq!(&song_of(&app), &before);
            plugs.hear(&app, 4_800);
            app.pass_on(&Nobody);
            app.keep_in(folder.path());
            prop_assert_eq!(&song_of(&app), &before);
            prop_assert_eq!(&deck_files::open(folder.path(), &name).unwrap(), &before);
            prop_assert!(app.wires.position().is_some(), "the song goes on");
        }
    }

    #[test]
    fn the_changes_are_saved_when_somebody_wants_to_keep_them() {
        let (folder, plugs, app, name) = on_stage();
        app.begin_live_in(folder.path()).unwrap();
        assert_eq!(app.save_in(folder.path()).unwrap_err(), LIVE);
        edit(&app, Change::Bars { bars: 4 });
        app.wires.order(Order::Play(Event::Knob {
            part: 0,
            knob: 0,
            value: 0.25,
        }));
        plugs.hear(&app, 480);
        app.pass_on(&Nobody);
        app.end_live_in(folder.path(), true, &Nobody).unwrap();
        let saved = deck_files::open(folder.path(), &name).unwrap();
        assert_eq!((saved.bars, saved.parts[0].knobs[0]), (4, 0.25));
        assert!(!app.stage().is_live);
        edit(&app, Change::Bars { bars: 2 });
        app.keep_in(folder.path());
        assert_eq!(deck_files::open(folder.path(), &name).unwrap().bars, 2);
    }

    #[test]
    fn what_was_just_changed_is_saved_before_the_show() {
        let (folder, _plugs, app, name) = on_stage();
        edit(&app, Change::Bars { bars: 8 });
        app.begin_live_in(folder.path()).unwrap();
        assert_eq!(deck_files::open(folder.path(), &name).unwrap().bars, 8);
        // Once more changes nothing: the song from before is still that one.
        edit(&app, Change::Bars { bars: 1 });
        app.begin_live_in(folder.path()).unwrap();
        app.keep_in(folder.path());
        assert_eq!(deck_files::open(folder.path(), &name).unwrap().bars, 8);
    }

    #[test]
    fn it_does_not_begin_when_the_song_can_not_be_saved_or_somebody_records() {
        let (folder, _plugs, app, _) = on_stage();
        edit(&app, Change::Bars { bars: 8 });
        let blocked = folder.path().join("in the way");
        std::fs::write(&blocked, "").unwrap();
        assert!(app.begin_live_in(&*blocked).is_err());
        assert!(!app.stage().is_live);
        app.step(Order::Song, Recorder::started);
        let refused = app.begin_live_in(folder.path());
        assert_eq!(refused.unwrap_err(), RECORDING);
        app.step(Order::Song, |recorder| recorder.finished(None));
        app.begin_live_in(folder.path()).unwrap();
        app.step(Order::Song, Recorder::started);
        for keeps in [true, false] {
            let refused = app.end_live_in(folder.path(), keeps, &Nobody);
            assert_eq!(refused.unwrap_err(), RECORDING);
        }
        assert!(app.stage().is_live);
    }

    #[test]
    fn another_song_comes_only_when_nothing_was_changed_and_the_show_goes_on_with_it() {
        let (folder, _plugs, app, name) = on_stage();
        app.begin_live_in(folder.path()).unwrap();
        edit(&app, Change::Bars { bars: 4 });
        let place = folder.path();
        assert_eq!(app.begin_in(place).unwrap_err(), CHANGED);
        assert_eq!(app.open_in(place, &name).unwrap_err(), CHANGED);
        edit(&app, Change::Bars { bars: 1 });
        // Which part is open is no change.
        edit(&app, open(1));
        app.begin_in(place).unwrap();
        assert!(app.stage().is_live && song_of(&app).is_empty());
        app.open_in(place, &name).unwrap();
        let before = song_of(&app);
        edit(&app, Change::Bars { bars: 8 });
        app.keep_in(place);
        assert_eq!(deck_files::open(place, &name).unwrap(), before);
        app.end_live_in(place, false, &Nobody).unwrap();
        assert_eq!(song_of(&app), before);
    }

    #[test]
    fn closing_the_app_in_a_show_keeps_the_song_and_puts_the_changes_beside_it() {
        let (folder, _plugs, app, name) = on_stage();
        let before = song_of(&app);
        app.begin_live_in(folder.path()).unwrap();
        app.keep_live_changes(folder.path().into()).unwrap();
        assert_eq!(deck_files::names(folder.path(), Saved::Song).len(), 1);
        edit(&app, Change::Bars { bars: 8 });
        app.keep_in(folder.path());
        app.keep_live_changes(folder.path().into()).unwrap();
        assert_eq!(deck_files::open(folder.path(), &name).unwrap(), before);
        let songs = deck_files::names(folder.path(), Saved::Song);
        let other = songs.iter().find(|other| **other != name).unwrap();
        assert_eq!(
            deck_files::open(folder.path(), other).unwrap(),
            song_of(&app)
        );
    }

    #[test]
    fn what_takes_something_away_waits_for_the_lock_and_what_is_played_does_not() {
        let (folder, _plugs, app, name) = on_stage();
        app.begin_live_in(folder.path()).unwrap();
        app.lock(true);
        let song = song_of(&app);
        let step = NoteChange::Step {
            part: 1,
            step: 0,
            note: 33,
        };
        let pull = Pull {
            grid: Grid::default(),
            how_far: HowFar::FULLY,
        };
        for how in [
            Change::Clear,
            Change::ClearLines,
            Change::Erase { from: 0, to: 9 },
            Change::RemoveLayer { layer: 0 },
            Change::Rig {
                rig: 0,
                how: RigChange::Remove { id: 0 },
            },
            Change::Effects {
                what: Sent::Song,
                how: RigChange::TakeOut { id: None },
            },
            Change::Pull { layer: 0, pull },
            Change::Note {
                how: NoteChange::Chance {
                    layer: 0,
                    index: 0,
                    chance: 50,
                },
            },
            Change::Note {
                how: NoteChange::HitChance {
                    part: 1,
                    at: 0,
                    chance: 50,
                },
            },
            Change::Note {
                how: NoteChange::Sound {
                    layer: 0,
                    index: 0,
                    part: 3,
                },
            },
            Change::StripEverywhere { layer: 0 },
            Change::Voice {
                layer: 0,
                voice: deck_core::first_parts()[3],
                knob: None,
            },
            Change::Split { layer: 0 },
            Change::Arrange {
                how: Arrange::Remove { place: 0 },
            },
            Change::Arrange {
                how: Arrange::AsElsewhere,
            },
        ] {
            assert_eq!(app.edit(how).unwrap_err(), LOCKED, "{how:?}");
        }
        let place = folder.path();
        assert_eq!(app.begin_in(place).unwrap_err(), LOCKED);
        assert_eq!(app.open_in(place, &name).unwrap_err(), LOCKED);
        assert_eq!(app.open_microphone().unwrap_err(), LOCKED);
        for keeps in [true, false] {
            let refused = app.end_live_in(place, keeps, &Nobody);
            assert_eq!(refused.unwrap_err(), LOCKED);
        }
        assert_eq!(song_of(&app), song);
        assert!(app.stage().is_live && app.stage().is_locked);
        for change in [
            Change::Mute {
                layer: Some(0),
                muted: true,
            },
            Change::Tempo { tempo: 90.0 },
            Change::Note { how: step },
            open(1),
        ] {
            assert!(app.edit(change).is_ok(), "{change:?}");
        }
        assert!(app.go_on_at(Some(1)).is_ok());
        app.lock(false);
        assert!(app.edit(Change::RemoveLayer { layer: 0 }).is_ok());
    }

    fn only(told: &[(String, Value)], what: &str) -> Vec<Value> {
        let all = told.iter().filter(|(name, _)| name == what);
        all.map(|(_, how)| how.clone()).collect()
    }

    /// The notes of the loop while so many frames go by, and what the window was told of what waits.
    fn heard(plugs: &Plugs, app: &App, frames: usize) -> Vec<(String, Value)> {
        (0..frames.div_ceil(480))
            .flat_map(|_| {
                plugs.hear(app, 480);
                told(app)
            })
            .collect()
    }

    #[test]
    fn the_next_part_comes_at_the_next_bar_and_is_the_open_one_then() {
        let (_folder, plugs, app, _) = on_stage();
        run(&app);
        heard(&plugs, &app, BAR_FRAMES / 2);
        app.go_on_at(Some(1)).unwrap();
        let told = heard(&plugs, &app, BAR_FRAMES / 4);
        assert_eq!(only(&told, "waiting"), [json!(1)]);
        assert_eq!(only(&told, "loop"), [] as [Value; 0]);
        let told = heard(&plugs, &app, BAR_FRAMES * 3 / 2);
        assert_eq!(only(&told, "waiting"), [json!(null)]);
        assert_eq!(only(&told, "arrived"), [json!(1)]);
        assert_eq!(only(&told, "loop"), [json!([0, 50]), json!([0, 50])]);
        assert_eq!(app.look(|recorder| recorder.song().open()), 1);
        let bar = app.wires.position().unwrap() / BAR;
        assert_eq!(bar, 1, "it counts from its own beginning");
    }

    #[test]
    fn a_part_that_waits_never_comes_into_a_recording() {
        let (_folder, plugs, app, _) = on_stage();
        run(&app);
        heard(&plugs, &app, BAR_FRAMES / 2);
        app.step(Order::Song, Recorder::started);
        assert_eq!(app.go_on_at(Some(1)).unwrap_err(), RECORDING);
        // It was asked for just before the recording began.
        app.wires.order(Order::Next(Some(1)));
        let told = heard(&plugs, &app, BAR_FRAMES * 2);
        assert_eq!(only(&told, "arrived"), [] as [Value; 0]);
        assert_eq!(app.look(|recorder| recorder.song().open()), 0);
        assert_eq!(only(&told, "loop").last(), Some(&json!([0, 40])));
    }

    /// Nobody passes anything on here, so this is a window that hangs.
    #[test]
    fn stop_and_panic_from_the_panel_and_from_a_pedal_need_no_window() {
        let (_folder, plugs, app, _) = on_stage();
        let panel = Device::new("Panel".into(), true);
        let pedal = Device::new("Pedal".into(), false);
        for (job, number) in [("play", 20), ("panic", 21)] {
            app.learn(Some(job));
            pedal.hear(&app.reach(), &[0xB0, number, 127]);
            pedal.hear(&app.reach(), &[0xB0, number, 0]);
        }
        let stop_by_pedal = || pedal.hear(&app.reach(), &[0xB0, 20, 127]);
        let stop_by_panel = || panel.hear(&app.reach(), &play_button());
        let stops: [&dyn Fn(); 2] = [&stop_by_panel, &stop_by_pedal];
        for stop in stops {
            run(&app);
            plugs.hear(&app, 4_800);
            assert!(app.wires.position().is_some());
            stop();
            plugs.hear(&app, 4_800);
            assert_eq!(app.wires.position(), None);
        }
        // Play itself waits for the window, because only that knows what to play.
        stop_by_panel();
        plugs.hear(&app, 4_800);
        assert_eq!(app.wires.position(), None);

        run(&app);
        app.wires.order(Order::Click(false));
        app.wires.order(key(48, true));
        assert!(loudest(&plugs.hear(&app, 4_800)) > 0.01);
        app.buttons_do(vec![("play".into(), "panic".into())]);
        stop_by_panel();
        let quiet = plugs.hear(&app, 9_600);
        assert!(loudest(&quiet[1_600..]) < 1e-6);
        assert!(app.wires.position().is_some());
        app.wires.order(key(50, true));
        assert!(loudest(&plugs.hear(&app, 4_800)) > 0.01);
        pedal.hear(&app.reach(), &[0xB0, 21, 127]);
        assert!(loudest(&plugs.hear(&app, 9_600)[1_600..]) < 1e-6);
    }

    /// The window says that the song has stopped only when nobody asked for it.
    #[test]
    fn panic_and_stop_without_the_window_are_never_told_as_a_song_that_has_stopped() {
        let (_folder, plugs, app, _) = on_stage();
        let panel = Device::new("Panel".into(), true);
        let press = || panel.hear(&app.reach(), &play_button());
        let is_calm = |told: &[(String, Value)]| {
            let is_news = |(what, _): &(String, Value)| what == "stopped" || what == "lost";
            !told.iter().any(is_news)
        };
        run(&app);
        assert!(is_calm(&heard(&plugs, &app, BAR_FRAMES / 4)));
        app.buttons_do(vec![("play".into(), "panic".into())]);
        press();
        let told = heard(&plugs, &app, BAR_FRAMES);
        assert!(is_calm(&told), "{told:?}");
        assert!(!only(&told, "step").is_empty(), "the beat goes on");
        app.buttons_do(vec![("play".into(), "play".into())]);
        press();
        assert!(is_calm(&heard(&plugs, &app, BAR_FRAMES)));
        assert_eq!(app.wires.position(), None);

        // The window hangs, and hears of both only later.
        run(&app);
        plugs.hear(&app, 4_800);
        app.wires.order(Order::Panic);
        press();
        plugs.hear(&app, BAR_FRAMES);
        let told = heard(&plugs, &app, BAR_FRAMES);
        assert!(is_calm(&told), "{told:?}");
        assert_eq!(app.wires.position(), None);
    }

    #[test]
    fn a_part_that_waits_is_forgotten_with_the_sound() {
        let (_folder, plugs, app, _) = on_stage();
        run(&app);
        heard(&plugs, &app, BAR_FRAMES / 2);
        app.go_on_at(Some(1)).unwrap();
        let told_of = heard(&plugs, &app, BAR_FRAMES / 4);
        assert_eq!(only(&told_of, "waiting"), [json!(1)]);
        plugs.pull_out(&app);
        plugs.are(&[USUAL]);
        app.look_for_sound();
        told(&app);
        run(&app);
        let told = heard(&plugs, &app, BAR_FRAMES * 2);
        assert_eq!(only(&told, "arrived"), [] as [Value; 0]);
        assert_eq!(only(&told, "stopped"), [] as [Value; 0]);
        assert_eq!(app.look(|recorder| recorder.song().open()), 0);
    }

    /// What the panel sends when somebody presses its first button, which is Play.
    fn play_button() -> [u8; 3] {
        let mut sent = None;
        let play = 1 << (deck_panel::KEYS + deck_panel::PADS);
        let still = [0b11; deck_panel::KNOBS];
        deck_panel::Panel::default().scan(play, still, |message| sent = Some(message));
        sent.unwrap()
    }

    #[test]
    fn a_note_that_is_held_is_in_the_recording_when_the_panel_stops_the_song() {
        let (_folder, plugs, app, _) = on_stage();
        run(&app);
        app.step(Order::Song, Recorder::started);
        app.wires.order(key(60, true));
        heard(&plugs, &app, BAR_FRAMES / 4);
        app.wires.order(Order::Stop);
        heard(&plugs, &app, 480);
        // The window comes only now, and ends the recording.
        app.step(Order::Song, |recorder| recorder.finished(None));
        let length = app.look(|recorder| recorder.song().layers[1].notes[0].length);
        assert!((length - BAR / 4).abs() < 60, "{length}");
    }

    /// What a second of a held key gives: how many hits, and what is heard of them.
    fn second_of(plugs: &Plugs, app: &App) -> (usize, f32) {
        let (mut hits, mut loudest) = (0, 0.0_f32);
        for _ in 0..100 {
            let sound = plugs.hear(app, BAR_FRAMES / 100);
            loudest = sound.iter().fold(loudest, |most, x| most.max(x.abs()));
            hits += told(app).iter().filter(|(what, _)| what == "loop").count();
        }
        (hits, loudest)
    }

    /// The song plays only silence, so that everything heard is from the hand.
    fn on_stage_with_repeats() -> (tempfile::TempDir, Plugs, App, String) {
        let (folder, plugs, app, name) = on_stage();
        app.wires.order(Order::Click(false));
        app.wires
            .order(Order::Repeat(Some(deck_core::Grid::default())));
        (folder, plugs, app, name)
    }

    #[test]
    fn a_roll_recorded_while_playing_live_is_not_saved_and_goes_with_the_way_back() {
        let (folder, plugs, app, name) = on_stage_with_repeats();
        let saved = song_of(&app);
        app.begin_live_in(folder.path()).unwrap();
        let files = files_in(folder.path());
        app.step(Order::Song, Recorder::started);
        run(&app);
        app.wires.order(key(60, true));
        assert!(second_of(&plugs, &app).0 >= 15);
        app.wires.order(key(60, false));
        second_of(&plugs, &app);
        let now = app.wires.position();
        app.step(Order::Song, |recorder| recorder.finished(now));
        let count = |song: &Song| {
            song.layers
                .iter()
                .map(|layer| layer.notes.len())
                .sum::<usize>()
        };
        assert!(count(&song_of(&app)) >= count(&saved) + 15);
        app.keep_in(folder.path());
        assert_eq!(files_in(folder.path()), files);

        app.end_live_in(folder.path(), false, &Nobody).unwrap();
        app.keep_in(folder.path());
        assert_eq!(song_of(&app).layers, saved.layers);
        let on_disk = deck_files::open(folder.path(), &name).unwrap();
        assert_eq!(on_disk.layers, saved.layers);
    }

    #[test]
    fn panic_ends_every_repeat_and_the_next_press_repeats_again() {
        let (_folder, plugs, app, _) = on_stage_with_repeats();
        app.wires.order(key(60, true));
        app.wires.order(key(64, true));
        app.wires.order(Order::Hit {
            part: 2,
            velocity: 0.9,
        });
        let (hits, loudest) = second_of(&plugs, &app);
        assert!(hits > 30 && loudest > 0.01, "{hits} {loudest}");
        app.wires.order(Order::Panic);
        plugs.hear(&app, BAR_FRAMES / 10);
        told(&app);
        let (hits, loudest) = second_of(&plugs, &app);
        assert_eq!((hits, loudest.to_bits()), (0, 0));
        // The hands come up later, and nothing begins again.
        app.wires.order(key(60, false));
        assert_eq!(second_of(&plugs, &app).0, 0);
        app.wires.order(key(60, true));
        assert!(second_of(&plugs, &app).0 > 5);
    }

    #[test]
    fn a_locked_deck_still_repeats() {
        let (_folder, plugs, app, _) = on_stage_with_repeats();
        app.lock(true);
        run(&app);
        app.wires.order(key(60, true));
        assert!(second_of(&plugs, &app).0 >= 15);
        app.wires.order(key(60, false));
        plugs.hear(&app, BAR_FRAMES / 10);
        told(&app);
        // The note of the song itself comes once in every bar.
        assert!(second_of(&plugs, &app).0 <= 2);
    }
}
