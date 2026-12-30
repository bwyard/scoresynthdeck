//! A part that is different in one place.

use super::*;

/// Two notes in a part that is played twice, open where it is only for the second place.
fn only_here() -> Recorder {
    let first = recording(&[(0, on(60)), (10, off(60))]).finished(None);
    let twice = arrange(first, Arrange::Again { section: 0 });
    arrange(twice, Arrange::Here { place: 1 })
}

fn layers_in_each(recorder: &Recorder) -> Vec<usize> {
    let song = recorder.song();
    let after = song.after.iter().map(|section| section.layers.len());
    let before = song.before.iter().map(|section| section.layers.len());
    before.chain([song.layers.len()]).chain(after).collect()
}

#[test]
fn what_is_played_drawn_or_sung_everywhere_is_in_the_different_place_too() {
    let there = arrange(only_here().edited(STEP_ON), Arrange::Everywhere);
    let played = played(
        there.started(),
        &[(0, on(70)), (10, off(70)), (20, on(72)), (30, off(72))],
    );
    assert_eq!(layers_in_each(&played), [2, 2]);
    assert_eq!(played.song().after[0].layers[1].notes.len(), 2);
    let sung = played.clone().finished(None).with_take(Take {
        id: 1,
        ticks: BAR,
        sample_rate: 48_000,
        sound: Arc::from([]),
    });
    let drawn = sung.drawn(&[point(0, 60.0), point(900, 60.0)]);
    assert_eq!(layers_in_each(&drawn), [4, 4]);
    let back = (0..3).fold(drawn, |recorder, _| recorder.undone());
    assert_eq!(layers_in_each(&back), [1, 1]);
    assert!(back.song().after[0].steps[1][0].is_some());
    assert!(back.song().steps[1][0].is_none());
}

#[test]
fn what_is_recorded_only_here_is_heard_only_here_and_one_undo_takes_it_back() {
    let here = only_here();
    let recorded = played(here.clone().started(), &[(0, on(70)), (10, off(70))]).finished(None);
    assert_eq!(layers_in_each(&recorded), [1, 2]);
    assert_eq!(recorded.undone().song(), here.song());
}

#[test]
fn only_here_is_undone_as_one_change_and_opening_the_usual_one_is_none() {
    let here = only_here();
    let before = here.clone().undone();
    assert!(!before.song().has_only_here());
    assert_eq!(before.song().order.len(), 2);
    let changed = here.edited(STEP_ON);
    let there = arrange(changed.clone(), Arrange::Everywhere);
    assert_eq!(there.song().open(), 0);
    assert_eq!(there.before.len(), changed.before.len());
    let as_elsewhere = arrange(changed.clone(), Arrange::AsElsewhere);
    assert!(!as_elsewhere.song().has_only_here());
    assert_eq!(as_elsewhere.undone().song(), changed.song());
}

#[test]
fn while_it_records_the_place_stays_as_it_is() {
    let recording = only_here().started();
    for how in [
        Arrange::Everywhere,
        Arrange::AsElsewhere,
        Arrange::Here { place: 0 },
    ] {
        let next = arrange(recording.clone(), how);
        assert!(Arc::ptr_eq(next.song(), recording.song()));
    }
}
