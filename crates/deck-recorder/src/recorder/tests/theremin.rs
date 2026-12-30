//! A hand on the theremin, and lines that are drawn.

use super::*;

#[test]
fn the_theremin_is_recorded_as_a_line_in_the_layer_with_the_notes() {
    let recorder = recording(&[
        (0, on(60)),
        (100, hand(60.0)),
        (140, hand(64.0)),
        (300, off(60)),
        (500, AWAY),
    ])
    .finished(Some(800));
    assert_eq!(recorder.song().layers.len(), 1);
    assert_eq!(times(&recorder), [[(0, 300)]]);
    assert_eq!(lines(&recorder), [[(100, 60.0), (140, 64.0), (500, 64.0)]]);
    assert!(recorder.undone().song().is_empty());
}

#[test]
fn a_hand_that_stood_still_did_not_glide() {
    let recorder = recording(&[(0, hand(60.0)), (1_000, hand(72.0)), (1_010, AWAY)]);
    let line = &recorder.song().layers[0].lines[0];
    let pitch = line.at(1_000.0 - STILL as f64).expect("a sound").pitch;
    assert!((pitch - 60.0).abs() < 0.05, "{pitch}");
}

#[test]
fn a_hand_that_stays_when_the_loop_begins_again_makes_a_line_for_each_side() {
    let hands = [(2 * BAR - 500, hand(60.0))];
    let recorder = played(in_two_bars().started(), &hands).finished(Some(2 * BAR + 700));
    assert_eq!(
        lines(&recorder),
        [
            [(2 * BAR - 500, 60.0), (2 * BAR, 60.0)],
            [(0, 60.0), (700, 60.0)]
        ]
    );
}

#[test]
fn a_drawing_is_heard_but_only_its_line_is_kept() {
    let drawing = Event::Drawing {
        pitch: 60.0,
        volume: 0.8,
    };
    let heard = recording(&[(0, drawing), (500, drawing)]).finished(Some(900));
    assert!(heard.song().is_empty() && !heard.can_undo());
    let drawn = heard.drawn(&[point(0, 60.0), point(500, 62.0)]);
    assert_eq!(lines(&drawn), [[(0, 60.0), (500, 62.0)]]);
}

#[test]
fn undo_takes_back_the_last_line_or_brings_back_what_was_cleared() {
    let one = Recorder::default().drawn(&[point(0, 60.0), point(900, 60.0)]);
    let two = one.clone().drawn(&[point(2_000, 70.0), point(3_000, 70.0)]);
    assert_eq!(lines(&two).len(), 2);
    assert_eq!(lines(&two.clone().undone()), lines(&one));
    let cleared = two.clone().edited(Change::ClearLines);
    assert!(cleared.song().is_empty());
    assert_eq!(cleared.undone().song(), two.song());
}

#[test]
fn rubbing_where_nothing_is_leaves_nothing_to_undo() {
    let nothing = Recorder::default()
        .edited(Change::Erase { from: 0, to: 500 })
        .edited(Change::ClearLines)
        .drawn(&[]);
    assert!(!nothing.can_undo());
}

#[test]
fn a_song_with_lines_opens_the_same_and_a_broken_line_is_refused() {
    let song = Recorder::default()
        .drawn(&[point(0, 60.0), point(3_840, 60.0)])
        .to_save();
    let text = serde_json::to_string(&song).expect("text");
    let read = |text: &str| serde_json::from_str::<Song>(text).expect("a song");
    assert_eq!(read(&text), song);
    for (whole, broken) in [
        ("\"at\":0", "\"at\":-1"),
        ("\"at\":3840", "\"at\":0"),
        ("60.0", "500.0"),
    ] {
        assert!(text.contains(whole));
        assert!(!read(&text.replace(whole, broken)).is_sound());
    }
}

#[test]
fn a_song_without_lines_is_written_as_before() {
    let song = recording(&[(0, on(60)), (10, off(60))]).to_save();
    let text = serde_json::to_string(&song).expect("text");
    assert!(!text.contains("lines"));
    assert_eq!(serde_json::from_str::<Song>(&text).expect("a song"), song);
}
