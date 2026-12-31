//! Taps the speed of a song, and pushes it a little while something is held.

use super::news::Window;
use super::{App, locked};
use crate::shown::Tapped;
use deck_core::{Change, Order};
use std::time::{Duration, Instant};

/// The window says again and again that it still pushes. When it hangs, the song goes as it did before.
const FORGOTTEN: Duration = Duration::from_secs(2);

impl App {
    /// One tap, at this second of any clock. It counts a moment later, with those of the MIDI devices.
    pub fn tap(&self, at: f64) {
        locked(&self.tapped).push(at);
    }

    /// After enough taps the song has their speed.
    fn count_tap(&self, at: f64, window: &impl Window) {
        let taps = {
            let mut taps = locked(&self.taps);
            *taps = taps.tapped(at);
            *taps
        };
        let (count, tempo) = (taps.count(), taps.tempo());
        if let Some(tempo) = tempo
            && let Ok(song) = self.edit(Change::Tempo { tempo })
        {
            window.tell("song", song);
        }
        window.tell("tapped", Tapped { count, tempo });
    }

    /// Goes a little faster or slower, from 1 to -1, until this comes again with 0.
    pub fn push(&self, how: f32) {
        let is_pushing = how.abs() > 0.0;
        *locked(&self.pushed) = is_pushing.then(Instant::now);
        self.wires.order(Order::Push(how));
    }

    pub(super) fn let_go_of_push(&self, now: Instant) {
        let mut pushed = locked(&self.pushed);
        if pushed.is_some_and(|last| now.duration_since(last) > FORGOTTEN) {
            *pushed = None;
            self.wires.order(Order::Push(0.0));
        }
    }

    /// What was tapped on the screen and on MIDI devices.
    pub(super) fn tap_all(&self, window: &impl Window) {
        let on_screen = std::mem::take(&mut *locked(&self.tapped));
        let on_devices = locked(&self.jobs).taps();
        for at in on_screen.into_iter().chain(on_devices) {
            self.count_tap(at, window);
        }
    }
}
