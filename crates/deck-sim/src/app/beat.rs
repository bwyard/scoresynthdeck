//! What the app does with a beat that it shares with other MIDI devices.

use super::{App, locked};
use crate::beat::following::Asks;
use crate::beat::{BeatWay, ChosenBeat, Led, SharedBeat, Sleep};
use deck_core::{BAR, BEAT, Order};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::thread::{park, park_timeout, sleep, spawn};
use std::time::{Duration, Instant};
use thread_priority::{ThreadPriority, set_current_thread_priority};

/// How often it looks which devices are plugged in.
const PLUG_EVERY: Duration = Duration::from_secs(2);

impl App {
    /// Shares the beat from now on, when somebody wants that.
    pub fn share_beats(&self) {
        self.beat.begin(&self.wires);
        let app = self.clone();
        spawn(move || {
            // A late tick is heard. Without permission it still works.
            let _ = set_current_thread_priority(ThreadPriority::Max);
            app.beat.works_here();
            loop {
                match app.turn_beat(Instant::now()) {
                    Sleep::For(time) => sleep(time),
                    Sleep::Until(time) => park_timeout(time),
                    Sleep::Long => park(),
                }
            }
        });
        let beat = Arc::clone(&self.beat);
        spawn(move || {
            loop {
                if beat.needs_sockets() {
                    beat.plug();
                }
                sleep(PLUG_EVERY);
            }
        });
    }

    /// Follows the other device, or lets it follow.
    pub fn turn_beat(&self, now: Instant) -> Sleep {
        let mut asked = Vec::new();
        let sleep = self.beat.turn(&self.wires, now, |asks| asked.push(asks));
        for asks in asked {
            match asks {
                Asks::Begin(beat) => self.begin_at(beat, now),
                Asks::Stop => self.stop_with_the_other(),
            }
        }
        sleep
    }

    /// Another device began to play at this beat of the song.
    fn begin_at(&self, beat: f64, now: Instant) {
        self.beat.let_go();
        self.end_trying();
        let whole = self.beat.is_for_whole();
        let there = self.look(|recorder| recorder.song().begin_at(beat * BEAT as f64, whole));
        let Some((from, place, began)) = there else {
            // The other song is longer than this one.
            self.stop_with_the_other();
            return;
        };
        let base = if whole {
            0.0
        } else {
            began as f64 / BEAT as f64
        };
        if !self.beat.begins(beat, base, now) {
            return;
        }
        self.wires.order(Order::RunFrom { from, place });
        let led = if whole { Led::Whole } else { Led::Part };
        self.beat.news.force_push(led);
    }

    fn stop_with_the_other(&self) {
        self.beat.let_go();
        self.wires.order(Order::Stop);
        self.beat.news.force_push(Led::Stop);
    }

    /// Lets a song that somebody begins wait for the next bar of the other device, or gives it back.
    pub(super) fn wait_for_the_beat(&self, order: Order, now: Instant) -> Option<Order> {
        let from = match order {
            Order::Run { count_in: true, .. } => -BAR as f64,
            Order::Run { .. } | Order::Around { .. } => 0.0,
            Order::RunFrom { from, place } => {
                self.look(|recorder| recorder.song().begins_at(from, place))
            }
            _ => {
                self.beat.let_go();
                return Some(order);
            }
        };
        self.beat.hold(order, from / BEAT as f64, now)
    }

    /// What Play is for, when another device presses it.
    pub fn plays_whole(&self, is_whole: bool) {
        self.beat.plays_whole(is_whole);
    }

    pub fn shared_beat(&self) -> SharedBeat {
        // Somebody looks at the list.
        self.beat.plug();
        self.beat.shown()
    }

    pub fn share_beat(&self, way: BeatWay) {
        self.choose_beat(ChosenBeat {
            way,
            ..self.beat.chosen()
        });
    }

    pub fn use_output(&self, output: Option<String>) {
        self.choose_beat(ChosenBeat {
            output,
            ..self.beat.chosen()
        });
    }

    fn choose_beat(&self, chosen: ChosenBeat) {
        if chosen == self.beat.chosen() {
            return;
        }
        self.beat.choose(chosen.clone(), &self.wires);
        locked(&self.chosen).beat = chosen;
        self.gear_changed.store(true, Ordering::Relaxed);
    }

    /// How fast the song is heard now, in beats per minute.
    pub fn tempo(&self) -> f32 {
        let own = || self.look(|recorder| recorder.song().tempo);
        self.wires.led().map_or_else(own, |led| led.tempo)
    }
}
