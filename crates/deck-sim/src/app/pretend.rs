pub mod speaker;

use super::news::Window;
use super::{App, locked};
use crate::audio::{self, Moment, Wires};
use crate::beat::{Beat, cables};
use crate::mic::Ear;
use crate::mic::Microphone;
use deck_core::{Change, Event, Heard, Order};
use deck_recorder::Recorder;
use serde::Serialize;
use serde_json::Value;
use std::path::Path;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::Instant;

impl App {
    /// An app without a sound card, keyboards or a folder.
    pub fn quiet() -> Self {
        Self {
            wires: Arc::new(Wires::new()),
            keeper: Arc::default(),
            keyboards: Arc::default(),
            kept: Arc::default(),
            saver: Arc::default(),
            listening: Arc::default(),
            trying: Arc::default(),
            sampling: Arc::default(),
            chosen: Arc::default(),
            settings: Arc::default(),
            gear_changed: Arc::default(),
            jobs: Arc::default(),
            beat: Arc::new(Beat::new(
                crate::beat::ChosenBeat::default(),
                Box::new(cables::pretend::NoSockets),
            )),
            is_locked: Arc::default(),
            show: Arc::default(),
            taps: Arc::default(),
            tapped: Arc::default(),
            pushed: Arc::default(),
            knobs_for: Arc::default(),
            sound: channel().0,
            speaker: Arc::default(),
            problem: Arc::default(),
            is_back: Arc::default(),
            nurse: Arc::default(),
            trouble: Arc::default(),
            apart: Arc::default(),
            exporting: Arc::default(),
            told_trouble: Arc::default(),
            folder: None,
        }
    }

    /// With pretend devices to send the beat to.
    pub fn quiet_with(sockets: impl cables::Sockets + 'static) -> Self {
        let chosen = crate::beat::ChosenBeat::default();
        Self {
            beat: Arc::new(Beat::new(chosen, Box::new(sockets))),
            ..Self::quiet()
        }
    }

    pub fn quiet_in(folder: &Path) -> Self {
        Self {
            folder: Some(folder.into()),
            ..Self::quiet()
        }
    }

    /// The deck of this app, for a pretend sound card.
    pub fn speakers<H: deck_core::Helper>(
        &self,
        (rate, channels): (u32, u16),
        helper: H,
    ) -> audio::Speakers<H> {
        let song = locked(&self.keeper).lend_as_now();
        audio::Speakers::new(deck_core::Deck::new(rate, song, helper), rate, channels)
    }

    /// Does something while somebody else holds every lock there is.
    pub fn while_locked<T>(&self, then: impl FnOnce() -> T) -> T {
        let Self {
            wires: _,
            saver: _,
            keeper,
            keyboards,
            kept,
            listening,
            trying,
            sampling,
            chosen,
            settings,
            gear_changed: _,
            jobs,
            beat,
            is_locked: _,
            show,
            taps,
            tapped,
            pushed,
            knobs_for,
            sound: _,
            speaker,
            problem,
            is_back: _,
            nurse,
            trouble,
            told_trouble,
            apart: _,
            exporting,
            folder: _,
        } = self;
        let _all = (
            (locked(keeper), locked(keyboards), locked(kept)),
            (locked(listening), locked(trying), locked(chosen)),
            (locked(jobs), locked(problem), locked(trouble)),
            (locked(told_trouble), locked(speaker), locked(sampling)),
            (
                locked(nurse),
                locked(show),
                locked(taps),
                locked(tapped),
                locked(pushed),
                locked(knobs_for),
                locked(settings),
                locked(exporting),
            ),
        );
        beat.while_locked(then)
    }
}

#[derive(Clone, Default)]
pub struct Notebook(pub Arc<Mutex<Vec<(String, Value)>>>);

impl Window for Notebook {
    fn tell(&self, what: &str, details: impl Serialize + Clone) {
        let details = serde_json::to_value(details).unwrap();
        locked(&self.0).push((what.to_owned(), details));
    }
}

pub fn told(app: &App, happened: impl IntoIterator<Item = Heard>) -> Vec<(String, Value)> {
    for what in happened {
        app.wires.heard.force_push(what);
    }
    let window = Notebook::default();
    app.pass_on(&window);
    // The time is another one at every start.
    let mut told = locked(&window.0).clone();
    for (what, how) in &mut told {
        if what == "control" {
            let at = how.as_object_mut().unwrap().remove("at");
            assert!(at.is_some_and(|at| at.as_u64() > Some(1_700_000_000_000)));
        }
    }
    told
}

pub fn names(told: &[(String, Value)]) -> Vec<&str> {
    told.iter().map(|(what, _)| what.as_str()).collect()
}

pub fn with_bars(app: &App, bars: u8) {
    app.step(Order::Song, |recorder| {
        recorder.edited(Change::Bars { bars })
    });
}

pub fn with_beat(app: &App) {
    let (part, step, note) = (1, 0, Some(33));
    app.step(Order::Song, |recorder| {
        recorder.edited(Change::Step { part, step, note })
    });
}

pub fn record_note(app: &App) {
    let note = Event::NoteOn {
        part: 0,
        note: 60,
        velocity: 0.8,
    };
    let end = Event::NoteOff { part: 0, note: 60 };
    app.step(Order::Song, Recorder::started);
    app.step(Order::Song, |recorder| {
        recorder.heard(Some(0), note).heard(Some(40), end)
    });
}

/// An open microphone that hears this from now on, for one round.
pub fn heard_by(app: &App, level: f32) -> Vec<(String, Value)> {
    let ear = Arc::new(Ear::new(8_000));
    app.listen_to(Microphone::pretend(Arc::clone(&ear)));
    assert_eq!(names(&told(app, [])), Vec::<&str>::new());
    let now = Instant::now();
    ear.began.set(now).unwrap();
    app.wires.moments.force_push(Moment {
        heard: now,
        tick: 0,
    });
    // Two bars at 100 beats per minute are 4.8 seconds.
    (0..5)
        .flat_map(|_| {
            for _ in 0..8_000 {
                ear.sound.push(level).unwrap();
            }
            told(app, [])
        })
        .collect()
}
