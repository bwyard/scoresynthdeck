use super::news::Window;
use super::{App, locked};
use crate::shown::ShownSong;
use deck_core::{Change, Event, Order, Song};
use deck_recorder::Recorder;
use std::sync::Arc;

impl App {
    /// Takes the next step with the song, and says whether it changed. The sound thread gets it before
    /// the lock is let go, so songs arrive in the order they were made.
    pub(super) fn change(
        &self,
        order: fn(Arc<Song>) -> Order,
        step: impl FnOnce(Recorder) -> Recorder,
    ) -> bool {
        let mut keeper = locked(&self.keeper);
        let song = keeper.update(step);
        let is_new = song.is_some();
        if is_new && keeper.end_trying().is_some() {
            self.wires.order(Order::Stop);
        }
        song.into_iter()
            .map(order)
            .for_each(|order| self.wires.order(order));
        is_new
    }

    /// What was written ahead of the song is played by nobody twice. The sound thread has to know that first.
    pub fn with_ahead(&self, recorder: Recorder) -> Recorder {
        let ahead = recorder.ahead().iter().copied();
        ahead.for_each(|ahead| self.wires.order(Order::Ahead(ahead)));
        recorder
    }

    /// Takes the next step with the song, and gives what the window shows of it.
    pub fn step(
        &self,
        order: fn(Arc<Song>) -> Order,
        step: impl FnOnce(Recorder) -> Recorder,
    ) -> ShownSong {
        self.end_trying();
        self.change(order, step);
        self.shown_song()
    }

    /// Records what is played from now on. A robot begins again with the word that is chosen.
    pub fn begin_recording(&self) -> ShownSong {
        self.wires.order(Order::ChosenWords);
        self.step(Order::Song, Recorder::started)
    }

    /// Ends the recording. Nobody can play it a second time in the same way, so it is written down at once.
    pub fn finish(&self) -> ShownSong {
        let now = self.wires.position();
        let order = if self.look(Recorder::is_first_loop) {
            Order::Closed
        } else {
            Order::Song
        };
        let song = self.step(order, |recorder| self.with_ahead(recorder.finished(now)));
        self.keep_soon();
        song
    }

    /// Changes the song. One note that was added or changed is heard once.
    pub fn edit(&self, change: Change) -> Result<ShownSong, String> {
        self.check_change(change)?;
        self.end_trying();
        let before = self.look(|recorder| *recorder.parts());
        let back = self.look(|recorder| recorder.song().placed_anew(recorder.parts(), change));
        // The song may go on from another moment then, so what is held ends here.
        let now = matches!(change, Change::Bars { .. }).then(|| self.wires.position());
        let is_new = self.change(Order::Song, |recorder| match now {
            Some(now) => self.with_ahead(recorder.let_go(now)).edited(change),
            None => recorder.edited(change),
        });
        // It comes back with the moment of the song it was turned at.
        let turned = match change {
            Change::Effect { dial, value } => Some(Event::Effect { dial, value }),
            _ => None,
        };
        for event in back.into_iter().chain(turned) {
            self.wires.order(Order::Play(event));
        }
        // The deck plays the keys and pads with sounds of its own.
        for (part, (old, to)) in (0..).zip(before.into_iter().zip(self.look(|it| *it.parts()))) {
            if old != to {
                self.wires.order(Order::Play(Event::Part { part, to }));
            }
        }
        if is_new && let Change::Note { how } = change {
            self.hear(how);
        }
        Ok(self.shown_song())
    }

    pub(super) fn heard(&self, at: Option<i64>, event: Event, window: &impl Window) {
        self.heard_as(event, window, |recorder| recorder.heard(at, event));
    }

    pub(super) fn heard_as(
        &self,
        event: Event,
        window: &impl Window,
        heard: impl FnOnce(Recorder) -> Recorder,
    ) {
        if self.change(Order::Song, |recorder| self.with_ahead(heard(recorder))) {
            window.tell("song", self.shown_song());
        }
        if matches!(event, Event::Effect { .. }) {
            return;
        }
        window.tell("live", event);
        if event.is_setting() {
            window.tell("parts", self.look(|recorder| *recorder.parts()));
        }
    }

    /// Follows what a held key or pad plays by itself. For the window it stays down, and only blinks.
    pub(super) fn heard_again(&self, at: Option<i64>, event: Event, window: &impl Window) {
        let step = |recorder: Recorder| self.with_ahead(recorder.heard_again(at, event));
        if self.change(Order::Song, step) {
            window.tell("song", self.shown_song());
        }
        if let Event::NoteOn { part, note, .. } = event {
            window.tell("loop", (part, note));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::pretend::window::{names, orders, told_after};
    use super::*;
    use deck_core::{Heard, NoteChange, Output, Source, Speakers, StripDial};
    use serde_json::json;

    #[test]
    fn a_changed_song_goes_to_the_sound_and_the_window() {
        let app = App::quiet();
        let shown = app.step(Order::Song, |recorder| {
            recorder.edited(Change::Bars { bars: 4 })
        });
        assert_eq!(shown, app.shown_song());
        assert!(matches!(app.wires.orders.pop(), Some(Order::Song(song)) if song.bars == 4));
    }

    #[test]
    fn a_note_is_heard_when_it_is_added_or_changed_and_not_while_recording() {
        let app = App::quiet();
        let edit = |note| {
            let (part, step) = (1, 0);
            let how = NoteChange::Step { part, step, note };
            app.edit(Change::Note { how }).unwrap();
            std::iter::from_fn(|| app.wires.orders.pop())
                .filter_map(|order| match order {
                    Order::Hear(note, _) => Some(note.note),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(edit(33), [33]);
        assert_eq!(edit(34), [34]);
        assert_eq!(edit(34), [] as [u8; 0]);
        app.step(Order::Song, Recorder::started);
        assert_eq!(edit(35), [] as [u8; 0]);
    }

    #[test]
    fn a_note_that_was_played_by_hand_is_added_without_a_second_sound() {
        let app = App::quiet();
        app.edit(Change::NewLayer).unwrap();
        let how = NoteChange::Write {
            layer: 0,
            at: 0,
            length: 240,
            part: 0,
            note: 60,
            loudness: 0.4,
        };
        let shown = app.edit(Change::Note { how }).unwrap();
        assert_ne!(shown, App::quiet().shown_song());
        let mut orders = std::iter::from_fn(|| app.wires.orders.pop());
        assert!(orders.all(|order| matches!(order, Order::Song(_))));
    }

    #[test]
    fn undo_without_a_change_sends_nothing() {
        let app = App::quiet();
        app.step(Order::Song, Recorder::undone);
        assert!(app.wires.orders.is_empty());
    }

    #[test]
    fn another_side_in_groups_puts_a_pad_back_in_the_middle_for_the_deck_and_the_window() {
        let app = App::quiet();
        let place = |value| Event::Strip {
            part: 3,
            dial: StripDial::Place,
            value,
        };
        let live = |event| Heard::Live { at: None, event };
        told_after(&app, [live(place(0.9))]);
        let output = Output {
            speakers: Speakers::Left,
            ..Song::default().mix.beat
        };
        let left = Change::Output {
            source: Source::Beat,
            output,
        };
        app.edit(left).unwrap();
        let orders: Vec<_> = orders(&app);
        let [Order::Song(_), Order::Play(event)] = &orders[..] else {
            panic!("{orders:?}");
        };
        assert_eq!(*event, place(0.5));
        // The deck says what it did, as always, and that is what the window and the song get.
        let told = told_after(&app, [live(*event)]);
        assert!(told.iter().any(|(what, _)| what == "parts"));
        app.look(|recorder| assert_eq!(recorder.parts()[3], Song::default().parts[3]));
        app.edit(left).unwrap();
        assert!(app.wires.orders.is_empty());
    }

    #[test]
    fn a_note_played_while_recording_is_added_to_the_song() {
        let app = App::quiet();
        app.step(Order::Song, Recorder::started);
        let live = |at, event| Heard::Live {
            at: Some(at),
            event,
        };
        let (part, note) = (0, 60);
        let press = Event::NoteOn {
            part,
            note,
            velocity: 1.0,
        };
        let told = told_after(
            &app,
            [live(0, press), live(90, Event::NoteOff { part, note })],
        );
        assert_eq!(names(&told), ["live", "song", "live"]);
        assert!(matches!(app.wires.orders.pop(), Some(Order::Song(_))));
    }

    #[test]
    fn a_knob_stays_where_it_was_when_another_pad_is_hit() {
        let app = App::quiet();
        let live = |event| Heard::Live { at: None, event };
        let (part, knob, value) = (1, 0, 0.9);
        let kick = live(Event::Knob { part, knob, value });
        let bell = live(Event::NoteOn {
            part: 7,
            note: 72,
            velocity: 1.0,
        });
        told_after(&app, [kick, bell]);
        let kept = app.look(Recorder::to_save).parts;
        assert_eq!(kept[1].knobs[0].to_bits(), value.to_bits());
        assert_eq!(kept[7], deck_core::first_parts()[7]);
    }

    #[test]
    fn a_turned_knob_shows_its_new_place() {
        let event = Event::Volume {
            part: 2,
            value: 7.0,
        };
        let told = told_after(&App::quiet(), [Heard::Live { at: None, event }]);
        assert_eq!(names(&told), ["live", "parts"]);
        assert_eq!(told[1].1[2]["volume"], json!(1.0));
    }
}
