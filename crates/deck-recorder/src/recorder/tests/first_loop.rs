//! The first recording says how long the loop is.

use super::*;

/// A key for a moment, at each of these.
fn taps(at: &[i64]) -> Vec<(i64, Event)> {
    at.iter()
        .flat_map(|at| [(*at, on(60)), (at + 100, off(60))])
        .collect()
}

#[test]
fn the_first_recording_says_how_long_the_loop_is() {
    let begun = recording(&taps(&[0, BAR, 2 * BAR]));
    assert!(begun.is_first_loop());
    assert_eq!(begun.song().bars, LONGEST);
    let ended = begun.finished(Some(3 * BAR + 200));
    assert!(!ended.is_first_loop());
    assert_eq!(ended.song().bars, 3);
    assert_eq!(times(&ended), [[(0, 100), (BAR, 100), (2 * BAR, 100)]]);
    // The next one goes round in it.
    let next = played(ended.started(), &taps(&[4 * BAR])).finished(Some(9 * BAR));
    assert_eq!(next.song().bars, 3);
    assert_eq!(times(&next)[1], [(BAR, 100)]);
}

#[test]
fn undo_takes_the_first_recording_away_and_the_next_one_can_be_another_length() {
    let ended = recording(&taps(&[0, 4 * BAR])).finished(Some(5 * BAR));
    assert_eq!(ended.song().bars, 5);
    let undone = ended.undone();
    assert!(undone.song().is_empty() && !undone.can_undo());
    assert_eq!(undone.song().bars, 2);
    let again = played(undone.started(), &taps(&[0])).finished(Some(BAR));
    assert_eq!(again.song().bars, 1);
}

#[test]
fn undo_during_the_first_recording_and_after_it_never_leaves_the_longest_loop() {
    let events = taps(&[0, BAR]);
    let begun = recording(&events).edited(Change::Swing { amount: 0.5 });
    let begun = played(begun, &taps(&[2 * BAR]));
    let one_less = begun.clone().undone();
    assert_eq!(one_less.finished(Some(3 * BAR)).song().bars, 3);
    let mut now = begun.finished(Some(3 * BAR));
    while now.can_undo() {
        assert_eq!(now.song().bars, 3);
        now = now.undone();
    }
    assert_eq!(now.song().bars, 2);
}

#[test]
fn what_was_done_before_the_first_recording_can_still_be_undone_after_it() {
    let step = |note| Change::Step {
        part: 3,
        step: 0,
        note,
    };
    let empty = Recorder::default()
        .edited(step(Some(40)))
        .edited(step(None));
    let ended = played(empty.started(), &taps(&[0])).finished(Some(3 * BAR));
    assert_eq!(ended.song().bars, 3);
    let before = ended.undone().undone();
    assert_eq!(before.song().steps[3][0], Some(40));
    assert_eq!(before.song().bars, 2);
}

#[test]
fn a_first_recording_without_anything_changes_nothing() {
    for now in [None, Some(5 * BAR)] {
        let ended = Recorder::default().started().finished(now);
        assert_eq!(ended.song().bars, 2);
        assert!(!ended.can_undo());
    }
}

#[test]
fn a_first_recording_that_ends_with_the_song_is_as_long_as_it_played() {
    let stopped = recording(&taps(&[0])).let_go(Some(4 * BAR - 50));
    assert_eq!(stopped.finished(None).song().bars, 4);
    let begun = recording(&taps(&[0, BAR + 50]));
    assert_eq!(begun.finished(None).song().bars, 1);
    assert_eq!(
        recording(&taps(&[0])).finished(Some(20 * BAR)).song().bars,
        8
    );
}

#[test]
fn a_length_that_somebody_picked_stays() {
    let bars = |bars| Change::Bars { bars };
    // Also when it was that already, and also while the first recording goes on.
    for (before, during) in [
        (Some(2), None),
        (Some(5), None),
        (None, Some(3)),
        (None, Some(8)),
    ] {
        let begun = Recorder::default();
        let begun = match before {
            Some(picked) => begun.edited(bars(picked)),
            None => begun,
        };
        let begun = played(begun.started(), &taps(&[0]));
        assert_eq!(begun.is_first_loop(), before.is_none());
        let begun = match during {
            Some(picked) => begun.edited(bars(picked)),
            None => begun,
        };
        let ended = begun.finished(Some(BAR));
        assert_eq!(Some(ended.song().bars), before.or(during));
        assert_eq!(Some(ended.cleared().bars), before.or(during));
        assert!(!ended.begun().started().is_first_loop());
    }
    let taken_back = Recorder::default().edited(bars(5)).undone().started();
    assert!(taken_back.is_first_loop());
    let still = Recorder::default().edited(bars(4)).edited(bars(5));
    assert!(!still.undone().started().is_first_loop());
    // The length that a new song has anyway can be picked too.
    let step = Change::Step {
        part: 3,
        step: 0,
        note: Some(40),
    };
    for lengths in [&[2][..], &[4, 2]] {
        let begun = Recorder::default();
        let picked = lengths.iter().fold(begun, |it, to| it.edited(bars(*to)));
        assert!(!picked.edited(step).undone().started().is_first_loop());
    }
    let back = Recorder::default().edited(bars(4)).edited(bars(2));
    assert!(back.undone().undone().started().is_first_loop());
}

#[test]
fn a_song_with_something_in_it_keeps_its_length() {
    let beat = Recorder::default().edited(Change::Step {
        part: 3,
        step: 0,
        note: Some(40),
    });
    assert!(!beat.started().is_first_loop());
    let saved = Song {
        bars: 4,
        ..Song::default()
    };
    assert!(!Recorder::default().opened(saved).started().is_first_loop());
    let copy = Change::Arrange { how: Arrange::Copy };
    assert!(!Recorder::default().edited(copy).started().is_first_loop());
}

#[test]
fn a_new_song_after_a_first_recording_can_have_another_length() {
    let ended = recording(&taps(&[0])).finished(Some(5 * BAR));
    let song = ended.cleared();
    assert!(song.is_empty());
    assert_eq!(song.bars, 2);
    assert!(ended.opened(song).started().is_first_loop());
}

#[test]
fn a_new_song_after_a_saved_one_can_have_another_length_too() {
    let saved = recording(&taps(&[0])).finished(Some(3 * BAR)).to_save();
    assert_eq!(saved.bars, 3);
    let again = Recorder::default().opened(saved);
    let song = again.cleared();
    assert_eq!(song.bars, 2);
    assert!(again.opened(song).started().is_first_loop());
    // A length that waits for its first note was picked.
    let picked = Recorder::default().edited(Change::Bars { bars: 5 });
    let again = Recorder::default().opened(picked.to_save());
    assert_eq!(again.cleared().bars, 5);
}

#[test]
fn a_song_that_is_saved_during_the_first_recording_is_as_long_as_it_is_by_then() {
    let begun = recording(&taps(&[0, BAR + BAR / 2]));
    assert_eq!(begun.to_save().bars, 2);
    for (now, bars) in [(None, 2), (Some(4 * BAR), 4), (Some(30 * BAR), 8)] {
        let saved = begun.to_save_at(now);
        assert_eq!(saved.bars, bars);
        assert_eq!(saved.layers[0].notes.len(), 2);
    }
    // The recording itself goes on as before.
    assert!(begun.is_first_loop());
    assert_eq!(begun.song().bars, LONGEST);
    let moved = begun.edited(Change::Note {
        how: NoteChange::Remove { layer: 0, index: 1 },
    });
    assert_eq!(moved.song().bars, LONGEST);
    // Without anything in it there is no length yet.
    let empty = Recorder::default().started();
    assert_eq!(empty.to_save_at(Some(5 * BAR)).bars, 2);
}
