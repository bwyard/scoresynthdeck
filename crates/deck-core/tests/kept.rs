//! A loop that is kept, and put in another song.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use deck_core::{
    Arrange, BAR, Change, Event, Extra, Layer, Note, PARTS, Part, Point, STEP, STEPS, Song, Take,
    changed, first_parts, render,
};
use proptest::prelude::*;
use std::sync::Arc;

const RATE: u32 = 48_000;

fn voice(sound: u8) -> Part {
    changed(first_parts(), Event::Sound { part: 0, sound })[0]
}

fn note(at: i64, note: u8, sound: u8) -> Note {
    Note {
        at,
        length: STEP,
        part: 0,
        note,
        velocity: 0.8,
        voice: voice(sound),
        extra: Extra::default(),
    }
}

fn song(bars: u8, tempo: f32, layers: Vec<Layer>) -> Song {
    Song {
        bars,
        tempo,
        layers,
        ..Song::default()
    }
}

fn noted(notes: Vec<Note>) -> Layer {
    Layer {
        notes,
        ..Layer::default()
    }
}

/// A pure tone, one bar long at this tempo.
fn sung(tempo: f32, pitch: f32) -> Layer {
    let frames = (RATE as f32 * 240.0 / tempo) as u32;
    let wave = |at: u32| (at as f32 * pitch * std::f32::consts::TAU / RATE as f32).sin() * 0.5;
    Layer {
        take: Some(Take {
            id: 9,
            ticks: BAR,
            sample_rate: RATE,
            sound: (0..frames).map(wave).collect(),
        }),
        ..Layer::default()
    }
}

fn sound(song: &Song) -> Vec<f32> {
    render(&Arc::new(song.clone()), RATE, 1)
}

fn put(into: Song, from: &Song, layer: Option<usize>) -> Song {
    into.with_kept(from.kept(layer).unwrap().1).unwrap()
}

fn beat(steps: &[(usize, usize, u8)], sounds: &[u8]) -> Song {
    let mut song = song(1, 160.0, vec![]);
    for (part, step, note) in steps {
        song.steps[*part][*step] = Some(*note);
    }
    for (part, sound) in (1_u8..).zip(sounds) {
        song.parts = changed(
            song.parts.as_slice().try_into().unwrap(),
            Event::Sound {
                part,
                sound: *sound,
            },
        )
        .to_vec();
    }
    song
}

#[test]
fn a_layer_is_kept_alone_and_sounds_the_same_in_an_empty_song() {
    let old = song(
        2,
        160.0,
        vec![noted(vec![note(0, 60, 3)]), noted(vec![note(STEP, 67, 9)])],
    );
    let (name, kept) = old.kept(Some(1)).unwrap();
    assert_eq!(name, deck_core::name_of(&voice(9)));
    assert_eq!((kept.layers.len(), kept.bars, kept.tempo), (1, 2, 160.0));
    let new = put(song(2, 160.0, vec![]), &old, Some(1));
    let alone = song(2, 160.0, vec![old.layers[1].clone()]);
    assert_eq!(sound(&new), sound(&alone));
}

#[test]
fn a_beat_brings_its_own_sounds_and_leaves_the_pads_as_they_are() {
    let old = beat(&[(1, 0, 40), (2, 4, 45)], &[9, 11]);
    let new = put(beat(&[], &[3, 4]), &old, None);
    assert_eq!(new.parts, beat(&[], &[3, 4]).parts);
    assert!(new.steps.iter().flatten().all(Option::is_none));
    let voices: Vec<_> = new.layers[0].notes.iter().map(|it| it.voice).collect();
    assert_eq!(voices, old.parts[1..3]);
}

#[test]
fn a_short_loop_goes_round_under_a_longer_part_and_a_long_one_is_kept_whole() {
    let old = song(2, 160.0, vec![noted(vec![note(BAR, 60, 3)])]);
    let round = |bars| put(song(bars, 160.0, vec![]), &old, Some(0));
    assert_eq!(round(2).layers[0].bars, None);
    assert_eq!(round(8).layers[0].bars, Some(2));
    let short = round(1);
    // Its second bar waits for a longer part.
    assert!(sound(&short).iter().all(|x| x.abs() < 1e-6));
    assert_eq!(short.layers[0].notes[0].at, BAR);
    let longer = short.changed(Change::Bars { bars: 4 });
    assert_eq!(longer.layers[0].bars, Some(2));
    assert!(sound(&longer).iter().any(|x| x.abs() > 0.01));
}

#[test]
fn a_layer_that_went_round_by_itself_is_as_long_as_its_round() {
    let mut old = song(4, 160.0, vec![noted(vec![note(0, 60, 3)])]);
    old.layers[0].bars = Some(1);
    assert_eq!(old.kept(Some(0)).unwrap().1.bars, 1);
}

#[test]
fn a_voice_follows_the_speed_and_gets_higher_with_it() {
    let old = song(1, 100.0, vec![sung(100.0, 200.0)]);
    let crossings = |tempo: f32| {
        let new = put(song(1, tempo, vec![]), &old, Some(0));
        let sound = sound(&new);
        let bar = (RATE as f32 * 240.0 / tempo) as usize;
        let up = sound[..bar]
            .windows(2)
            .filter(|x| x[0] <= 0.0 && x[1] > 0.0);
        // In a second.
        up.count() as f32 / bar as f32 * RATE as f32
    };
    assert!((crossings(100.0) - 200.0).abs() < 2.0);
    assert!((crossings(150.0) - 300.0).abs() < 2.0);
    assert!((crossings(50.0) - 100.0).abs() < 2.0);
}

#[test]
fn nothing_is_kept_of_what_is_empty_or_not_there() {
    let empty = song(1, 160.0, vec![Layer::default()]);
    assert_eq!(empty.kept(Some(0)), None);
    assert_eq!(empty.kept(Some(1)), None);
    assert_eq!(empty.kept(None), None);
    assert_eq!(empty.with_kept(song(1, 160.0, vec![])), None);
}

#[test]
fn a_layer_that_is_off_is_on_again_as_loud_as_before() {
    let mut old = song(1, 160.0, vec![noted(vec![note(0, 60, 3)])]);
    old.layers[0].muted = true;
    old.layers[0].volume = 0.4;
    let new = put(song(1, 160.0, vec![]), &old, Some(0));
    assert_eq!((new.layers[0].muted, new.layers[0].volume), (false, 0.4));
}

#[test]
fn a_loop_from_one_place_has_no_ties_to_its_old_song() {
    let arrange = |song: Song, how| {
        let next = song.clone().changed(Change::Arrange { how });
        next.followed_from(&song)
    };
    let twice = arrange(
        song(1, 160.0, vec![noted(vec![note(0, 60, 3)])]),
        Arrange::Again { section: 0 },
    );
    let here = arrange(twice, Arrange::Here { place: 1 });
    assert_ne!(here.layers[0].id, 0);
    let kept = here.kept(Some(0)).unwrap().1;
    assert_eq!((kept.layers[0].id, kept.of, kept.order.len()), (0, None, 0));
}

type Step = (usize, usize, u8);

/// Noise is different every time, so only the other sounds can be compared sample by sample.
fn is_steady(step: Step, sounds: &[u8]) -> bool {
    let one = beat(&[step], sounds);
    sound(&one) == sound(&one)
}

/// A beat in its own song, and as a kept loop in another one.
fn both(steps: &[Step], sounds: &[u8], volume: f32) -> [Song; 2] {
    let mut old = beat(steps, sounds);
    old.beat.volume = volume;
    let mut empty = song(1, 160.0, vec![]);
    // The groups do not count here: both are at full.
    empty.parts.clone_from(&old.parts);
    let new = put(empty, &old, None);
    [old, new]
}

/// Whether every step is a note with the sound of its own pad, and nothing else is in it.
fn has_every_step(old: &Song, new: &Song) -> bool {
    let layer = &new.layers[0];
    let is_step = |note: &Note| {
        let [part, step] = [usize::from(note.part), (note.at / STEP) as usize];
        old.steps[part][step] == Some(note.note)
            && note.voice == old.parts[part]
            && note.velocity.to_bits() == 0.8_f32.to_bits()
    };
    layer.notes.len() == old.steps.iter().flatten().flatten().count()
        && layer.notes.iter().all(is_step)
        && layer.volume.to_bits() == old.beat.volume.to_bits()
}

/// How loud this was could not be compared: a plucked string is six times as loud in one play as in another
/// one of the same song. In 200 plays of each step, both songs were equally loud on average.
#[test]
fn a_kept_beat_with_noise_in_it_is_the_same_beat() {
    let steps = [
        (14, 4, 45),
        (2, 9, 45),
        (2, 12, 52),
        (12, 1, 76),
        (10, 0, 76),
        (13, 11, 43),
        (4, 3, 46),
    ];
    let sounds = [2, 18, 8, 5, 1, 7, 21, 20, 1, 19, 21, 8, 11, 16, 19, 13];
    let [old, new] = both(&steps, &sounds, 1.566_871_4);
    assert!(has_every_step(&old, &new));
    let steady: Vec<Step> = steps
        .into_iter()
        .filter(|step| is_steady(*step, &sounds))
        .collect();
    assert_eq!(steady.len(), 4);
    let [old, new] = both(&steady, &sounds, 1.566_871_4);
    assert_eq!(sound(&old), sound(&new));
}

#[test]
fn a_loop_by_itself_sounds_as_it_will_in_the_song_and_without_the_rest_of_it() {
    let old = song(2, 90.0, vec![noted(vec![note(0, 60, 0), note(BAR, 64, 0)])]);
    let kept = old.kept(Some(0)).unwrap().1;
    let now = beat(&[(1, 0, 40)], &[]).changed(Change::Tempo { tempo: 130.0 });
    let only = now.only_kept(kept.clone()).unwrap();
    let empty = song(2, 130.0, Vec::new());
    assert_eq!(sound(&only), sound(&put(empty, &old, Some(0))));
    assert!(sound(&only).iter().any(|x| x.abs() > 0.01));
    assert_eq!(now.only_kept(Song::default()), None);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    /// It has the speed and the effects of the song, all of the loop, and nothing else.
    #[test]
    fn a_loop_by_itself_is_all_of_the_loop_and_nothing_else(
        notes in proptest::collection::vec((0_i64..8 * BAR, 40_u8..80, 0_u8..24), 1..8),
        (from, to) in (1_u8..=8, 1_u8..=8),
        round in proptest::option::of(1_u8..=8),
        tempo in 40.0_f32..240.0,
    ) {
        let mut layer = noted(notes.into_iter().map(|(at, key, sound)| note(at, key, sound)).collect());
        layer.bars = round;
        let kept = song(from, 90.0, vec![layer]).kept(Some(0)).unwrap().1;
        let now = beat(&[(1, 0, 40)], &[])
            .changed(Change::Bars { bars: to })
            .changed(Change::Tempo { tempo });
        let only = now.only_kept(kept.clone()).unwrap();
        prop_assert!(only.is_sound());
        prop_assert!(only.steps.iter().flatten().all(Option::is_none));
        prop_assert_eq!(only.layers.len(), 1);
        prop_assert_eq!(&only.layers[0].notes, &kept.layers[0].notes);
        prop_assert_eq!((only.bars, only.layers[0].bars), (kept.bars, None));
        prop_assert_eq!((only.tempo, only.effects, only.mix), (now.tempo, now.effects, now.mix));
    }

    /// Whatever the beat is, its loop sounds as it did in its own song.
    #[test]
    fn a_kept_beat_sounds_as_the_beat(
        steps in proptest::collection::vec((0..PARTS, 0..STEPS, 30_u8..80), 1..12),
        sounds in proptest::collection::vec(0_u8..24, 16),
        volume in 0.2_f32..2.0,
    ) {
        let steady: Vec<_> = steps.into_iter().filter(|step| is_steady(*step, &sounds)).collect();
        prop_assume!(!steady.is_empty());
        let [old, new] = both(&steady, &sounds, volume);
        prop_assert!(sound(&new) == sound(&old));
    }

    /// Every step is a note with the sound of its own pad, also when that is noise.
    #[test]
    fn a_kept_beat_has_every_step_with_its_own_sound(
        steps in proptest::collection::vec((0..PARTS, 0..STEPS, 30_u8..80), 1..12),
        sounds in proptest::collection::vec(0_u8..24, 16),
        volume in 0.2_f32..2.0,
    ) {
        let [old, new] = both(&steps, &sounds, volume);
        prop_assert!(has_every_step(&old, &new));
    }

    /// What goes in never changes what is there, and is always a song that can be saved.
    #[test]
    fn a_kept_loop_only_adds_a_layer(
        notes in proptest::collection::vec((0_i64..8 * BAR, 40_u8..80, 0_u8..24), 1..8),
        (from, to) in (1_u8..=8, 1_u8..=8),
        round in proptest::option::of(1_u8..=8),
        tempo in 40.0_f32..240.0,
        has_line in any::<bool>(),
    ) {
        let mut layer = noted(notes.into_iter().map(|(at, key, sound)| note(at, key, sound)).collect());
        layer.bars = round;
        let mut old = song(from, tempo, vec![layer]);
        if has_line {
            let point = |at| Point { at, pitch: 60.0, volume: 0.5 };
            old = old.drawn(&[point(0), point(STEP)]).unwrap();
        }
        let last = old.layers.len() - 1;
        let before = beat(&[(1, 0, 40)], &[]).changed(Change::Bars { bars: to });
        let new = put(before.clone(), &old, Some(last));
        prop_assert!(new.is_sound());
        let mut rest = new.clone();
        let added = rest.layers.pop().unwrap();
        prop_assert_eq!(rest, before);
        prop_assert_eq!(&added.notes, &old.layers[last].notes);
        prop_assert_eq!(&added.lines, &old.layers[last].lines);
        // Kept once more, it is still the same.
        let again = new.kept(Some(0)).unwrap().1;
        prop_assert_eq!(&again.layers[0].notes, &added.notes);
    }
}
