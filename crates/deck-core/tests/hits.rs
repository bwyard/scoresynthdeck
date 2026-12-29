//! Notes of the beat between its 16 steps: triplets, 32nds and finer ones. They have to sound as if somebody had
//! written them in a layer.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use deck_core::{
    Arrange, BAR, BEAT, Change, Extra, Hit, Layer, Note, NoteChange, STEP, Song, Span, SpanChange,
    Track, When, first_parts, render,
};
use proptest::prelude::*;
use std::sync::Arc;

const RATE: u32 = 48_000;
/// Its sound has no noise, so it is the same every time.
const PAD: u8 = 0;
const TRIPLET_16TH: i64 = STEP * 2 / 3;
const THIRTY_SECOND: i64 = STEP / 2;

fn hit(at: i64, note: u8) -> Change {
    of(PAD, at, Some(note))
}

fn of(part: u8, at: i64, note: Option<u8>) -> Change {
    Change::Hit { part, at, note }
}

fn after(song: Song, changes: &[Change]) -> Song {
    changes.iter().copied().fold(song, Song::changed)
}

fn beat(changes: &[Change]) -> Song {
    after(Song::default(), changes)
}

fn note_change(how: NoteChange) -> Change {
    Change::Note { how }
}

fn between(song: &Song) -> Vec<(u8, i64, u8)> {
    let hits = song.between.iter();
    hits.map(|hit| (hit.part, hit.at, hit.note)).collect()
}

fn on_steps(song: &Song) -> Vec<(usize, u8)> {
    let steps = song.steps[usize::from(PAD)].iter().enumerate();
    steps
        .filter_map(|(at, note)| Some((at, (*note)?)))
        .collect()
}

fn sound(song: &Song) -> Vec<f32> {
    render(&Arc::new(song.clone()), RATE, 1)
}

/// The same notes in a layer that goes where the beat goes.
fn written_out(song: &Song, notes: &[(i64, i64, u8)]) -> Song {
    let notes = (0..i64::from(song.bars)).flat_map(|bar| {
        notes.iter().map(move |(at, length, note)| Note {
            at: bar * BAR + at,
            length: *length,
            part: PAD,
            note: *note,
            velocity: 0.8,
            voice: first_parts()[usize::from(PAD)],
            extra: Extra::default(),
        })
    });
    Song {
        steps: Song::default().steps,
        between: Vec::new(),
        layers: vec![Layer {
            notes: notes.collect(),
            output: song.mix.beat,
            ..Layer::default()
        }],
        ..song.clone()
    }
}

#[test]
fn a_triplet_and_a_32nd_sound_as_the_same_notes_in_a_layer_in_every_bar() {
    let song = beat(&[
        hit(0, 48),
        hit(BEAT / 3, 52),
        hit(2 * BEAT / 3, 55),
        hit(BEAT + THIRTY_SECOND, 60),
        hit(2 * BEAT + STEP / 3, 62),
        hit(3 * BEAT + STEP / 4, 64),
    ]);
    // Nine tenths of the longest step that each of them can be on, as on the 16 steps.
    let wanted = [
        (0, 216, 48),
        (320, 144, 52),
        (640, 144, 55),
        (1_080, 108, 60),
        (2_000, 72, 62),
        (2_940, 54, 64),
    ];
    let same = written_out(&song, &wanted);
    assert!(sound(&song).iter().any(|x| x.abs() > 0.05));
    assert!(sound(&song) == sound(&same), "another sound");
    // With swing too, which brings both of them to the same moments.
    let [song, same] = [song, same].map(|song| after(song, &[Change::Swing { amount: 0.7 }]));
    assert!(sound(&song) == sound(&same), "another sound with swing");
}

#[test]
fn a_note_on_one_of_the_16_steps_is_written_there_as_always() {
    let old = beat(&[Change::Step {
        part: PAD,
        step: 3,
        note: Some(50),
    }]);
    assert_eq!(beat(&[hit(3 * STEP, 50)]), old);
    assert_eq!(between(&old), [] as [(u8, i64, u8); 0]);
    assert!(!old.has_hits_between());
    let new = after(old, &[hit(TRIPLET_16TH, 51)]);
    assert!(new.has_hits_between() && new.is_sound());
}

#[test]
fn a_place_has_one_note_and_what_is_no_step_changes_nothing() {
    let song = beat(&[hit(160, 40), hit(120, 41), of(3, 160, Some(42))]);
    assert_eq!(between(&song), [(0, 120, 41), (0, 160, 40), (3, 160, 42)]);
    let other = after(song.clone(), &[hit(160, 43)]);
    assert_eq!(between(&other), [(0, 120, 41), (0, 160, 43), (3, 160, 42)]);
    let less = after(song.clone(), &[of(PAD, 160, None)]);
    assert_eq!(between(&less), [(0, 120, 41), (3, 160, 42)]);
    let nowhere = [1, 100, -160, -STEP, BAR, BAR + 160, i64::MAX, i64::MIN];
    for at in nowhere {
        assert_eq!(after(song.clone(), &[hit(at, 40)]), song, "{at}");
    }
    assert_eq!(after(song.clone(), &[of(17, 160, Some(40))]), song);
    assert_eq!(after(song.clone(), &[of(PAD, 80, Some(128))]), song);
}

#[test]
fn a_file_with_notes_that_can_not_be_there_is_not_opened() {
    let with = |hits: &[(u8, i64, u8)]| Song {
        between: hits
            .iter()
            .map(|(part, at, note)| Hit {
                part: *part,
                at: *at,
                note: *note,
            })
            .collect(),
        ..Song::default()
    };
    assert!(with(&[(0, 120, 1), (1, 120, 1), (0, 160, 1)]).is_sound());
    let wrong: [&[(u8, i64, u8)]; 8] = [
        &[(0, 240, 1)],
        &[(0, 7, 1)],
        &[(0, BAR + 80, 1)],
        &[(0, -80, 1)],
        &[(17, 120, 1)],
        &[(0, 120, 128)],
        &[(0, 120, 1), (0, 120, 2)],
        &[(0, 160, 1), (0, 120, 2)],
    ];
    for hits in wrong {
        assert!(!with(hits).is_sound(), "{hits:?}");
    }
}

#[test]
fn it_is_part_of_the_beat_wherever_the_beat_is_changed_as_a_whole() {
    let song = beat(&[hit(0, 48), hit(TRIPLET_16TH, 52)]);
    let first = sound(&song);
    let changed = |change| sound(&after(song.clone(), &[change]));
    let silent = |sound: &[f32]| sound.iter().all(|x| x.abs() < 1e-4);
    assert!(silent(&changed(Change::Mute {
        layer: None,
        muted: true
    })));
    assert!(silent(&changed(Change::Loudness {
        layer: None,
        volume: 0.0
    })));
    assert!(changed(Change::Clear).iter().all(|x| x.abs() < 1e-4));
    let last = changed(Change::When {
        layer: None,
        when: When::LastBar,
    });
    let bar = first.len() / 2;
    assert!(silent(&last[..bar.min(last.len()) / 2]) && !silent(&last));
    // Alone it is music too: it can be kept as a loop, and it is in the file of the beat.
    let only = beat(&[hit(TRIPLET_16TH, 52)]);
    assert!(!only.is_empty());
    assert_eq!(only.stems().len(), 1);
    let (name, kept) = only.kept(None).unwrap();
    assert_eq!(name, "Beat");
    let notes = kept.layers[0].notes.iter();
    let notes: Vec<_> = notes
        .map(|note| (note.at, note.length, note.note))
        .collect();
    assert_eq!(notes, [(TRIPLET_16TH, 144, 52)]);
}

#[test]
fn one_note_moves_and_turns_between_the_steps_too() {
    let song = beat(&[hit(0, 48), hit(TRIPLET_16TH, 52)]);
    let moved = |from, to| {
        let how = NoteChange::MoveHit {
            part: PAD,
            from,
            to,
        };
        after(song.clone(), &[note_change(how)])
    };
    let there = moved(TRIPLET_16TH, 2 * TRIPLET_16TH);
    assert_eq!(between(&there), [(0, 320, 52)]);
    let on_step = moved(TRIPLET_16TH, STEP);
    assert_eq!(between(&on_step), [] as [(u8, i64, u8); 0]);
    assert_eq!(on_steps(&on_step), [(0, 48), (1, 52)]);
    let off_step = moved(0, 80);
    assert_eq!(between(&off_step), [(0, 80, 48), (0, 160, 52)]);
    assert_eq!(on_steps(&off_step), [] as [(usize, u8); 0]);
    // Never onto another one, out of the bar, or from nowhere.
    for (from, to) in [
        (0, TRIPLET_16TH),
        (TRIPLET_16TH, 0),
        (0, BAR),
        (0, 7),
        (80, 120),
    ] {
        assert_eq!(moved(from, to), song, "{from} to {to}");
    }
    let how = NoteChange::Hit {
        part: PAD,
        at: TRIPLET_16TH,
        note: 60,
    };
    assert!(how.is_turn(&song) && how.goes_on_from(how));
    let turned = after(song.clone(), &[note_change(how)]);
    assert_eq!(between(&turned), [(0, 160, 60)]);
    assert_eq!(turned.changed_note(how).unwrap().at, TRIPLET_16TH);
}

#[test]
fn many_notes_at_once_are_copied_filled_and_taken_away_between_the_steps_too() {
    let track = Track::Beat { part: PAD };
    let span = |from, to| Span { track, from, to };
    let every = |every| Change::Notes {
        how: SpanChange::Fill {
            span: span(0, BEAT),
            every,
            length: every,
            part: PAD,
            note: 50,
        },
    };
    let triplets = beat(&[every(BEAT / 3)]);
    assert_eq!(between(&triplets), [(0, 320, 50), (0, 640, 50)]);
    assert_eq!(on_steps(&triplets), [(0, 50)]);
    let there = triplets
        .clone()
        .pasted(&triplets.copied(span(0, BEAT)), track, BEAT);
    assert_eq!(
        between(&there),
        [(0, 320, 50), (0, 640, 50), (0, 1_280, 50), (0, 1_600, 50)]
    );
    let how = SpanChange::Higher {
        span: span(1, BEAT),
        by: 2,
    };
    let higher = after(triplets.clone(), &[Change::Notes { how }]);
    assert_eq!(between(&higher), [(0, 320, 52), (0, 640, 52)]);
    assert_eq!(on_steps(&higher), [(0, 50)]);
    let how = SpanChange::TakeAway {
        span: span(320, 640),
    };
    let less = after(triplets, &[Change::Notes { how }]);
    assert_eq!(between(&less), [(0, 640, 50)]);
}

#[test]
fn every_part_has_its_own_and_one_that_is_different_in_one_place_follows_the_others() {
    let arrange = |how| Change::Arrange { how };
    let song = beat(&[hit(120, 48), arrange(Arrange::Copy), hit(160, 50)]);
    assert_eq!(between(&song), [(0, 120, 48), (0, 160, 50)]);
    let first = after(song, &[arrange(Arrange::Open { section: 0 })]);
    assert_eq!(between(&first), [(0, 120, 48)]);

    // Twice the same part, and the second time with another beat of one pad.
    let again = after(
        beat(&[hit(120, 48), of(3, 120, Some(30))]),
        &[
            arrange(Arrange::Again { section: 0 }),
            arrange(Arrange::Here { place: 1 }),
            hit(160, 50),
        ],
    );
    assert!(again.is_different(None));
    let usual = after(again.clone(), &[arrange(Arrange::Open { section: 0 })]);
    let changed = after(usual.clone(), &[hit(80, 40), of(3, 80, Some(31))]).followed_from(&usual);
    let here = after(changed, &[arrange(Arrange::Open { section: 1 })]);
    // Pad 0 was changed here, so it stays. The other one goes along.
    assert_eq!(
        between(&here),
        [(3, 80, 31), (0, 120, 48), (3, 120, 30), (0, 160, 50)]
    );
}

proptest! {
    /// Whatever is done, the song can be opened again, and everything can be taken away again.
    #[test]
    fn whatever_is_touched_the_song_can_be_opened_again_and_be_emptied(
        touched in prop::collection::vec((0_u8..18, -300_i64..4_200, prop::option::of(0_u8..130)), 0..40),
        swing in 0.0_f32..=1.0,
    ) {
        let changes: Vec<_> = touched.iter().map(|(part, at, note)| of(*part, at / 20 * 20, *note)).collect();
        let song = after(beat(&changes), &[Change::Swing { amount: swing }]);
        prop_assert!(song.is_sound());
        for hit in &song.between {
            prop_assert!(hit.at % STEP != 0 && (hit.at % 60 == 0 || hit.at % 80 == 0));
        }
        let emptied: Vec<_> = touched.iter().map(|(part, at, _)| of(*part, at / 20 * 20, None)).collect();
        prop_assert!(after(song, &emptied).is_empty());
    }
}
