//! Hearing a change: the end of one place and the begin of the next one, round and round.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use deck_core::{
    Alone, Arrange, BAR, BLOCK, Change, Deck, Ending, EndingKind, Extra, Heard, Layer, Note, Order,
    STEP, Song, first_parts,
};
use proptest::prelude::*;
use std::sync::Arc;

const RATE: u32 = 48_000;
/// At 240 beats in a minute.
const BAR_FRAMES: usize = RATE as usize;

fn arrange(song: Song, how: Arrange) -> Song {
    song.changed(Change::Arrange { how })
}

/// Every bar of this part has a note of its own: `first`, the next one, and so on.
fn part(bars: u8, first: u8) -> Vec<Layer> {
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

/// Parts of so many bars, one after the other. Their notes begin at 40, 50, 60 and so on.
fn song(bars: &[u8]) -> Song {
    let one = |at: usize| (bars[at], part(bars[at], 40 + 10 * at as u8));
    let (first, layers) = one(0);
    let begin = Song {
        tempo: 240.0,
        bars: first,
        layers,
        ..Song::default()
    };
    (1..bars.len()).fold(begin, |song, at| {
        let (bars, layers) = one(at);
        Song {
            bars,
            layers,
            ..arrange(song, Arrange::Copy)
        }
    })
}

struct Player {
    deck: Deck<Alone>,
    /// Which note came in which bar.
    notes: Vec<(usize, u8)>,
    places: Vec<usize>,
    has_ended: bool,
    blocks: usize,
}

impl Player {
    fn new(song: &Song) -> Self {
        Self {
            deck: Deck::new(RATE, Arc::new(song.clone()), Alone::default()),
            notes: Vec::new(),
            places: Vec::new(),
            has_ended: false,
            blocks: 0,
        }
    }

    fn play(&mut self, order: impl Into<Option<Order>>, bars: usize) -> Vec<f32> {
        let mut orders: Vec<Order> = order
            .into()
            .into_iter()
            .chain([Order::Click(false)])
            .collect();
        let mut sound = vec![0.0; bars * BAR_FRAMES];
        for block in sound.chunks_mut(BLOCK) {
            self.blocks += 1;
            // The first tick of a bar can fall at the very end of the block before it.
            let bar = self.blocks * BLOCK / BAR_FRAMES;
            let (notes, places, ended) = (&mut self.notes, &mut self.places, &mut self.has_ended);
            self.deck.fill(
                block,
                1,
                || orders.pop(),
                |what| match what {
                    Heard::Loop { note, .. } => notes.push((bar, note)),
                    Heard::Place { place } => places.push(place),
                    Heard::End => *ended = true,
                    _ => {}
                },
            );
        }
        sound
    }

    fn keys(&self) -> Vec<u8> {
        self.notes.iter().map(|(_, note)| *note).collect()
    }
}

fn around(place: usize) -> Order {
    Order::Around { place }
}

fn loudest(sound: &[f32]) -> f32 {
    sound.iter().fold(0.0, |most, x| most.max(x.abs()))
}

#[test]
fn the_last_two_bars_and_the_first_two_of_the_next_go_round() {
    let mut player = Player::new(&song(&[4, 3, 1]));
    player.play(around(0), 9);
    assert_eq!(player.keys(), [42, 43, 50, 51, 42, 43, 50, 51, 42]);
    assert_eq!(player.places, [0, 1, 0, 1, 0]);
    assert!(!player.has_ended);
}

#[test]
fn a_short_part_is_heard_as_a_whole() {
    let mut player = Player::new(&song(&[4, 1, 4]));
    player.play(around(1), 6);
    assert_eq!(player.keys(), [50, 60, 61, 50, 60, 61]);
}

#[test]
fn after_the_last_part_comes_an_empty_bar() {
    let mut player = Player::new(&song(&[2, 4]));
    let sound = player.play(around(1), 6);
    let wanted = [(0, 52), (1, 53), (3, 52), (4, 53)];
    assert_eq!(player.notes, wanted);
    assert!(loudest(&sound[2 * BAR_FRAMES + BAR_FRAMES / 2..3 * BAR_FRAMES]) < 1e-3);
    assert_eq!(player.places, [1, 1]);
    assert!(!player.has_ended);
}

#[test]
fn a_part_that_plays_more_than_once_has_only_its_last_bars() {
    let twice = arrange(song(&[1, 1]), Arrange::Times { place: 0, times: 3 });
    let mut player = Player::new(&twice);
    player.play(around(0), 6);
    assert_eq!(player.keys(), [40, 40, 50, 40, 40, 50]);
}

#[test]
fn the_ending_is_heard_and_what_comes_next_is_as_loud_as_ever() {
    let kind = EndingKind::Silence;
    let ending = Some(Ending { kind, beats: 4 });
    let song = arrange(song(&[4, 4]), Arrange::Ending { place: 0, ending });
    let mut player = Player::new(&song);
    let sound = player.play(around(0), 5);
    assert_eq!(player.keys(), [42, 50, 51, 42]);
    let bar = |at: usize| loudest(&sound[at * BAR_FRAMES + 1_000..(at + 1) * BAR_FRAMES]);
    assert!(bar(1) < 1e-6 && bar(0) > 0.02 && bar(2) > 0.02 && bar(4) > 0.02);
}

#[test]
fn it_goes_on_in_time_when_the_song_is_changed_and_follows_its_place() {
    let first = song(&[4, 4, 4]);
    let mut player = Player::new(&first);
    player.play(around(1), 1);
    // The part before it goes away, so the place has another number.
    let changed = arrange(first.clone(), Arrange::Remove { place: 0 });
    player.play(Some(Order::Song(Arc::new(changed))), 5);
    assert_eq!(player.keys(), [52, 53, 60, 61, 52, 53]);
    // And when the place itself goes away, the next one is what goes round.
    let gone = arrange(first, Arrange::Remove { place: 1 });
    player.notes.clear();
    player.play(Some(Order::Song(Arc::new(gone))), 12);
    assert!(!player.has_ended);
    assert_eq!(player.keys().last_chunk::<2>().unwrap(), &[62, 63]);
}

#[test]
fn a_place_that_is_not_there_is_the_last_one_and_one_loop_goes_round_too() {
    let mut player = Player::new(&song(&[1, 2]));
    player.play(around(9), 3);
    assert_eq!(player.keys(), [50, 51]);
    let mut player = Player::new(&song(&[1]));
    player.play(around(0), 4);
    assert_eq!(player.notes, [(0, 40), (2, 40)]);
}

#[test]
fn stop_stops_it_and_the_whole_song_ends_again_after_it() {
    let mut player = Player::new(&song(&[2, 1]));
    player.play(around(0), 4);
    player.play(Some(Order::Stop), 1);
    player.notes.clear();
    player.play(None::<Order>, 2);
    assert_eq!(player.notes, []);
    let whole = Order::Run {
        count_in: false,
        whole: true,
    };
    player.play(Some(whole), 5);
    assert_eq!(player.keys(), [40, 41, 50]);
    assert!(player.has_ended);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    /// It never ends, never leaves the two places, and is in time, whatever the parts are.
    #[test]
    fn it_only_plays_the_two_places_and_never_ends(
        bars in prop::collection::vec(1_u8..5, 1..5),
        place in 0_usize..5,
    ) {
        let song = song(&bars);
        let mut player = Player::new(&song);
        player.play(around(place), 12);
        let place = place.min(bars.len() - 1);
        let tail = |at: usize| (bars[at].saturating_sub(2)..bars[at]).map(move |bar| (at, bar));
        let head = |at: usize| (0..bars[at].min(2)).map(move |bar| (at, bar));
        let next = place + 1;
        let one: Vec<Option<(usize, u8)>> = if next < bars.len() {
            tail(place).chain(head(next)).map(Some).collect()
        } else {
            tail(place).map(Some).chain([None]).collect()
        };
        let wanted: Vec<(usize, u8)> = one
            .iter()
            .cycle()
            .take(12)
            .enumerate()
            .filter_map(|(at, bar)| bar.map(|(part, bar)| (at, 40 + 10 * part as u8 + bar)))
            .collect();
        prop_assert_eq!(&player.notes, &wanted);
        prop_assert!(!player.has_ended);
    }
}
