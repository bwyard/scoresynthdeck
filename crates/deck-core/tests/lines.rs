#![allow(clippy::expect_used, clippy::indexing_slicing)]

use deck_core::{
    Alone, BAR, BEAT, Change, Deck, Event, Layer, Line, Order, Point, STEP, Song, render,
};
use std::collections::VecDeque;
use std::f32::consts::TAU;
use std::sync::Arc;

const RATE: u32 = 48_000;
/// One bar at this speed takes two seconds.
const TEMPO: f32 = 120.0;
const BAR_FRAMES: usize = 2 * RATE as usize;

fn point(at: i64, pitch: f32) -> Point {
    Point {
        at,
        pitch,
        volume: 0.8,
    }
}

fn empty() -> Song {
    Song {
        tempo: TEMPO,
        bars: 1,
        ..Song::default()
    }
}

/// A song with these lines, drawn one after the other.
fn drawn(strokes: &[&[Point]]) -> Song {
    strokes
        .iter()
        .fold(empty(), |song, stroke| song.drawn(stroke).expect("a line"))
}

fn sound(song: &Song, times: u16) -> Vec<f32> {
    render(&Arc::new(song.clone()), RATE, times)
}

fn loudest(sound: &[f32]) -> f32 {
    sound.iter().fold(0.0, |top, x| top.max(x.abs()))
}

/// The note that is heard, from how often the sound goes up through zero.
fn note(sound: &[f32]) -> f32 {
    let ups: Vec<usize> = sound
        .windows(2)
        .enumerate()
        .filter(|(_, two)| two[0] < 0.0 && two[1] >= 0.0)
        .map(|(at, _)| at)
        .collect();
    let (first, last) = (ups[0], ups[ups.len() - 1]);
    let hertz = (ups.len() - 1) as f32 * RATE as f32 / (last - first) as f32;
    69.0 + 12.0 * (hertz / 440.0).log2()
}

fn near(heard: f32, wanted: f32) {
    assert!((heard - wanted).abs() < 0.1, "{heard} is not {wanted}");
}

/// The frames of a beat, without its edges.
fn beat(sound: &[f32], beat: usize) -> &[f32] {
    let long = BAR_FRAMES / 4;
    &sound[beat * long + long / 4..(beat + 1) * long - long / 4]
}

#[test]
fn a_line_plays_its_notes_in_time_and_goes_round() {
    let song = drawn(&[&[
        point(BEAT, 60.0),
        point(2 * BEAT, 60.0),
        point(2 * BEAT + 1, 72.0),
        point(3 * BEAT, 72.0),
    ]]);
    let sound = sound(&song, 2);
    for round in [0, 4] {
        assert_eq!(loudest(beat(&sound, round)), 0.0);
        near(note(beat(&sound, round + 1)), 60.0);
        near(note(beat(&sound, round + 2)), 72.0);
        assert!(loudest(beat(&sound, round + 3)) < 1e-3);
    }
}

#[test]
fn a_line_follows_the_tempo_and_keeps_its_pitch() {
    let song = drawn(&[&[point(2 * BEAT, 64.0), point(3 * BEAT, 64.0)]]);
    let slow = sound(&song.changed(Change::Tempo { tempo: 60.0 }), 1);
    assert_eq!(loudest(&slow[..BAR_FRAMES]), 0.0);
    near(
        note(&slow[BAR_FRAMES + 2_000..BAR_FRAMES * 3 / 2 - 2_000]),
        64.0,
    );
}

#[test]
fn what_is_past_a_shorter_loop_is_silent_and_comes_back() {
    let long = Song { bars: 2, ..empty() };
    let song = long
        .drawn(&[point(BAR + BEAT, 60.0), point(BAR + 2 * BEAT, 60.0)])
        .expect("a line");
    let short = song.clone().changed(Change::Bars { bars: 1 });
    assert!(short.is_sound());
    assert_eq!(loudest(&sound(&short, 2)), 0.0);
    let again = short.changed(Change::Bars { bars: 2 });
    assert!(loudest(&sound(&again, 1)) > 0.1);
}

#[test]
fn a_later_line_takes_the_place_of_what_it_covers() {
    let song = drawn(&[
        &[point(0, 60.0), point(BAR, 60.0)],
        &[point(BEAT, 72.0), point(2 * BEAT, 72.0)],
    ]);
    assert_eq!(song.layers.len(), 1);
    assert_eq!(song.layers[0].lines.len(), 3);
    let sound = sound(&song, 1);
    let notes = [0, 1, 2, 3].map(|at| note(beat(&sound, at)).round() as i32);
    assert_eq!(notes, [60, 72, 60, 60]);
}

#[test]
fn a_drawing_goes_on_top_of_what_was_played_before_it() {
    let line = Line::drawn(&[point(0, 60.0), point(BAR, 60.0)], BAR).expect("a line");
    let layer = |muted| Layer {
        muted,
        ..Layer::default().with_line(line.clone())
    };
    let stroke = [point(0, 72.0), point(BEAT, 72.0)];
    for (muted, layers) in [(false, 1), (true, 2)] {
        let song = Song {
            layers: vec![layer(muted)],
            ..empty()
        };
        let song = song.drawn(&stroke).expect("a line");
        assert_eq!(song.layers.len(), layers);
        near(note(beat(&sound(&song, 1), 0)), 72.0);
    }
}

#[test]
fn erasing_leaves_the_rest_and_clearing_leaves_the_beat() {
    let song = drawn(&[&[point(0, 60.0), point(BAR, 60.0)]]).changed(Change::Step {
        part: 1,
        step: 0,
        note: Some(33),
    });
    let part = Change::Erase {
        from: BEAT,
        to: 3 * BEAT,
    };
    let erased = song.clone().changed(part);
    assert_eq!(erased.layers[0].lines.len(), 2);
    let sound = sound(&erased, 1);
    assert!(loudest(beat(&sound, 2)) < 1e-3 && loudest(beat(&sound, 3)) > 0.1);
    let all = song.clone().changed(Change::Erase { from: 0, to: BAR });
    let cleared = song.changed(Change::ClearLines);
    for song in [all, cleared] {
        assert!(song.layers.is_empty() && !song.is_empty());
    }
}

#[test]
fn erasing_backwards_takes_away_the_same() {
    let song = drawn(&[&[point(0, 60.0), point(BAR, 60.0)]]);
    let (from, to) = (BEAT, 3 * BEAT);
    let erased = song.clone().changed(Change::Erase { from, to });
    let back = song.changed(Change::Erase { from: to, to: from });
    assert_eq!(back, erased);
}

#[test]
fn a_line_played_past_the_end_is_heard_on_both_sides() {
    let hand = [point(3 * BEAT, 64.0), point(5 * BEAT, 64.0)];
    let layer = Line::played(&hand, BAR)
        .into_iter()
        .fold(Layer::default(), Layer::with_line);
    let song = Song {
        layers: vec![layer],
        ..empty()
    };
    let sound = sound(&song, 2);
    near(note(beat(&sound, 0)), 64.0);
    assert!(loudest(beat(&sound, 1)) < 1e-3 && loudest(beat(&sound, 2)) < 1e-3);
    // No gap where the loop begins again.
    let two_waves = RATE as usize / 150;
    let quietest = 0.9 * loudest(beat(&sound, 0));
    let seam = &sound[BAR_FRAMES * 7 / 8..BAR_FRAMES * 9 / 8];
    assert!(
        seam.chunks(two_waves)
            .all(|part| loudest(part) > quietest || part.len() < two_waves)
    );
    near(note(seam), 64.0);
}

#[test]
fn a_dot_is_heard_and_is_soon_over() {
    let sound = sound(&drawn(&[&[point(BEAT, 72.0)]]), 1);
    assert_eq!(loudest(beat(&sound, 0)), 0.0);
    assert!(loudest(&sound[BAR_FRAMES / 4..BAR_FRAMES * 5 / 16]) > 0.1);
    assert!(loudest(beat(&sound, 2)) < 1e-3);
}

#[test]
fn a_muted_line_is_silent_and_stays_when_others_are_cleared() {
    let song = drawn(&[&[point(0, 60.0), point(BAR, 60.0)]]);
    let muted = song.changed(Change::Mute {
        layer: Some(0),
        muted: true,
    });
    assert_eq!(loudest(&sound(&muted, 1)), 0.0);
    assert_eq!(muted.clone().changed(Change::ClearLines), muted);
}

/// Every place where a line begins, ends or jumps, and the place where the loop begins again.
#[test]
fn nothing_clicks() {
    let song = drawn(&[
        &[point(0, 84.0), point(BAR, 50.0)],
        &[point(BEAT, 60.0), point(BEAT + STEP, 84.0)],
        &[point(2 * BEAT, 48.0), point(2 * BEAT + 1, 84.0)],
    ])
    .changed(Change::Erase {
        from: 3 * BEAT,
        to: 3 * BEAT + STEP,
    });
    let sound = sound(&song, 3);
    let steepest = sound
        .windows(2)
        .fold(0.0_f32, |most, two| most.max((two[1] - two[0]).abs()));
    // The highest note by itself moves this fast at most. The loudest of the theremin is 0.6, and
    // the deck plays everything at half.
    let hertz = 440.0 * ((84.0_f32 - 69.0) / 12.0).exp2();
    let highest = 0.8 * 0.6 * 0.5 * TAU * hertz / RATE as f32 * 1.96 / 1.42;
    assert!(
        steepest <= highest * 1.05,
        "{steepest} is more than {highest}"
    );
    assert!(sound.last().is_some_and(|last| last.abs() < 1e-4));
}

#[test]
fn stopping_and_letting_go_leave_no_sound() {
    let song = drawn(&[&[point(0, 60.0), point(BAR, 60.0)]]);
    let mut deck = Deck::new(RATE, Arc::new(song), Alone::default());
    let mut listen = |orders: Vec<Order>, frames: usize| {
        let mut orders = VecDeque::from(orders);
        let mut sound = vec![0.0; frames];
        deck.fill(&mut sound, 1, || orders.pop_front(), |_| {});
        loudest(&sound[frames / 2..])
    };
    let hand = |volume| {
        Order::Play(Event::Drawing {
            pitch: 70.0,
            volume,
        })
    };
    assert!(
        listen(
            vec![
                Order::Click(false),
                Order::Run {
                    count_in: false,
                    whole: false
                }
            ],
            24_000
        ) > 0.1
    );
    assert!(listen(vec![Order::Stop], 48_000) < 1e-6);
    assert!(listen(vec![hand(0.8)], 24_000) > 0.1);
    assert!(listen(vec![hand(0.0)], 48_000) < 1e-6);
}

#[test]
fn it_counts_in_without_the_line() {
    let song = drawn(&[&[point(0, 60.0), point(BAR, 60.0)]]);
    let mut deck = Deck::new(RATE, Arc::new(song), Alone::default());
    let mut orders = VecDeque::from([Order::Run {
        count_in: true,
        whole: false,
    }]);
    let mut sound = vec![0.0; BAR_FRAMES * 5 / 4];
    deck.fill(&mut sound, 1, || orders.pop_front(), |_| {});
    // Between two clicks.
    assert!(loudest(&sound[BAR_FRAMES / 8..BAR_FRAMES / 4 - 100]) < 1e-3);
    assert!(loudest(&sound[BAR_FRAMES + BAR_FRAMES / 8..]) > 0.1);
}
