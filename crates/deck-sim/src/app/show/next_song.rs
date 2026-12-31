use super::{Answer, NO_SHOW, Running, Showing};
use crate::app::saving::InFile;
use crate::app::{App, locked};
use deck_core::{Order, Song, Wave};
use deck_files::OpenedSong;
use deck_files::shows::Wrong;
use std::collections::BTreeSet;
use std::sync::{Arc, Weak};
use std::thread::{sleep, spawn};
use std::time::{Duration, Instant};

pub(super) const LAST: &str = "this is the last song of the show";

/// The old song rings out for less than this, and then its memory is free.
const LONGEST_WAIT: Duration = Duration::from_secs(25);

const LOOK_EVERY: Duration = Duration::from_millis(50);

/// A song that the sound thread may have as its next one.
pub(super) struct Sent {
    pub(super) number: u64,
    pub(super) at: usize,
    pub(super) turn: u64,
    pub(super) song: Arc<Song>,
    /// What is not heard of it.
    pub(super) silent: Option<String>,
    pub(super) in_file: Option<InFile>,
}

/// The sound of a song that is over. It is in the memory until nobody has it any more.
#[derive(Default)]
pub(super) struct Gone {
    waves: Vec<Weak<Wave>>,
    takes: Vec<Weak<[f32]>>,
}

impl Gone {
    /// Of what the old song has and the new one has not.
    pub(super) fn of(old: &Song, new: &Song) -> Self {
        let samples: BTreeSet<u64> = new.samples.iter().map(|sample| sample.id).collect();
        let takes = old.takes().map(|take| Arc::downgrade(&take.sound));
        let gone = old.samples.iter().filter(|it| !samples.contains(&it.id));
        Self {
            waves: gone.map(|sample| Arc::downgrade(&sample.wave)).collect(),
            takes: takes.collect(),
        }
    }

    fn is_free(&self) -> bool {
        self.waves.iter().all(|wave| wave.strong_count() == 0)
            && self.takes.iter().all(|take| take.strong_count() == 0)
    }
}

impl App {
    /// Lets this song of the list be the next one.
    pub fn show_next(&self, at: usize) -> Answer<()> {
        let mut show = locked(&self.show);
        if show.on.is_none() {
            return Err(NO_SHOW.into());
        }
        if at >= show.names().len() {
            return Err("it is not in the list".into());
        }
        self.prepare(&mut show, at);
        Ok(())
    }

    /// Reads a song on another thread. The one that was ready before is not the next one any more.
    pub(super) fn prepare(&self, show: &mut Showing, at: usize) {
        let is_there = at < show.names().len();
        let turn = show.number();
        let Some(on) = &mut show.on else {
            return;
        };
        on.turn = turn;
        on.next = is_there.then_some(at);
        show.is_new = true;
        self.wires.order(Order::Ready(None));
        if is_there {
            let app = self.clone();
            spawn(move || app.read_next(turn, at));
        }
    }

    /// Does something for the show, as long as nothing else was wanted since.
    pub(super) fn for_turn<T>(&self, turn: u64, act: impl FnOnce(&mut Showing) -> T) -> Option<T> {
        let mut show = locked(&self.show);
        let is_it = show.on.as_ref().is_some_and(|on| on.turn == turn);
        is_it.then(|| act(&mut show))
    }

    pub(super) fn read_next(&self, turn: u64, from: usize) {
        self.wait_for_room(turn);
        let Ok(folder) = self.folder() else {
            return;
        };
        for at in from.. {
            let name = self.for_turn(turn, |show| {
                let name = show.names().get(at).cloned();
                show.is_new = true;
                if let Some(on) = &mut show.on {
                    on.next = name.is_some().then_some(at);
                }
                name
            });
            let Some(name) = name.flatten() else {
                return;
            };
            let known = self.look(|recorder| recorder.song().samples.clone());
            match deck_files::open_for_show(folder.into(), &name, &known) {
                Ok(opened) => {
                    self.send_next(turn, at, opened);
                    return;
                }
                Err(problem) => {
                    let why = problem.to_string();
                    self.for_turn(turn, |show| {
                        show.skipped.push((name.clone(), why.clone()));
                        show.wrong.insert(name, Wrong { is_out: true, why });
                    });
                }
            }
        }
    }

    /// Never more than two songs are in the memory: the one that plays, and the next one.
    pub(super) fn wait_for_room(&self, turn: u64) {
        let since = Instant::now();
        while since.elapsed() < LONGEST_WAIT && self.problem().is_none() {
            let is_free = self.for_turn(turn, |show| {
                show.on.as_ref().is_none_or(|on| {
                    locked(&self.keeper).sweep();
                    on.sent.is_empty() && on.gone.is_free()
                })
            });
            if is_free.unwrap_or(true) {
                return;
            }
            sleep(LOOK_EVERY);
        }
    }

    pub(super) fn send_next(&self, turn: u64, at: usize, opened: OpenedSong) {
        let in_file = self.in_file(&opened);
        self.for_turn(turn, |show| {
            let sent = Sent {
                number: show.number(),
                at,
                turn,
                song: Arc::new(opened.song),
                silent: opened.news,
                in_file,
            };
            show.is_new = true;
            if let Some(on) = &mut show.on {
                self.order_next(on, &sent);
                on.sent.push(sent);
            }
        });
    }

    pub(super) fn order_next(&self, on: &Running, sent: &Sent) {
        let song = locked(&self.keeper).lend_this(Arc::clone(&sent.song));
        if on.is_waiting && self.wires.position().is_none() {
            // It begins as soon as it is there.
            self.wires.want(true);
        }
        self.wires.order(Order::Ready(Some((sent.number, song))));
    }

    /// A new speaker knows only the song that is open.
    pub(in crate::app) fn show_again(&self) {
        let mut show = locked(&self.show);
        let number = show.number();
        let Some(on) = &mut show.on else {
            return;
        };
        (on.is_waiting, on.goes_on) = (false, false);
        let last = on.sent.pop();
        on.sent.clear();
        if let Some(sent) = last {
            let sent = Sent { number, ..sent };
            self.order_next(on, &sent);
            on.sent.push(sent);
        }
        show.is_new = true;
    }

    /// The sound thread has this one as its next song now, so it has let go of those from before.
    pub(in crate::app) fn next_is(&self, number: Option<u64>) {
        let mut show = locked(&self.show);
        let Some(on) = &mut show.on else {
            return;
        };
        let last = on.arrived;
        on.sent.retain(|sent| match number {
            Some(number) => sent.number >= number,
            None => sent.number > last,
        });
        on.arrived = number.unwrap_or(last);
    }

    pub(in crate::app) fn song_waits(&self, is_waiting: bool) {
        let mut show = locked(&self.show);
        show.is_new = true;
        if let Some(on) = &mut show.on {
            on.is_waiting = is_waiting;
        }
    }

    /// Lets the next song begin at the next bar, or takes that back. When nothing plays it begins at once.
    pub fn next_song(&self, begins: bool) -> Answer<()> {
        if begins {
            self.check_recording()?;
        }
        self.end_trying();
        let show = locked(&self.show);
        let on = show.on.as_ref().ok_or(NO_SHOW)?;
        if begins {
            on.next.ok_or(LAST)?;
            if !on.sent.is_empty() && self.wires.position().is_none() {
                self.wires.want(true);
            }
        }
        self.wires.order(Order::NextSong(begins));
        Ok(())
    }

    /// Before a recording begins: no other part and no other song takes its place.
    pub fn stay_here(&self) -> Answer<()> {
        self.wires.order(Order::NextSong(false));
        self.go_on_at(None)
    }

    /// The song was over before the next one was read. That begins as soon as it is there.
    pub(in crate::app) fn song_ended(&self) {
        let is_next = {
            let show = locked(&self.show);
            show.goes_on() && show.on.as_ref().is_some_and(|on| on.next.is_some())
        };
        if is_next {
            let _ = self.next_song(true);
        }
    }
}
