//! Knobs that are turned while it records.

use super::*;

/// The points of every move, by the layer they are in.
fn moves(recorder: &Recorder) -> Vec<(usize, Vec<(i64, f32)>)> {
    let layers = recorder.song().layers.iter().enumerate();
    let of = |sweep: &deck_core::Sweep| {
        let points = sweep.points().iter();
        points.map(|point| (point.at, point.value)).collect()
    };
    layers
        .filter_map(|(at, layer)| Some((at, of(layer.sweep.as_ref()?))))
        .collect()
}

/// Records two bars, with a layer of one note already there.
fn with_a_note() -> Recorder {
    played(in_two_bars().started(), &[(0, on(60)), (200, off(60))])
        .finished(Some(300))
        .started()
}

#[test]
fn a_move_in_the_first_recording_is_as_long_as_the_loop_and_nothing_turned_is_lost() {
    let bars = |turns: &[(i64, f32)], end| {
        let turns: Vec<_> = turns.iter().map(|&(at, v)| (at, filter(v))).collect();
        let begun = recording(&[(0, on(60)), (200, off(60))]);
        let recorder = played(begun, &turns).finished(Some(end));
        let song = recorder.song();
        let last = moves(&recorder)[0].1.last().copied().unwrap();
        assert_eq!(song.layers[1].bars.unwrap_or(song.bars), song.bars);
        (song.bars, last)
    };
    let late = BAR + BAR / 4;
    assert_eq!(bars(&[(0, 0.9), (BAR / 2, 0.3)], BAR), (1, (BAR / 2, 0.3)));
    // Record was pressed nearest to one bar, but the knob still turned after that.
    assert_eq!(bars(&[(BAR, 0.9), (late, 0.3)], late), (2, (late, 0.3)));
}

#[test]
fn undo_in_the_first_recording_takes_the_move_back_before_the_note() {
    let begun = recording(&[(0, on(60)), (200, off(60))]);
    let recorder = played(begun, &[(400, filter(0.8)), (440, filter(0.3))]);
    let note = recorder.clone().undone();
    assert!(moves(&note).is_empty() && note.is_first_loop());
    assert_eq!(times(&note), [vec![(0, 200)]]);
    let recorder = recorder.finished(Some(BAR));
    assert_eq!(moves(&recorder).len(), 1);
    assert!(recorder.undone().song().is_empty());
}

#[test]
fn a_knob_that_is_turned_while_recording_is_a_layer_and_one_undo() {
    // Every step of a MIDI knob is a little further.
    let turn: Vec<_> = (0..=60)
        .map(|n| (n * 100, filter(1.0 - n as f32 / 100.0)))
        .collect();
    let recorder = played(with_a_note(), &turn);
    assert_eq!(recorder.song().layers.len(), 2);
    let recorder = recorder.finished(Some(7_000));
    let all = moves(&recorder);
    assert_eq!(all.len(), 1);
    let (layer, points) = &all[0];
    assert_eq!(*layer, 1);
    assert!(points.len() < 6, "it has stairs: {points:?}");
    let last = points.last().copied().unwrap();
    assert_eq!(last.0, 6_000);
    assert!((points[0].1 - 1.0).abs() < 0.01 && (last.1 - 0.4).abs() < 0.01);
    let undone = recorder.undone();
    assert_eq!(undone.song().layers.len(), 1);
    assert_eq!(moves(&undone).len(), 0);
}

#[test]
fn a_knob_is_only_kept_while_it_records() {
    let turn = [(100, filter(0.9)), (200, filter(0.5))];
    let not = vec![
        played(with_a_note().finished(None), &turn),
        played(with_a_note().paused(), &turn),
        played(with_a_note(), &[(-900, filter(0.5)), (-300, filter(0.2))]),
        // A touch, and a knob of a sound that is not in this part.
        played(with_a_note(), &[(100, filter(0.99)), (200, filter(1.0))]),
        played(with_a_note(), &[(100, turned(5, CUTOFF, 0.2))]),
        played(recording(&[]), &turn),
    ];
    for (at, recorder) in not.into_iter().enumerate() {
        let layers = recorder.song().layers.len();
        assert!(moves(&recorder).is_empty(), "number {at}");
        assert_eq!(recorder.finished(Some(400)).song().layers.len(), layers);
    }
    assert_eq!(moves(&played(with_a_note(), &turn)).len(), 1);
}

#[test]
fn a_knob_that_picks_from_a_list_makes_no_move() {
    let speech = (0_u8..)
        .zip(&deck_core::SOUNDS)
        .find(|(_, sound)| sound.name == "Robot voice")
        .map(|(sound, _)| Event::Sound { part: 0, sound })
        .unwrap();
    let knob = |knob, value| turned(0, SweepDial::Knob { knob }, value);
    let turn = |knob_nr| {
        let begin = [(0, speech), (0, on(60))];
        let turn = [(100, knob(knob_nr, 0.1)), (200, knob(knob_nr, 0.9))];
        moves(&played(recording(&begin), &turn)).len()
    };
    assert_eq!([turn(0), turn(1)], [0, 1]);
}

#[test]
fn a_held_note_is_enough_for_a_move_and_both_are_there_afterwards() {
    let recorder = recording(&[
        (0, on(60)),
        (100, filter(0.8)),
        (900, filter(0.3)),
        (1_000, off(60)),
    ])
    .finished(Some(1_100));
    assert_eq!(recorder.song().layers.len(), 2);
    assert_eq!(moves(&recorder).len(), 1);
    let notes = recorder.song().layers.iter().map(|it| it.notes.len());
    assert_eq!(notes.sum::<usize>(), 1);
    let undone = recorder.undone();
    assert!(undone.song().is_empty() && !undone.can_undo());
}

#[test]
fn undo_while_recording_takes_back_a_whole_turn_and_not_a_step_of_it() {
    let recorder = with_a_note();
    let recorder = played(
        recorder,
        &[
            (100, filter(0.97)),
            (140, filter(0.8)),
            (180, filter(0.6)),
            // A while later, and far from there.
            (3_000, filter(0.2)),
            (3_040, filter(0.1)),
        ],
    );
    let second = moves(&recorder);
    let first = recorder.undone();
    assert_ne!(moves(&first), second);
    assert_eq!(moves(&first)[0].1.last().map(|it| it.0), Some(180));
    let none = first.undone();
    assert_eq!(moves(&none).len(), 0);
    assert_eq!(none.song().layers.len(), 1);
    // And a note after that goes into a layer of its own.
    let next = played(none, &[(4_000, on(62)), (4_100, off(62))]);
    assert_eq!(times(&next), [vec![(0, 200)], vec![(4_000, 100)]]);
}

#[test]
fn a_move_goes_on_while_its_part_plays_again() {
    let times = Arrange::Times { place: 0, times: 2 };
    let twice = with_a_note().finished(None);
    let twice = twice.edited(Change::Arrange { how: times }).started();
    let bar = |n: i64| n * BAR / 2;
    let turn: Vec<_> = (0..8)
        .map(|n| (bar(n), filter(1.0 - n as f32 * 0.04)))
        .collect();
    let recorder = played(twice, &turn).finished(Some(BAR * 4));
    assert_eq!(recorder.song().layers[1].bars, Some(4));
    assert_eq!(moves(&recorder)[0].1.last().map(|it| it.0), Some(bar(7)));
}

#[test]
fn an_effect_goes_back_to_where_it_was_and_only_its_part_has_the_move() {
    let edit = |value| Change::Effect {
        dial: EffectDial::Echo,
        value,
    };
    let recorder = Recorder::default().edited(edit(0.1)).started();
    // The window turns it, and the deck says a little later when that was.
    let recorder = [(0, 0.2), (400, 0.4), (800, 0.6)]
        .into_iter()
        .fold(recorder, |recorder, (at, value)| {
            recorder.edited(edit(value)).heard(Some(at), echo(value))
        });
    assert_eq!(recorder.song().effects.echo, 0.6);
    let recorder = recorder.finished(Some(1_000));
    assert_eq!(recorder.song().effects.echo, 0.1);
    let all = moves(&recorder);
    assert_eq!(all[0].1.first().map(|it| it.1), Some(0.2));
    assert_eq!(all[0].1.last().map(|it| it.1), Some(0.6));
    let undone = recorder.undone();
    assert_eq!(
        (undone.song().layers.len(), undone.song().effects.echo),
        (0, 0.1)
    );
}

#[test]
fn undo_while_recording_puts_an_effect_back_when_its_move_is_gone() {
    let edit = |value| Change::Effect {
        dial: EffectDial::Echo,
        value,
    };
    let turned = |recorder: Recorder, turn: &[(i64, f32)]| {
        turn.iter().fold(recorder, |recorder, &(at, value)| {
            recorder.edited(edit(value)).heard(Some(at), echo(value))
        })
    };
    let echo_of = |recorder: &Recorder| recorder.song().effects.echo;
    let start = || Recorder::default().edited(edit(0.1)).started();
    let first = [(200, 0.2), (240, 0.4), (280, 0.6)];
    // As the first thing that is recorded, and after a note.
    for recorder in [start(), played(start(), &[(0, on(60)), (100, off(60))])] {
        let undone = turned(recorder, &first).undone();
        assert_eq!((moves(&undone).len(), echo_of(&undone)), (0, 0.1));
        assert_eq!(echo_of(&undone.clone().finished(Some(1_000))), 0.1);
        // The next turn begins there again.
        let again = turned(undone, &first).finished(Some(1_000));
        assert_eq!((moves(&again).len(), echo_of(&again)), (1, 0.1));
    }
    // Its first turn is still there after one undo.
    let twice = turned(turned(start(), &first), &[(4_000, 0.9), (4_040, 1.0)]);
    let once = twice.undone();
    assert_eq!((moves(&once).len(), echo_of(&once)), (1, 1.0));
    assert_eq!(echo_of(&once.undone()), 0.1);
}

#[test]
fn a_move_from_here_to_there_waits_for_a_recording() {
    let slow = Change::Sweep {
        layer: Some(0),
        dial: CUTOFF,
        from: 0.2,
        to: 0.9,
        bars: 2,
    };
    assert_eq!(moves(&with_a_note().edited(slow)).len(), 0);
    let made = with_a_note().finished(None).edited(slow);
    assert_eq!(moves(&made), [(1, vec![(0, 0.2), (BAR * 2, 0.9)])]);
    assert_eq!(moves(&made.undone()).len(), 0);
}
