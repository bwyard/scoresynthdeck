//! Pull into time. What is pulled has to sound as if somebody had written it on the steps.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use deck_core::{
    Ahead, Alone, BAR, BEAT, BLOCK, Change, Deck, Extra, Grid, Heard, HowFar, Layer, Line, Note,
    NoteLength, Order, Part, Point, Pull, STEP, Song, Swing, Take, first_parts, render,
};
use proptest::prelude::*;
use std::sync::Arc;

const RATE: u32 = 48_000;
/// Its sound has no noise, so it is the same every time.
const PAD: u8 = 0;
const LENGTHS: [NoteLength; 4] = [
    NoteLength::Quarter,
    NoteLength::Eighth,
    NoteLength::Sixteenth,
    NoteLength::ThirtySecond,
];

fn pull(length: NoteLength, triplet: bool, how_far: HowFar) -> Pull {
    Pull {
        grid: Grid { length, triplet },
        how_far,
    }
}

fn sixteenths() -> Pull {
    pull(NoteLength::Sixteenth, false, HowFar::FULLY)
}

fn note(at: i64, length: i64, note: u8) -> Note {
    Note {
        at,
        length,
        part: PAD,
        note,
        velocity: 0.7,
        voice: first_parts()[usize::from(PAD)],
        extra: Extra::default(),
    }
}

/// Two bars, with these notes in the only layer.
fn song(notes: Vec<Note>) -> Song {
    Song {
        layers: vec![Layer {
            notes,
            ..Layer::default()
        }],
        ..Song::default()
    }
}

fn pulled(song: &Song, pull: Pull) -> Song {
    song.clone().changed(Change::Pull { layer: 0, pull })
}

fn times(song: &Song) -> Vec<(i64, i64, u8)> {
    let notes = song.layers[0].notes.iter();
    notes
        .map(|note| (note.at, note.length, note.note))
        .collect()
}

#[test]
fn a_note_goes_to_the_nearest_step_and_stays_as_long_as_it_was() {
    let played = song(vec![
        note(10, 100, 40),
        note(119, 300, 41),
        // Right in the middle is late, and not early.
        note(120, 77, 42),
        note(230, 1, 43),
        note(2 * STEP, 55, 44),
    ]);
    let wanted = [
        (0, 100, 40),
        (0, 300, 41),
        (STEP, 77, 42),
        (STEP, 1, 43),
        (2 * STEP, 55, 44),
    ];
    assert_eq!(times(&pulled(&played, sixteenths())), wanted);
}

#[test]
fn it_goes_as_much_of_the_way_as_somebody_wants() {
    // 80 ticks late, and 40 early.
    let played = song(vec![note(80, 50, 40), note(200, 50, 41)]);
    let wanted = [
        (0, [80, 200]),
        (25, [60, 210]),
        (50, [40, 220]),
        (75, [20, 230]),
        (100, [0, 240]),
        // Nobody can send this from the screen, and it does not go past the step.
        (255, [0, 240]),
    ];
    for (percent, begins) in wanted {
        let pull = pull(NoteLength::Sixteenth, false, HowFar(percent));
        let now = times(&pulled(&played, pull));
        assert_eq!([now[0].0, now[1].0], begins, "{percent}");
    }
}

#[test]
fn a_little_is_half_of_the_way() {
    let played = song(vec![note(20, 50, 40), note(200, 50, 41), note(480, 50, 42)]);
    let little = pull(NoteLength::Sixteenth, false, HowFar::LITTLE);
    let once = pulled(&played, little);
    assert_eq!(times(&once), [(10, 50, 40), (220, 50, 41), (480, 50, 42)]);
    let twice = pulled(&once, little);
    assert_eq!(times(&twice), [(5, 50, 40), (230, 50, 41), (480, 50, 42)]);
}

#[test]
fn every_length_has_its_own_steps() {
    let steps = |triplet| {
        LENGTHS.map(|length| {
            let played = song(vec![note(410, 50, 40)]);
            times(&pulled(&played, pull(length, triplet, HowFar::FULLY)))[0].0
        })
    };
    assert_eq!(steps(false), [0, 480, 480, 360]);
    assert_eq!(steps(true), [640, 320, 480, 400]);
}

#[test]
fn a_note_just_before_the_end_belongs_to_the_begin_and_is_heard_there() {
    let early = song(vec![note(2 * BAR - 9, 500, 40)]);
    assert_eq!(times(&pulled(&early, sixteenths())), [(0, 500, 40)]);
    // A layer of one bar in a part of two goes round after its own bar. What is behind that is not heard, so
    // it stays, and does not come to the begin.
    let mut short = song(vec![
        note(BAR - 9, 500, 40),
        note(BAR + 7, 50, 41),
        note(2 * BAR - 9, 50, 42),
    ]);
    short.layers[0].bars = Some(1);
    let wanted = [(0, 500, 40), (BAR + 7, 50, 41), (2 * BAR - 9, 50, 42)];
    assert_eq!(times(&pulled(&short, sixteenths())), wanted);
}

#[test]
fn equal_notes_on_one_step_become_one_and_different_ones_stay() {
    let [mut soft, loud] = [note(5, 300, 40), note(-9 + STEP, 60, 40)];
    soft.velocity = 0.3;
    let other_sound = Note {
        voice: Part {
            sound: 7,
            ..soft.voice
        },
        ..note(8, 20, 40)
    };
    let other_pad = Note {
        part: 4,
        ..note(8, 20, 40)
    };
    let twin = note(12, 60, 40);
    let played = song(vec![
        soft,
        loud,
        twin,
        other_sound,
        other_pad,
        note(9, 20, 41),
    ]);
    let layers = pulled(&played, sixteenths()).layers;
    let now = &layers[0].notes;
    // The one that is left is as loud and as long as the larger of both.
    let kept = Note {
        at: 0,
        velocity: 0.7,
        ..soft
    };
    let wanted = [
        kept,
        Note { at: STEP, ..loud },
        Note {
            at: 0,
            ..other_sound
        },
        Note { at: 0, ..other_pad },
        note(0, 20, 41),
    ];
    assert_eq!(now[..], wanted);
}

#[test]
fn equal_notes_at_both_ends_of_the_loop_become_one() {
    let played = song(vec![note(0, 1, 42), note(7200, 1, 42)]);
    let quarter = pull(NoteLength::Quarter, false, HowFar::FULLY);
    assert_eq!(times(&pulled(&played, quarter)), [(0, 1, 42)]);
}

#[test]
fn voices_lines_other_layers_and_the_beat_stay_as_they_are() {
    let points = [30, 700].map(|at| Point {
        at,
        pitch: 60.0,
        volume: 0.5,
    });
    let take = Take {
        id: 1,
        ticks: 2 * BAR,
        sample_rate: RATE,
        sound: vec![0.1; 480].into(),
    };
    let mut full = song(vec![note(33, 50, 40)]).changed(Change::Step {
        part: 1,
        step: 3,
        note: Some(33),
    });
    full.layers[0].lines = vec![Line::drawn(&points, 2 * BAR).unwrap()];
    full.layers.push(Layer {
        take: Some(take),
        ..Layer::default()
    });
    full.layers.push(Layer {
        notes: vec![note(55, 50, 45)],
        ..Layer::default()
    });
    let mut wanted = full.clone();
    wanted.layers[0].notes[0].at = 0;
    assert_eq!(pulled(&full, sixteenths()), wanted);
    for layer in [1, 3, usize::MAX] {
        let pull = sixteenths();
        assert_eq!(full.clone().changed(Change::Pull { layer, pull }), full);
    }
}

#[test]
fn with_swing_it_is_heard_as_late_as_a_note_that_was_written_on_the_step() {
    let swing = |song: Song| song.changed(Change::Swing { amount: 1.0 });
    let played = swing(song(vec![note(220, 100, 40), note(500, 100, 41)]));
    let written = swing(song(vec![note(STEP, 100, 40), note(2 * STEP, 100, 41)]));
    let now = pulled(&played, sixteenths());
    assert_eq!(now, written);
    let [now, wanted] = [now, written].map(|song| render(&Arc::new(song), RATE, 1));
    let first = now
        .iter()
        .zip(&wanted)
        .position(|(now, wanted)| now.to_bits() != wanted.to_bits());
    assert_eq!((first, now.len()), (None, wanted.len()));
}

fn hit_at(told: &[(i64, Heard)]) -> Vec<i64> {
    let hits = told.iter();
    hits.filter(|(_, what)| {
        *what
            == Heard::Loop {
                part: PAD,
                note: 40,
            }
    })
    .map(|(at, _)| *at)
    .collect()
}

/// Plays, and does this at these moments. Says when the song played its note.
fn heard(song: Song, ticks: i64, orders: Vec<(i64, Order)>) -> Vec<i64> {
    let mut deck = Deck::new(RATE, Arc::new(song), Alone::default());
    let mut orders = orders.into_iter().peekable();
    let run = Order::Run {
        count_in: false,
        whole: false,
    };
    let mut told = Vec::new();
    let mut begin = Some(run);
    while deck.position().is_none_or(|now| now < ticks) {
        let now = deck.position().unwrap_or(0);
        deck.fill(
            &mut [0.0; BLOCK],
            1,
            || {
                begin
                    .take()
                    .or_else(|| orders.next_if(|(at, _)| *at <= now).map(|it| it.1))
            },
            |what| told.push((now, what)),
        );
    }
    hit_at(&told)
}

#[test]
fn a_note_that_a_hand_played_ahead_is_not_played_again_by_the_song_until_the_next_round() {
    let empty = Song {
        bars: 1,
        ..Song::default()
    };
    let written = Song {
        layers: song(vec![note(STEP, 50, 40)]).layers,
        ..empty.clone()
    };
    let ahead = Ahead {
        part: PAD,
        note: 40,
        at: STEP,
    };
    let late = |at| (at - 2..=at + 2).contains(&STEP);
    let twice = heard(
        empty.clone(),
        2 * BAR,
        vec![(200, Order::Song(Arc::new(written.clone())))],
    );
    assert!(twice.len() == 2 && late(twice[0]), "{twice:?}");
    let known = |ahead| {
        let orders = vec![
            (200, Order::Ahead(ahead)),
            (200, Order::Song(Arc::new(written.clone()))),
        ];
        heard(empty.clone(), 2 * BAR, orders)
    };
    assert_eq!((known(ahead).len(), known(ahead)[0] > BAR), (1, true));
    // Another pad, another note and another moment are others.
    for other in [
        Ahead { part: 4, ..ahead },
        Ahead { note: 41, ..ahead },
        Ahead { at: 0, ..ahead },
    ] {
        assert_eq!(known(other).len(), 2);
    }
}

#[test]
fn a_song_that_begins_again_has_every_note_and_the_beat_is_never_left_out() {
    let ahead = Ahead {
        part: PAD,
        note: 40,
        at: STEP,
    };
    let run = || Order::Run {
        count_in: false,
        whole: false,
    };
    let written = song(vec![note(STEP, 50, 40)]);
    let again = heard(written, BAR, vec![(100, Order::Ahead(ahead)), (150, run())]);
    assert_eq!(again.len(), 1);
    let beat = Song::default().changed(Change::Step {
        part: PAD,
        step: 1,
        note: Some(40),
    });
    assert_eq!(heard(beat, BAR, vec![(100, Order::Ahead(ahead))]).len(), 1);
}

#[test]
fn many_notes_ahead_are_all_known_and_old_ones_make_room() {
    let round = |at: i64| {
        (0..10).map(move |note| Ahead {
            part: PAD,
            note: 40 + note,
            at,
        })
    };
    // Six chords of ten notes, one after the other, and then the one that counts.
    let old = (1..7).flat_map(|nth| round(nth * STEP).map(move |it| (nth * STEP - 40, it)));
    let last = round(8 * STEP).map(|it| (8 * STEP - 40, it));
    let orders = old.chain(last).map(|(at, it)| (at, Order::Ahead(it)));
    let written = song(vec![note(8 * STEP, 50, 40)]);
    assert_eq!(heard(written, BAR, orders.collect()), [] as [i64; 0]);
}

fn grids() -> impl Strategy<Value = Pull> {
    let far = prop_oneof![(0_u8..=100).prop_map(HowFar), Just(HowFar::FULLY)];
    (0_usize..4, any::<bool>(), far)
        .prop_map(|(length, triplet, how_far)| pull(LENGTHS[length], triplet, how_far))
}

proptest! {
    #[test]
    fn whatever_is_played_nothing_is_lost_doubled_or_far_from_where_it_was(
        played in proptest::collection::vec((0..2 * BAR, 1..BAR, 40_u8..43), 0..30),
        pull in grids(),
        amount in 0.0_f32..=1.0,
    ) {
        let notes: Vec<_> = played.iter().map(|(at, length, key)| note(*at, *length, *key)).collect();
        let before = song(notes.clone()).changed(Change::Swing { amount });
        let after = pulled(&before, pull);
        prop_assert!(after.is_sound());
        let step = pull.grid.ticks();
        let now = &after.layers[0].notes;
        // Nothing is on top of an equal one.
        let places: std::collections::BTreeSet<_> = now.iter().map(|it| (it.at, it.note)).collect();
        prop_assert_eq!(places.len(), now.len());
        // Every note that was played is still there, not further away than half a step, round the end too.
        for old in &notes {
            let is_it = |new: &&Note| {
                let away = (new.at - old.at).rem_euclid(2 * BAR);
                new.note == old.note
                    && away.min(2 * BAR - away) <= step / 2
                    && new.length >= old.length
            };
            prop_assert!(now.iter().any(|new| is_it(&new)), "{old:?} is gone");
        }
        if pull.how_far == HowFar::FULLY {
            prop_assert!(now.iter().all(|it| it.at % step == 0));
            prop_assert_eq!(pulled(&after, pull), after);
        }
    }

    #[test]
    fn no_note_overtakes_another(a in -BEAT..4 * BAR, b in -BEAT..4 * BAR, pull in grids()) {
        let (first, second) = (a.min(b), a.max(b));
        prop_assert!(pull.moved(first) <= pull.moved(second));
    }

    #[test]
    fn a_note_that_is_pulled_is_heard_on_a_step_that_swings(
        at in 0..BAR,
        amount in 0.0_f32..=1.0,
    ) {
        let to = sixteenths().moved(at);
        let swing = Swing::new(amount).unwrap();
        let late = swing.heard(to as f64) - to as f64;
        prop_assert!((late > 0.0) == (to % (2 * STEP) != 0 && amount > 1e-6));
    }
}
