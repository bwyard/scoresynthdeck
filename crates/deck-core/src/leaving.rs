//! Which song comes after this one, and when.

use crate::deck::{Heard, Order};
use crate::player::Player;
use crate::song::Song;
use std::sync::Arc;

#[derive(Debug, Default)]
pub(crate) struct Leaving {
    /// The next song, and the number that whoever sent it knows it by.
    ready: Option<(u64, Arc<Song>)>,
    /// It begins by itself where this one ends.
    at_end: bool,
    /// It begins at the next bar.
    now: bool,
    told: bool,
    /// The song that began, until whoever sends the orders knows of it. What they say of a song until then is
    /// about the old one.
    unsettled: Option<u64>,
}

impl Leaving {
    /// Takes what is only about this, and gives everything else back. What is about the old song is left out.
    pub fn follow(&mut self, order: Order, heard: &mut impl FnMut(Heard)) -> Option<Order> {
        match order {
            Order::Ready(ready) => {
                let number = ready.as_ref().map(|(number, _)| *number);
                self.ready = ready;
                heard(Heard::Ready { number });
            }
            Order::AtEnd(on) => self.at_end = on,
            Order::NextSong(on) => self.now = on,
            Order::Settled(number) => {
                self.unsettled = self.unsettled.filter(|it| *it != number);
            }
            other if self.unsettled.is_some() && is_about_a_song(&other) => {}
            other => {
                // As a part that waits, it is forgotten when the song is stopped.
                self.now &= !matches!(other, Order::Stop | Order::Open(_));
                return Some(other);
            }
        }
        None
    }

    /// How many blocks this song still has, when they are fewer than `most`.
    pub fn blocks_left(&self, player: &Player, most: usize) -> Option<usize> {
        self.ready.as_ref()?;
        let Some(bar) = player.next_bar() else {
            return self.now.then_some(0);
        };
        let bar = self.now.then_some(bar);
        let end = self.at_end.then(|| player.end_of_song()).flatten();
        player.blocks_before(bar.into_iter().chain(end).min()?, most)
    }

    /// Gives the next song, which begins now.
    pub fn take(&mut self, heard: &mut impl FnMut(Heard)) -> Option<Arc<Song>> {
        let (number, song) = self.ready.take()?;
        self.now = false;
        self.unsettled = Some(number);
        heard(Heard::Changed { number });
        Some(song)
    }

    /// Says whether the next song waits for a bar, when that is new.
    pub fn tell(&mut self, heard: &mut impl FnMut(Heard)) {
        if self.told != self.now {
            self.told = self.now;
            heard(Heard::SongWaits { on: self.now });
        }
    }
}

fn is_about_a_song(order: &Order) -> bool {
    match order {
        Order::Song(_)
        | Order::Closed(_)
        | Order::Ahead(_)
        | Order::Open(_)
        | Order::RunFrom { .. }
        | Order::Around { .. }
        | Order::Next(_)
        | Order::Only(_) => true,
        Order::Play(event) | Order::PlayOnce(event) => event.is_setting(),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pull::Ahead;

    #[test]
    fn a_note_played_ahead_of_the_old_song_is_not_left_out_of_the_new_one() {
        let ahead = || {
            Order::Ahead(Ahead {
                part: 0,
                note: 60,
                at: 240,
            })
        };
        let mut leaving = Leaving::default();
        let song = Arc::new(Song::default());
        leaving.follow(Order::Ready(Some((7, song))), &mut |_| {});
        assert!(leaving.follow(ahead(), &mut |_| {}).is_some());
        leaving.take(&mut |_| {});
        assert!(leaving.follow(ahead(), &mut |_| {}).is_none());
        leaving.follow(Order::Settled(7), &mut |_| {});
        assert!(leaving.follow(ahead(), &mut |_| {}).is_some());
    }
}
