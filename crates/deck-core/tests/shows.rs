//! One song goes on where another one ends: in time, without a click, and with nothing left of the old one but its
//! echoes.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use deck_core::{
    Alone, Arrange, BAR, BLOCK, Change, Deck, Effects, Ending, EndingKind, Event, Heard, KEYS,
    Layer, Note, Order, STEP, Song, Swing, first_parts,
};
use proptest::prelude::*;
use std::sync::Arc;

const RATE: u32 = 48_000;
/// At 240 beats in a minute.
const BAR_FRAMES: usize = RATE as usize;
/// The most that is worked out at once.
const PIECE: usize = BLOCK * 20;

/// A note at the beginning of every bar, each a key higher than the one before.
fn layers(bars: u8, first: u8, length: i64) -> Vec<Layer> {
    let note = |bar: u8| Note {
        at: i64::from(bar) * BAR,
        length,
        part: KEYS,
        note: first + bar,
        velocity: 0.8,
        voice: first_parts()[usize::from(KEYS)],
        extra: deck_core::Extra::default(),
    };
    vec![Layer {
        notes: (0..bars).map(note).collect(),
        ..Layer::default()
    }]
}

fn one_loop(bars: u8, first: u8) -> Song {
    Song {
        tempo: 240.0,
        bars,
        layers: layers(bars, first, STEP),
        ..Song::default()
    }
}

/// With an end: two parts, the second a copy of the first.
fn song(bars: u8, first: u8) -> Song {
    let how = Arrange::Copy;
    one_loop(bars, first).changed(Change::Arrange { how })
}

struct Stage {
    deck: Deck<Alone>,
    heard: Vec<(usize, Heard)>,
    at: usize,
}

impl Stage {
    fn new(song: Song) -> Self {
        Self {
            deck: Deck::new(RATE, Arc::new(song), Alone::default()),
            heard: Vec::new(),
            at: 0,
        }
    }

    /// In pieces of so many frames, as a sound card asks for them.
    fn play_in(
        &mut self,
        piece: usize,
        orders: impl IntoIterator<Item = Order>,
        frames: usize,
    ) -> Vec<f32> {
        let mut orders = orders.into_iter();
        let mut sound = vec![0.0; frames];
        for block in sound.chunks_mut(piece) {
            let (at, heard) = (self.at, &mut self.heard);
            self.deck.fill(
                block,
                1,
                || orders.next(),
                |what| {
                    heard.push((at, what));
                },
            );
            self.at += block.len();
        }
        sound
    }

    fn play(&mut self, orders: impl IntoIterator<Item = Order>, frames: usize) -> Vec<f32> {
        self.play_in(BLOCK, orders, frames)
    }

    fn when(&self, what: Heard) -> Vec<usize> {
        let all = self.heard.iter().filter(|(_, heard)| *heard == what);
        all.map(|(at, _)| *at).collect()
    }

    /// Which note of the song came in which bar since it began.
    fn notes(&self) -> Vec<(usize, u8)> {
        let note = |(at, heard): &(usize, Heard)| match heard {
            Heard::Loop { note, .. } => Some(((at + BLOCK * 8) / BAR_FRAMES, *note)),
            _ => None,
        };
        self.heard.iter().filter_map(note).collect()
    }
}

fn run(whole: bool) -> Order {
    Order::Run {
        count_in: false,
        whole,
    }
}

fn ready(number: u64, song: Song) -> Order {
    Order::Ready(Some((number, Arc::new(song))))
}

const fn bars(bars: usize) -> usize {
    bars * BAR_FRAMES
}

fn loudest(sound: &[f32]) -> f32 {
    sound.iter().fold(0.0, |most, x| most.max(x.abs()))
}

fn steepest(sound: &[f32]) -> f32 {
    sound
        .windows(2)
        .fold(0.0, |most, pair| most.max((pair[1] - pair[0]).abs()))
}

#[test]
fn the_next_song_begins_by_itself_where_this_one_ends() {
    let mut stage = Stage::new(song(1, 40));
    let orders = [
        Order::Click(false),
        Order::AtEnd(true),
        ready(7, song(2, 60)),
        run(true),
    ];
    stage.play(orders, bars(5) - 1_200);
    assert_eq!(stage.notes(), [(0, 40), (1, 40), (2, 60), (3, 61), (4, 60)]);
    assert_eq!(stage.when(Heard::Changed { number: 7 }).len(), 1);
    assert_eq!(stage.when(Heard::End), [0; 0]);
    // Nothing comes after it, so it ends as ever.
    stage.play([Order::Settled(7)], bars(2));
    assert_eq!(stage.when(Heard::End).len(), 1);
}

#[test]
fn it_waits_for_the_end_only_when_it_should_go_on_by_itself() {
    let mut stage = Stage::new(song(1, 40));
    stage.play(
        [Order::Click(false), ready(1, song(1, 60)), run(true)],
        bars(3),
    );
    assert_eq!(stage.when(Heard::End).len(), 1);
    assert_eq!(stage.notes(), [(0, 40), (1, 40)]);
    // Nothing plays, so there is no bar to wait for.
    let at = stage.at;
    stage.play([Order::NextSong(true)], bars(1));
    assert_eq!(stage.when(Heard::Changed { number: 1 }), [at]);
    assert!(stage.deck.position().is_some());
}

#[test]
fn it_begins_at_the_next_bar_when_somebody_wants_that() {
    let mut stage = Stage::new(one_loop(4, 40));
    stage.play(
        [Order::Click(false), ready(1, one_loop(1, 60)), run(false)],
        bars(1) + 1_200,
    );
    stage.play([Order::NextSong(true)], bars(2));
    assert_eq!(stage.notes(), [(0, 40), (1, 41), (2, 60), (3, 60)]);
    let waits = |on| stage.when(Heard::SongWaits { on }).len();
    assert_eq!((waits(true), waits(false)), (1, 1));
}

#[test]
fn what_waits_can_be_taken_back_and_stop_forgets_it() {
    let mut stage = Stage::new(one_loop(4, 40));
    stage.play(
        [Order::Click(false), ready(1, one_loop(1, 60)), run(false)],
        bars(1) / 4,
    );
    stage.play([Order::NextSong(true)], bars(1) / 4);
    stage.play([Order::NextSong(false)], bars(1));
    assert_eq!(stage.notes(), [(0, 40), (1, 41)]);
    stage.play([Order::NextSong(true)], 1_200);
    stage.play([Order::Stop], 1_200);
    stage.play([run(false)], bars(2));
    assert!(stage.notes().iter().all(|(_, note)| *note < 60));
}

#[test]
fn it_begins_as_soon_as_it_is_there_when_it_was_wanted_before_that() {
    let mut stage = Stage::new(song(1, 40));
    stage.play(
        [Order::Click(false), Order::AtEnd(true), run(true)],
        bars(3),
    );
    assert_eq!(stage.when(Heard::End).len(), 1);
    stage.play([Order::NextSong(true)], 4_800);
    assert!(stage.deck.position().is_none());
    let at = stage.at;
    stage.play([ready(3, song(1, 60))], 4_800);
    assert_eq!(stage.when(Heard::Changed { number: 3 }), [at]);
}

#[test]
fn a_part_that_waits_comes_before_the_end_of_the_song() {
    let mut stage = Stage::new(song(1, 40));
    let orders = [
        Order::Click(false),
        Order::AtEnd(true),
        ready(1, song(1, 60)),
        run(true),
    ];
    stage.play(orders, 1_200);
    stage.play([Order::Next(Some(0))], bars(4) - 2_400);
    assert_eq!(stage.notes(), [(0, 40), (1, 40), (2, 40), (3, 60)]);
}

#[test]
fn what_was_said_of_the_old_song_does_nothing_until_the_new_one_is_known() {
    let mut stage = Stage::new(song(1, 40));
    stage.play(
        [
            Order::Click(false),
            ready(9, song(4, 60)),
            Order::NextSong(true),
        ],
        1_200,
    );
    let knob = |value| {
        Order::Play(Event::Knob {
            part: 4,
            knob: 0,
            value,
        })
    };
    let old = Arc::new(song(1, 40));
    stage.play(
        [
            Order::Song(Arc::clone(&old)),
            knob(0.1),
            Order::Next(Some(1)),
            Order::RunFrom {
                from: 0,
                place: None,
            },
            Order::Settled(8),
            Order::Open(old),
        ],
        1_200,
    );
    assert!(stage.deck.position().is_some(), "it still plays");
    assert!(
        !stage
            .heard
            .iter()
            .any(|(_, it)| matches!(it, Heard::Live { event, .. } if event.is_setting()))
    );
    stage.play([Order::Settled(9), knob(0.2)], bars(1));
    assert_eq!(stage.notes().last(), Some(&(1, 61)));
    let knobs = stage
        .heard
        .iter()
        .filter(|(_, it)| matches!(it, Heard::Live { event, .. } if event.is_setting()));
    assert_eq!(knobs.count(), 1);
}

#[test]
fn it_tells_which_one_is_ready_so_that_the_one_before_can_go() {
    let mut stage = Stage::new(song(1, 40));
    let first = Arc::new(song(1, 60));
    let kept = Arc::downgrade(&first);
    stage.play([Order::Ready(Some((1, first)))], BLOCK);
    assert!(kept.upgrade().is_some());
    stage.play([ready(2, song(1, 70))], BLOCK);
    assert!(kept.upgrade().is_none());
    stage.play([Order::Ready(None), Order::NextSong(true)], bars(1));
    let told = |number| stage.when(Heard::Ready { number }).len();
    assert_eq!([told(Some(1)), told(Some(2)), told(None)], [1, 1, 1]);
    assert!(stage.deck.position().is_none(), "there is no next song");
}

fn wet(song: Song) -> Song {
    Song {
        effects: Effects {
            echo: 0.7,
            reverb: 0.5,
            ..Effects::default()
        },
        ..song
    }
}

#[test]
fn the_echoes_of_the_old_song_ring_out_and_then_its_memory_is_free() {
    let old = Arc::new(wet(song(1, 60)));
    let kept = Arc::downgrade(&old);
    let mut stage = Stage {
        deck: Deck::new(RATE, old, Alone::default()),
        heard: Vec::new(),
        at: 0,
    };
    let empty = Song {
        tempo: 240.0,
        ..Song::default()
    };
    stage.play(
        [Order::Click(false), ready(1, empty), run(true)],
        bars(1) + 9_600,
    );
    stage.play([Order::NextSong(true)], bars(1) - 9_600);
    let ringing = stage.play([], bars(1));
    assert!(loudest(&ringing[bars(1) / 2..]) > 0.002, "it rings");
    assert!(kept.upgrade().is_some());
    let last = stage.play([], bars(24));
    assert_eq!(loudest(&last[bars(22)..]), 0.0);
    assert!(kept.upgrade().is_none(), "nobody needs it any more");
}

#[test]
fn a_sound_with_a_reverb_of_its_own_rings_out_after_its_song_and_the_next_song_has_none_of_it() {
    let rings = |reverb: f32| {
        let mut old = one_loop(1, 60);
        old.layers[0].strip.reverb = reverb;
        let old = Arc::new(old);
        let kept = Arc::downgrade(&old);
        let mut stage = Stage {
            deck: Deck::new(RATE, old, Alone::default()),
            heard: Vec::new(),
            at: 0,
        };
        let empty = Song {
            tempo: 240.0,
            ..Song::default()
        };
        stage.play([Order::Click(false), ready(1, empty), run(false)], 9_600);
        stage.play([Order::NextSong(true)], bars(1) - 9_600);
        let after = stage.play([], bars(1));
        let last = stage.play([Order::Settled(1)], bars(24));
        assert_eq!(loudest(&last[bars(22)..]), 0.0);
        assert!(kept.upgrade().is_none(), "nobody needs it any more");
        loudest(&after[bars(1) / 2..])
    };
    assert!(rings(1.0) > 0.002);
    assert_eq!(rings(0.0), 0.0);
}

fn key(note: u8) -> Order {
    Order::Play(Event::NoteOn {
        part: KEYS,
        note,
        velocity: 0.9,
    })
}

#[test]
fn nothing_that_is_held_hangs_on() {
    let empty = Song {
        tempo: 240.0,
        ..Song::default()
    };
    let held = [
        Order::Click(false),
        ready(1, empty),
        Order::Hold(true),
        key(48),
        key(55),
        Order::Play(Event::NoteOff {
            part: KEYS,
            note: 55,
        }),
        Order::Hit {
            part: 3,
            velocity: 0.9,
        },
        Order::Play(Event::Theremin {
            pitch: 70.0,
            volume: 0.8,
        }),
        run(false),
    ];
    let long = Song {
        layers: layers(1, 52, BAR * 8),
        ..one_loop(1, 52)
    };
    let mut stage = Stage::new(long);
    assert!(loudest(&stage.play(held, bars(1) / 2)) > 0.05);
    stage.play([Order::NextSong(true)], bars(1));
    let after = stage.play([], bars(8));
    assert_eq!(loudest(&after[bars(7)..]), 0.0);
    // A key that is let go now, or pressed again, is one of the new song.
    let off = Order::Play(Event::NoteOff {
        part: KEYS,
        note: 48,
    });
    assert_eq!(loudest(&stage.play([off], bars(1))), 0.0);
    assert!(loudest(&stage.play([Order::Hold(false), key(48)], 9_600)) > 0.02);
}

/// A held chord of a calm sound, so that a click would be steeper than all of it.
#[test]
fn the_change_does_not_click_whenever_it_comes() {
    let quiet = |first| Song {
        layers: vec![],
        ..wet(one_loop(1, first))
    };
    for wait in [0, 1_212, 3_000, 7_777, 11_111] {
        let mut stage = Stage::new(quiet(40));
        let begin = [Order::Click(false), key(48), key(55), run(false)];
        let before = stage.play(begin, bars(1) + wait);
        let two = [ready(1, quiet(40)), Order::NextSong(true)];
        let after = stage.play(two, bars(1) - wait + 4_800);
        // And once more, while the first one still rings.
        let three = [
            Order::Settled(1),
            key(60),
            key(64),
            ready(2, quiet(40)),
            Order::NextSong(true),
        ];
        let last = stage.play(three, bars(1) + 4_800);
        let whole: Vec<f32> = before.iter().chain(&after).chain(&last).copied().collect();
        let calm = steepest(&stage_alone(&quiet(40), bars(1)));
        assert!(
            steepest(&whole) <= calm * 1.1,
            "{} {calm}",
            steepest(&whole)
        );
        assert_eq!(stage.when(Heard::Changed { number: 2 }).len(), 1);
    }
}

/// How steep the same four keys are in a song that nothing comes after.
fn stage_alone(song: &Song, frames: usize) -> Vec<f32> {
    let mut stage = Stage::new(song.clone());
    let keys = [Order::Click(false), key(48), key(55), key(60), key(64)];
    stage.play(keys, frames)
}

#[test]
fn panic_ends_the_old_song_too() {
    let mut stage = Stage::new(wet(song(1, 60)));
    let empty = Song::default();
    stage.play([Order::Click(false), ready(1, empty), run(true)], 9_600);
    stage.play([Order::NextSong(true)], bars(1));
    let after = stage.play([Order::Panic], bars(1));
    assert!(loudest(&after[700..]) < 1e-6);
}

fn any_song(first: u8) -> impl Strategy<Value = Song> {
    let ending = prop_oneof![
        Just(None),
        (1_u8..=4).prop_map(|beats| Some((EndingKind::Fade, beats))),
        (1_u8..=4).prop_map(|beats| Some((EndingKind::Silence, beats))),
    ];
    (
        1_u8..=2,
        60.0_f32..240.0,
        0.0_f32..1.0,
        1_u8..=2,
        ending,
        (0.0_f32..1.0, 0.0_f32..1.0),
    )
        .prop_map(move |(bars, tempo, swing, times, ending, (echo, reverb))| {
            let how = [
                Some(Arrange::Times { place: 0, times }),
                ending.map(|(kind, beats)| Arrange::Ending {
                    place: 1,
                    ending: Some(Ending { kind, beats }),
                }),
            ];
            let song = Song {
                tempo,
                swing: Swing::new(swing).unwrap(),
                effects: Effects {
                    echo: (echo - 0.5).max(0.0),
                    reverb: (reverb - 0.5).max(0.0),
                    ..Effects::default()
                },
                ..song(bars, first)
            };
            how.into_iter()
                .flatten()
                .fold(song, |song, how| song.changed(Change::Arrange { how }))
        })
}

/// How many frames a whole song takes until the deck says that it is over.
fn end_of(song: &Song) -> usize {
    let mut stage = Stage::new(song.clone());
    while stage.when(Heard::End).is_empty() {
        let orders = (stage.at == 0).then(|| run(true));
        stage.play(orders, BLOCK);
    }
    stage.at - BLOCK
}

/// The same song with nothing in it, so that nothing rings out.
fn silent(song: Song) -> Song {
    Song {
        effects: Effects::default(),
        ..song.with_all_layers(|_| Layer::default())
    }
}

/// Where two sounds are not the same any more.
fn first_other(one: &[f32], other: &[f32], most: f32) -> Option<(usize, f32, f32)> {
    let pairs = one.iter().zip(other).enumerate();
    pairs
        .map(|(at, (one, other))| (at, *one, *other))
        .find(|(_, one, other)| (one - other).abs() > most)
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 48,
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    /// To the block, whatever the speed, the swing, the ending and the sound card are. Until then nothing is
    /// different, and from then on the next song sounds as it does alone. Only the last digit of an echo can differ.
    #[test]
    fn the_change_is_exactly_at_the_end_and_changes_neither_song(
        old in any_song(40),
        next in any_song(60),
        piece in prop_oneof![Just(BLOCK), Just(PIECE), Just(441), Just(1_024)],
    ) {
        let end = end_of(&old);
        let tail = 24_000;
        let begin = |more: Vec<Order>| {
            let first = [Order::Click(false), run(true)];
            more.into_iter().chain(first).collect::<Vec<_>>()
        };
        let both = |old: Song, piece| {
            let mut stage = Stage::new(old);
            let orders = vec![Order::AtEnd(true), ready(1, next.clone())];
            // It has been there for a while, as in the app.
            stage.play(None, 24_000);
            stage.play_in(piece, begin(orders), end + tail)
        };
        let alone = |song: Song, frames| {
            let mut stage = Stage::new(song);
            stage.play(None, 24_000);
            stage.play(begin(vec![]), frames)
        };
        let sound = both(old.clone(), piece);
        prop_assert_eq!(first_other(&sound[..end], &alone(old.clone(), end), 0.0), None, "before");
        let after_silence = both(silent(old), piece);
        prop_assert!(loudest(&after_silence[..end]) <= 0.0);
        prop_assert_eq!(first_other(&after_silence[end..], &alone(next.clone(), tail), 1e-6), None, "after");
    }

    /// However it is pushed on the way, no note is lost, and it goes on as the song says once it is let go.
    #[test]
    fn a_push_moves_the_song_and_leaves_its_speed(
        pushes in prop::collection::vec((-1.0_f32..1.0, 1_usize..40), 1..12),
    ) {
        let mut stage = Stage::new(one_loop(1, 40));
        stage.play([Order::Click(false), run(false)], BLOCK * 10);
        let mut wanted = 10.0;
        for (how, blocks) in pushes {
            stage.play([Order::Push(how)], blocks * BLOCK);
            wanted += blocks as f64 * f64::from(1.0 + how * 0.04);
        }
        stage.play([Order::Push(0.0)], BLOCK * 100);
        wanted += 100.0;
        let ticks = BAR as f64 / BAR_FRAMES as f64 * BLOCK as f64;
        let at = stage.deck.position().unwrap() as f64;
        prop_assert!((at - wanted * ticks).abs() < 1.5, "{at} and not {}", wanted * ticks);
        prop_assert_eq!(stage.notes().len(), 1);
    }
}

#[test]
fn a_push_goes_on_into_the_next_song_until_it_is_let_go() {
    let mut stage = Stage::new(one_loop(1, 40));
    stage.play(
        [
            Order::Click(false),
            ready(1, one_loop(1, 60)),
            run(false),
            Order::Push(1.0),
        ],
        1_200,
    );
    stage.play([Order::NextSong(true)], bars(1));
    let at = |stage: &Stage| stage.deck.position().unwrap();
    let passed = |stage: &mut Stage, orders: Vec<Order>| {
        let before = at(stage);
        stage.play(orders, 12_000);
        at(stage) - before
    };
    let pushed = passed(&mut stage, vec![]);
    let free = passed(&mut stage, vec![Order::Push(0.0)]);
    assert!(
        (998..=1_000).contains(&pushed) && (959..=961).contains(&free),
        "{pushed} {free}"
    );
}
