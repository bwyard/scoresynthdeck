//! A show: the songs of a list, one after the other. While one plays, the next one is read on a thread of its own and
//! lies ready in the memory, so nothing has to be waited for when it begins. Every song is played live, so none of
//! them is changed.

mod changes;
mod next_song;

use super::news::Window;
use super::{App, locked};
use crate::shown::{Dressed, Show, ShowSong};
use deck_core::{Order, Song};
use deck_files::disk::Place;
use deck_files::shows::{self, List, MOST, Wrong};
use next_song::{Gone, Sent};
use std::collections::BTreeMap;

type Answer<T> = Result<T, String>;

/// Why another song can't be opened, or the list not be changed.
pub const SHOW: &str = "a show is on. End it first in Settings, Songs for a show";
const NO_SHOW: &str = "there is no show now";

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
}

#[cfg(test)]
mod tests;
