#![deny(
    clippy::disallowed_types,
    clippy::disallowed_methods,
    clippy::disallowed_macros
)]

use crossbeam_queue::ArrayQueue;
use deck_core::{Helper, SongHalf};
use std::hint::spin_loop;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{JoinHandle, park, spawn, yield_now};
use thread_priority::{ThreadPriority, set_current_thread_priority};

/// Tries this often before it lets others go first.
const SPINS: u32 = 2_000;

type Place = Arc<ArrayQueue<Box<SongHalf>>>;

/// Plays the song on another core.
pub struct SecondCore {
    todo: Place,
    done: Place,
    /// Nobody plays with it any more, so its thread ends.
    is_over: Arc<AtomicBool>,
    thread: JoinHandle<()>,
}

impl SecondCore {
    #[allow(clippy::disallowed_macros, reason = "it has not begun to play")]
    pub fn start() -> Self {
        // The sound card waits for this, so it goes before everything else. Without permission it still
        // works, but can crackle when the computer is busy.
        Self::after(|| {
            if let Err(error) = set_current_thread_priority(ThreadPriority::Max) {
                eprintln!("sound helper has no priority: {error:?}");
            }
        })
    }

    /// With something that its thread does before it begins.
    pub fn after(begin: impl FnOnce() + Send + 'static) -> Self {
        let (todo, done) = (
            Place::new(ArrayQueue::new(1)),
            Place::new(ArrayQueue::new(1)),
        );
        let is_over = Arc::<AtomicBool>::default();
        let (from, to, ends) = (Arc::clone(&todo), Arc::clone(&done), Arc::clone(&is_over));
        let worker = spawn(move || {
            begin();
            while !ends.load(Ordering::Acquire) {
                if let Some(mut half) = from.pop() {
                    half.work();
                    let _ = to.push(half);
                } else {
                    park();
                }
            }
        });
        Self {
            todo,
            done,
            is_over,
            thread: worker,
        }
    }
}

impl Drop for SecondCore {
    fn drop(&mut self) {
        self.is_over.store(true, Ordering::Release);
        self.thread.thread().unpark();
    }
}

impl Helper for SecondCore {
    fn start(&mut self, half: Box<SongHalf>) {
        let _ = self.todo.push(half);
        self.thread.thread().unpark();
    }

    fn finish(&mut self) -> Option<Box<SongHalf>> {
        let mut tries = 0;
        loop {
            if let Some(half) = self.done.pop() {
                return Some(half);
            }
            tries += 1;
            if tries < SPINS {
                spin_loop();
            } else if self.thread.is_finished() {
                // It broke. The deck goes on without it, instead of waiting for ever.
                return self.done.pop();
            } else {
                yield_now();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use deck_core::{Alone, Change, Deck, Event, Order, Song};
    use std::collections::VecDeque;
    use std::sync::Weak;
    use std::time::Instant;

    const RATE: u32 = 48_000;
    const ORGAN: u8 = 9;

    /// Twelve notes by hand over twelve from the song, all with the heaviest sound.
    fn busy(helper: impl Helper) -> (Vec<f32>, f32) {
        let song = (0..12).fold(Song::default(), |song, part| {
            let song = song.changed(Change::Step {
                part,
                step: 0,
                note: Some(48 + part),
            });
            Song {
                parts: vec![Song::default().parts[0]; song.parts.len()],
                ..song
            }
        });
        let mut orders: VecDeque<_> = (0..17)
            .map(|part| Order::Play(Event::Sound { part, sound: ORGAN }))
            .chain((0..12).map(|n| {
                Order::Play(Event::NoteOn {
                    part: 0,
                    note: 60 + n,
                    velocity: 0.8,
                })
            }))
            .chain([Order::Run {
                count_in: false,
                whole: false,
            }])
            .collect();
        let mut deck = Deck::new(RATE, Arc::new(song), helper);
        let mut sound = vec![0.0; RATE as usize * 4];
        let begun = Instant::now();
        for piece in sound.chunks_mut(256) {
            deck.fill(piece, 1, || orders.pop_front(), |_| {});
        }
        (sound, begun.elapsed().as_secs_f32() / 4.0)
    }

    /// Looking for a speaker makes a new one every two seconds.
    #[test]
    fn its_thread_ends_with_it() {
        let ends = |todo: &Weak<_>| {
            let since = Instant::now();
            while todo.strong_count() > 0 {
                assert!(since.elapsed().as_secs() < 20, "it is still there");
                yield_now();
            }
        };
        let unused = SecondCore::start();
        let todo = Arc::downgrade(&unused.todo);
        drop(unused);
        ends(&todo);

        let used = SecondCore::start();
        let todo = Arc::downgrade(&used.todo);
        let mut deck = Deck::new(RATE, Arc::default(), used);
        deck.fill(&mut [0.0; 256], 1, || None, |_| {});
        drop(deck);
        ends(&todo);
    }

    #[allow(clippy::disallowed_macros, reason = "it tells how fast it was")]
    #[test]
    fn two_cores_make_exactly_the_same_sound() {
        let (alone, one) = busy(Alone::default());
        let (together, two) = busy(SecondCore::start());
        println!(
            "one core {:.1}%, two cores {:.1}%",
            one * 100.0,
            two * 100.0
        );
        assert!(alone.iter().any(|x| x.abs() > 0.1));
        assert!(
            alone
                .iter()
                .zip(&together)
                .all(|(one, two)| one.to_bits() == two.to_bits())
        );
        assert_eq!(alone.len(), together.len());
    }
}
