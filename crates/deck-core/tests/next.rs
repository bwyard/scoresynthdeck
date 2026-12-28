//! The next part begins at the next bar, and Panic ends all that sounds while the song goes on.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use deck_core::{
    Alone, Arrange, BAR, BLOCK, Change, Deck, Effects, Event, Extra, Heard, KEYS, Layer, Note,
    Order, STEP, Song, first_parts,
};
use proptest::prelude::*;
use std::sync::Arc;

const RATE: u32 = 48_000;
/// At 240 beats in a minute.
const BAR_FRAMES: usize = RATE as usize;
/// The longest that Panic takes: to close, and to the end of the piece in which that happens.
const QUIET: usize = 700;

/// Every bar of a part has a note of its own: 40, 41 in the first part, 50, 51 in the next.
fn layers(bars: u8, first: u8) -> Vec<Layer> {
    let note = |bar: u8| Note {
        at: i64::from(bar) * BAR,
        length: STEP,
        part: 0,
        note: first + bar,
        velocity: 0.8,
        voice: first_parts()[0],
        extra: Extra::default(),
    };
    vec![Layer {
        notes: (0..bars).map(note).collect(),
        ..Layer::default()
    }]
}

fn arrange(song: Song, how: Arrange) -> Song {
    song.changed(Change::Arrange { how })
}

/// Its last part is the open one.
fn song(bars: &[u8]) -> Song {
    let begin = Song {
        tempo: 240.0,
        bars: bars[0],
        layers: layers(bars[0], 40),
        ..Song::default()
    };
    (1..bars.len()).fold(begin, |song, at| Song {
        bars: bars[at],
        layers: layers(bars[at], 40 + 10 * at as u8),
        ..arrange(song, Arrange::Copy)
    })
}

fn open(song: Song, section: usize) -> Song {
    arrange(song, Arrange::Open { section })
}

struct Stage {
    deck: Deck<Alone>,
    song: Song,
    /// Which note came at which 16th of a bar since it began.
    notes: Vec<(usize, u8)>,
    waiting: Vec<Option<usize>>,
    arrived: Vec<usize>,
    at: usize,
}

impl Stage {
    fn new(song: Song) -> Self {
        Self {
            deck: Deck::new(RATE, Arc::new(song.clone()), Alone::default()),
            song,
            notes: Vec::new(),
            waiting: Vec::new(),
            arrived: Vec::new(),
            at: 0,
        }
    }

    /// Plays on, and opens a part that came, as the app does.
    fn play<const N: usize>(&mut self, orders: [Order; N], frames: usize) -> Vec<f32> {
        let mut orders = std::collections::VecDeque::from(orders);
        orders.push_front(Order::Click(false));
        let mut sound = vec![0.0; frames];
        for block in sound.chunks_mut(BLOCK) {
            self.at += block.len();
            let step = self.at * 16 / BAR_FRAMES;
            let mut opens = None;
            let (notes, waiting, arrived) = (&mut self.notes, &mut self.waiting, &mut self.arrived);
            self.deck.fill(
                block,
                1,
                || orders.pop_front(),
                |what| match what {
                    Heard::Loop { note, .. } => notes.push((step, note)),
                    Heard::Waiting { place } => waiting.push(place),
                    Heard::Arrived { place } => {
                        arrived.push(place);
                        opens = Some(place);
                    }
                    _ => {}
                },
            );
            if let Some(place) = opens {
                let section = self.song.order[place].section;
                self.song = open(self.song.clone(), section);
                orders.push_back(Order::Song(Arc::new(self.song.clone())));
            }
        }
        sound
    }
}

fn run(whole: bool) -> Order {
    Order::Run {
        count_in: false,
        whole,
    }
}

const fn bars(bars: usize) -> usize {
    bars * BAR_FRAMES
}

#[test]
fn it_begins_at_the_next_bar_from_its_start_and_goes_round_from_there() {
    let mut stage = Stage::new(open(song(&[4, 3]), 0));
    stage.play([run(false)], bars(1) + bars(1) / 2);
    stage.play([Order::Next(Some(1))], bars(5));
    assert_eq!(
        stage.notes,
        [
            (0, 40),
            (16, 41),
            (32, 50),
            (48, 51),
            (64, 52),
            (80, 50),
            (96, 51)
        ]
    );
    assert_eq!(stage.waiting, [Some(1), None]);
    assert_eq!(stage.arrived, [1]);
    let at = stage.deck.position().unwrap();
    assert_eq!(at / BAR, 4, "it counts from where the part began");
}

#[test]
fn what_waits_can_be_another_one_or_be_taken_back() {
    let mut stage = Stage::new(open(song(&[2, 1, 1]), 0));
    stage.play([run(false)], bars(1) / 2);
    stage.play([Order::Next(Some(1))], BLOCK * 25);
    stage.play([Order::Next(Some(2))], bars(1) - BLOCK * 25);
    assert_eq!(stage.notes, [(0, 40), (16, 60)]);
    stage.play([Order::Next(Some(1))], bars(1) / 4);
    stage.play([Order::Next(None)], bars(1));
    assert_eq!(stage.notes, [(0, 40), (16, 60), (32, 60)]);
    assert_eq!(stage.waiting, [Some(1), Some(2), None, Some(1), None]);
}

#[test]
fn it_is_there_at_once_when_nothing_plays_and_stop_forgets_it() {
    let mut stage = Stage::new(open(song(&[2, 1]), 0));
    stage.play([Order::Next(Some(1))], BLOCK);
    assert_eq!(stage.arrived, [1]);
    assert_eq!(stage.waiting, []);
    stage.play([run(false)], bars(1) / 4);
    stage.play([Order::Next(Some(0))], bars(1) / 4);
    stage.play([Order::Stop, run(false)], bars(2));
    assert_eq!(stage.waiting, [Some(0), None]);
    assert_eq!(stage.arrived.len(), 1);
    stage.play([Order::Next(Some(7))], bars(1));
    assert_eq!(stage.arrived.len(), 1, "there is no such place");
}

#[test]
fn the_whole_song_goes_on_from_there() {
    let mut stage = Stage::new(song(&[4, 1, 1]));
    stage.play([run(true)], bars(1) / 2);
    stage.play([Order::Next(Some(1))], bars(3));
    assert_eq!(stage.notes, [(0, 40), (16, 50), (32, 60)]);
    assert_eq!(stage.arrived, [1]);
}

#[test]
fn the_end_of_another_place_can_go_round_from_the_next_bar() {
    let mut stage = Stage::new(song(&[2, 1, 1]));
    stage.play([Order::Around { place: 0 }], bars(1) / 2);
    stage.play([Order::Next(Some(1))], bars(4));
    assert_eq!(
        stage.notes,
        [(0, 40), (16, 50), (32, 60), (48, 50), (64, 60)]
    );
}

#[test]
fn it_is_not_stopped_by_a_count_in_and_comes_after_it() {
    let mut stage = Stage::new(open(song(&[1, 1]), 0));
    let count = Order::Run {
        count_in: true,
        whole: false,
    };
    stage.play([count, Order::Next(Some(1))], bars(2) - 100);
    assert_eq!(stage.notes.len(), 1);
    assert_eq!(stage.notes[0].1, 50);
}

#[test]
fn a_place_that_moves_in_the_order_is_still_the_one_and_one_that_is_gone_is_not() {
    let first = open(song(&[1, 1, 1]), 2);
    let mut stage = Stage::new(first.clone());
    stage.play([run(false)], bars(1) / 4);
    stage.play([Order::Next(Some(1))], bars(1) / 4);
    let moved = arrange(first, Arrange::Remove { place: 0 });
    stage.song = moved.clone();
    stage.play([Order::Song(Arc::new(moved.clone()))], bars(1) / 4);
    assert_eq!(stage.waiting, [Some(1), Some(0)]);
    let gone = arrange(moved, Arrange::Remove { place: 0 });
    stage.song = gone.clone();
    stage.play([Order::Song(Arc::new(gone))], bars(1));
    assert_eq!(stage.waiting, [Some(1), Some(0), None]);
    assert_eq!(stage.arrived, [0_usize; 0]);
}

/// A song with long notes, in an echo and a reverb.
fn wet(beat_only: bool) -> Song {
    let long = Note {
        at: 0,
        length: BAR,
        part: KEYS,
        note: 60,
        velocity: 0.9,
        voice: first_parts()[usize::from(KEYS)],
        extra: Extra::default(),
    };
    let mut song = Song {
        tempo: 240.0,
        bars: 1,
        effects: Effects {
            echo: 0.6,
            reverb: 0.6,
            ..Effects::default()
        },
        ..Song::default()
    };
    if !beat_only {
        song.layers = vec![Layer {
            notes: vec![long],
            ..Layer::default()
        }];
    }
    song
}

fn loudest(sound: &[f32]) -> f32 {
    sound.iter().fold(0.0, |most, x| most.max(x.abs()))
}

/// The biggest step from one frame to the next.
fn steepest(sound: &[f32]) -> f32 {
    sound
        .windows(2)
        .fold(0.0, |most, pair| most.max((pair[1] - pair[0]).abs()))
}

fn key(note: u8) -> Order {
    Order::Play(Event::NoteOn {
        part: KEYS,
        note,
        velocity: 0.9,
    })
}

#[test]
fn panic_ends_notes_echoes_and_held_keys_at_once_and_the_song_goes_on() {
    let mut stage = Stage::new(wet(false));
    stage.play([Order::Hold(true), run(false)], bars(1) / 8);
    let before = stage.play([key(48), key(64)], bars(1) / 8);
    assert!(loudest(&before) > 0.02);
    let after = stage.play([Order::Panic], bars(1) / 2);
    assert!(loudest(&after[QUIET..]) < 1e-6, "all of it is quiet");
    assert!(stage.deck.position().is_some());
    // The next time round the long note is heard again, and exactly in time.
    let next = stage.play([], bars(1) / 2);
    assert!(loudest(&next[bars(1) / 4..]) > 0.02);
    assert_eq!(stage.notes, [(0, 60), (16, 60)]);
}

#[test]
fn panic_does_not_click() {
    // A calm sound, so that a click would be steeper than all of it.
    let mut stage = Stage::new(wet(true));
    let before = stage.play([key(48), key(55)], bars(1) / 2);
    let after = stage.play([Order::Panic], 4_800);
    let whole: Vec<f32> = before.iter().chain(&after).copied().collect();
    let around = &whole[before.len() - 1..];
    assert!(steepest(around) <= steepest(&before) * 1.05);
    assert!(loudest(&after[QUIET..]) < 1e-6);
}

#[test]
fn a_key_after_panic_sounds_and_ends_as_ever() {
    let mut stage = Stage::new(wet(true));
    stage.play([key(48)], 4_800);
    stage.play([Order::Panic], 4_800);
    assert!(loudest(&stage.play([key(60)], 9_600)) > 0.02);
}

/// A number by chance that is the same every time.
const fn chance(seed: u32) -> u32 {
    let seed = seed ^ (seed << 13);
    let seed = seed ^ (seed >> 17);
    seed ^ (seed << 5)
}

#[test]
fn a_thousand_presses_at_any_moment_each_begin_once_and_with_a_bar() {
    let mut stage = Stage::new(open(song(&[1, 1]), 0));
    stage.play([run(false)], BLOCK);
    let mut seed = 7;
    for press in 0..1_000_usize {
        seed = chance(seed);
        let place = (press + 1) % 2;
        let rest = BAR_FRAMES - stage.at % BAR_FRAMES;
        // Never in the last moment of a bar, because then it is the next one.
        let wait = seed as usize % (rest / BLOCK - 8) * BLOCK;
        stage.play([], wait);
        stage.play([Order::Next(Some(place))], BLOCK);
        let to_bar = BAR_FRAMES - stage.at % BAR_FRAMES;
        stage.play([], to_bar + BLOCK * 2);
        assert_eq!(stage.arrived.len(), press + 1);
        let wanted = ((press + 1) * 16, 40 + 10 * place as u8);
        assert_eq!(stage.notes.last(), Some(&wanted));
    }
    assert_eq!(stage.notes.len(), 1_001);
}

/// Both clocks are the same at every bar, so a part that comes swings from its first step on.
#[test]
fn with_swing_it_still_begins_exactly_at_the_bar() {
    let heard = |swing: f32| {
        let song = open(song(&[2, 3]), 0).changed(Change::Swing { amount: swing });
        let mut stage = Stage::new(song);
        stage.play([run(false)], bars(1) + bars(1) / 3);
        stage.play([Order::Next(Some(1))], bars(4));
        (stage.notes, stage.arrived, stage.deck.position())
    };
    let straight = heard(0.0);
    assert_eq!(straight.1, [1]);
    assert_eq!(heard(1.0), straight);
    assert_eq!(heard(0.4), straight);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    /// Whenever it is asked for, it begins with the first bar after that, and each bar keeps its time.
    #[test]
    fn it_always_begins_with_a_bar(asked in 1_usize..63, first in 1_u8..4, second in 1_u8..4) {
        // Exactly at a bar it is there at once.
        prop_assume!(asked % 16 != 0);
        let mut stage = Stage::new(open(song(&[first, second]), 0));
        stage.play([run(false)], asked * BAR_FRAMES / 16);
        stage.play([Order::Next(Some(1))], bars(6));
        let turns = asked / 16 + 1;
        let wanted: Vec<(usize, u8)> = (0..stage.notes.len())
            .map(|bar| {
                let note = if bar < turns {
                    40 + (bar % usize::from(first)) as u8
                } else {
                    50 + ((bar - turns) % usize::from(second)) as u8
                };
                (bar * 16, note)
            })
            .collect();
        prop_assert_eq!(&stage.notes, &wanted);
    }

    /// Panic never moves the song: the same notes come at the same frames.
    #[test]
    fn panic_changes_nothing_of_the_time(asked in 1_usize..4_000) {
        let whole = |panics: bool| {
            let mut stage = Stage::new(song(&[2, 1]));
            stage.play([run(true)], asked * BLOCK);
            let orders = if panics { Order::Panic } else { Order::Click(false) };
            stage.play([orders], bars(3));
            (stage.notes, stage.deck.position())
        };
        prop_assert_eq!(whole(true), whole(false));
    }
}
