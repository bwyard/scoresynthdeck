use super::news::Window;
use super::{App, locked};
use crate::audio::{Begin, Wires};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::spawn;
use std::time::Instant;

/// What is said when the sound stops by itself.
pub(super) const LOST: &str = "the sound stopped. Choose a speaker in Settings";

/// Asks the sound thread to go on with another speaker.
pub(super) struct Wanted {
    begin: Begin,
    tell: Sender<Result<(), String>>,
}

impl App {
    /// Without the speaker of the last time, there is still sound from the usual one.
    pub(super) fn first_sound(&self) {
        *locked(&self.problem) = self.find_sound(&mut locked(&self.speaker)).err();
    }

    /// Goes on by itself when a speaker is there again, or for the first time.
    pub(super) fn look_for_sound(&self) {
        let mut speaker = locked(&self.speaker);
        if self.problem().is_some() && self.find_sound(&mut speaker).is_ok() {
            *locked(&self.problem) = None;
            self.is_back.store(true, Ordering::Relaxed);
        }
    }

    /// Takes the speaker that somebody chose, or the one that worked last. It never goes to one that nobody
    /// heard before: not everybody wants to be heard when the headphones are pulled out.
    fn find_sound(&self, last: &mut Option<String>) -> Result<(), String> {
        let chosen = locked(&self.chosen).speaker.clone();
        let sound = self.sound_from(chosen.clone());
        if sound.is_err() && *last != chosen {
            return self.sound_from(last.clone());
        }
        sound.map(|()| *last = chosen)
    }

    pub(super) fn sound_from(&self, speaker: Option<String>) -> Result<(), String> {
        let (tell, told) = channel();
        let song = {
            // No other song can come in between. A speaker that begins has the song, and nothing that was tried.
            let mut keeper = locked(&self.keeper);
            self.wires.forget_orders();
            keeper.end_trying();
            keeper.lend_as_now()
        };
        let volume = self.volume();
        let begin = Begin {
            speaker,
            song,
            volume,
        };
        let wanted = Wanted { begin, tell };
        self.sound.send(wanted).map_err(|error| error.to_string())?;
        told.recv().unwrap_or_else(|error| Err(error.to_string()))?;
        self.show_again();
        Ok(())
    }

    pub fn problem(&self) -> Option<String> {
        locked(&self.problem).clone()
    }

    /// Goes on with another speaker. The song stops. When it doesn't work, the old one is used again.
    pub fn use_speaker(&self, speaker: Option<String>) -> Result<(), String> {
        let mut last = locked(&self.speaker);
        if let Err(problem) = self.sound_from(speaker.clone()) {
            *locked(&self.problem) = self.find_sound(&mut last).err();
            return Err(problem);
        }
        last.clone_from(&speaker);
        *locked(&self.problem) = None;
        self.remember_gear(|chosen| chosen.speaker = speaker);
        Ok(())
    }

    /// Says that there is no sound any more, or that it is back. Each once.
    pub(super) fn tell_lost(&self, window: &impl Window) {
        if self.is_back.swap(false, Ordering::Relaxed) {
            window.tell("lost", None::<&str>);
        }
        let pulse = &self.wires.pulse;
        let (complaint, is_lost) = {
            let (nurse, _) = &mut *locked(&self.nurse);
            let now = Instant::now();
            (nurse.complaint(pulse, now), nurse.is_lost(pulse, now))
        };
        if let Some(complaint) = complaint {
            eprintln!("sound: {complaint}");
        }
        if is_lost {
            self.wires.stopped();
            // That is part of the news.
            self.wires.want(false);
            *locked(&self.problem) = Some(LOST.to_owned());
            window.tell("lost", LOST);
        }
    }

    /// Says that nothing plays, though the window began something. It only remembers what was pressed.
    pub(super) fn tell_stopped(&self, window: &impl Window) {
        let problem = self.problem();
        let has_stopped = {
            let (_, watch) = &mut *locked(&self.nurse);
            watch.has_stopped(&self.wires, problem.is_some())
        };
        if has_stopped {
            window.tell("stopped", problem);
        }
    }
}

/// Keeps the sound on a thread of its own, because not every system lets it move.
pub(super) fn keep_sound<S>(
    wires: Arc<Wires>,
    asked: Receiver<Wanted>,
    start: impl Fn(&Arc<Wires>, Begin) -> Result<S, String> + Send + 'static,
) {
    spawn(move || {
        let mut playing: Option<S> = None;
        for Wanted { begin, tell } in asked {
            // Two at once would both take what is played.
            drop(playing.take());
            wires.stopped();
            wires.pulse.begin();
            let _ = tell.send(start(&wires, begin).map(|stream| {
                playing = Some(stream);
            }));
        }
    });
}

#[cfg(test)]
mod tests;
