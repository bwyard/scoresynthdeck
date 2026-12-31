//! A show: the songs of a list, one after the other. While one plays, the next one is read on a thread of its own and
//! lies ready in the memory, so nothing has to be waited for when it begins. Every song is played live, so none of
//! them is changed.

use super::news::Window;
use super::saving::{InFile, Kept};
use super::{App, locked};
use crate::shown::{Dressed, Show, ShowSong};
use deck_core::{Layer, Order, Sample, Song, Take, Wave};
use deck_files::OpenedSong;
use deck_files::disk::Place;
use deck_files::shows::{self, List, MOST, Wrong};
use deck_recorder::Keeper;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Weak};
use std::thread::{sleep, spawn};
use std::time::{Duration, Instant};

type Answer<T> = Result<T, String>;

/// Why another song can't be opened, or the list not be changed.
pub const SHOW: &str = "a show is on. End it first in Settings, Songs for a show";
const NO_SHOW: &str = "there is no show now";
const LAST: &str = "this is the last song of the show";
/// The old song rings out for less than this, and then its memory is free.
const LONGEST_WAIT: Duration = Duration::from_secs(25);
const LOOK_EVERY: Duration = Duration::from_millis(50);

/// A song that the sound thread may have as its next one.
struct Sent {
    number: u64,
    at: usize,
    turn: u64,
    song: Arc<Song>,
    /// What is not heard of it.
    silent: Option<String>,
    in_file: Option<InFile>,
}

/// The sound of a song that is over. It is in the memory until nobody has it any more.
#[derive(Default)]
struct Gone {
    waves: Vec<Weak<Wave>>,
    takes: Vec<Weak<[f32]>>,
}

impl Gone {
    /// Of what the old song has and the new one has not.
    fn of(old: &Song, new: &Song) -> Self {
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

/// How far the show is.
#[derive(Default)]
struct Running {
    at: usize,
    /// The song that comes next. After the last one there is none.
    next: Option<usize>,
    /// Goes up whenever another one is to be next. What was read for an older turn is not used.
    turn: u64,
    sent: Vec<Sent>,
    /// The last one of them that has arrived at the sound thread.
    arrived: u64,
    is_waiting: bool,
    goes_on: bool,
    /// Songs that were changed, with the saved ones that they were. They are offered at the end.
    changed: Vec<(Option<String>, Song)>,
    gone: Gone,
}

#[derive(Default)]
pub(super) struct Showing {
    /// Nothing until it was read.
    list: Option<List>,
    problem: Option<String>,
    wrong: BTreeMap<String, Wrong>,
    on: Option<Running>,
    count: u64,
    /// Whether the window has to be told again.
    is_new: bool,
    /// The songs that were left out, and why, until the window knows.
    skipped: Vec<(String, String)>,
}

impl Showing {
    fn names(&self) -> &[String] {
        self.list.as_ref().map_or(&[], |list| &list.songs)
    }

    fn goes_on(&self) -> bool {
        self.list.as_ref().is_some_and(|list| list.by_itself)
    }

    fn number(&mut self) -> u64 {
        self.count += 1;
        self.count
    }

    fn shown(&self) -> Show {
        let songs = self.names().iter().map(|name| {
            let wrong = self.wrong.get(name);
            ShowSong {
                name: name.clone(),
                wrong: wrong.map(|wrong| wrong.why.clone()),
                is_out: wrong.is_some_and(|wrong| wrong.is_out),
            }
        });
        let on = self.on.as_ref();
        let next = on.and_then(|on| on.next);
        Show {
            songs: songs.collect(),
            by_itself: self.goes_on(),
            at: on.map(|on| on.at),
            next,
            is_ready: on.is_some_and(|on| on.sent.iter().any(|sent| Some(sent.at) == next)),
            is_waiting: on.is_some_and(|on| on.is_waiting),
            problem: self.problem.clone(),
        }
    }
}

/// A changed song without the sound that is in files already, because it is in the memory for the whole show.
fn only_notes(mut song: Song, before: &Song) -> Song {
    let known: BTreeSet<u64> = before.takes().map(|take| take.id).collect();
    song.samples = (song.samples.into_iter())
        .map(|sample| Sample {
            wave: Arc::default(),
            ..sample
        })
        .collect();
    song.with_all_layers(|layer| {
        let take = layer.take.map(|take| Take {
            sound: if known.contains(&take.id) {
                Arc::default()
            } else {
                take.sound
            },
            ..take
        });
        Layer { take, ..layer }
    })
}

/// The song as it is now, when it is not as it was before.
fn changed_live(keeper: &Keeper) -> Option<Song> {
    let before = keeper.before_live().filter(|_| keeper.has_live_changes())?;
    Some(only_notes(keeper.recorder().to_save(), &before.to_save()))
}

impl App {
    fn read_show(&self, show: &mut Showing) -> Answer<()> {
        if show.list.is_none() {
            let (list, problem) = shows::read(self.folder()?.into());
            show.list = Some(list);
            show.problem = problem;
        }
        Ok(())
    }

    /// The list, with what is wrong in it. That is looked up again unless a show is on.
    pub fn show(&self) -> Answer<Show> {
        let place = Place::from(self.folder()?);
        self.show_with(|songs| shows::wrong_in(place, songs))
    }

    /// Looking can take long. Nobody else has to wait for it, least of all what follows the deck.
    fn show_with(&self, look: impl FnOnce(&[String]) -> BTreeMap<String, Wrong>) -> Answer<Show> {
        let songs = {
            let mut show = locked(&self.show);
            self.read_show(&mut show)?;
            if show.on.is_some() {
                return Ok(show.shown());
            }
            show.names().to_vec()
        };
        let wrong = look(&songs);
        let mut show = locked(&self.show);
        // Whoever changed the list meanwhile looked again.
        if show.on.is_none() && show.names() == songs {
            show.wrong = wrong;
        }
        Ok(show.shown())
    }

    /// Changes which songs are in the show, and whether they go on by themselves.
    pub fn arrange_show(&self, list: List) -> Answer<Show> {
        {
            let mut show = locked(&self.show);
            self.read_show(&mut show)?;
            if show.names() != list.songs {
                self.check_lock()?;
                if show.on.is_some() {
                    return Err(SHOW.into());
                }
            }
            if list.songs.len() > MOST {
                return Err(format!("a show has at most {MOST} songs"));
            }
            shows::write(self.folder()?.into(), &list).map_err(|error| error.to_string())?;
            show.list = Some(list);
            show.problem = None;
        }
        self.show()
    }

    pub fn check_no_show(&self) -> Answer<()> {
        if locked(&self.show).on.is_some() {
            return Err(SHOW.into());
        }
        Ok(())
    }

    /// Opens this song of the list, or the first one after it that can be opened. From now on all is live, and the
    /// next one is made ready.
    pub fn begin_show(&self, from: usize) -> Answer<()> {
        self.check_leaving()?;
        self.check_recording()?;
        let place = Place::from(self.folder()?);
        self.show()?;
        let songs = locked(&self.show).names().to_vec();
        let can_open = |name: &String| deck_files::look_at_song(place, name).is_ok();
        let (at, name) = (songs.iter().enumerate().skip(from))
            .find(|(_, name)| can_open(name))
            .ok_or("there is no song in the list that can be opened")?;
        self.open_in(place, name)?;
        self.begin_live_in(place)?;
        let mut show = locked(&self.show);
        show.on = Some(Running {
            at,
            ..Running::default()
        });
        self.prepare(&mut show, at + 1);
        Ok(())
    }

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
    fn prepare(&self, show: &mut Showing, at: usize) {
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
    fn for_turn<T>(&self, turn: u64, act: impl FnOnce(&mut Showing) -> T) -> Option<T> {
        let mut show = locked(&self.show);
        let is_it = show.on.as_ref().is_some_and(|on| on.turn == turn);
        is_it.then(|| act(&mut show))
    }

    fn read_next(&self, turn: u64, from: usize) {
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
    fn wait_for_room(&self, turn: u64) {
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

    fn send_next(&self, turn: u64, at: usize, opened: OpenedSong) {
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

    fn order_next(&self, on: &Running, sent: &Sent) {
        let song = locked(&self.keeper).lend_this(Arc::clone(&sent.song));
        if on.is_waiting && self.wires.position().is_none() {
            // It begins as soon as it is there.
            self.wires.want(true);
        }
        self.wires.order(Order::Ready(Some((sent.number, song))));
    }

    /// A new speaker knows only the song that is open.
    pub(super) fn show_again(&self) {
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
    pub(super) fn next_is(&self, number: Option<u64>) {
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

    pub(super) fn song_waits(&self, is_waiting: bool) {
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
    pub(super) fn song_ended(&self) {
        let is_next = {
            let show = locked(&self.show);
            show.goes_on() && show.on.as_ref().is_some_and(|on| on.next.is_some())
        };
        if is_next {
            let _ = self.next_song(true);
        }
    }

    /// The next song has begun. The one before is as it was saved again, and what was changed in it is kept for the
    /// end of the show.
    pub(super) fn changed_to(&self, number: u64, window: &impl Window) {
        let mut kept = locked(&self.kept);
        let mut show = locked(&self.show);
        let mut keeper = locked(&self.keeper);
        self.wires.order(Order::Settled(number));
        let begun = show.on.as_mut().and_then(|on| {
            let place = on.sent.iter().position(|sent| sent.number == number)?;
            let sent = on.sent.swap_remove(place);
            on.sent.retain(|other| other.number > number);
            Some((on, sent))
        });
        let Some((on, sent)) = begun else {
            // The show was ended in this moment, so it goes on with the song that is open, from its beginning.
            let song = keeper.lend_as_now();
            let whole = song.is_arranged();
            let is_playing = self.wires.position().is_some();
            self.wires.order(Order::Open(song));
            if is_playing {
                let count_in = false;
                self.wires.order(Order::Run { count_in, whole });
            }
            return;
        };
        let changed = changed_live(&keeper);
        on.changed
            .extend(changed.map(|song| (kept.name.clone(), song)));
        on.at = sent.at;
        on.is_waiting = false;
        on.gone = Gone::of(keeper.recorder().song(), &sent.song);
        let is_last_wish = on.turn == sent.turn;
        keeper.go_on_live(Song::clone(&sent.song));
        // Nothing is written down while somebody plays live.
        *kept = Kept {
            song: Some(keeper.to_keep(None)),
            name: show.names().get(sent.at).cloned(),
            in_file: sent.in_file,
            is_in_the_way: kept.is_in_the_way,
            ..Kept::default()
        };
        drop(keeper);
        locked(&self.trouble).recording = sent.silent;
        show.is_new = true;
        if is_last_wish {
            self.prepare(&mut show, sent.at + 1);
        }
        window.tell("changed", &kept.name);
    }

    /// Says how far the show is. While somebody records, no song goes on by itself.
    pub(super) fn tell_show(&self, window: &impl Window) {
        let is_free = self.check_recording().is_ok();
        let (shown, skipped) = {
            let mut show = locked(&self.show);
            let goes_on = show.goes_on() && is_free;
            if let Some(on) = &mut show.on {
                let goes_on = goes_on && on.next.is_some();
                if on.goes_on != goes_on {
                    on.goes_on = goes_on;
                    self.wires.order(Order::AtEnd(goes_on));
                }
            }
            let is_new = std::mem::take(&mut show.is_new);
            let skipped = std::mem::take(&mut show.skipped);
            (is_new.then(|| show.shown()), skipped)
        };
        if let Some(shown) = shown {
            window.tell("show", shown);
        }
        for one in skipped {
            window.tell("skipped", one);
        }
    }

    /// Ends the show and playing live. The song that is open goes on as it was saved. What was changed is put in the
    /// list as new songs when somebody wants that.
    pub fn end_show(&self, keeps: bool, window: &impl Window) -> Answer<Dressed> {
        self.check_lock()?;
        self.check_recording()?;
        let place = Place::from(self.folder()?);
        if locked(&self.show).on.is_none() {
            return Err(NO_SHOW.into());
        }
        let mut missing = None;
        if keeps {
            let before = self.keep_show_changes(place);
            let before = before.map_err(|error| error.to_string())?;
            let last = self.keep_live_changes(place);
            let last = last.map_err(|error| error.to_string())?;
            missing = deck_files::joined([before, last]);
        }
        {
            let mut show = locked(&self.show);
            show.on = None;
            show.is_new = true;
            self.wires.order(Order::Ready(None));
            self.wires.order(Order::AtEnd(false));
            self.wires.order(Order::NextSong(false));
        }
        let dressed = self.end_live_in(place, false, window)?;
        self.say(missing);
        self.keep_samples(place);
        Ok(dressed)
    }

    /// The song of a show has its samples only in its own file. What is kept from it looks for them beside the songs.
    pub fn keep_samples(&self, place: Place) {
        let name = locked(&self.kept).name.clone();
        if let Some(name) = name {
            deck_files::keep_samples(place, &name, &self.look(super::Recorder::to_save));
        }
    }

    /// Puts every song that was changed in the show in the list, beside the saved one. Gives what their files lack.
    pub fn keep_show_changes(&self, place: Place) -> deck_files::Result<Option<String>> {
        let mut show = locked(&self.show);
        let Some(on) = &mut show.on else {
            return Ok(None);
        };
        let mut missing = Vec::new();
        while let Some((from, song)) = on.changed.last() {
            missing.push(deck_files::save_beside(place, from.as_deref(), song)?.missing);
            on.changed.pop();
        }
        Ok(deck_files::joined(missing))
    }

    /// How many songs of the show are not as they were saved, with the one that is open.
    pub fn changed_in_show(&self) -> usize {
        let show = locked(&self.show);
        let before = show.on.as_ref().map_or(0, |on| on.changed.len());
        before + usize::from(locked(&self.keeper).has_live_changes())
    }
}

#[cfg(test)]
#[path = "show_tests.rs"]
mod tests;
