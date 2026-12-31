use super::news::Window;
use super::{App, locked};
use crate::midi::Reach;
use crate::shown::{Touch, Touched};
use deck_controls::{Does, Handle, Midi};
use deck_core::{Change, Event, LOUDEST, Layer, MixDial, Order};
use deck_recorder::Recorder;
use std::sync::Arc;
use std::sync::atomic::Ordering;

/// The slowest and the fastest that a knob makes the song, as in the window.
const TEMPOS: (f32, f32) = (60.0, 180.0);

impl App {
    pub fn keyboards(&self) -> Vec<String> {
        locked(&self.keyboards).clone()
    }

    pub fn reach(&self) -> Reach {
        Reach {
            wires: Arc::clone(&self.wires),
            jobs: Arc::clone(&self.jobs),
            beat: Arc::clone(&self.beat),
        }
    }

    pub fn midi(&self) -> Midi {
        locked(&self.jobs).shown()
    }

    /// Gives this job to whatever is touched next on a MIDI device.
    pub fn learn(&self, job: Option<&str>) {
        self.reach().with_jobs(|jobs| jobs.learn(job));
    }

    pub fn forget(&self, handle: Option<&Handle>) {
        self.reach().with_jobs(|jobs| jobs.forget(handle));
    }

    /// Says what the buttons of the deck do. Some of that also works while the window hangs.
    pub fn buttons_do(&self, jobs: Vec<(String, String)>) {
        self.reach().with_jobs(|all| all.set_buttons(jobs));
    }

    pub fn reverse(&self, handle: &Handle) {
        self.reach().with_jobs(|jobs| jobs.reverse(handle));
    }

    /// How many half steps a keyboard bends the pitch from now on.
    pub fn bend(&self, notes: u8) {
        self.reach().with_jobs(|jobs| jobs.set_bend(notes));
    }

    /// Says which part the knobs of MIDI devices change from now on, or which layer.
    pub fn knobs_turn(&self, part: u8, layer: Option<usize>) {
        *locked(&self.knobs_for) = (part, layer);
    }

    /// Where the thing is now that a knob has as its job, from 0 to 1.
    pub(super) fn place_of(&self, does: Does) -> f32 {
        let (part, layer) = *locked(&self.knobs_for);
        self.look(|recorder| {
            let song = recorder.song();
            let layer = layer.and_then(|at| song.layers.get(at));
            let own = layer.filter(|layer| !layer.waits_for_piano());
            let part = own.map_or_else(|| recorder.parts().get(usize::from(part)), Layer::voice);
            let levels = song.mix.levels;
            match does {
                Does::Volume => Some(self.volume()),
                Does::Level(MixDial::Fade) => Some(levels.fade),
                Does::Level(MixDial::One) => Some(levels.one),
                Does::Level(MixDial::Two) => Some(levels.two),
                Does::ThisSound => layer
                    .map(|layer| layer.volume / LOUDEST)
                    .or(part.map(|part| part.volume)),
                Does::Knob(knob) => part.and_then(|part| part.knobs.get(knob).copied()),
                Does::Shape(dial) => part.map(|part| part.shape.of(dial)),
                Does::Effect(dial) => Some(song.effects.of(dial)),
                Does::Speed => Some((song.tempo - TEMPOS.0) / (TEMPOS.1 - TEMPOS.0)),
                Does::Hold | Does::Tap | Does::Push(_) | Does::Command(_) => None,
            }
        })
        .unwrap_or_default()
        .clamp(0.0, 1.0)
    }

    pub(super) fn waits_for_piano(&self, layer: usize) -> bool {
        self.look(|recorder| {
            let layer = recorder.song().layers.get(layer);
            layer.is_some_and(Layer::waits_for_piano)
        })
    }

    fn voice_with(&self, layer: usize, knob: u8, value: f32) -> Option<Change> {
        let voice = |recorder: &Recorder| recorder.song().layers.get(layer)?.voice().copied();
        let mut voice = self.look(voice)?;
        *voice.knobs.get_mut(usize::from(knob))? = value;
        let knob = Some(knob);
        Some(Change::Voice { layer, voice, knob })
    }

    /// Turns the thing that a knob has as its job.
    fn turn_to(&self, does: Does, value: f32, window: &impl Window) {
        let (part, layer) = *locked(&self.knobs_for);
        let with_sound = layer.filter(|at| !self.waits_for_piano(*at));
        let edit = |change| {
            if self.change(Order::Song, |recorder| recorder.edited(change)) {
                window.tell("song", self.shown_song());
            }
        };
        match does {
            Does::Volume => {
                self.set_volume(value);
                window.tell("volume", self.volume());
            }
            Does::Level(dial) => edit(Change::Mix { dial, value }),
            Does::Shape(_) if with_sound.is_some() => {}
            Does::ThisSound if layer.is_some() => edit(Change::Loudness {
                layer,
                volume: value * LOUDEST,
            }),
            Does::ThisSound => self.wires.order(Order::Play(Event::Volume { part, value })),
            Does::Knob(knob) => {
                let knob = knob as u8;
                if let Some(layer) = with_sound {
                    self.voice_with(layer, knob, value)
                        .into_iter()
                        .for_each(edit);
                } else {
                    self.wires
                        .order(Order::Play(Event::Knob { part, knob, value }));
                }
            }
            Does::Shape(dial) => self
                .wires
                .order(Order::Play(Event::Shape { part, dial, value })),
            Does::Effect(dial) => {
                edit(Change::Effect { dial, value });
                self.wires.order(Order::Play(Event::Effect { dial, value }));
            }
            Does::Speed => {
                let tempo = (TEMPOS.0 + value * (TEMPOS.1 - TEMPOS.0)).round();
                edit(Change::Tempo { tempo });
            }
            Does::Hold | Does::Tap | Does::Push(_) | Does::Command(_) => {}
        }
    }

    /// Does what the knobs of MIDI devices were turned for since the last time.
    pub(super) fn turn_all(&self, window: &impl Window) {
        let turns = locked(&self.jobs).turns(|does| self.place_of(does));
        for (does, value) in turns {
            self.turn_to(does, value, window);
        }
    }

    /// Passes on which buttons were pressed, and who has which job when that changed.
    pub(super) fn tell_jobs(&self, window: &impl Window) {
        let (presses, news) = {
            let mut jobs = locked(&self.jobs);
            let news = jobs
                .is_new()
                .then(|| (jobs.assigned(), jobs.bend(), jobs.shown()));
            (jobs.presses(), news)
        };
        for command in presses {
            window.tell(
                "control",
                Touch::now(Touched::Do {
                    command: command.id(),
                }),
            );
        }
        if let Some((assigned, bend, shown)) = news {
            let mut chosen = locked(&self.chosen);
            chosen.jobs = assigned;
            chosen.bend = bend;
            drop(chosen);
            self.gear_changed.store(true, Ordering::Relaxed);
            window.tell("midi", shown);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::pretend::{Notebook, names, told};
    use super::*;
    use crate::{gear, midi};
    use deck_controls::Jobs;
    use serde_json::{Value, json};
    use std::sync::Mutex;

    /// Gives this job to number 21, and turns that through these places.
    fn turned(app: &App, job: &str, places: &[u8]) -> Vec<(String, Value)> {
        let window = Notebook::default();
        let turn = |value: u8| {
            app.reach()
                .with_jobs(|jobs| assert!(midi::follow(jobs, "Keys", &[0xB0, 21, value])));
            app.turn_all(&window);
        };
        app.learn(Some(job));
        turn(0);
        places.iter().copied().for_each(turn);
        locked(&window.0).clone()
    }

    #[test]
    fn a_knob_with_a_job_turns_it_in_the_song_and_in_the_window() {
        for (job, dial) in [("one", "one"), ("two", "two"), ("fade", "fade")] {
            let app = App::quiet();
            let told = turned(&app, job, &[127, 32]);
            assert_eq!(names(&told).last(), Some(&"song"));
            let song = &told.last().unwrap().1;
            assert_eq!(song["mix"]["levels"][dial], json!(0.25));
            assert_eq!(song["canUndo"], json!(false));
        }
        let app = App::quiet();
        let told = turned(&app, "speed", &[127, 64]);
        assert_eq!(told.last().unwrap().1["tempo"], json!(120.0));
        assert_eq!(app.look(|recorder| recorder.song().tempo), 120.0);
        // A saved song can be faster than any knob goes, and the knob still has to find it.
        app.step(Order::Song, |it| it.edited(Change::Tempo { tempo: 240.0 }));
        assert_eq!(app.place_of(Does::Speed), 1.0);
    }

    #[test]
    fn a_knob_for_the_volume_waits_until_it_gets_there() {
        let app = App::quiet();
        app.set_volume(0.5);
        assert_eq!(turned(&app, "volume", &[20, 50]), []);
        assert_eq!(app.volume(), 0.5);
        let told = turned(&app, "volume", &[96, 32]);
        assert_eq!(told.last(), Some(&("volume".to_owned(), json!(0.25))));
        assert_eq!(app.volume(), 0.25);
    }

    #[test]
    fn a_knob_changes_the_sound_that_is_chosen() {
        let app = App::quiet();
        app.knobs_turn(3, None);
        turned(&app, "knob2", &[127, 32]);
        turned(&app, "thisSound", &[127, 32]);
        let orders: Vec<Event> = std::iter::from_fn(|| app.wires.orders.pop())
            .filter_map(|order| match order {
                Order::Play(event) => Some(event),
                _ => None,
            })
            .collect();
        let (part, value) = (3, 0.25);
        let knob = 1;
        assert!(orders.contains(&Event::Knob { part, knob, value }));
        assert_eq!(orders.last(), Some(&Event::Volume { part, value }));
        app.knobs_turn(200, None);
        assert_eq!(app.place_of(Does::ThisSound), 0.0);
    }

    #[test]
    fn a_knob_changes_the_layer_that_is_chosen_and_never_the_piano() {
        let app = App::quiet();
        let voice = deck_core::first_parts()[4];
        app.edit(Change::NewSound { voice }).unwrap();
        app.knobs_turn(0, Some(0));
        let told = turned(&app, "knob2", &[127, 32]);
        assert_eq!(names(&told).last(), Some(&"song"));
        turned(&app, "thisSound", &[127, 32]);
        turned(&app, "filter", &[127, 32]);
        let layer = app.look(|recorder| recorder.song().layers[0].clone());
        let mut knobs = voice.knobs;
        knobs[1] = 0.25;
        assert_eq!(layer.voice().unwrap().knobs, knobs);
        assert_eq!(layer.volume, 0.5);
        let is_for_piano = |order| {
            matches!(
                order,
                Order::Play(Event::Knob { .. } | Event::Volume { .. })
            )
        };
        assert!(!std::iter::from_fn(|| app.wires.orders.pop()).any(is_for_piano));
        app.knobs_turn(0, Some(9));
        turned(&app, "knob2", &[127, 32]);
        assert_eq!(app.look(|recorder| recorder.song().layers.len()), 1);
    }

    #[test]
    fn a_knob_turns_how_loud_a_new_layer_is_and_the_sound_of_the_piano_in_it() {
        let app = App::quiet();
        app.edit(Change::NewLayer).unwrap();
        app.knobs_turn(0, Some(0));
        turned(&app, "thisSound", &[127, 32]);
        turned(&app, "knob2", &[127, 32]);
        assert_eq!(app.look(|recorder| recorder.song().layers[0].volume), 0.5);
        let orders: Vec<_> = std::iter::from_fn(|| app.wires.orders.pop()).collect();
        let is_volume = |order: &Order| matches!(order, Order::Play(Event::Volume { .. }));
        assert!(!orders.iter().any(is_volume));
        let (part, knob, value) = (0, 1, 0.25);
        let is_turned = |order: &Order| matches!(order, Order::Play(it) if *it == Event::Knob { part, knob, value });
        assert!(orders.iter().any(is_turned));
    }

    #[test]
    fn a_pressed_button_and_a_new_job_reach_the_window() {
        let app = App::quiet();
        app.learn(Some("undo"));
        let press = |value| {
            app.reach()
                .with_jobs(|jobs| midi::follow(jobs, "Keys", &[0xB0, 64, value]));
        };
        press(127);
        press(0);
        let told_first = told(&app, []);
        assert_eq!(names(&told_first), ["midi"]);
        assert_eq!(told_first[0].1["assigned"][0]["job"], json!("undo"));
        press(127);
        let wanted = json!({ "kind": "do", "command": "undo" });
        assert_eq!(told(&app, []), [("control".to_owned(), wanted)]);
    }

    #[test]
    fn how_far_the_pitch_bends_is_told_and_there_again_after_a_restart() {
        let place = tempfile::tempdir().unwrap();
        let app = App::quiet();
        let song = app.look(Recorder::to_save);
        app.bend(5);
        let news = told(&app, []);
        assert_eq!(names(&news), ["midi"]);
        assert_eq!(news[0].1["bend"], json!(5));
        app.keep_gear_in(place.path());
        assert_eq!(gear::read(place.path()).bend, 5);
        assert_eq!(app.look(Recorder::to_save), song);
        // Settings from before have what every keyboard does.
        std::fs::write(place.path().join("settings.json"), r#"{"volume":0.5}"#).unwrap();
        assert_eq!(gear::read(place.path()).bend, 2);
    }

    #[test]
    fn the_jobs_are_there_again_after_a_restart_with_every_song() {
        let place = tempfile::tempdir().unwrap();
        let app = App::quiet();
        turned(&app, "volume", &[]);
        let song = app.look(Recorder::to_save);
        told(&app, []);
        app.keep_gear_in(place.path());
        assert_eq!(app.look(Recorder::to_save), song);
        let read = gear::read(place.path());
        let again = Jobs::new(read.jobs, read.bend);
        assert_eq!(again.assigned(), locked(&app.jobs).assigned());
        assert_eq!(again.assigned().len(), 1);
        app.forget(None);
        told(&app, []);
        app.keep_gear_in(place.path());
        assert_eq!(gear::read(place.path()).jobs, []);
    }

    /// Goes over the whole list, each from the settings that the version before wrote.
    #[test]
    fn every_job_there_is_reaches_the_deck_or_the_window() {
        let jobs = json!(App::quiet().midi())["jobs"].clone();
        for job in jobs.as_array().unwrap() {
            let id = job["id"].as_str().unwrap();
            let place = tempfile::tempdir().unwrap();
            let handle = r#"{"device":"Keys","kind":"control","channel":0,"number":21}"#;
            let settings =
                format!(r#"{{"volume":0.5,"jobs":[{{"handle":{handle},"job":"{id}"}}]}}"#);
            std::fs::write(place.path().join("settings.json"), settings).unwrap();
            let read = gear::read(place.path());
            let app = App {
                jobs: Arc::new(Mutex::new(Jobs::new(read.jobs, read.bend))),
                ..App::quiet()
            };
            let (device, window) = (midi::Device::new("Keys".into(), false), Notebook::default());
            for value in [0, 127, 32] {
                device.hear(&app.reach(), &[0xB0, 21, value]);
                app.turn_all(&window);
            }
            let has_told = !locked(&window.0).is_empty() || !told(&app, []).is_empty();
            assert!(has_told || !app.wires.orders.is_empty(), "{id}");
        }
    }
}
