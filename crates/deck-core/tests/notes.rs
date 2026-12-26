//! Changing one note at a time.

use deck_core::{
    Alone, BAR, Change, Deck, KEYS, Layer, Note, NoteChange, Order, STEP, Song, first_parts,
};
use proptest::prelude::*;
use std::sync::Arc;

fn note(at: i64, note: u8) -> Note {
    Note {
        at,
        length: 100,
        part: 3,
        note,
        velocity: 0.5,
        voice: first_parts()[9],
    }
}

fn song() -> Song {
    Song {
        layers: vec![
            Layer::default(),
            Layer {
                notes: vec![note(STEP + 90, 60), note(0, 64)],
                ..Layer::default()
            },
        ],
        ..Song::default()
    }
}

fn after(song: Song, how: NoteChange) -> Song {
    song.changed(Change::Note { how })
}

#[test]
fn a_new_note_takes_one_step_and_has_the_sound_of_its_part() {
    let how = NoteChange::Add {
        layer: 1,
        at: 5 * STEP,
        part: 2,
        note: 67,
    };
    let added = after(song(), how);
    let notes = &added.layers[1].notes;
    assert_eq!(notes[..2], song().layers[1].notes[..]);
    assert_eq!((notes[2].at, notes[2].length), (5 * STEP, STEP));
    assert_eq!((notes[2].part, notes[2].note), (2, 67));
    assert_eq!(notes[2].voice, first_parts()[2]);
    assert_eq!(added.changed_note(how), Some(notes[2]));
}

#[test]
fn a_changed_note_keeps_its_place_and_its_sound() {
    let (layer, index) = (1, 0);
    let changes = [
        NoteChange::Pitch {
            layer,
            index,
            note: 72,
        },
        NoteChange::Loudness {
            layer,
            index,
            loudness: 0.9,
        },
        NoteChange::Length {
            layer,
            index,
            length: 3 * STEP,
        },
    ];
    let after_all = changes.into_iter().fold(song(), after);
    let wanted = Note {
        note: 72,
        velocity: 0.9,
        length: 3 * STEP,
        ..note(STEP + 90, 60)
    };
    assert_eq!(after_all.layers[1].notes, [wanted, note(0, 64)]);
    assert_eq!(after_all.changed_note(changes[0]), Some(wanted));
}

#[test]
fn the_other_notes_stay_when_one_is_taken_away() {
    let how = NoteChange::Remove { layer: 1, index: 0 };
    let left = after(song(), how);
    assert_eq!(left.layers[1].notes, [note(0, 64)]);
    assert_eq!(left.changed_note(how), None);
    assert_eq!(after(left, how).layers.len(), 2);
}

#[test]
fn what_can_not_be_done_changes_nothing() {
    let (layer, index) = (1, 0);
    let add = |layer, at, part, note| NoteChange::Add {
        layer,
        at,
        part,
        note,
    };
    let nothing = [
        add(2, 0, 0, 60),
        add(1, -1, 0, 60),
        add(1, 2 * BAR, 0, 60),
        add(1, 0, 17, 60),
        add(1, 0, 0, 128),
        NoteChange::Remove { layer, index: 2 },
        NoteChange::Pitch {
            layer,
            index,
            note: 128,
        },
        NoteChange::Loudness {
            layer,
            index,
            loudness: f32::NAN,
        },
        NoteChange::Step {
            part: 0,
            step: 0,
            note: 128,
        },
        NoteChange::Step {
            part: 0,
            step: 16,
            note: 60,
        },
    ];
    for how in nothing {
        assert_eq!(after(song(), how), song(), "{how:?}");
    }
}

#[test]
fn a_note_that_is_tried_is_heard_with_its_own_sound_and_then_ends() {
    let heard = |voice| {
        let mut deck = Deck::new(48_000, Arc::default(), Alone::default());
        let note = Note {
            voice: first_parts()[voice],
            part: KEYS,
            length: 8 * BAR,
            ..note(0, 60)
        };
        let mut orders = vec![Order::Hear(note)];
        let mut sound = vec![0.0; 48_000 * 12];
        let mut told = 0;
        deck.fill(&mut sound, 1, || orders.pop(), |_| told += 1);
        assert_eq!(told, 0, "nobody played it by hand");
        sound
    };
    let loudest = |sound: &[f32]| sound.iter().fold(0.0_f32, |most, x| most.max(x.abs()));
    let (one, other) = (heard(0), heard(12));
    assert!(loudest(&one[..24_000]) > 0.02 && loudest(&other[..24_000]) > 0.02);
    assert_ne!(one, other);
    assert!(loudest(&one[48_000 * 11..]) < 0.001);
    assert!(loudest(&other[48_000 * 11..]) < 0.001);
}

fn note_changes() -> impl Strategy<Value = NoteChange> {
    let place = || (0_usize..4, 0_usize..6);
    prop_oneof![
        (0_usize..4, -BAR..10 * BAR, 0_u8..20, any::<u8>()).prop_map(|(layer, at, part, note)| {
            NoteChange::Add {
                layer,
                at,
                part,
                note,
            }
        }),
        place().prop_map(|(layer, index)| NoteChange::Remove { layer, index }),
        (place(), any::<u8>()).prop_map(|((layer, index), note)| NoteChange::Pitch {
            layer,
            index,
            note
        }),
        (place(), any::<f32>()).prop_map(|((layer, index), loudness)| NoteChange::Loudness {
            layer,
            index,
            loudness
        }),
        (place(), any::<i64>()).prop_map(|((layer, index), length)| NoteChange::Length {
            layer,
            index,
            length
        }),
        (0_u8..20, 0_u8..20, any::<u8>()).prop_map(|(part, step, note)| NoteChange::Step {
            part,
            step,
            note
        }),
    ]
}

proptest! {
    #[test]
    fn after_any_changes_the_song_can_still_be_played(
        changes in proptest::collection::vec((note_changes(), 1_u8..9), 0..60),
    ) {
        let changed = changes.into_iter().fold(song(), |song, (how, bars)| {
            after(song.changed(Change::Bars { bars }), how)
        });
        prop_assert!(changed.is_sound());
        prop_assert_eq!(changed.layers.len(), 2);
    }
}
