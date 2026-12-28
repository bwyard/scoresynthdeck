//! How a part ends before the next one begins: with a silence, a fade or a rise.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use deck_core::{
    Alone, Arrange, BAR, BLOCK, Change, Deck, Ending, EndingKind, Layer, Order, Song, Take, render,
};
use proptest::prelude::*;
use std::f32::consts::TAU;
use std::sync::Arc;

const RATE: u32 = 48_000;
/// At 240 beats in a minute.
const BAR_FRAMES: usize = RATE as usize;
const BEAT_FRAMES: usize = BAR_FRAMES / 4;
/// The voices are a little louder than this when nothing ends.
const FULL: f32 = 0.14;
/// How long it takes to go silent.
const CLOSING: usize = 300;

use EndingKind::{Fade, Rise, Silence};

fn ends(kind: EndingKind, beats: u8) -> Ending {
    Ending { kind, beats }
}

fn arrange(song: Song, how: Arrange) -> Song {
    song.changed(Change::Arrange { how })
}

fn ending(song: Song, place: usize, ending: impl Into<Option<Ending>>) -> Song {
    arrange(
        song,
        Arrange::Ending {
            place,
            ending: ending.into(),
        },
    )
}

/// A voice that never pauses, so that everything that happens to it can be heard. It goes round without a
/// click.
fn hum(id: u64, bars: u8, waves_in_a_bar: usize) -> Layer {
    let wave = |at: usize| (at * waves_in_a_bar % BAR_FRAMES) as f32 / BAR_FRAMES as f32;
    let sound = (0..usize::from(bars) * BAR_FRAMES).map(|at| (wave(at) * TAU).sin() * 0.3);
    Layer {
        take: Some(Take {
            id,
            ticks: i64::from(bars) * BAR,
            sample_rate: RATE,
            sound: sound.collect(),
        }),
        ..Layer::default()
    }
}

/// Two bars, and then one of a higher voice.
fn two_parts() -> Song {
    let first = Song {
        tempo: 240.0,
        bars: 2,
        layers: vec![hum(1, 2, 230)],
        ..Song::default()
    };
    Song {
        bars: 1,
        layers: vec![hum(2, 1, 380)],
        ..arrange(first, Arrange::Copy)
    }
}

fn sound(song: &Song) -> Vec<f32> {
    render(&Arc::new(song.clone()), RATE, 1)
}

fn loudest(sound: &[f32]) -> f32 {
    sound.iter().fold(0.0, |most, x| most.max(x.abs()))
}

/// The biggest step from one sample to the next. A click is a big one.
fn roughest(sound: &[f32]) -> f32 {
    sound
        .windows(2)
        .fold(0.0, |most, x| most.max((x[1] - x[0]).abs()))
}

#[test]
fn before_a_silence_all_is_as_it_was_and_the_next_part_begins_at_once() {
    let plain = sound(&two_parts());
    let song = sound(&ending(two_parts(), 0, ends(Silence, 1)));
    let silence = 2 * BAR_FRAMES - BEAT_FRAMES;
    assert_eq!(song[..silence - BLOCK], plain[..silence - BLOCK]);
    assert_eq!(loudest(&song[silence + CLOSING..2 * BAR_FRAMES]), 0.0);
    // A recording takes 15 ms to begin without a click.
    let next = 2 * BAR_FRAMES + 1_500;
    assert!(loudest(&song[2 * BAR_FRAMES..next]) > 0.1);
    let is_same = |(a, b): (&f32, &f32)| (a - b).abs() < 1e-4;
    assert!(song[next..].iter().zip(&plain[next..]).all(is_same));
    assert!(roughest(&song) < 0.01, "{}", roughest(&song));
}

#[test]
fn a_fade_gets_softer_until_it_is_silent() {
    let song = sound(&ending(two_parts(), 0, ends(Fade, 4)));
    let fading: Vec<f32> = song[BAR_FRAMES..2 * BAR_FRAMES]
        .chunks(BEAT_FRAMES / 2)
        .map(loudest)
        .collect();
    assert!(fading.windows(2).all(|x| x[1] < x[0]), "{fading:?}");
    assert!(fading[7] < 0.01, "{fading:?}");
    assert!(loudest(&song[2 * BAR_FRAMES + 1_500..]) > FULL);
    assert!(roughest(&song) < 0.01);
}

#[test]
fn a_song_can_fade_out_and_nothing_comes_after_it() {
    let held = Song {
        layers: vec![hum(1, 1, 230)],
        tempo: 240.0,
        bars: 1,
        ..Song::default()
    };
    let song = ending(held, 0, ends(Fade, 4));
    assert!(song.is_arranged());
    let sound = sound(&song);
    assert!(sound.len() <= BAR_FRAMES + 2 * BLOCK, "{}", sound.len());
    assert!(loudest(&sound[BAR_FRAMES - 100..]) < 1e-3);
}

#[test]
fn a_long_note_does_not_come_back_after_a_silence() {
    let with_note = |song: Song| {
        let note = deck_core::Note {
            at: 0,
            length: 2 * BAR,
            part: 0,
            note: 48,
            velocity: 0.9,
            voice: deck_core::first_parts()[0],
            extra: deck_core::Extra::default(),
        };
        let layers = vec![Layer {
            notes: vec![note],
            ..Layer::default()
        }];
        arrange(Song { layers, ..song }, Arrange::Copy)
    };
    let first = with_note(Song {
        tempo: 240.0,
        bars: 2,
        ..Song::default()
    });
    let song = Song {
        layers: Vec::new(),
        ..first
    };
    let after = 2 * BAR_FRAMES + BLOCK;
    assert!(loudest(&sound(&song)[after..]) > 0.0);
    for kind in [Silence, Fade] {
        let ended = sound(&ending(song.clone(), 0, ends(kind, 4)));
        assert_eq!(loudest(&ended[after..]), 0.0, "{kind:?}");
    }
}

#[test]
fn a_rise_is_only_before_the_next_part_and_gets_louder() {
    let quiet = arrange(
        Song {
            tempo: 240.0,
            bars: 2,
            ..Song::default()
        },
        Arrange::Copy,
    );
    let song = sound(&ending(quiet, 0, ends(Rise, 4)));
    assert_eq!(loudest(&song[..BAR_FRAMES - BLOCK]), 0.0);
    let beats: Vec<f32> = song[BAR_FRAMES..2 * BAR_FRAMES]
        .chunks(BEAT_FRAMES)
        .map(loudest)
        .collect();
    assert!(beats.windows(2).all(|x| x[1] > x[0]), "{beats:?}");
    assert!((0.1..0.9).contains(&beats[3]), "{beats:?}");
    assert_eq!(loudest(&song[2 * BAR_FRAMES + 2 * CLOSING..]), 0.0);
}

#[test]
fn an_ending_comes_after_the_last_time_only() {
    let twice = arrange(two_parts(), Arrange::Times { place: 0, times: 2 });
    let song = sound(&ending(twice, 0, ends(Silence, 1)));
    let end_of = |bar: usize| &song[bar * BAR_FRAMES - BEAT_FRAMES + CLOSING..bar * BAR_FRAMES];
    assert!(loudest(end_of(2)) > FULL);
    assert_eq!(loudest(end_of(4)), 0.0);
}

#[test]
fn an_ending_that_is_longer_than_its_place_takes_all_of_it() {
    let song = sound(&ending(two_parts(), 1, ends(Fade, 32)));
    assert!(loudest(&song[BAR_FRAMES..2 * BAR_FRAMES]) > FULL);
    let last: Vec<f32> = song[2 * BAR_FRAMES..3 * BAR_FRAMES]
        .chunks(BEAT_FRAMES)
        .map(loudest)
        .collect();
    assert!(
        last[0] > FULL && last.windows(2).all(|x| x[1] < x[0]),
        "{last:?}"
    );
}

#[test]
fn one_loop_with_an_ending_is_a_song_and_without_it_a_loop_again() {
    let loop_of_one = Song {
        tempo: 240.0,
        ..Song::default()
    };
    let ended = ending(loop_of_one.clone(), 0, ends(Fade, 4));
    assert!(ended.is_arranged() && ended.has_endings() && ended.is_sound());
    assert_eq!(ending(ended, 0, None), loop_of_one);
}

#[test]
fn an_ending_stays_within_its_limits_and_needs_a_place() {
    let beats = |beats| ending(two_parts(), 0, ends(Rise, beats)).order[0].ending;
    assert_eq!(beats(0), Some(ends(Rise, 1)));
    assert_eq!(beats(255), Some(ends(Rise, 64)));
    assert_eq!(ending(two_parts(), 2, ends(Rise, 4)), two_parts());
    for beats in [0, 65] {
        let mut song = two_parts();
        song.order[0].ending = Some(ends(Fade, beats));
        assert!(!song.is_sound(), "{beats}");
    }
}

#[test]
fn a_rise_has_a_file_of_its_own_and_all_files_together_are_the_song() {
    let mut song = ending(two_parts(), 0, ends(Rise, 4));
    song = ending(song, 1, ends(Fade, 2));
    let stems = song.stems();
    assert_eq!(stems.last().unwrap().name, "Rise");
    assert_eq!(stems.iter().filter(|stem| stem.name == "Rise").count(), 1);
    let whole = sound(&song);
    let parts: Vec<_> = stems.iter().map(|stem| sound(&stem.song)).collect();
    for (at, x) in whole.iter().enumerate() {
        let sum: f32 = parts
            .iter()
            .filter_map(|part| part.get(at))
            .map(|x| x.atanh())
            .sum();
        assert!((sum - x.atanh()).abs() < 1e-4, "{at}: {sum} and {x}");
    }
    let plain = two_parts().stems();
    assert!(plain.iter().all(|stem| stem.name != "Rise"));
}

type Heard = Vec<f32>;

fn hear(deck: &mut Deck<Alone>, orders: &[Order], frames: usize) -> Heard {
    let mut orders: Vec<Order> = orders.iter().rev().cloned().collect();
    let mut sound = vec![0.0; frames / BLOCK * BLOCK];
    deck.fill(&mut sound, 1, || orders.pop(), |_| {});
    sound
}

fn whole() -> Order {
    Order::RunFrom {
        from: 0,
        place: Some(0),
    }
}

fn deck(song: &Song) -> Deck<Alone> {
    let mut deck = Deck::new(RATE, Arc::new(song.clone()), Alone::default());
    hear(&mut deck, &[Order::Click(false)], BLOCK);
    deck
}

#[test]
fn stopping_in_a_fade_never_makes_it_louder_and_the_next_start_is_as_loud_as_ever() {
    let song = ending(two_parts(), 0, ends(Fade, 4));
    let mut deck = deck(&song);
    hear(&mut deck, &[whole()], BAR_FRAMES + BAR_FRAMES * 3 / 4);
    let before = loudest(&hear(&mut deck, &[], 1_000));
    let after = hear(&mut deck, &[Order::Stop], BAR_FRAMES);
    assert!(loudest(&after) <= before * 1.05, "{before}");
    assert!(loudest(&hear(&mut deck, &[whole()], BEAT_FRAMES)) > FULL);
}

#[test]
fn an_ending_can_be_changed_while_it_plays_without_a_click() {
    let plain = two_parts();
    let ended = |kind| Order::Song(Arc::new(ending(plain.clone(), 0, ends(kind, 4))));
    let mut deck = deck(&plain);
    let mut heard = hear(&mut deck, &[whole()], BAR_FRAMES + BEAT_FRAMES);
    heard.extend(hear(&mut deck, &[ended(Silence)], BEAT_FRAMES));
    assert_eq!(loudest(&heard[heard.len() - 1_000..]), 0.0);
    heard.extend(hear(&mut deck, &[ended(Fade)], BEAT_FRAMES / 2));
    assert!((0.02..0.13).contains(&loudest(&heard[heard.len() - 1_000..])));
    heard.extend(hear(
        &mut deck,
        &[Order::Song(Arc::new(plain.clone()))],
        BEAT_FRAMES / 4,
    ));
    assert!(loudest(&heard[heard.len() - 1_000..]) > FULL);
    assert!(roughest(&heard) < 0.01, "{}", roughest(&heard));
}

#[test]
fn while_only_the_open_part_goes_round_it_has_no_ending() {
    let song = ending(two_parts(), 1, ends(Silence, 4));
    let mut deck = deck(&song);
    let run = Order::Run {
        count_in: false,
        whole: false,
    };
    assert!(loudest(&hear(&mut deck, &[run], BAR_FRAMES)[BEAT_FRAMES..]) > FULL);
}

fn any_ending() -> impl Strategy<Value = Option<Ending>> {
    let kind = prop_oneof![Just(Silence), Just(Rise), Just(Fade)];
    prop::option::of((kind, 1_u8..20).prop_map(|(kind, beats)| Ending { kind, beats }))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    /// It stays as long as it was, never gets out of range, never clicks, and nothing changes before.
    #[test]
    fn an_ending_only_changes_the_end_of_its_own_place(
        first in any_ending(),
        last in any_ending(),
        times in 1_u8..3,
    ) {
        let plain = arrange(two_parts(), Arrange::Times { place: 0, times });
        let song = ending(ending(plain.clone(), 0, first), 1, last);
        prop_assert!(song.is_sound());
        prop_assert!((song.minutes(1) - plain.minutes(1)).abs() < 1e-9);
        let (plain, heard) = (sound(&plain), sound(&song));
        let begin = usize::from(times) * 2 * BAR_FRAMES;
        let length = |ending: Option<Ending>| {
            ending.map_or(0, |it| usize::from(it.beats) * BEAT_FRAMES)
        };
        let same = begin.saturating_sub(length(first) + BLOCK);
        prop_assert_eq!(&heard[..same], &plain[..same]);
        prop_assert!(heard.iter().all(|x| x.is_finite() && x.abs() <= 1.0));
        let has_rise = [first, last].iter().flatten().any(|it| it.kind == Rise);
        prop_assert!(has_rise || roughest(&heard) < 0.01);
        let after = begin + 1_500..begin + BAR_FRAMES - length(last).min(BAR_FRAMES);
        if after.start < after.end {
            let (a, b) = (&heard[after.clone()], &plain[after]);
            prop_assert!(a.iter().zip(b).all(|(a, b)| (a - b).abs() < 2e-3));
        }
    }
}
