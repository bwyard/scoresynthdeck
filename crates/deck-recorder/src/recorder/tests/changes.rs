//! Each change of a song is one step for undo.

use super::*;

#[test]
fn undo_goes_back_to_the_part_that_was_changed_and_opening_one_is_no_change() {
    let arrange = |how| Change::Arrange { how };
    let bars = |recorder: &Recorder| (recorder.song().open(), recorder.song().bars);
    let both = Recorder::default()
        .edited(arrange(Arrange::Copy))
        .edited(Change::Bars { bars: 4 })
        .edited(arrange(Arrange::Open { section: 0 }));
    assert_eq!(bars(&both), (0, 2));
    let undone = both.undone();
    assert_eq!(bars(&undone), (1, 2));
    let one = undone.undone();
    assert!(!one.song().is_arranged() && !one.can_undo());
}

fn pitches(recorder: &Recorder) -> Vec<u8> {
    let notes = recorder.song().layers[0].notes.iter();
    notes.map(|note| note.note).collect()
}

#[test]
fn turning_a_knob_on_one_note_is_undone_at_once() {
    let turn = |recorder, index| {
        (70..90).fold(recorder, |recorder: Recorder, note| {
            recorder.edited(pitch(index, note))
        })
    };
    let first = turn(two_notes(), 0);
    let both = turn(first, 1);
    assert_eq!(pitches(&both), [89, 89]);
    let one = both.undone();
    assert_eq!(pitches(&one), [89, 62]);
    let again = one.clone().edited(pitch(0, 40));
    assert_eq!(pitches(&again.undone()), [89, 62]);
    let none = one.undone();
    assert_eq!(pitches(&none), [60, 62]);
    assert!(none.undone().song().is_empty());
}

#[test]
fn how_often_a_note_plays_and_its_sound_are_undone_at_once() {
    let note = |how| Change::Note { how };
    let (layer, index) = (0, 0);
    let sound = |part| note(NoteChange::Sound { layer, index, part });
    let chance = |chance| {
        note(NoteChange::Chance {
            layer,
            index,
            chance,
        })
    };
    let of = |recorder: &Recorder| {
        let note = recorder.song().layers[0].notes[0];
        (note.part, note.extra.chance)
    };
    let before = two_notes();
    let pitch = before.song().layers[0].notes[0].note;
    let (part, always) = of(&before);
    let turned = (1..5).map(sound).chain([90, 75, 50].map(chance));
    let both = turned.fold(before, Recorder::edited);
    assert_eq!(of(&both), (4, 50));
    let one = both.undone();
    assert_eq!(of(&one), (4, always));
    let first = one.undone();
    assert_eq!(of(&first), (part, always));
    assert_eq!(first.song().layers[0].notes[0].note, pitch);
    assert!(first.undone().song().is_empty());
}

#[test]
fn how_often_a_step_of_the_beat_plays_is_undone_at_once() {
    let step = |step| Change::Step {
        part: 1,
        step,
        note: Some(33),
    };
    let chance = |at, chance| Change::Note {
        how: NoteChange::HitChance {
            part: 1,
            at,
            chance,
        },
    };
    let of = |recorder: &Recorder| -> Vec<(i64, u8)> {
        let special = recorder.song().special.iter();
        special.map(|it| (it.at, it.extra.chance)).collect()
    };
    let beat = [step(0), step(4)]
        .into_iter()
        .fold(two_notes(), Recorder::edited);
    let turned = [90, 75, 50].map(|percent| chance(0, percent));
    let first = turned.into_iter().fold(beat, Recorder::edited);
    let both = first.edited(chance(BEAT, 25));
    assert_eq!(of(&both), [(0, 50), (BEAT, 25)]);
    let one = both.undone();
    assert_eq!(of(&one), [(0, 50)]);
    assert_eq!(of(&one.clone().undone()), []);
    // Taking the note away takes this with it, and undo brings both back.
    let without = one.edited(Change::Step {
        part: 1,
        step: 0,
        note: None,
    });
    assert_eq!(of(&without), []);
    assert_eq!(of(&without.undone()), [(0, 50)]);
}

#[test]
fn a_note_that_was_taken_away_or_added_is_undone_one_by_one() {
    let note = |how| Change::Note { how };
    let remove = note(NoteChange::Remove { layer: 0, index: 0 });
    let add = note(NoteChange::Add {
        layer: 0,
        at: 0,
        length: STEP,
        part: 0,
        note: 72,
    });
    let changed = two_notes().edited(remove).edited(remove).edited(add);
    assert_eq!(pitches(&changed), [72]);
    let empty = changed.undone();
    assert_eq!(pitches(&empty), [] as [u8; 0]);
    let one = empty.edited(remove).undone();
    assert_eq!(pitches(&one), [62]);
    assert_eq!(pitches(&one.undone()), [60, 62]);
}

#[test]
fn every_move_of_a_note_is_undone_by_itself() {
    let to = |at| Change::Note {
        how: NoteChange::Move {
            layer: 0,
            index: 0,
            at,
        },
    };
    let at = |recorder: &Recorder| recorder.song().layers[0].notes[0].at;
    let moved = two_notes().edited(to(STEP)).edited(to(2 * STEP));
    assert_eq!(at(&moved), 2 * STEP);
    assert_eq!(at(&moved.clone().edited(to(-1)).undone()), STEP);
    assert_eq!(at(&moved.undone().undone()), 0);
}

#[test]
fn a_new_layer_and_its_first_note_are_undone_one_by_one() {
    let first = Change::Note {
        how: NoteChange::Add {
            layer: 0,
            at: 0,
            length: STEP,
            part: 3,
            note: 40,
        },
    };
    let added = Recorder::default().edited(Change::NewLayer);
    assert_eq!((added.song().layers.len(), added.can_undo()), (1, true));
    let twice = added.clone().edited(Change::NewLayer);
    assert!(Arc::ptr_eq(twice.song(), added.song()));
    let played = added.edited(first);
    assert_eq!(pitches(&played), [40]);
    let second = played.edited(Change::NewLayer);
    assert_eq!(second.song().layers.len(), 2);
    let empty = second.undone().undone();
    assert_eq!(pitches(&empty), [] as [u8; 0]);
    let none = empty.undone();
    assert!(none.song().layers.is_empty() && !none.can_undo());
}

#[test]
fn a_recording_goes_beside_an_empty_layer_and_adds_none_meanwhile() {
    let started = Recorder::default().edited(Change::NewLayer).started();
    assert_eq!(
        started.clone().edited(Change::NewLayer).song().layers.len(),
        1
    );
    let played = started
        .heard(Some(0), on(60))
        .heard(Some(10), off(60))
        .finished(None);
    let notes = played.song().layers.iter().map(|layer| layer.notes.len());
    assert_eq!(notes.collect::<Vec<_>>(), [0, 1]);
}

#[test]
fn a_note_of_another_part_is_another_turn() {
    let arrange = |how| Change::Arrange { how };
    let turned = two_notes()
        .edited(arrange(Arrange::Copy))
        .edited(pitch(0, 70))
        .edited(arrange(Arrange::Open { section: 0 }))
        .edited(pitch(0, 71));
    assert_eq!(pitches(&turned), [71, 62]);
    let first = turned.undone();
    assert_eq!((first.song().open(), pitches(&first)), (0, vec![60, 62]));
    let second = first.edited(arrange(Arrange::Open { section: 1 }));
    assert_eq!(pitches(&second), [70, 62]);
}

#[test]
fn how_long_a_layer_is_is_one_change_in_one_turn_and_waits_for_a_recording() {
    let one = recording(&[(0, on(60)), (10, off(60))]);
    let round = |bars| Change::Round {
        layer: 0,
        bars: Some(bars),
    };
    let long = one.clone().finished(None).edited(Change::Bars { bars: 8 });
    let turned = [3, 2, 1]
        .map(round)
        .into_iter()
        .fold(long.clone(), Recorder::edited);
    assert_eq!(turned.song().layers[0].bars, Some(1));
    assert_eq!(turned.clone().undone().song(), long.song());
    // Longer than the part is as the part, so nothing was changed.
    assert_eq!(
        long.clone().edited(round(8)).before.len(),
        long.before.len()
    );
    let recording = one.edited(Change::Bars { bars: 8 });
    assert_eq!(recording.clone().edited(round(1)).song(), recording.song());
}

#[test]
fn how_a_place_ends_is_one_change_in_one_turn_and_waits_for_a_recording() {
    let arrange = |how| Change::Arrange { how };
    let ends = |place, beats| {
        let kind = EndingKind::Fade;
        let ending = Some(Ending { kind, beats });
        arrange(Arrange::Ending { place, ending })
    };
    let beats = |recorder: &Recorder| -> Vec<_> {
        let order = recorder.song().order.iter();
        order.map(|it| it.ending.map(|it| it.beats)).collect()
    };
    let two = two_notes().edited(arrange(Arrange::Copy));
    let turned = [ends(0, 4), ends(0, 8), ends(1, 4)]
        .into_iter()
        .fold(two.clone(), Recorder::edited);
    assert_eq!(beats(&turned), [Some(8), Some(4)]);
    let once = turned.undone();
    assert_eq!(beats(&once), [Some(8), None]);
    assert_eq!(once.undone().song(), two.song());
    let recording = two.started();
    assert_eq!(
        recording.clone().edited(ends(0, 4)).song(),
        recording.song()
    );
}

#[test]
fn in_which_bars_a_layer_is_heard_is_one_change_in_one_turn() {
    let only = |layer, when| Change::When { layer, when };
    let before = two_notes();
    let turned = before
        .clone()
        .edited(only(Some(0), When::LastBar))
        .edited(only(Some(0), When::NotLastBar))
        .edited(only(None, When::LastBar));
    assert_eq!(turned.song().beat.when, When::LastBar);
    let once = turned.undone();
    assert_eq!(once.song().beat.when, When::Always);
    assert_eq!(once.song().layers[0].when, When::NotLastBar);
    assert_eq!(once.undone().song(), before.song());
}

#[test]
fn all_of_one_turn_of_a_volume_is_one_change() {
    let louder = |layer, volume| Change::Loudness { layer, volume };
    let turned = two_notes()
        .edited(louder(Some(0), 0.8))
        .edited(louder(Some(0), 0.6))
        .edited(louder(None, 0.5));
    assert_eq!(turned.song().beat.volume, 0.5);
    let once = turned.undone();
    assert_eq!(
        (once.song().beat.volume, once.song().layers[0].volume),
        (1.0, 0.6)
    );
    assert_eq!(once.undone().song().layers[0].volume, 1.0);
}

#[test]
fn all_of_one_turn_of_a_knob_of_a_layer_is_one_change() {
    let old = two_notes().song().layers[0].notes[0].voice;
    let turn = |knob: u8, value: f32| {
        let mut voice = old;
        voice.knobs[usize::from(knob)] = value;
        let (layer, knob) = (0, Some(knob));
        Change::Voice { layer, voice, knob }
    };
    let turned = two_notes()
        .edited(turn(0, 0.8))
        .edited(turn(0, 0.9))
        .edited(turn(1, 0.1));
    let first = |recorder: &Recorder| recorder.song().layers[0].notes[0].voice.knobs;
    let once = turned.undone();
    assert_eq!(first(&once)[..2], [0.9, old.knobs[1]]);
    assert_eq!(first(&once.undone()), old.knobs);
}

#[test]
fn a_volume_can_change_while_it_records() {
    let before = two_notes().started();
    let turned = before.edited(Change::Loudness {
        layer: Some(0),
        volume: 0.5,
    });
    assert_eq!(turned.song().layers[0].volume, 0.5);
    let played = turned.heard(Some(0), on(60)).heard(Some(STEP), off(60));
    assert_eq!(played.song().layers.len(), 2);
    assert_eq!(played.song().layers[0].volume, 0.5);
}

#[test]
fn another_change_in_between_begins_a_new_turn() {
    let mute = |muted| Change::Mute {
        layer: Some(0),
        muted,
    };
    let turned = two_notes()
        .edited(pitch(0, 70))
        .edited(mute(true))
        .edited(pitch(0, 71));
    assert_eq!(pitches(&turned.clone().undone()), [70, 62]);
    assert_eq!(pitches(&turned.undone().undone().undone()), [60, 62]);
}

#[test]
fn a_change_of_something_that_is_not_there_leaves_nothing_to_undo() {
    let step = |part, step, note| Change::Step { part, step, note };
    let one = Recorder::default().edited(step(1, 0, Some(33)));
    let nothing = [
        step(1, 99, Some(33)),
        step(99, 0, Some(33)),
        step(1, 0, Some(33)),
        step(1, 1, None),
        Change::Mute {
            layer: Some(5),
            muted: true,
        },
        Change::Bars { bars: 2 },
    ];
    for change in nothing {
        let same = one.clone().edited(change);
        assert!(Arc::ptr_eq(same.song(), one.song()), "{change:?}");
        assert!(same.undone().song().is_empty(), "{change:?}");
    }
}

#[test]
fn a_turn_that_changes_nothing_leaves_nothing_to_undo() {
    let same = two_notes().edited(pitch(0, 60)).edited(pitch(9, 60));
    assert!(same.undone().song().is_empty());
}

#[test]
fn adding_a_note_to_the_beat_and_turning_it_are_two_changes() {
    let step = |note| Change::Note {
        how: NoteChange::Step {
            part: 1,
            step: 2,
            note,
        },
    };
    let first = |recorder: &Recorder| recorder.song().steps[1][2];
    let turned = [33, 34, 35]
        .into_iter()
        .fold(Recorder::default(), |recorder, note| {
            recorder.edited(step(note))
        });
    assert_eq!(first(&turned), Some(35));
    let added = turned.undone();
    assert_eq!(first(&added), Some(33));
    assert_eq!(first(&added.undone()), None);
}

#[test]
fn a_note_that_is_added_has_the_sound_of_now() {
    let how = NoteChange::Add {
        layer: 0,
        at: STEP,
        length: STEP,
        part: 0,
        note: 64,
    };
    let added = two_notes()
        .heard(None, Event::Sound { part: 0, sound: 9 })
        .edited(Change::Note { how });
    let notes = &added.song().layers[0].notes;
    assert_eq!((notes[2].voice.sound, notes.len()), (9, 3));
    assert_ne!(notes[0].voice.sound, 9);
}

fn higher(by: i8) -> Change {
    let span = whole(0);
    let how = SpanChange::Higher { span, by };
    Change::Notes { how }
}

#[test]
fn many_notes_that_are_turned_go_back_at_once() {
    let turned = [1, 1, -3]
        .into_iter()
        .fold(two_notes(), |all, by| all.edited(higher(by)));
    assert_eq!(pitches(&turned), [59, 61]);
    let other = turned.edited(Change::Notes {
        how: SpanChange::Higher {
            span: Span { to: 20, ..whole(0) },
            by: 1,
        },
    });
    assert_eq!(pitches(&other), [60, 61]);
    assert_eq!(pitches(&other.clone().undone()), [59, 61]);
    assert_eq!(pitches(&other.undone().undone()), [60, 62]);
}

#[test]
fn what_was_copied_can_be_put_in_another_part_and_another_song() {
    let copied = two_notes().copied(whole(0));
    assert_eq!(copied.clip().count(), 2);
    let track = Track::Layer { layer: 0 };
    let there = |recorder: Recorder| recorder.edited(Change::NewLayer).pasted(track, BAR);
    let part = there(
        copied
            .clone()
            .edited(Change::Arrange { how: Arrange::Copy }),
    );
    assert_eq!(times(&part)[0].len(), 4);
    assert_eq!(pitches(&part.undone()), [60, 62]);
    let song = there(copied.opened(Song::default()));
    assert_eq!(times(&song), [[(BAR, 10), (BAR + 20, 10)]]);
    assert!(song.undone().song().is_empty());
}

#[test]
fn nothing_is_put_in_while_it_records_and_nothing_twice() {
    let track = Track::Layer { layer: 0 };
    let copied = two_notes().copied(whole(0));
    let same = copied.clone().pasted(track, 0);
    assert!(Arc::ptr_eq(same.song(), copied.song()));
    let recording = copied.started();
    let song = Arc::clone(recording.song());
    assert!(Arc::ptr_eq(
        recording.clone().pasted(track, BAR).song(),
        &song
    ));
    assert!(Arc::ptr_eq(recording.edited(higher(1)).song(), &song));
}

#[test]
fn no_note_is_changed_while_it_records() {
    let waiting = two_notes().started();
    let song = Arc::clone(waiting.song());
    for recorder in [waiting.clone(), waiting.paused()] {
        assert!(Arc::ptr_eq(recorder.edited(pitch(0, 70)).song(), &song));
    }
}

#[test]
fn undo_while_recording_never_goes_to_another_part() {
    let arrange = |how| Change::Arrange { how };
    let recording = Recorder::default()
        .edited(arrange(Arrange::Copy))
        .edited(arrange(Arrange::Open { section: 0 }))
        .edited(Change::Bars { bars: 4 })
        .edited(arrange(Arrange::Open { section: 1 }))
        .started();
    let undone = recording.clone().undone();
    assert_eq!((undone.song().open(), undone.song().bars), (1, 2));
    assert!(!recording.can_undo());
    assert_eq!(undone.finished(None).undone().song().open(), 0);
}

#[test]
fn what_can_not_be_done_leaves_nothing_to_undo() {
    let arrange = |how| Change::Arrange { how };
    let full = (0..20).fold(Recorder::default(), |recorder, _| {
        recorder.edited(arrange(Arrange::Copy))
    });
    assert_eq!(full.song().sections().count(), 16);
    assert_eq!(full.before.len(), 15);
    let same = full.edited(arrange(Arrange::Move { from: 2, to: 2 }));
    assert_eq!(same.before.len(), 15);
}

#[test]
fn the_part_that_is_recorded_into_stays_open() {
    let both = Recorder::default().edited(Change::Arrange { how: Arrange::Copy });
    let recorder = played(both.started(), &[(0, on(60))])
        .edited(Change::Arrange {
            how: Arrange::Open { section: 0 },
        })
        .finished(Some(100));
    assert_eq!(recorder.song().open(), 1);
    assert_eq!(times(&recorder), [[(0, 100)]]);
}

#[test]
fn undo_while_recording_takes_away_the_last_note_and_then_the_one_before() {
    let three = recording(&[
        (0, on(60)),
        (10, off(60)),
        (20, on(62)),
        (30, off(62)),
        (40, on(64)),
        (50, off(64)),
    ])
    .edited(Change::Tempo { tempo: 140.0 });
    let two = three.clone().undone();
    assert_eq!(times(&two), [[(0, 10), (20, 10)]]);
    assert!((two.song().tempo - 140.0).abs() < f32::EPSILON);
    let one = two.undone();
    assert_eq!(times(&one), [[(0, 10)]]);
    assert!(one.clone().undone().song().is_empty());
    let other = played(one, &[(60, on(65)), (90, off(65))]).finished(None);
    assert_eq!(times(&other), [[(0, 10), (60, 30)]]);
    assert!(other.undone().song().is_empty());
    assert!(three.finished(None).undone().song().is_empty());
}

#[test]
fn clearing_while_recording_begins_another_layer() {
    let cleared = recording(&[(0, on(60)), (10, off(60))]).edited(Change::Clear);
    let recorder = played(cleared, &[(20, on(60)), (50, off(60))]);
    assert_eq!(times(&recorder), [[(20, 30)]]);
    assert_eq!(times(&recorder.undone().undone()), [[(0, 10)]]);
}

#[test]
fn a_change_while_recording_is_undone_apart_from_the_notes_around_it() {
    let take = Take {
        id: 5,
        ticks: 100,
        sample_rate: 8_000,
        sound: vec![0.5].into(),
    };
    let first = || recording(&[(0, on(60)), (10, off(60))]);
    let step = Change::Step {
        part: 1,
        step: 0,
        note: Some(33),
    };
    for changed in [first().edited(step), first().with_take(take)] {
        let song = Arc::clone(changed.song());
        let later = played(
            changed,
            &[(20, on(62)), (50, off(62)), (60, on(64)), (70, off(64))],
        );
        assert_eq!(times(&later)[0], [(0, 10), (20, 30), (60, 10)]);
        let undone = later.undone().undone();
        assert_eq!(undone.song(), &song);
        let again = played(undone, &[(80, on(65)), (90, off(65))]).undone();
        assert_eq!(again.song(), &song);
        assert_eq!(times(&again.undone()), [[(0, 10)]]);
    }
}

#[test]
fn the_last_two_hundred_changes_can_be_undone() {
    let many = (0..=MOST_UNDOS).fold(Recorder::default(), |recorder, at| {
        recorder.edited(Change::Step {
            part: 0,
            step: 0,
            note: Some(if at == 0 { 100 } else { 40 + (at % 2) as u8 }),
        })
    });
    let oldest = (0..MOST_UNDOS).fold(many, |recorder, _| {
        assert!(recorder.can_undo());
        recorder.undone()
    });
    assert_eq!(oldest.song().steps[0][0], Some(100));
    assert!(!oldest.can_undo());
}

#[test]
fn one_turn_of_the_swing_is_one_undo_and_leaves_the_notes_alone() {
    let old = recording(&[(0, on(60)), (300, off(60))]).finished(None);
    let song = Arc::clone(old.song());
    let turned = [0.2, 0.7, 0.4].into_iter().fold(old, |recorder, amount| {
        recorder.edited(Change::Swing { amount })
    });
    assert_eq!(turned.song().swing.amount(), 0.4);
    assert_eq!(turned.song().layers, song.layers);
    // The same again is no change.
    let same = turned.edited(Change::Swing { amount: 0.4 });
    assert_eq!(same.undone().song(), &song);
    let kept = Recorder::default().edited(Change::Swing { amount: 0.0 });
    assert!(!kept.can_undo());
}

#[test]
fn undo_keeps_the_tempo_and_the_effects_and_does_nothing_at_the_start() {
    let recorder = Recorder::default()
        .edited(Change::Bars { bars: 4 })
        .edited(Change::Tempo { tempo: 140.0 })
        .edited(Change::Effect {
            dial: EffectDial::Echo,
            value: 1.0,
        })
        .undone();
    assert!((recorder.song().effects.echo - 1.0).abs() < f32::EPSILON);
    assert_eq!(recorder.song().bars, Song::default().bars);
    assert!((recorder.song().tempo - 140.0).abs() < f32::EPSILON);
    let song = Arc::clone(recorder.song());
    assert!(Arc::ptr_eq(&song, recorder.undone().song()));
}

#[test]
fn opening_a_song_ends_the_recording_and_forgets_the_undos() {
    let other = Song::default().changed(Change::Bars { bars: 8 });
    let recorder = recording(&[(0, on(60)), (10, off(60)), (20, on(62))]).opened(other.clone());
    assert!(!recorder.can_undo());
    assert_eq!(**recorder.finished(Some(500)).song(), other);
}

#[test]
fn a_saved_song_opens_the_same() -> Result<(), serde_json::Error> {
    let song = recording(&[(0, on(60))])
        .edited(Change::Step {
            part: 1,
            step: 4,
            note: Some(33),
        })
        .finished(Some(100))
        .to_save();
    let read: Song = serde_json::from_str(&serde_json::to_string(&song)?)?;
    assert!(read.is_sound());
    assert_eq!(read, song);
    Ok(())
}
