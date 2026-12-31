use super::{App, locked};
use deck_core::{NoteChange, Order, Solo, Song};
use std::time::Instant;

impl App {
    /// Whoever wants to try something asks for this first, and then takes as long as it needs.
    pub fn ticket(&self) -> u64 {
        locked(&self.keeper).ticket()
    }

    /// Plays something else round and round, and leaves the song as it is. Says whether it plays, because
    /// something else may have been done since the ticket.
    pub fn try_out(&self, ticket: u64, other: Song) -> bool {
        let mut keeper = locked(&self.keeper);
        let Some(other) = keeper.try_out(ticket, other) else {
            return false;
        };
        self.wires.order(Order::Song(other));
        self.wires.order(Order::Run {
            count_in: false,
            whole: false,
        });
        true
    }

    /// Goes back to the song when something else was tried. It stands still then.
    pub fn end_trying(&self) {
        let mut keeper = locked(&self.keeper);
        if let Some(song) = keeper.end_trying() {
            self.wires.order(Order::Stop);
            self.wires.order(Order::Song(song));
        }
    }

    /// Begins or ends the song, and not what was only tried.
    ///
    /// While the deck follows another device that plays, it begins with the next bar of that.
    pub fn conduct(&self, order: Order) {
        self.conduct_at(order, Instant::now());
    }

    pub(super) fn conduct_at(&self, order: Order, now: Instant) {
        self.end_trying();
        if let Some(order) = self.wait_for_the_beat(order, now) {
            self.wires.order(order);
        }
    }

    /// Lets only this be heard of the song, or everything again. It changes nothing that is saved.
    pub fn solo(&self, solo: Option<Solo>) {
        self.end_trying();
        let mut keeper = locked(&self.keeper);
        if let Some(song) = keeper.solo(solo) {
            self.wires.order(Order::Song(song));
        }
    }

    /// Lets the note that this change is about be heard once, as it is now. It changes nothing.
    pub fn hear(&self, how: NoteChange) {
        let heard = self.look(|recorder| {
            let song = recorder.as_it_plays();
            let note = song.changed_note(how)?;
            Some((note, song.route_of_note(how)))
        });
        if let Some((note, route)) = heard {
            self.wires.order(Order::Hear(note, route));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use deck_core::Change;

    #[test]
    fn a_note_that_is_only_heard_stays_as_it_is() {
        let app = App::quiet();
        let (part, step) = (1, 15);
        let how = |note| NoteChange::Step { part, step, note };
        let shown = app.edit(Change::Note { how: how(33) }).unwrap();
        std::iter::from_fn(|| app.wires.orders.pop()).for_each(drop);
        app.hear(how(90));
        assert!(matches!(app.wires.orders.pop(), Some(Order::Hear(note, _)) if note.note == 33));
        app.hear(NoteChange::Step {
            part,
            step: 16,
            note: 33,
        });
        assert!(app.wires.orders.pop().is_none());
        assert_eq!(app.shown_song(), shown);
    }
}
