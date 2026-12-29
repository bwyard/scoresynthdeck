//! Notes that are pulled into time, and layers that are split.

use super::*;

fn pull(how_far: HowFar) -> Pull {
    Pull {
        grid: Grid::default(),
        how_far,
    }
}

fn pulling(how_far: HowFar) -> Recorder {
    in_two_bars().pulling(Some(pull(how_far))).started()
}

fn ahead(recorder: &Recorder) -> Vec<i64> {
    recorder.ahead().iter().map(|it| it.at).collect()
}

#[test]
fn while_it_records_a_note_is_written_on_its_step_with_the_length_it_was_played_with() {
    let events = [
        (20, on(60)),
        (130, off(60)),
        (230, on(62)),
        (700, off(62)),
        // Just before the end it is for the begin of the next round.
        (2 * BAR - 30, on(64)),
        (2 * BAR + 100, off(64)),
    ];
    let full = played(pulling(HowFar::FULLY), &events);
    assert_eq!(times(&full), [[(0, 110), (240, 470), (0, 130)]]);
    let little = played(pulling(HowFar::LITTLE), &events);
    assert_eq!(
        times(&little),
        [[(10, 110), (235, 470), (2 * BAR - 15, 130)]]
    );
    let none = played(Recorder::default().started(), &events);
    assert_eq!(times(&none)[0][0], (20, 110));
}

#[test]
fn a_note_that_comes_early_is_told_once_so_that_it_is_not_heard_twice() {
    let next = |recorder: Recorder, at, event| recorder.heard(Some(at), event);
    let early = next(next(pulling(HowFar::FULLY), 230, on(60)), 236, off(60));
    assert_eq!(ahead(&early), [240]);
    assert_eq!(ahead(&next(early.clone(), 300, on(62))), [] as [i64; 0]);
    assert_eq!(ahead(&early.clone().let_go(Some(300))), [] as [i64; 0]);
    // One that is held until then was not in the song yet when its moment came.
    let long = next(next(early.clone(), 470, on(60)), 490, off(60));
    assert_eq!(ahead(&long), [] as [i64; 0]);
    // In the next round too, counted from where the song began.
    let later = next(next(early, 2 * BAR + 230, on(60)), 2 * BAR + 239, off(60));
    assert_eq!(ahead(&later), [2 * BAR + 240]);
    // Two keys that are down when it ends.
    let both = next(next(pulling(HowFar::FULLY), 230, on(60)), 231, on(62));
    assert_eq!(ahead(&both.finished(Some(235))), [240, 240]);
    // A tap before the first beat is written there, also when nothing is pulled.
    let tap = next(
        next(Recorder::default().started(), -50, on(60)),
        -20,
        off(60),
    );
    assert_eq!(ahead(&tap), [0]);
}

#[test]
fn the_same_note_on_the_same_step_is_there_once_and_one_undo_takes_back_one_press() {
    let one = played(pulling(HowFar::FULLY), &[(10, on(60)), (60, off(60))]);
    let two = played(one, &[(2 * BAR + 5, on(60)), (2 * BAR + 205, off(60))]);
    assert_eq!(times(&two), [[(0, 200)]]);
    let undone = two.undone();
    assert_eq!(times(&undone), [[(0, 50)]]);
    assert!(undone.undone().song().is_empty());
    // Without it both stay, as they were played.
    let free = played(
        in_two_bars().started(),
        &[
            (0, on(60)),
            (60, off(60)),
            (2 * BAR, on(60)),
            (2 * BAR + 9, off(60)),
        ],
    );
    assert_eq!(times(&free)[0].len(), 2);
}

#[test]
fn only_the_first_hit_of_a_roll_is_pulled_because_the_others_are_in_time() {
    let recorder = pulling(HowFar::FULLY)
        .heard(Some(37), on(60))
        .heard_again(Some(110), off(60))
        .heard_again(Some(120), on(60))
        .heard_again(Some(220), off(60))
        .heard_again(Some(240), on(60))
        .heard(Some(300), off(60));
    // Every 32nd, though it pulls to 16ths.
    assert_eq!(times(&recorder), [[(0, 73), (120, 100), (240, 60)]]);
    assert!(recorder.undone().song().is_empty());
}

#[test]
fn a_first_hit_that_is_pulled_onto_the_next_one_of_its_roll_is_one_note_with_it() {
    let roll = |recorder: Recorder| {
        recorder
            .heard(Some(170), on(60))
            .heard_again(Some(216), off(60))
            .heard_again(Some(240), on(60))
            .heard_again(Some(336), off(60))
            .heard_again(Some(360), on(60))
            .heard(Some(400), off(60))
    };
    let once = roll(pulling(HowFar::FULLY));
    assert_eq!(times(&once), [[(240, 96), (360, 40)]]);
    // The same roll once more, over the notes of the round before.
    assert_eq!(times(&roll(once)), [[(240, 96), (360, 40)]]);
    // Without pulling, all that was played is written.
    let free = Recorder::default().started();
    assert_eq!(times(&roll(free)), [[(170, 46), (240, 96), (360, 40)]]);
}

#[test]
fn what_is_off_in_the_mixer_is_not_recorded_by_hand_or_in_a_roll() {
    let turned = |recorder: Recorder, off| recorder.edited(Change::Off { part: 0, off });
    let silent = turned(Recorder::default().started(), true)
        .heard(Some(100), on(60))
        .heard_again(Some(200), off(60))
        .heard_again(Some(240), on(60))
        .heard(Some(300), off(60));
    assert_eq!(silent.song().layers, [] as [deck_core::Layer; 0]);
    // What began before that is written, and so is what comes after it.
    let held = turned(Recorder::default().started().heard(Some(0), on(60)), true);
    let released = turned(held.heard(Some(90), off(60)), false);
    let recorder = played(released, &[(240, on(62)), (300, off(62))]);
    let notes: Vec<_> = times(&recorder).concat();
    assert_eq!(notes, [(0, 90), (240, 60)]);
}

#[test]
fn with_swing_a_note_is_pulled_to_the_step_that_is_heard_late() {
    let swung = pulling(HowFar::FULLY).edited(Change::Swing { amount: 1.0 });
    // The second step is heard at 320, so 270 is nearer to it than to the first one.
    let recorder = played(swung, &[(270, on(60)), (290, off(60))]);
    assert_eq!(times(&recorder)[0][0].0, STEP);
    assert_eq!(ahead(&recorder), [STEP]);
}

#[test]
fn a_hand_on_the_theremin_is_never_pulled() {
    let lines = |recorder: Recorder| {
        let done = recorder
            .heard(Some(33), hand(60.0))
            .heard(Some(77), hand(62.0))
            .heard(Some(130), hand(0.0))
            .finished(Some(130));
        lines(&done)
    };
    let pulled = lines(pulling(HowFar::FULLY));
    assert_eq!(pulled.len(), 1);
    assert_eq!(pulled, lines(Recorder::default().started()));
}

#[test]
fn pulling_goes_on_in_another_song_and_after_a_show() {
    let keys = [(10, on(60)), (60, off(60))];
    let opened = pulling(HowFar::FULLY).opened(Song::default());
    assert_eq!(times(&played(opened.started(), &keys))[0][0].0, 0);
    let back = pulling(HowFar::FULLY).back_to(Recorder::default());
    assert_eq!(times(&played(back.started(), &keys))[0][0].0, 0);
}

#[test]
fn a_layer_is_pulled_afterwards_as_one_change_but_not_while_it_records() {
    let change = Change::Pull {
        layer: 0,
        pull: pull(HowFar::FULLY),
    };
    let recorder = recording(&[(20, on(60)), (90, off(60)), (250, on(62)), (300, off(62))]);
    assert!(Arc::ptr_eq(
        recorder.clone().edited(change).song(),
        recorder.song()
    ));
    let done = recorder.finished(None);
    let pulled = done.clone().edited(change);
    assert_eq!(times(&pulled), [[(0, 70), (240, 50)]]);
    // What is in time already leaves nothing to undo.
    let again = pulled.clone().edited(change);
    assert!(Arc::ptr_eq(again.song(), pulled.song()));
    assert_eq!(again.undone().song(), done.song());
}

#[test]
fn a_layer_is_split_as_one_change_but_not_while_it_records() {
    let change = Change::Split { layer: 0 };
    let begin = Event::Sound { part: 0, sound: 21 };
    let recorder = recording(&[(20, on(60)), (90, off(60)), (100, begin), (250, on(62))]);
    let recorder = recorder.heard(Some(300), off(62));
    assert!(recorder.song().layers[0].can_split());
    assert!(Arc::ptr_eq(
        recorder.clone().edited(change).song(),
        recorder.song()
    ));
    let done = recorder.finished(Some(300));
    let split = done.clone().edited(change);
    assert_eq!(times(&split), [[(20, 70)], [(250, 50)]]);
    // One sound leaves nothing to split, and nothing to undo.
    let again = split.clone().edited(change);
    assert!(Arc::ptr_eq(again.song(), split.song()));
    assert_eq!(again.undone().song().layers, done.song().layers);
}

#[test]
fn where_a_part_is_different_a_split_layer_is_not_followed_a_second_time() {
    let add = |part, at| {
        let how = NoteChange::Add {
            layer: 0,
            at,
            length: STEP,
            part,
            note: 60,
        };
        Change::Note { how }
    };
    let song = [Change::NewLayer, add(0, 0), add(1, STEP)]
        .into_iter()
        .fold(Recorder::default(), Recorder::edited);
    let again = arrange(song, Arrange::Again { section: 0 });
    let here = arrange(again, Arrange::Here { place: 1 });
    let only_first = here.edited(Change::Note {
        how: NoteChange::Remove { layer: 0, index: 1 },
    });
    let open = arrange(only_first, Arrange::Open { section: 0 });
    let split = open.edited(Change::Split { layer: 0 });
    let there = arrange(split.clone(), Arrange::Open { section: 1 });
    assert_eq!(times(&split), [[(0, STEP)], [(STEP, STEP)]]);
    assert_eq!(times(&there), [[(0, STEP)]]);
}
