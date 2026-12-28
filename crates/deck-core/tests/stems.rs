//! A song taken apart into its layers: nothing is lost, and nothing is in it twice.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use deck_core::{
    Arrange, BAR, Change, Event, Extra, Layer, Note, Part, Point, STEP, Song, Take, changed,
    first_parts, render,
};
use proptest::prelude::*;
use std::sync::Arc;

const RATE: u32 = 48_000;

fn voice(sound: u8) -> Part {
    changed(first_parts(), Event::Sound { part: 0, sound })[0]
}

fn layer(sound: u8, note: u8, at: i64) -> Layer {
    let note = Note {
        at,
        length: STEP,
        part: 0,
        note,
        velocity: 0.8,
        voice: voice(sound),
        extra: Extra::default(),
    };
    Layer {
        notes: vec![note],
        ..Layer::default()
    }
}

fn line(from: i64, to: i64, pitch: f32) -> Layer {
    let point = |at| Point {
        at,
        pitch,
        volume: 0.8,
    };
    let song = Song {
        bars: 1,
        ..Song::default()
    };
    song.drawn(&[point(from), point(to)]).unwrap().layers[0].clone()
}

fn song(layers: Vec<Layer>) -> Song {
    Song {
        bars: 1,
        tempo: 160.0,
        layers,
        ..Song::default()
    }
}

fn names(song: &Song) -> Vec<String> {
    song.stems().into_iter().map(|stem| stem.name).collect()
}

fn arrange(song: Song, how: Arrange) -> Song {
    song.changed(Change::Arrange { how })
}

fn kick(song: Song) -> Song {
    song.changed(Change::Step {
        part: 1,
        step: 0,
        note: Some(33),
    })
}

#[test]
fn the_same_layer_of_every_part_is_one_file_in_the_order_they_are_heard() {
    let verse = song(vec![layer(3, 60, 0), layer(5, 60, 0)]);
    let copy = arrange(verse, Arrange::Copy);
    let chorus = Song {
        layers: vec![layer(5, 72, 0), layer(7, 60, 0)],
        ..copy
    };
    let [three, five, seven] = [3, 5, 7].map(|sound| deck_core::name_of(&voice(sound)));
    let wanted = |names: [&str; 3]| {
        [
            format!("1 {}", names[0]),
            format!("2 {}", names[1]),
            format!("3 {}", names[2]),
        ]
    };
    assert_eq!(names(&chorus), wanted([three, five, seven]));
    // With the chorus first, its layers are first.
    let turned = arrange(chorus, Arrange::Move { from: 1, to: 0 });
    assert_eq!(names(&turned), wanted([five, seven, three]));
}

#[test]
fn a_layer_is_only_off_when_it_is_heard_nowhere() {
    let verse = arrange(kick(song(vec![layer(3, 60, 0)])), Arrange::Copy);
    let off = |song: &Song| {
        song.stems()
            .iter()
            .map(|stem| stem.is_off)
            .collect::<Vec<_>>()
    };
    let mute = |song: Song, layer| song.changed(Change::Mute { layer, muted: true });
    let here = mute(mute(verse, Some(0)), None);
    assert_eq!(off(&here), [false, false]);
    let everywhere = [Some(0), None].into_iter().fold(here, |song, layer| {
        song.changed(Change::LevelEverywhere { layer })
    });
    assert_eq!(off(&everywhere), [true, true]);
}

#[test]
fn what_is_empty_has_no_file() {
    assert_eq!(names(&song(vec![])), [] as [&str; 0]);
    assert_eq!(names(&kick(song(vec![Layer::default()]))), ["Beat"]);
}

#[test]
fn many_sounds_in_one_layer_do_not_make_the_name_too_long() {
    let notes = (0..12).map(|sound| layer(sound, 60, 0).notes[0]).collect();
    let name = &names(&song(vec![Layer {
        notes,
        ..Layer::default()
    }]))[0];
    assert!(name.ends_with(" and more") && name.len() < 80, "{name}");
}

/// Two lines are never heard together. The one below is silent where the other covers it, in its file too.
#[test]
fn a_line_that_is_covered_in_the_song_is_covered_in_its_file() {
    let both = song(vec![line(0, BAR - 1, 60.0), line(0, BAR / 2, 72.0)]);
    let stems = both.stems();
    assert_eq!(names(&both), ["1 Theremin", "2 Theremin 2"]);
    let sound = |song: &Song| render(&Arc::new(song.clone()), RATE, 1);
    let below = sound(&stems[0].song);
    let loudest = |sound: &[f32]| sound.iter().fold(0.0_f32, |top, x| top.max(x.abs()));
    // A bar takes a second and a half. The first moments are left out, where it still fades.
    assert!(loudest(&below[9_600..34_000]) < 1e-3);
    assert!(loudest(&below[40_000..70_000]) > 0.05);
    // One that is off covers nothing.
    let off = both.changed(Change::Mute {
        layer: Some(1),
        muted: true,
    });
    assert!(loudest(&sound(&off.stems()[0].song)[9_600..34_000]) > 0.05);
}

/// Everything that is heard, with its part of the song.
fn notes_of(song: &Song) -> Vec<(usize, i64, u8, f32)> {
    let open = song.open();
    let sections = 0..=open + song.after.len();
    let mut all: Vec<_> = sections
        .flat_map(|section| {
            let there = arrange(song.clone(), Arrange::Open { section });
            let layers = there.layers.into_iter().filter(|layer| !layer.muted);
            layers
                .flat_map(|layer| {
                    let volume = layer.volume;
                    layer.notes.into_iter().map(move |note| (note, volume))
                })
                .map(move |(note, volume)| (section, note.at, note.note, volume))
                .collect::<Vec<_>>()
        })
        .collect();
    all.sort_by(|one, other| one.partial_cmp(other).unwrap());
    all
}

/// Its sound and note, when it begins, whether it is off, how loud it is, whether it is sung and its bars.
type Made = (u8, u8, i64, bool, f32, bool, Option<u8>);

fn songs() -> impl Strategy<Value = Song> {
    let one = (
        0_u8..6,
        40_u8..80,
        0..BAR,
        any::<bool>(),
        0.0_f32..2.0,
        any::<bool>(),
        proptest::option::of(1_u8..4),
    );
    let layers = proptest::collection::vec(one, 0..5);
    let made = |all: Vec<Made>| {
        let layers = all
            .into_iter()
            .map(|(sound, note, at, muted, volume, sings, bars)| {
                let take = Take {
                    id: 1,
                    ticks: BAR,
                    sample_rate: RATE,
                    sound: Arc::from([0.5; 8]),
                };
                Layer {
                    muted,
                    volume,
                    take: sings.then_some(take),
                    bars,
                    ..layer(sound, note, at)
                }
            });
        layers.collect::<Vec<_>>()
    };
    let sections = proptest::collection::vec((layers.prop_map(made), any::<bool>()), 1..4);
    (sections, 0_usize..4, 0_usize..4).prop_map(|(sections, from, to)| {
        let first = Song {
            bars: 1,
            ..Song::default()
        };
        let whole = sections
            .into_iter()
            .enumerate()
            .fold(first, |song, (at, (layers, beats))| {
                let song = if at > 0 {
                    arrange(song, Arrange::Copy)
                } else {
                    song
                };
                let song = Song { layers, ..song };
                if beats { kick(song) } else { song }
            });
        arrange(whole, Arrange::Move { from, to })
    })
}

proptest! {
    #[test]
    fn every_note_is_in_exactly_one_file(song in songs()) {
        let stems = song.stems();
        let mut all: Vec<_> = stems.iter().flat_map(|stem| notes_of(&stem.song)).collect();
        all.sort_by(|one, other| one.partial_cmp(other).unwrap());
        prop_assert_eq!(all, notes_of(&song));
        for stem in &stems {
            prop_assert!(stem.song.is_sound());
            let longer = stem.song.minutes(4) - song.minutes(4);
            prop_assert!(longer.abs() < 1e-9);
            prop_assert_eq!(&stem.song.order, &song.order);
            // What is off is silent, so nothing is missed when it is left out.
            let silent = notes_of(&stem.song).iter().all(|note| note.3 <= 0.0);
            prop_assert!(!stem.is_off || silent);
        }
        let mut names = names(&song);
        names.sort();
        names.dedup();
        prop_assert_eq!(names.len(), stems.len());
    }
}
