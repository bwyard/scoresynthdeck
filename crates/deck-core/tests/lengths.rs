//! A loop gets another length while it goes round. It goes on from where it is, and when that is outside, the
//! box that plays still plays to its end.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use deck_core::{
    Ahead, Alone, Arrange, BAR, BLOCK, Change, Deck, Heard, Layer, Note, Order, STEP, Song,
    first_parts,
};
use proptest::prelude::*;
use std::sync::Arc;

const RATE: u32 = 48_000;
/// At 240 beats in a minute.
const BAR_FRAMES: usize = RATE as usize;

/// Every bar has a note of its own: 40 in the first, 41 in the next.
fn song(bars: u8) -> Song {
    let note = |bar: u8| Note {
        at: i64::from(bar) * BAR,
        length: STEP,
        part: 0,
        note: 40 + bar,
        velocity: 0.8,
        voice: first_parts()[0],
        extra: deck_core::Extra::default(),
    };
    Song {
        tempo: 240.0,
        bars,
        layers: vec![Layer {
            notes: (0..8).map(note).collect(),
            ..Layer::default()
        }],
        ..Song::default()
    }
}

struct Stage {
    deck: Deck<Alone>,
    song: Song,
    /// Which note came in which bar since it began.
    notes: Vec<(usize, u8)>,
    steps: Vec<i64>,
    ends: usize,
    at: usize,
}

impl Stage {
    fn new(song: Song) -> Self {
        Self {
            deck: Deck::new(RATE, Arc::new(song.clone()), Alone::default()),
            song,
            notes: Vec::new(),
            steps: Vec::new(),
            ends: 0,
            at: 0,
        }
    }

    fn play(&mut self, order: impl Into<Option<Order>>, bars: f32) {
        let mut orders = order.into().into_iter();
        let mut sound = vec![0.0; (bars * BAR_FRAMES as f32) as usize];
        for block in sound.chunks_mut(BLOCK) {
            // The nearest one: a bar begins within a block.
            let bar = (self.at + BAR_FRAMES / 2) / BAR_FRAMES;
            self.at += block.len();
            let (notes, steps, ends) = (&mut self.notes, &mut self.steps, &mut self.ends);
            self.deck.fill(
                block,
                1,
                || orders.next(),
                |what| match what {
                    Heard::Loop { note, .. } => notes.push((bar, note)),
                    Heard::Step { step } => steps.push(step),
                    Heard::End => *ends += 1,
                    _ => {}
                },
            );
        }
    }

    fn is_now(&mut self, bars: u8, for_bars: f32) {
        self.song = self.song.clone().changed(Change::Bars { bars });
        self.play(Some(Order::Song(Arc::new(self.song.clone()))), for_bars);
    }

    /// The bars of the loop, in the order in which they were heard. No bar was left out or came late.
    fn heard(&self) -> Vec<u8> {
        let bars: Vec<_> = self.notes.iter().map(|(bar, _)| *bar).collect();
        assert_eq!(bars, (0..bars.len()).collect::<Vec<_>>());
        self.notes.iter().map(|(_, note)| note - 40).collect()
    }
}

fn run(whole: bool) -> Order {
    Order::Run {
        count_in: false,
        whole,
    }
}

/// How a loop of so many bars goes round when it has another length after a while.
fn changed(from: u8, after: f32, to: u8) -> Vec<u8> {
    let mut stage = Stage::new(song(from));
    stage.play(run(false), after);
    stage.is_now(to, 9.0 - after);
    stage.heard()
}

#[test]
fn a_longer_loop_goes_on_from_where_it_is() {
    assert_eq!(changed(2, 0.5, 3), [0, 1, 2, 0, 1, 2, 0, 1, 2]);
    // In the second round it is not suddenly in another bar.
    assert_eq!(changed(2, 2.5, 3), [0, 1, 0, 1, 2, 0, 1, 2, 0]);
    assert_eq!(changed(1, 3.5, 8), [0, 0, 0, 0, 1, 2, 3, 4, 5]);
}

#[test]
fn a_shorter_loop_goes_round_at_its_new_end() {
    assert_eq!(changed(4, 0.5, 2), [0, 1, 0, 1, 0, 1, 0, 1, 0]);
    assert_eq!(changed(4, 4.5, 3), [0, 1, 2, 3, 0, 1, 2, 0, 1]);
}

#[test]
fn when_that_is_over_already_the_bar_that_plays_comes_to_its_end() {
    assert_eq!(changed(4, 2.5, 2), [0, 1, 2, 0, 1, 0, 1, 0, 1]);
    assert_eq!(changed(4, 3.5, 1), [0, 1, 2, 3, 0, 0, 0, 0, 0]);
    assert_eq!(changed(3, 5.5, 2), [0, 1, 2, 0, 1, 2, 0, 1, 0]);
}

#[test]
fn it_can_be_made_longer_again_before_that() {
    let mut stage = Stage::new(song(4));
    stage.play(run(false), 2.25);
    stage.is_now(1, 0.25);
    stage.is_now(2, 0.25);
    stage.is_now(4, 6.25);
    assert_eq!(stage.heard(), [0, 1, 2, 3, 0, 1, 2, 3, 0]);
}

#[test]
fn as_long_as_before_it_goes_on_as_if_nothing_had_been() {
    let mut stage = Stage::new(song(2));
    stage.play(run(false), 1.25);
    stage.is_now(1, 0.25);
    stage.is_now(2, 3.0);
    assert_eq!(stage.heard(), [0, 1, 0, 1, 0]);
}

#[test]
fn a_place_that_is_taken_out_is_no_shorter_loop() {
    let how = |how| Change::Arrange { how };
    let two = song(4)
        .changed(how(Arrange::Copy))
        .changed(Change::Bars { bars: 3 });
    let mut stage = Stage::new(two);
    stage.play(run(true), 2.5);
    stage.song = stage
        .song
        .clone()
        .changed(how(Arrange::Remove { place: 0 }));
    stage.play(Some(Order::Song(Arc::new(stage.song.clone()))), 4.0);
    // The next one goes on in the same bar.
    assert_eq!(stage.heard(), [0, 1, 2, 1, 2]);
    assert_eq!(stage.ends, 1);
}

#[test]
fn another_change_before_that_changes_nothing_of_it() {
    let mut stage = Stage::new(song(4));
    stage.play(run(false), 2.25);
    stage.is_now(2, 0.25);
    stage.song.tempo = 239.9;
    stage.play(Some(Order::Song(Arc::new(stage.song.clone()))), 0.25);
    stage.play(None, 1.5);
    let heard: Vec<_> = stage.notes.iter().map(|(_, note)| note - 40).collect();
    assert_eq!(heard, [0, 1, 2, 0, 1]);
}

#[test]
fn every_step_is_told_until_the_end_of_the_bar_that_plays() {
    let mut stage = Stage::new(song(4));
    stage.play(run(false), 3.5);
    stage.is_now(2, 1.5);
    let after = &stage.steps[48..];
    assert_eq!(
        after,
        [(48..64).collect::<Vec<_>>(), (0..16).collect()].concat()
    );
}

#[test]
fn it_counts_from_the_begin_of_the_new_loop() {
    let mut stage = Stage::new(song(4));
    stage.play(run(false), 3.5);
    stage.is_now(2, 0.25);
    assert_eq!(
        stage.deck.position().unwrap() / BAR,
        1,
        "in the last bar of it"
    );
    stage.play(None, 0.5);
    assert_eq!(stage.deck.position().unwrap() / BAR % 2, 0);
}

#[test]
fn a_note_that_was_played_ahead_is_still_left_out_once() {
    // The second bar of the second round.
    let ahead = Ahead {
        part: 0,
        note: 41,
        at: 3 * BAR,
    };
    let mut stage = Stage::new(song(2));
    stage.play(run(false), 2.5);
    stage.play(Order::Ahead(ahead), 0.25);
    stage.is_now(3, 5.0);
    assert_eq!(
        stage.notes,
        [
            (0, 40),
            (1, 41),
            (2, 40),
            (4, 42),
            (5, 40),
            (6, 41),
            (7, 42)
        ]
    );
}

#[test]
fn another_part_that_is_opened_is_no_shorter_loop() {
    let how = |how| Change::Arrange { how };
    let two = song(2)
        .changed(how(Arrange::Copy))
        .changed(Change::Bars { bars: 4 });
    let mut stage = Stage::new(two);
    stage.play(run(false), 2.5);
    stage.song = stage
        .song
        .clone()
        .changed(how(Arrange::Open { section: 0 }));
    stage.play(Order::Song(Arc::new(stage.song.clone())), 3.0);
    assert_eq!(stage.heard(), [0, 1, 2, 1, 0, 1]);
}

#[test]
fn a_part_of_the_whole_song_still_plays_as_often() {
    let two = |bars| {
        song(bars)
            .changed(Change::Arrange { how: Arrange::Copy })
            .changed(Change::Arrange {
                how: Arrange::Open { section: 0 },
            })
            .changed(Change::Arrange {
                how: Arrange::Times { place: 0, times: 2 },
            })
            .changed(Change::Arrange {
                how: Arrange::Open { section: 1 },
            })
            .changed(Change::Bars { bars: 1 })
            .changed(Change::Arrange {
                how: Arrange::Open { section: 0 },
            })
    };
    let played = |from, after, to| {
        let mut stage = Stage::new(two(from));
        stage.play(run(true), after);
        stage.is_now(to, 12.0 - after);
        assert_eq!(stage.ends, 1);
        stage.heard()
    };
    assert_eq!(played(3, 0.5, 2), [0, 1, 0, 1, 0]);
    assert_eq!(played(3, 2.5, 2), [0, 1, 2, 0, 1, 0]);
    assert_eq!(played(3, 5.5, 2), [0, 1, 2, 0, 1, 2, 0]);
    assert_eq!(played(2, 2.5, 3), [0, 1, 0, 1, 2, 0]);
}

#[test]
fn while_it_counts_in_nothing_has_to_wait() {
    let mut stage = Stage::new(song(4));
    let count = Order::Run {
        count_in: true,
        whole: false,
    };
    stage.play(Some(count), 0.5);
    stage.is_now(2, 3.4);
    let heard: Vec<_> = stage.notes.iter().map(|(_, note)| note - 40).collect();
    assert_eq!(heard, [0, 1, 0]);
}

#[test]
fn the_end_of_the_first_recording_goes_round_at_once() {
    let mut stage = Stage::new(song(8));
    stage.play(run(false), 2.25);
    let closed = stage.song.clone().changed(Change::Bars { bars: 2 });
    stage.play(Some(Order::Closed(Arc::new(closed))), 2.5);
    // A quarter of the first bar is over already, and the second one comes in time.
    assert_eq!(stage.notes, [(0, 40), (1, 41), (2, 42), (3, 41), (4, 40)]);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(200))]

    /// Whatever somebody turns it to: every bar begins in time, and the next one or the first one follows it.
    #[test]
    fn it_never_jumps(from in 1_u8..=8, turns in prop::collection::vec((0.05_f32..2.0, 1_u8..=8), 1..6)) {
        let mut stage = Stage::new(song(from));
        stage.play(run(false), 0.5);
        for (bars, to) in turns {
            stage.is_now(to, bars);
        }
        stage.play(None, 3.0);
        for pair in stage.heard().windows(2) {
            prop_assert!(pair[1] == pair[0] + 1 || pair[1] == 0, "{pair:?}");
        }
        let bars = stage.song.bars;
        let last: Vec<_> = stage.heard().into_iter().rev().take(2).collect();
        prop_assert!(last.iter().all(|bar| *bar < bars), "{last:?} of {bars}");
    }
}
