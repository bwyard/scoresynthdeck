//! How loud each layer is, and the beat, beside the groups and everything else.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use deck_core::{
    Alone, Arrange, BAR, Change, Deck, Extra, KEYS, Layer, Level, MixDial, Note, NoteChange, Order,
    Point, Song, Take, Track, first_parts, render,
};
use std::collections::VecDeque;
use std::sync::Arc;

const RATE: u32 = 48_000;
const ORGAN: u8 = 9;
const KICK: u8 = 1;
const BEAT: Option<usize> = None;
const FIRST: Option<usize> = Some(0);

fn loudness(song: &Song, layer: Option<usize>, volume: f32) -> Song {
    song.clone().changed(Change::Loudness { layer, volume })
}

fn mute(song: &Song, layer: Option<usize>, muted: bool) -> Song {
    song.clone().changed(Change::Mute { layer, muted })
}

fn loudest(sound: &[f32]) -> f32 {
    sound.iter().fold(0.0, |top, x| top.max(x.abs()))
}

fn steepest(sound: &[f32]) -> f32 {
    let jumps = sound.windows(2).map(|two| (two[1] - two[0]).abs());
    jumps.fold(0.0, f32::max)
}

/// Without all the numbers when it is not.
fn is_same(one: &[f32], other: &[f32]) -> bool {
    one == other
}

/// What the voices made before the last step, which keeps loud chords from crackling.
fn bare(sound: &[f32]) -> Vec<f32> {
    sound.iter().map(|x| x.atanh()).collect()
}

/// One bar in two seconds.
fn song(layers: Vec<Layer>) -> Song {
    Song {
        tempo: 120.0,
        bars: 1,
        layers,
        ..Song::default()
    }
}

fn organ(at: i64, note: u8) -> Layer {
    let voice = deck_core::Part {
        sound: ORGAN,
        ..first_parts()[0]
    };
    Layer {
        notes: vec![Note {
            at,
            length: BAR - at,
            part: KEYS,
            note,
            velocity: 0.8,
            voice,
            extra: Extra::default(),
        }],
        ..Layer::default()
    }
}

fn hummed() -> Layer {
    let sound: Vec<f32> = (0..RATE * 2)
        .map(|n| (n as f32 * 0.02).sin() * 0.5)
        .collect();
    Layer {
        take: Some(Take {
            id: 1,
            ticks: BAR,
            sample_rate: RATE,
            sound: sound.into(),
        }),
        ..Layer::default()
    }
}

fn line() -> Layer {
    let point = |at| Point {
        at,
        pitch: 60.0,
        volume: 0.8,
    };
    let drawn = song(vec![]).drawn(&[point(0), point(BAR)]).unwrap();
    drawn.layers[0].clone()
}

fn kicks() -> Song {
    (0..16).step_by(4).fold(song(vec![]), |song, step| {
        song.changed(Change::Step {
            part: KICK,
            step,
            note: Some(33),
        })
    })
}

/// What is heard while it plays, with another song after a while.
fn swapped(first: &Song, next: &Song) -> Vec<f32> {
    let run = Order::Run {
        count_in: false,
        whole: false,
    };
    let mut deck = Deck::new(RATE, Arc::new(first.clone()), Alone::default());
    let mut play = |orders: Vec<Order>, frames| {
        let mut orders = VecDeque::from(orders);
        let mut sound = vec![0.0; frames];
        deck.fill(&mut sound, 1, || orders.pop_front(), |_| {});
        sound
    };
    let before = play(vec![Order::Click(false), run], 24_000);
    let after = play(vec![Order::Song(Arc::new(next.clone()))], 24_000);
    [before, after].concat()
}

#[test]
fn as_loud_as_it_was_made_every_sample_stays_the_same() {
    for song in [
        kicks(),
        song(vec![organ(0, 48)]),
        song(vec![hummed()]),
        song(vec![line()]),
    ] {
        let first = render(&Arc::new(song.clone()), RATE, 1);
        assert!(loudest(&first) > 0.05);
        for layer in [BEAT, FIRST] {
            let there_and_back = loudness(&loudness(&song, layer, 0.3), layer, 1.0);
            assert_eq!(there_and_back, song);
            assert!(is_same(&render(&Arc::new(there_and_back), RATE, 1), &first));
        }
    }
}

#[test]
fn half_as_loud_is_half_of_the_sound_and_nothing_is_silent() {
    for (song, layer) in [
        (kicks(), BEAT),
        (song(vec![organ(0, 48)]), FIRST),
        (song(vec![hummed()]), FIRST),
        (song(vec![line()]), FIRST),
    ] {
        let sound = |volume| bare(&render(&Arc::new(loudness(&song, layer, volume)), RATE, 1));
        let (full, half) = (sound(1.0), sound(0.5));
        let pairs = || full.iter().zip(&half);
        assert!(pairs().all(|(full, half)| (full * 0.5 - half).abs() < 1e-4));
        assert_eq!(loudest(&sound(0.0)), 0.0);
        assert!(loudest(&sound(2.0)) > loudest(&full) * 1.8);
    }
}

#[test]
fn it_goes_together_with_the_groups() {
    let song = song(vec![hummed()]);
    let half = |song: Song| {
        song.changed(Change::Mix {
            dial: MixDial::Two,
            value: 0.5,
        })
    };
    let quarter = bare(&render(
        &Arc::new(half(loudness(&song, FIRST, 0.5))),
        RATE,
        1,
    ));
    let full = bare(&render(&Arc::new(song), RATE, 1));
    let mut pairs = full.iter().zip(&quarter);
    assert!(pairs.all(|(full, quarter)| (full * 0.25 - quarter).abs() < 1e-4));
}

#[test]
fn a_volume_that_changes_while_it_sounds_does_not_crackle() {
    for (song, layer) in [
        (song(vec![organ(0, 48)]), FIRST),
        (song(vec![hummed()]), FIRST),
        (song(vec![line()]), FIRST),
    ] {
        let steady = steepest(&swapped(&song, &song));
        for next in [
            loudness(&song, layer, 0.0),
            loudness(&song, layer, 0.4),
            mute(&song, layer, true),
        ] {
            let moved = steepest(&swapped(&song, &next));
            assert!(moved < steady * 1.3, "{moved} and {steady}");
        }
    }
}

#[test]
fn a_beat_that_is_off_is_silent_and_keeps_its_steps() {
    let off = mute(&kicks(), BEAT, true);
    assert_eq!(loudest(&render(&Arc::new(off.clone()), RATE, 1)), 0.0);
    assert_eq!(mute(&off, BEAT, false), kicks());
    // It is heard when somebody asks for only that beat.
    let mut deck = Deck::new(RATE, Arc::new(off), Alone::default());
    let only = Order::Only(Some(Track::Beat { part: KICK }));
    let run = Order::Run {
        count_in: false,
        whole: false,
    };
    let mut orders = VecDeque::from([Order::Click(false), only, run]);
    let mut sound = vec![0.0; 9_600];
    deck.fill(&mut sound, 1, || orders.pop_front(), |_| {});
    assert!(loudest(&sound) > 0.05);
}

#[test]
fn each_part_has_its_own_until_it_is_for_everywhere() {
    let copy = Change::Arrange { how: Arrange::Copy };
    let two = Song {
        layers: vec![organ(0, 48), organ(960, 60), hummed()],
        ..kicks()
    }
    .changed(copy);
    let soft = loudness(&mute(&two, BEAT, true), Some(1), 0.5);
    let first = |song: &Song| {
        let volumes: Vec<f32> = song.before[0].layers.iter().map(|it| it.volume).collect();
        (volumes, song.before[0].beat)
    };
    let as_made = Level::default();
    assert_eq!(first(&soft), (vec![1.0; 3], as_made));
    // The second organ is not the first one.
    let everywhere = soft.changed(Change::LevelEverywhere { layer: Some(1) });
    assert_eq!(first(&everywhere), (vec![1.0, 0.5, 1.0], as_made));
    let everywhere = everywhere.changed(Change::LevelEverywhere { layer: BEAT });
    assert!(first(&everywhere).1.muted);
    // An empty layer is like no other.
    let empty = everywhere.changed(Change::NewLayer);
    let nothing = Change::LevelEverywhere { layer: Some(3) };
    assert_eq!(empty.clone().changed(nothing), empty);
}

#[test]
fn a_note_that_is_only_tried_is_as_loud_as_its_layer() {
    let song = song(vec![organ(0, 48)]);
    let how = NoteChange::Pitch {
        layer: 0,
        index: 0,
        note: 50,
    };
    let tried = |song: Song| {
        let order = Order::Hear(song.changed_note(how).unwrap(), song.route_of_note(how));
        let mut orders = VecDeque::from([order]);
        let mut deck = Deck::new(RATE, Arc::new(song), Alone::default());
        let mut sound = vec![0.0; 9_600];
        deck.fill(&mut sound, 1, || orders.pop_front(), |_| {});
        loudest(&bare(&sound))
    };
    let (full, half) = (tried(song.clone()), tried(loudness(&song, FIRST, 0.5)));
    assert!((full * 0.5 - half).abs() < 1e-3, "{full} and {half}");
    assert_eq!(tried(loudness(&song, FIRST, 0.0)), 0.0);
}

#[test]
fn a_layer_that_is_taken_out_leaves_the_others() {
    let song = song(vec![organ(0, 48), hummed(), organ(960, 60)]);
    let take_out = |layer| Change::RemoveLayer { layer };
    let left = song.clone().changed(take_out(1));
    assert_eq!(left.layers, [organ(0, 48), organ(960, 60)]);
    assert_eq!(song.clone().changed(take_out(3)), song);
}

#[test]
fn nonsense_changes_nothing_and_no_volume_goes_too_far() {
    let song = song(vec![organ(0, 48)]);
    assert_eq!(loudness(&song, FIRST, f32::NAN), song);
    assert_eq!(loudness(&song, Some(7), 0.5), song);
    assert_eq!(mute(&song, Some(7), true), song);
    let nobody = Change::LevelEverywhere { layer: Some(7) };
    assert_eq!(song.clone().changed(nobody), song);
    assert_eq!(loudness(&song, FIRST, 9.0).layers[0].volume, 2.0);
    assert_eq!(loudness(&song, BEAT, -1.0).beat.volume, 0.0);
    let broken = |volume| Song {
        layers: vec![Layer {
            volume,
            ..organ(0, 48)
        }],
        ..song.clone()
    };
    assert!(broken(2.0).is_sound());
    assert!(!broken(2.1).is_sound() && !broken(f32::NAN).is_sound());
}
