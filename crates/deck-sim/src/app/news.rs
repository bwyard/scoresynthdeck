use super::App;
use crate::shown::Touch;
use deck_core::{Heard, Order};
use serde::Serialize;
use std::thread::{sleep, spawn};
use std::time::{Duration, Instant};

pub(super) const LISTEN_EVERY: Duration = Duration::from_millis(5);

/// Every how many of those the picture of the sound is sent.
const DRAW_EVERY: u32 = 6;

/// Every how many of those the knobs of MIDI devices do their jobs. Each time is a step for the whole song.
const TURN_EVERY: u32 = 3;

/// Whoever is told what the deck does.
pub trait Window: Send + 'static {
    fn tell(&self, what: &str, details: impl Serialize + Clone);
}

impl<R: tauri::Runtime> Window for tauri::AppHandle<R> {
    fn tell(&self, what: &str, details: impl Serialize + Clone) {
        // It only fails while the window is closing.
        let _ = tauri::Emitter::emit(self, what, details);
    }
}

impl App {
    /// Passes on everything that happened since the last time.
    pub fn pass_on(&self, window: &impl Window) {
        self.tell_lost(window);
        self.tell_trouble(window);
        self.catch_round(window);
        while let Some(led) = self.beat.news.pop() {
            window.tell("led", led);
        }
        if let Some(beat) = self.beat.told() {
            window.tell("beat", beat);
        }
        while let Some(what) = self.wires.heard.pop() {
            match what {
                Heard::Live { at, event } => self.heard(at, event, window),
                Heard::Turned { at, event, chosen } => self.heard_as(event, window, |recorder| {
                    recorder.turned_from(chosen, at, event)
                }),
                Heard::Again { at, event } => self.heard_again(at, event, window),
                Heard::Key { note } => window.tell("key", note),
                Heard::Loop { part, note } => window.tell("loop", (part, note)),
                Heard::Step { step } => window.tell("step", step),
                Heard::Place { place } => window.tell("place", place),
                Heard::Waiting { place } => window.tell("waiting", place),
                Heard::Arrived { place } => self.arrived(place, window),
                Heard::Stopped { at } => {
                    if self.change(Order::Song, |recorder| recorder.let_go(Some(at))) {
                        window.tell("song", self.shown_song());
                    }
                }
                Heard::End => {
                    self.wires.want(false);
                    window.tell("end", ());
                    self.song_ended();
                }
                Heard::Ready { number } => self.next_is(number),
                Heard::SongWaits { on } => self.song_waits(on),
                Heard::Changed { number } => self.changed_to(number, window),
            }
        }
        self.tell_stopped(window);
        while let Some(control) = self.wires.controls.pop() {
            window.tell("control", Touch::now(control));
        }
        self.tell_jobs(window);
        self.tap_all(window);
        self.let_go_of_push(Instant::now());
        self.tell_show(window);
    }

    /// Keeps the window up to date from now on.
    pub fn follow(self, window: impl Window) {
        spawn(move || {
            for turn in (0..DRAW_EVERY).cycle() {
                self.pass_on(&window);
                if turn % TURN_EVERY == 0 {
                    self.turn_all(&window);
                }
                if turn == 0 {
                    self.tell_loudness(&window);
                    self.tell_sampling(&window);
                    let drawing: Vec<f32> =
                        std::iter::from_fn(|| self.wires.drawing.pop()).collect();
                    window.tell("drawing", drawing);
                }
                sleep(LISTEN_EVERY);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::super::pretend::window::told_after;
    use super::*;
    use deck_panel::{Button, Control};
    use serde_json::json;

    #[test]
    fn the_loop_and_the_buttons_reach_the_window() {
        let app = App::quiet();
        let _ = app.wires.controls.push(Control::Press(Button::Undo).into());
        let told = told_after(
            &app,
            [Heard::Step { step: -3 }, Heard::Loop { part: 1, note: 33 }],
        );
        let wanted = [
            ("step".to_owned(), json!(-3)),
            ("loop".to_owned(), json!([1, 33])),
            (
                "control".to_owned(),
                json!({ "kind": "press", "button": "undo" }),
            ),
        ];
        assert_eq!(told, wanted);
    }
}
