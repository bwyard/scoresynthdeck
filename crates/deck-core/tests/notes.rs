//! Changing one note at a time.

use deck_core::{
    Alone, Arrange, BAR, Change, Deck, Extra, KEYS, Layer, Note, NoteChange, Order, Part, Route,
    STEP, Song, Span, SpanChange, Track, first_parts, loudest, render,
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
        extra: Extra::default(),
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
        length: STEP,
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
fn all_notes_of_a_layer_get_another_sound_and_stay_as_loud_as_they_were() {
    let new = first_parts()[2];
    let give = |song: Song, voice| {
        let (layer, knob) = (1, None);
        song.changed(Change::Voice { layer, voice, knob })
    };
    let given = give(song(), new);
    for (note, before) in given.layers[1].notes.iter().zip(&song().layers[1].notes) {
        let voice = Part {
            volume: before.voice.volume,
            ..new
        };
        assert_eq!(*note, Note { voice, ..*before });
    }
    let broken = Part {
        volume: f32::NAN,
        ..new
    };
    assert_eq!(give(song(), broken), song());
    let mut two_sounds = song();
    two_sounds.layers[1].notes[0].voice = new;
    assert_eq!(give(two_sounds.clone(), first_parts()[4]), two_sounds);
    let how = NoteChange::Remove { layer: 1, index: 0 };
    assert_eq!(
        after(two_sounds, how).layers[1].voice(),
        Some(&first_parts()[9])
    );
}

#[test]
fn a_turned_knob_of_a_layer_leaves_all_other_knobs_of_its_notes_alone() {
    let mut words = song();
    words.layers[1].notes[0].voice.knobs = [0.1, 0.2, 0.3, 0.4];
    words.layers[1].notes[1].voice.knobs = [0.5, 0.6, 0.7, 0.8];
    let turn = |knob| {
        let mut voice = words.layers[1].notes[0].voice;
        voice.knobs[1] = 0.9;
        let layer = 1;
        let turned = words.clone().changed(Change::Voice { layer, voice, knob });
        let knobs = turned.layers[1].notes.iter().map(|note| note.voice.knobs);
        knobs.collect::<Vec<_>>()
    };
    assert_eq!(turn(Some(1)), [[0.1, 0.9, 0.3, 0.4], [0.5, 0.9, 0.7, 0.8]]);
    assert_eq!(
        turn(Some(200)),
        [[0.1, 0.2, 0.3, 0.4], [0.5, 0.6, 0.7, 0.8]]
    );
}

#[test]
fn a_note_that_was_played_keeps_how_loud_it_was_and_is_not_heard_again() {
    let how = |loudness, length| NoteChange::Write {
        layer: 0,
        at: 80,
        length,
        part: 3,
        note: 67,
        loudness,
    };
    let written = after(song(), how(0.3, 80));
    let note = written.layers[0].notes[0];
    assert_eq!((note.at, note.length, note.velocity), (80, 80, 0.3));
    assert_eq!(note.voice, first_parts()[3]);
    assert_eq!(written.changed_note(how(0.3, 80)), None);
    let wild = after(song(), how(7.0, -4)).layers[0].notes[0];
    assert_eq!((wild.velocity, wild.length), (1.0, 1));
    assert_eq!(after(song(), how(f32::NAN, 80)), song());
}

#[test]
fn a_note_like_another_one_has_its_sound_and_its_loudness_and_nothing_else_of_it() {
    let rare = NoteChange::Chance {
        layer: 1,
        index: 0,
        chance: 25,
    };
    let how = NoteChange::Like {
        layer: 1,
        index: 0,
        at: 5 * STEP,
        length: STEP,
        note: 67,
    };
    let before = after(song(), rare);
    let added = after(before.clone(), how);
    let wanted = Note {
        at: 5 * STEP,
        length: STEP,
        ..note(0, 67)
    };
    assert_ne!(wanted.voice, first_parts()[3]);
    assert_eq!(added.layers[1].notes[..2], before.layers[1].notes[..]);
    assert_eq!(added.layers[1].notes[2..], [wanted]);
    assert_eq!(added.changed_note(how), Some(wanted));
    assert!(!how.is_turn(&before));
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
fn a_note_can_be_added_to_the_first_and_the_last_step() {
    let last = 2 * BAR - STEP;
    let added = [0, last].into_iter().fold(song(), |song, at| {
        let how = NoteChange::Add {
            layer: 0,
            at,
            length: STEP,
            part: 0,
            note: 60,
        };
        after(song, how)
    });
    let at: Vec<_> = added.layers[0].notes.iter().map(|note| note.at).collect();
    assert_eq!(at, [0, last]);
    let on_beat = [0, 15].into_iter().fold(song(), |song, step| {
        let (part, note) = (2, 40);
        after(song, NoteChange::Step { part, step, note })
    });
    assert_eq!(
        (on_beat.steps[2][0], on_beat.steps[2][15]),
        (Some(40), Some(40))
    );
}

#[test]
fn a_new_layer_waits_for_a_note_and_there_is_only_one_that_waits() {
    let new = Song::default().changed(Change::NewLayer);
    assert_eq!(new.layers, [Layer::default()]);
    assert_eq!(new.bars, Song::default().bars);
    assert!(new.is_sound() && new.is_empty());
    assert_eq!(new.clone().changed(Change::NewLayer), new);
    let muted = new.clone().changed(Change::Mute {
        layer: Some(0),
        muted: true,
    });
    assert_eq!(muted.changed(Change::NewLayer).layers.len(), 2);
    let how = NoteChange::Add {
        layer: 0,
        at: 0,
        length: STEP,
        part: 2,
        note: 60,
    };
    let played = after(new, how);
    assert!(!played.is_empty());
    assert_eq!(played.layers[0].notes[0].voice, first_parts()[2]);
    assert_eq!(played.changed(Change::NewLayer).layers.len(), 2);
}

#[test]
fn a_layer_keeps_its_sound_without_notes_and_the_next_note_has_it() {
    let mut own = first_parts()[9];
    own.volume = 0.3;
    let mut old = song();
    old.layers[1].notes = vec![Note {
        voice: own,
        ..note(0, 60)
    }];
    old.layers.push(old.layers[1].clone());
    let (index, at) = (0, 2 * STEP);
    let empty = [1, 2].into_iter().fold(old, |song, layer| {
        after(song, NoteChange::Remove { layer, index })
    });
    for layer in [1, 2] {
        assert_eq!(empty.layers[layer].voice(), Some(&own));
        let add = |part| NoteChange::Add {
            layer,
            at,
            length: STEP,
            part,
            note: 64,
        };
        let filled = after(empty.clone(), add(KEYS));
        assert_eq!(filled.layers[layer].notes[0].voice, own);
        assert_eq!(filled.layers[layer].sound, None);
        // Another pad brings its own sound.
        let hit = after(empty.clone(), add(2));
        assert_eq!(hit.layers[layer].notes[0].voice, first_parts()[2]);
    }
    let (from, to, layer) = (0, BAR, 1);
    let span = Span {
        track: Track::Layer { layer },
        from,
        to,
    };
    let how = SpanChange::TakeAway { span };
    let filled = after(
        empty.clone(),
        NoteChange::Like {
            layer,
            index,
            at,
            length: STEP,
            note: 64,
        },
    );
    assert_eq!(filled, empty);
    assert_eq!(empty.clone().changed(Change::Notes { how }), empty);
}

#[test]
fn every_sound_that_is_added_waits_in_a_layer_of_its_own() {
    let [rain, bell] = [first_parts()[4], first_parts()[5]];
    let sounds = [rain, bell].map(|voice| Change::NewSound { voice });
    let song = sounds.into_iter().fold(Song::default(), Song::changed);
    let waiting: Vec<_> = song.layers.iter().map(Layer::voice).collect();
    assert_eq!(waiting, [Some(&rain), Some(&bell)]);
    assert!(song.is_sound() && song.is_empty());
    assert_eq!(song.clone().changed(Change::NewLayer).layers.len(), 3);
    let (layer, knob) = (1, Some(1));
    let mut voice = bell;
    voice.knobs[1] = 0.9;
    let turned = song.changed(Change::Voice { layer, voice, knob });
    assert_eq!(turned.layers[1].voice(), Some(&voice));
}

#[test]
fn a_layer_that_stays_empty_changes_nothing_that_is_heard() {
    let (part, step, note) = (1, 0, Some(33));
    let beat = Song::default().changed(Change::Step { part, step, note });
    let arrange = |song: &Song| song.clone().changed(Change::Arrange { how: Arrange::Copy });
    let heard = |song: Song| render(&Arc::new(song), 8_000, 1);
    let with = beat.clone().changed(Change::NewLayer);
    assert_eq!(heard(with.clone()), heard(beat.clone()));
    assert!(arrange(&with).is_sound());
    assert_eq!(heard(arrange(&with)), heard(arrange(&beat)));
    let nothing = heard(Song::default().changed(Change::NewLayer));
    assert!(nothing.iter().all(|x| x.abs() < 1e-3));
}

#[test]
fn a_moved_note_stays_the_same_note_and_does_not_leave_the_loop() {
    let (layer, index) = (1, 0);
    let to = |at| NoteChange::Move { layer, index, at };
    for at in [0, STEP, 2 * BAR - STEP, 2 * BAR - 1] {
        let moved = after(song(), to(at));
        assert_eq!(moved.layers[1].notes, [note(at, 60), note(0, 64)]);
        assert_eq!(moved.changed_note(to(at)), Some(note(at, 60)));
    }
    let index = 2;
    let nothing = [
        to(-1),
        to(2 * BAR),
        NoteChange::Move {
            layer,
            index,
            at: 0,
        },
    ];
    for how in nothing {
        assert_eq!(after(song(), how), song(), "{how:?}");
    }
}

#[test]
fn a_note_of_the_beat_only_moves_to_a_step_without_one() {
    let (part, note) = (2, 40);
    let put = |song, step| after(song, NoteChange::Step { part, step, note });
    let beat = put(put(song(), 0), 5);
    let to = |from, to| NoteChange::MoveStep { part, from, to };
    let moved = after(beat.clone(), to(0, 15));
    assert_eq!((moved.steps[2][0], moved.steps[2][15]), (None, Some(note)));
    let heard = moved.changed_note(to(0, 15)).unwrap();
    assert_eq!((heard.at, heard.note), (15 * STEP, note));
    for how in [to(0, 5), to(0, 0), to(0, 16), to(1, 2), to(16, 2)] {
        assert_eq!(after(beat.clone(), how), beat, "{how:?}");
    }
}

#[test]
fn an_empty_layer_has_no_note_to_change_or_to_hear() {
    let (layer, index) = (0, 0);
    let nothing = [
        NoteChange::Remove { layer, index },
        NoteChange::Pitch {
            layer,
            index,
            note: 60,
        },
        NoteChange::Loudness {
            layer,
            index,
            loudness: 0.5,
        },
        NoteChange::Length {
            layer,
            index,
            length: STEP,
        },
    ];
    for how in nothing {
        assert_eq!(after(song(), how), song(), "{how:?}");
        assert_eq!(song().changed_note(how), None, "{how:?}");
    }
}

#[test]
fn loudness_and_length_stay_within_what_can_be_played() {
    let (layer, index) = (1, 0);
    let changed = |how| after(song(), how).layers[layer].notes[index];
    let loudness = |loudness| {
        changed(NoteChange::Loudness {
            layer,
            index,
            loudness,
        })
        .velocity
    };
    let length = |length| {
        changed(NoteChange::Length {
            layer,
            index,
            length,
        })
        .length
    };
    assert_eq!((loudness(-1.0), loudness(2.0)), (0.0, 1.0));
    assert_eq!((length(0), length(9 * BAR)), (1, 2 * BAR));
}

#[test]
fn what_can_not_be_done_changes_nothing() {
    let (layer, index) = (1, 0);
    let add = |layer, at, part, note| NoteChange::Add {
        layer,
        at,
        length: STEP,
        part,
        note,
    };
    let like = |index, at, note| NoteChange::Like {
        layer,
        index,
        at,
        length: STEP,
        note,
    };
    let nothing = [
        like(2, 0, 60),
        like(index, 2 * BAR, 60),
        like(index, 0, 128),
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
        let mut orders = vec![Order::Hear(note, Route::default())];
        let mut sound = vec![0.0; 48_000 * 12];
        let mut told = 0;
        deck.fill(&mut sound, 1, || orders.pop(), |_| told += 1);
        assert_eq!(told, 0, "nobody played it by hand");
        sound
    };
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
                length: STEP,
                part,
                note,
            }
        }),
        (place(), -BAR..10 * BAR, any::<u8>()).prop_map(|((layer, index), at, note)| {
            NoteChange::Like {
                layer,
                index,
                at,
                length: STEP,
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
        (place(), -BAR..10 * BAR).prop_map(|((layer, index), at)| NoteChange::Move {
            layer,
            index,
            at
        }),
        (0_u8..20, 0_u8..20, 0_u8..20).prop_map(|(part, from, to)| NoteChange::MoveStep {
            part,
            from,
            to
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

#[test]
fn a_synth_that_waits_for_its_first_note_is_used() {
    let voice = Part {
        sound: 54,
        ..first_parts()[0]
    };
    let waits = Song::default().changed(Change::NewSound { voice });
    assert!(waits.synths_used().contains(&54));
}
