//! Notes and holds that are played into the song.

use super::*;

#[test]
fn notes_go_round_the_loop_into_one_layer() {
    let recorder = recording(&[
        (-50, on(60)),
        (400, off(60)),
        (2 * BAR + 100, on(62)),
        (2 * BAR + 150, off(62)),
        (2 * BAR + 200, on(64)),
    ])
    .finished(Some(2 * BAR + 500));
    assert_eq!(times(&recorder), [[(0, 400), (100, 50), (200, 300)]]);
}

#[test]
fn nothing_is_added_without_recording_or_during_the_count_in() {
    let before = played(Recorder::default(), &[(10, on(60)), (20, off(60))]);
    let recorder = played(before.started(), &[(-900, on(60)), (-700, off(60))]).finished(Some(500));
    assert!(recorder.song().is_empty());
    assert!(!recorder.can_undo());
}

#[test]
fn a_note_held_when_the_song_stops_is_not_added() {
    let recorder = recording(&[(100, on(60))]).finished(None);
    assert!(recorder.song().is_empty());
}

#[test]
fn a_key_pressed_twice_without_letting_go_makes_two_notes() {
    let recorder = recording(&[(0, on(60)), (100, on(60)), (250, off(60))]);
    assert_eq!(times(&recorder), [[(0, 100), (100, 150)]]);
}

#[test]
fn a_note_for_a_part_that_does_not_exist_is_ignored() {
    let nowhere = Event::NoteOn {
        part: 200,
        note: 60,
        velocity: 1.0,
    };
    let recorder = recording(&[(0, nowhere)]).finished(Some(100));
    assert!(recorder.song().is_empty());
}

#[test]
fn a_layer_keeps_its_sound_and_undo_takes_all_of_it_away() {
    let sound = |sound| Event::Sound { part: 0, sound };
    let recorder = recording(&[
        (0, sound(5)),
        (100, on(60)),
        (150, off(60)),
        (300, on(60)),
        (350, off(60)),
    ])
    .finished(Some(500))
    .heard(None, sound(9));
    let notes = &recorder.song().layers[0].notes;
    assert!(notes.iter().all(|note| note.voice.sound == 5));
    assert_eq!(recorder.to_save().parts[0].sound, 9);
    assert!(recorder.undone().song().is_empty());
}

#[test]
fn a_hold_is_written_as_single_notes_and_is_one_undo() {
    let one = roll(Recorder::default().started(), 60, 0, 4);
    let two = roll(one, 62, BAR, 3).heard(Some(BAR + 700), off(62));
    let written = [0, 240, 480, 720, BAR, BAR + 240, BAR + 480].map(|at| (at, 192));
    assert_eq!(times(&two), [written]);
    let undone = two.clone().undone();
    assert_eq!(times(&undone), [&written[..4]]);
    assert!(undone.undone().song().is_empty());
    // Once the recording is over, all of it is one change, and every note can be changed.
    let done = two.finished(Some(2 * BAR));
    let fewer = done.edited(Change::Note {
        how: NoteChange::Remove { layer: 0, index: 1 },
    });
    assert_eq!(times(&fewer)[0].len(), 6);
    assert_eq!(times(&fewer.undone())[0].len(), 7);
}

#[test]
fn undo_takes_back_one_of_two_holds_that_go_on_at_once() {
    let again = |recorder: Recorder, note, at| {
        recorder
            .heard_again(Some(at), on(note))
            .heard_again(Some(at + 100), off(note))
    };
    let first = |recorder: Recorder, note, at| {
        recorder
            .heard(Some(at), on(note))
            .heard_again(Some(at + 100), off(note))
    };
    let recorder = first(Recorder::default().started(), 60, 0);
    let recorder = first(recorder, 62, 10);
    let recorder = again(again(recorder, 60, 240), 62, 250);
    let recorder = again(recorder, 60, 480);
    let notes = |recorder: &Recorder| -> Vec<(i64, u8)> {
        let notes = recorder.song().layers.iter().flat_map(|layer| &layer.notes);
        notes.map(|note| (note.at, note.note)).collect()
    };
    assert_eq!(notes(&recorder).len(), 5);
    // The second one goes, with all of its notes. The first one stays, also what came later.
    let undone = recorder.undone();
    assert_eq!(notes(&undone), [(0, 60), (240, 60), (480, 60)]);
    // Whoever still holds it plays on, and that can be undone by itself.
    let more = again(again(undone, 62, 500), 60, 720);
    assert_eq!(notes(&more).len(), 5);
    let undone = more.undone();
    assert_eq!(notes(&undone), [(0, 60), (240, 60), (480, 60), (720, 60)]);
    assert_eq!(notes(&undone.undone()), []);
}

#[test]
fn a_change_or_a_pause_in_the_middle_of_a_hold_keeps_every_note() {
    let begun = roll(Recorder::default().started(), 60, 0, 2);
    let changed = begun.edited(Change::Bars { bars: 4 });
    let more = changed
        .heard_again(Some(480), on(60))
        .heard_again(Some(600), off(60));
    assert_eq!(times(&more)[0].len(), 3);
    let undone = more.undone();
    assert_eq!((times(&undone)[0].len(), undone.song().bars), (2, 4));
    let paused = undone.paused();
    let silent = paused.heard_again(Some(720), on(60));
    let resumed = silent.resumed();
    let more = resumed
        .heard_again(Some(960), on(60))
        .heard(Some(1_000), off(60));
    assert_eq!(times(&more)[0].last(), Some(&(960, 40)));
    assert_eq!(times(&more)[0].len(), 3);
}

#[test]
fn a_hold_across_the_end_of_the_loop_and_one_that_begins_before_the_recording_are_written() {
    let long = roll(in_two_bars().started(), 60, 2 * BAR - STEP, 3);
    assert_eq!(
        times(&long),
        [[(2 * BAR - STEP, 192), (0, 192), (STEP, 192)]]
    );
    assert!(long.undone().song().is_empty());
    let late = Recorder::default()
        .heard(Some(0), on(60))
        .started()
        .heard_again(Some(240), on(60))
        .heard_again(Some(300), off(60))
        .heard_again(Some(480), on(60))
        .finished(Some(500));
    assert_eq!(times(&late), [[(240, 60), (480, 20)]]);
    assert!(late.undone().song().is_empty());
}

#[test]
fn nothing_is_kept_while_it_is_paused_and_then_it_goes_on_in_the_same_layer() {
    let sound = |sound| Event::Sound { part: 0, sound };
    let paused = recording(&[(0, sound(5)), (0, on(60))])
        .let_go(Some(40))
        .paused();
    let tried = played(
        paused,
        &[
            (45, off(60)),
            (50, sound(9)),
            (60, on(62)),
            (70, off(62)),
            (80, hand(60.0)),
            (90, on(67)),
        ],
    );
    assert_eq!(times(&tried), [[(0, 40)]]);
    let on_again = played(
        tried.resumed(),
        &[(100, off(67)), (110, on(64)), (130, off(64))],
    )
    .finished(Some(200));
    assert_eq!(times(&on_again), [[(0, 40), (110, 20)]]);
    let sounds = on_again.song().layers[0].notes.iter();
    assert_eq!(
        sounds.map(|note| note.voice.sound).collect::<Vec<_>>(),
        [5, 9]
    );
    assert!(on_again.undone().song().is_empty());
}

#[test]
fn a_note_is_recorded_with_the_shape_it_began_with() {
    let dark = |value| Event::Shape {
        part: 0,
        dial: ShapeDial::Cutoff,
        value,
    };
    let recorder = recording(&[
        (0, dark(0.2)),
        (100, on(60)),
        (120, dark(0.9)),
        (150, off(60)),
    ]);
    // The turn is a move, and the note is beside it.
    let notes = recorder.song().layers.iter().flat_map(|it| &it.notes);
    let cutoffs: Vec<_> = notes.map(|note| note.voice.shape.cutoff).collect();
    assert_eq!(cutoffs, [0.2]);
    assert_eq!(recorder.to_save().parts[0].shape.cutoff, 0.9);
}

#[test]
fn a_note_in_time_with_the_swing_is_written_on_its_step_and_a_hand_stays_where_it_was() {
    let swung = in_two_bars().edited(Change::Swing { amount: 1.0 });
    let hand = |volume| Event::Theremin {
        pitch: 60.0,
        volume,
    };
    let events = [
        (320, on(60)),
        (480, off(60)),
        (800, hand(0.5)),
        (960, hand(0.0)),
        (2 * BAR + 800, on(62)),
    ];
    let recorder = played(swung.started(), &events).finished(Some(2 * BAR + 960));
    assert_eq!(times(&recorder), [[(240, 240), (720, 240)]]);
    let line = recorder.song().layers[0].lines[0].points();
    let ends = [line.first(), line.last()].map(|point| point.map(|it| it.at));
    assert_eq!(ends, [Some(800), Some(960)]);
}

proptest! {
    #[test]
    fn a_recorded_note_is_heard_again_when_it_was_played(
        (at, long) in (0..2 * BAR - 1, 2_i64..BAR),
        amount in 0.0_f32..=1.0,
    ) {
        let swung = Recorder::default().edited(Change::Swing { amount });
        let recorder = played(swung.started(), &[(at, on(60)), (at + long, off(60))]);
        let song = recorder.song();
        let [note] = song.layers[0].notes[..] else {
            panic!("one note");
        };
        let again = song.swing.heard(note.at as f64);
        prop_assert!((again - at as f64).abs() < 1.0 || note.at == 0 && at > 2 * BAR - 2);
        let end = song.swing.heard((note.at + note.length) as f64);
        prop_assert!((end - (at + long) as f64).abs() < 2.5);
    }
}
