//! Layers and beats that are heard only in the last bar of a place, or in all bars but that one.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use deck_core::{
    Alone, Arrange, BAR, BLOCK, Change, Deck, Extra, Layer, Level, Note, Order, Point, STEP, Song,
    Take, Track, When, first_parts, render,
};
use proptest::prelude::*;
use std::f32::consts::TAU;
use std::sync::Arc;

const RATE: u32 = 48_000;
/// At 240 beats in a minute.
const BAR_FRAMES: usize = RATE as usize;
/// The beat, where a layer is asked for.
const BEAT: Option<usize> = None;

use When::{Always, LastBar, NotLastBar};

fn note(at: i64, length: i64, note: u8) -> Note {
    Note {
        at,
        length,
        part: 0,
        note,
        velocity: 0.7,
        voice: first_parts()[0],
        extra: Extra::default(),
    }
}

fn layer(notes: Vec<Note>, when: When) -> Layer {
    Layer {
        notes,
        when,
        ..Layer::default()
    }
}

fn song(bars: u8, layers: Vec<Layer>) -> Song {
    Song {
        tempo: 240.0,
        bars,
        layers,
        ..Song::default()
    }
}

fn hum(bars: u8, when: When) -> Layer {
    let wave = |at: usize| (at * 230 % BAR_FRAMES) as f32 / BAR_FRAMES as f32;
    let sound = (0..usize::from(bars) * BAR_FRAMES).map(|at| (wave(at) * TAU).sin() * 0.3);
    Layer {
        take: Some(Take {
            id: 1,
            ticks: i64::from(bars) * BAR,
            sample_rate: RATE,
            sound: sound.collect(),
        }),
        when,
        ..Layer::default()
    }
}

fn arrange(song: Song, how: Arrange) -> Song {
    song.changed(Change::Arrange { how })
}

fn times(song: Song, times: u8) -> Song {
    arrange(song, Arrange::Times { place: 0, times })
}

fn when(song: Song, layer: Option<usize>, when: When) -> Song {
    song.changed(Change::When { layer, when })
}

fn sound(song: &Song) -> Vec<f32> {
    render(&Arc::new(song.clone()), RATE, 1)
}

fn loudest(sound: &[f32]) -> f32 {
    sound.iter().fold(0.0, |most, x| most.max(x.abs()))
}

fn roughest(sound: &[f32]) -> f32 {
    let steps = sound.windows(2).map(|x| (x[1] - x[0]).abs());
    steps.fold(0.0, f32::max)
}

/// The bars in which anything is loud.
fn bars_heard(sound: &[f32]) -> Vec<usize> {
    let bars = sound.as_chunks::<BAR_FRAMES>().0.iter().enumerate();
    // The end of a note from the bar before is not counted.
    let is_heard = |bar: &[f32]| loudest(&bar[BAR_FRAMES / 2..]) > 0.02;
    bars.filter(|(_, bar)| is_heard(bar.as_slice()))
        .map(|(at, _)| at)
        .collect()
}

/// A note in the middle of every bar.
fn every_bar(bars: u8) -> Vec<Note> {
    (0..i64::from(bars))
        .map(|bar| note(bar * BAR + 8 * STEP, 4 * STEP, 60))
        .collect()
}

#[test]
fn a_fill_takes_the_place_of_a_layer_in_the_last_bar() {
    let usual = every_bar(4);
    let fill = vec![note(3 * BAR, STEP, 67), note(3 * BAR + 2 * STEP, STEP, 72)];
    let made = song(
        4,
        vec![
            layer(usual.clone(), NotLastBar),
            layer(fill.clone(), LastBar),
        ],
    );
    let written = song(
        4,
        vec![layer(usual[..3].to_vec(), Always), layer(fill, Always)],
    );
    assert_eq!(sound(&made), sound(&written));
}

#[test]
fn a_place_that_plays_more_than_once_has_its_fill_only_the_last_time() {
    let of = |when| times(song(2, vec![layer(every_bar(2), when)]), 3);
    assert_eq!(bars_heard(&sound(&of(LastBar))), [5]);
    assert_eq!(bars_heard(&sound(&of(NotLastBar))), [0, 1, 2, 3, 4]);
    assert_eq!(bars_heard(&sound(&of(Always))), [0, 1, 2, 3, 4, 5]);
}

#[test]
fn a_layer_of_one_bar_can_be_a_fill_in_a_long_part() {
    let short = Layer {
        bars: Some(1),
        ..layer(every_bar(1), LastBar)
    };
    assert_eq!(bars_heard(&sound(&song(4, vec![short]))), [3]);
}

#[test]
fn in_a_part_of_one_bar_that_bar_is_the_last_one() {
    let of = |when| sound(&song(1, vec![layer(every_bar(1), when)]));
    assert_eq!(bars_heard(&of(LastBar)), [0]);
    assert_eq!(loudest(&of(NotLastBar)), 0.0);
}

#[test]
fn the_beat_makes_room_for_a_fill() {
    let beat = song(2, Vec::new()).changed(Change::Step {
        part: 0,
        step: 8,
        note: Some(60),
    });
    let of = |only| bars_heard(&sound(&when(beat.clone(), BEAT, only)));
    assert_eq!(of(Always), [0, 1]);
    assert_eq!(of(NotLastBar), [0]);
    assert_eq!(of(LastBar), [1]);
}

#[test]
fn a_long_note_does_not_sound_on_into_a_bar_where_its_layer_is_silent() {
    let of = |length| sound(&song(4, vec![layer(vec![note(0, length, 60)], NotLastBar)]));
    assert_eq!(of(4 * BAR), of(3 * BAR));
}

#[test]
fn a_voice_comes_and_goes_without_a_click() {
    for (only, heard) in [(LastBar, vec![3]), (NotLastBar, vec![0, 1, 2])] {
        let sound = sound(&song(4, vec![hum(4, only)]));
        assert_eq!(bars_heard(&sound), heard);
        assert!(roughest(&sound) < 0.01, "{only:?} {}", roughest(&sound));
    }
}

#[test]
fn a_line_is_heard_in_its_bars_and_makes_room_for_another_one() {
    let line = |pitch| {
        let point = |at| Point {
            at,
            pitch,
            volume: 0.8,
        };
        song(2, Vec::new())
            .drawn(&[point(0), point(2 * BAR - 1)])
            .unwrap()
            .layers[0]
            .clone()
    };
    let of = |pitch, when| Layer {
        when,
        ..line(pitch)
    };
    let one = |pitch, when| sound(&song(2, vec![of(pitch, when)]));
    assert_eq!(bars_heard(&one(60.0, LastBar)), [1]);
    assert_eq!(bars_heard(&one(60.0, NotLastBar)), [0]);
    let both = sound(&song(2, vec![of(60.0, Always), of(72.0, LastBar)]));
    let first = one(60.0, Always);
    assert_eq!(both[..BAR_FRAMES - BLOCK], first[..BAR_FRAMES - BLOCK]);
    assert_ne!(both[BAR_FRAMES..], first[BAR_FRAMES..]);
}

#[test]
fn a_new_line_does_not_go_into_a_layer_that_is_silent_in_some_bars() {
    let point = |at| Point {
        at,
        pitch: 60.0,
        volume: 0.8,
    };
    let one = song(2, Vec::new()).drawn(&[point(0), point(STEP)]).unwrap();
    let again = |song: &Song| {
        let line = [point(4 * STEP), point(5 * STEP)];
        song.clone().drawn(&line).unwrap().layers.len()
    };
    assert_eq!(again(&one), 1);
    assert_eq!(again(&when(one, Some(0), LastBar)), 2);
}

fn hear(song: Song, orders: &[Order], bars: usize) -> Vec<f32> {
    let mut deck = Deck::new(RATE, Arc::new(song), Alone::default());
    let mut orders: Vec<Order> = orders.iter().rev().cloned().collect();
    let mut sound = vec![0.0; bars * BAR_FRAMES];
    deck.fill(&mut sound, 1, || orders.pop(), |_| {});
    sound
}

fn round() -> [Order; 2] {
    let run = Order::Run {
        count_in: false,
        whole: false,
    };
    [Order::Click(false), run]
}

#[test]
fn while_one_part_goes_round_every_round_has_its_last_bar() {
    let song = song(2, vec![layer(every_bar(2), LastBar)]);
    assert_eq!(bars_heard(&hear(song, &round(), 6)), [1, 3, 5]);
}

#[test]
fn a_layer_that_is_heard_by_itself_is_heard_in_every_bar() {
    let song = song(2, vec![layer(every_bar(2), LastBar)]);
    let [click, run] = round();
    let only = Order::Only(Some(Track::Layer { layer: 0 }));
    assert_eq!(
        bars_heard(&hear(song, &[click, run, only], 4)),
        [0, 1, 2, 3]
    );
}

#[test]
fn choosing_the_bars_turns_it_on_and_off_keeps_them() {
    let off = |song: Song, muted| {
        song.changed(Change::Mute {
            layer: Some(0),
            muted,
        })
    };
    let first = song(2, vec![layer(every_bar(2), Always)]);
    let fill = when(off(first.clone(), true), Some(0), LastBar);
    assert!(!fill.layers[0].muted);
    let silent = off(fill.clone(), true);
    assert_eq!(loudest(&sound(&silent)), 0.0);
    assert_eq!(off(silent, false), fill);
    assert_eq!(when(fill, Some(0), Always), first);
    assert_eq!(when(first.clone(), Some(4), LastBar), first);
}

#[test]
fn it_follows_the_usual_part_and_can_be_different_in_one_place() {
    let first = song(2, vec![layer(every_bar(2), Always)]);
    let twice = arrange(first, Arrange::Again { section: 0 });
    let here = arrange(twice, Arrange::Here { place: 1 });
    let edit = |song: Song, layer, only| {
        let next = when(song.clone(), layer, only);
        next.followed_from(&song)
    };
    let whens = |song: &Song| {
        let layers = song.all_layers().map(|layer| layer.when);
        layers.collect::<Vec<_>>()
    };
    let changed = edit(here.clone(), Some(0), LastBar);
    assert_eq!(whens(&changed), [Always, LastBar]);
    assert!(changed.is_different(Some(0)));
    let usual = arrange(here, Arrange::Everywhere);
    assert_eq!(whens(&edit(usual, Some(0), NotLastBar)), [NotLastBar]);
    let usual = arrange(changed, Arrange::Everywhere);
    assert_eq!(
        whens(&edit(usual, Some(0), NotLastBar)),
        [NotLastBar, LastBar]
    );
}

#[test]
fn as_loud_in_all_parts_takes_the_bars_with_it() {
    let copy = arrange(song(2, vec![layer(every_bar(2), Always)]), Arrange::Copy);
    let one = when(when(copy, Some(0), LastBar), BEAT, NotLastBar);
    let all = one
        .changed(Change::LevelEverywhere { layer: Some(0) })
        .changed(Change::LevelEverywhere { layer: BEAT });
    assert!(all.all_layers().all(|layer| layer.when == LastBar));
    let beats = [&all.before[0].beat, &all.beat];
    let wanted = Level {
        when: NotLastBar,
        ..Level::default()
    };
    assert_eq!(beats, [&wanted; 2]);
}

#[test]
fn a_kept_loop_is_heard_in_every_bar_of_another_song() {
    let fill = song(2, vec![layer(every_bar(2), LastBar)]);
    let (_, kept) = fill.kept(Some(0)).unwrap();
    assert_eq!(kept.layers[0].when, Always);
}

#[test]
fn the_files_of_all_layers_have_the_fills_and_are_together_the_song() {
    let voices = vec![hum(2, NotLastBar), layer(every_bar(2), LastBar)];
    let song = times(song(2, voices), 2);
    let whole = sound(&song);
    let files: Vec<_> = song.stems().iter().map(|stem| sound(&stem.song)).collect();
    assert_eq!(bars_heard(&files[0]), [0, 1, 2]);
    assert_eq!(bars_heard(&files[1]), [3]);
    for (at, x) in whole.iter().enumerate() {
        let parts = files.iter().filter_map(|file| file.get(at));
        let sum: f32 = parts.map(|x| x.atanh()).sum();
        assert!((sum - x.atanh()).abs() < 1e-4, "{at}");
    }
}

fn notes() -> impl Strategy<Value = Vec<Note>> {
    let one = (0_i64..64, 1_i64..8, 48_u8..72);
    prop::collection::vec(one.prop_map(|(at, long, key)| (at, long, key)), 1..8).prop_map(|all| {
        all.into_iter()
            .map(|(at, long, key)| note(at * STEP, long * STEP, key))
            .collect()
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    /// Nothing is lost between the last bar and the others, and nothing is heard twice.
    #[test]
    fn the_last_bar_and_the_others_have_every_note_once(
        notes in notes(),
        bars in 1_u8..5,
        often in 1_u8..4,
        own in prop::option::of(1_u8..4),
    ) {
        let begins = |only| {
            let layers = vec![Layer { bars: own, ..layer(notes.clone(), only) }];
            let mut deck = Deck::new(
                RATE,
                Arc::new(times(song(bars, layers), often)),
                Alone::default(),
            );
            let mut orders = vec![Order::Run { count_in: false, whole: true }];
            let mut heard = Vec::new();
            let mut sound = [0.0; BLOCK];
            for block in 0..usize::from(bars * often) * BAR_FRAMES / BLOCK {
                let mut tell = |what| {
                    if let deck_core::Heard::Loop { note, .. } = what {
                        heard.push((block, note));
                    }
                };
                deck.fill(&mut sound, 1, || orders.pop(), &mut tell);
            }
            heard
        };
        let last = begins(LastBar);
        let mut both = begins(NotLastBar);
        let border = (usize::from(bars * often) - 1) * BAR_FRAMES / BLOCK;
        prop_assert!(both.iter().all(|(block, _)| *block < border));
        // The first tick of a bar can fall at the very end of the block before it.
        prop_assert!(last.iter().all(|(block, _)| *block + 1 >= border));
        both.extend(last);
        prop_assert_eq!(both, begins(Always));
    }
}
