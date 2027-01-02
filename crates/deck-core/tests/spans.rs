//! Changing many notes at once, and hearing only some of them.

use deck_core::{
    Alone, Arrange, BAR, BLOCK, Change, Clip, Deck, Extra, Heard, KEYS, Layer, Note, Order, STEP,
    Song, Span, SpanChange, Track, first_parts,
};
use proptest::prelude::*;
use std::sync::Arc;

const RATE: u32 = 48_000;
const FIRST: Track = Track::Layer { layer: 0 };
const OTHER: Track = Track::Layer { layer: 1 };
const PAD: Track = Track::Beat { part: 2 };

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

/// A layer with notes on, after and before a step, an empty one, and a beat.
fn song() -> Song {
    let notes = vec![note(STEP + 90, 60), note(0, 64), note(2 * STEP - 1, 67)];
    let layers = vec![
        Layer {
            notes,
            ..Layer::default()
        },
        Layer::default(),
    ];
    [(0, 40), (3, 43)].into_iter().fold(
        Song {
            tempo: 240.0,
            layers,
            ..Song::default()
        },
        |song, (step, note)| {
            song.changed(Change::Step {
                part: 2,
                step,
                note: Some(note),
            })
        },
    )
}

fn span(track: Track, from: i64, to: i64) -> Span {
    Span { track, from, to }
}

fn after(song: Song, how: SpanChange) -> Song {
    song.changed(Change::Notes { how })
}

fn notes(song: &Song, layer: usize) -> Vec<(i64, u8)> {
    let notes = song
        .layers
        .iter()
        .skip(layer)
        .take(1)
        .flat_map(|layer| &layer.notes);
    notes.map(|note| (note.at, note.note)).collect()
}

fn beat(song: &Song) -> Vec<(usize, u8)> {
    let steps = song.steps.iter().skip(2).take(1).flatten().enumerate();
    steps
        .filter_map(|(at, note)| Some((at, (*note)?)))
        .collect()
}

#[test]
fn a_copy_keeps_every_note_as_far_from_its_step_as_it_was() {
    let clip = song().copied(span(FIRST, STEP, 2 * STEP));
    assert_eq!(clip.count(), 2);
    let both = song().pasted(&clip, OTHER, 5 * STEP);
    assert_eq!(notes(&both, 1), [(5 * STEP + 90, 60), (6 * STEP - 1, 67)]);
    assert_eq!(notes(&both, 0), notes(&song(), 0));
    let first = both.layers[1].notes[0];
    assert_eq!(
        Note {
            at: STEP + 90,
            ..first
        },
        note(STEP + 90, 60)
    );
}

#[test]
fn what_is_there_stays_and_the_same_note_does_not_come_twice() {
    let clip = song().copied(span(FIRST, 0, 2 * STEP));
    assert_eq!(song().pasted(&clip, FIRST, 0), song());
    let more = song().pasted(&clip, FIRST, STEP);
    assert_eq!(more.layers[0].notes.len(), 6);
    assert_eq!(more.clone().pasted(&clip, FIRST, STEP), more);
}

#[test]
fn what_would_be_after_the_end_is_left_out() {
    let clip = song().copied(span(FIRST, 0, 2 * STEP));
    let last = song().pasted(&clip, OTHER, 2 * BAR - STEP);
    assert_eq!(notes(&last, 1), [(2 * BAR - STEP, 64)]);
    for at in [2 * BAR, -BAR, i64::MAX] {
        assert_eq!(song().pasted(&clip, OTHER, at), song());
    }
    assert_eq!(song().pasted(&clip, Track::Layer { layer: 9 }, 0), song());
    assert_eq!(song().pasted(&Clip::default(), OTHER, 0), song());
}

#[test]
fn a_beat_goes_into_a_layer_with_its_sound_and_only_fitting_notes_come_back() {
    let clip = song().copied(span(PAD, 0, BAR));
    let layered = song().pasted(&clip, OTHER, 0);
    assert_eq!(notes(&layered, 1), [(0, 40), (3 * STEP, 43)]);
    assert_eq!(layered.layers[1].notes[0].voice, first_parts()[2]);

    let clip = song().copied(span(FIRST, 0, 2 * STEP));
    let pasted = song().pasted(&clip, PAD, STEP);
    assert_eq!(beat(&pasted), [(0, 40), (1, 64), (3, 43)]);
    assert_eq!(beat(&song().pasted(&clip, PAD, 3 * STEP)), beat(&song()));
    assert_eq!(song().pasted(&clip, PAD, BAR), song());
}

#[test]
fn taking_away_leaves_what_is_outside() {
    let take = |track, from, to| {
        after(
            song(),
            SpanChange::TakeAway {
                span: span(track, from, to),
            },
        )
    };
    assert_eq!(notes(&take(FIRST, STEP, 2 * STEP), 0), [(0, 64)]);
    assert_eq!(beat(&take(PAD, STEP, BAR)), [(0, 40)]);
    for nothing in [
        take(FIRST, STEP, STEP),
        take(FIRST, BAR, 0),
        take(OTHER, 0, BAR),
    ] {
        assert_eq!(nothing, song());
    }
}

#[test]
fn a_chord_stays_the_same_chord_when_it_goes_as_far_as_it_can() {
    let higher = |track, by| {
        let span = span(track, 0, BAR);
        after(song(), SpanChange::Higher { span, by })
    };
    let pitches = |song: &Song| notes(song, 0).into_iter().map(|(_, note)| note);
    assert!(pitches(&higher(FIRST, 2)).eq([62, 66, 69]));
    assert!(pitches(&higher(FIRST, 127)).eq([120, 124, 127]));
    assert!(pitches(&higher(FIRST, -128)).eq([0, 4, 7]));
    assert_eq!(beat(&higher(PAD, -2)), [(0, 38), (3, 41)]);
    assert_eq!(higher(OTHER, 5), song());
}

#[test]
fn louder_and_softer_keep_the_difference_between_notes() {
    let mut song = song();
    song.layers[0].notes[1].velocity = 0.8;
    let louder = |by| {
        let span = span(FIRST, 0, BAR);
        let changed = after(song.clone(), SpanChange::Louder { span, by });
        let notes = changed.layers[0].notes.iter();
        notes
            .map(|note| (note.velocity * 100.0).round() as i32)
            .collect::<Vec<_>>()
    };
    assert_eq!(louder(0.1), [60, 90, 60]);
    assert_eq!(louder(9.0), [70, 100, 70]);
    assert_eq!(louder(-9.0), [5, 35, 5]);
    assert_eq!(louder(f32::NAN), [50, 80, 50]);
}

#[test]
fn a_fill_adds_a_note_every_so_often_and_leaves_what_is_there() {
    let fill = |track, every| {
        let how = SpanChange::Fill {
            span: span(track, 0, BAR),
            every,
            length: 80,
            part: 3,
            note: 50,
        };
        after(song(), how)
    };
    let filled = fill(OTHER, 320);
    assert_eq!(filled.layers[1].notes.len(), 12);
    let last = filled.layers[1].notes[11];
    assert_eq!((last.at, last.length, last.note), (11 * 320, 80, 50));
    assert_eq!(last.voice, first_parts()[3]);
    let again = SpanChange::Fill {
        span: span(OTHER, 0, BAR),
        every: 320,
        length: 80,
        part: 3,
        note: 50,
    };
    assert_eq!(after(filled.clone(), again), filled);
    assert_eq!(
        beat(&fill(PAD, 3 * STEP)),
        [(0, 40), (3, 43), (6, 50), (9, 50), (12, 50), (15, 50)]
    );
    for every in [0, -1, 59] {
        assert_eq!(fill(OTHER, every), song());
    }
}

/// What the deck tells of while it plays, for so many steps.
fn listen(song: Song, orders: Vec<Order>, steps: usize) -> Vec<Heard> {
    let mut deck = Deck::new(RATE, Arc::new(song), Alone::default());
    let mut orders = orders.into_iter();
    let mut heard = Vec::new();
    // A step takes 3000 frames at this speed.
    let mut sound = vec![0.0; BLOCK * 10];
    for _ in 0..steps * 3_000 / sound.len() {
        deck.fill(&mut sound, 1, || orders.next(), |what| heard.push(what));
    }
    heard
}

/// The notes that the loop played, and the first step it told of.
fn played(heard: &[Heard]) -> (Vec<u8>, Option<i64>) {
    let steps = heard.iter().find_map(|what| match what {
        Heard::Step { step } => Some(*step),
        _ => None,
    });
    let notes = heard.iter().filter_map(|what| match what {
        Heard::Loop { note, .. } => Some(*note),
        _ => None,
    });
    (notes.collect(), steps)
}

/// Every note has the sound of its part, so that the deck tells of it.
fn told() -> Song {
    let [_, _, _, voice, ..] = first_parts();
    let notes = |all: &[Note]| all.iter().map(|note| Note { voice, ..*note }).collect();
    let song = song();
    let own = song
        .layers
        .first()
        .map_or_default(|layer| notes(&layer.notes));
    let layer = |notes| Layer {
        notes,
        ..Layer::default()
    };
    Song {
        layers: vec![layer(own), layer(notes(&[note(0, 80)]))],
        ..song
    }
}

#[test]
fn it_can_begin_at_any_step_of_the_part() {
    let from = |from| {
        let orders = vec![Order::RunFrom { from, place: None }];
        played(&listen(told(), orders, 4))
    };
    let all = vec![40, 64, 80, 60, 67, 43];
    assert_eq!(from(0), (all.clone(), Some(0)));
    assert_eq!(from(3 * STEP), (vec![43], Some(3)));
    assert_eq!(from(STEP + 60), (vec![60, 67, 43], Some(2)));
    assert_eq!(from(-5).1, Some(0));
    // From the last moment it goes round to the first step.
    assert_eq!(from(i64::MAX), (all, Some(0)));
}

#[test]
fn the_whole_song_can_begin_in_the_middle_of_a_place() {
    let song = told()
        .changed(Change::Bars { bars: 1 })
        .changed(Change::Arrange { how: Arrange::Copy })
        .changed(Change::Notes {
            how: SpanChange::TakeAway {
                span: span(FIRST, 0, BAR),
            },
        });
    let begin = |place| {
        let from = 15 * STEP;
        listen(song.clone(), vec![Order::RunFrom { from, place }], 3)
    };
    let places = |heard: &[Heard]| {
        let places = heard.iter().filter_map(|what| match what {
            Heard::Place { place } => Some(*place),
            _ => None,
        });
        places.collect::<Vec<_>>()
    };
    let first = begin(Some(0));
    assert_eq!(places(&first), [0, 1]);
    assert_eq!(played(&first), (vec![40, 80], Some(15)));
    let last = begin(Some(1));
    assert_eq!(places(&last), [1]);
    assert!(last.contains(&Heard::End));
    // A place that is not there is the open part, which goes round.
    let none = begin(Some(7));
    assert_eq!((places(&none), played(&none).0), (vec![], vec![40, 80]));
}

#[test]
fn only_one_layer_or_beat_is_heard_and_then_everything_again() {
    let only = |song: Song, only| {
        let from = Order::RunFrom {
            from: 0,
            place: None,
        };
        played(&listen(song, vec![Order::Only(only), from], 4)).0
    };
    assert_eq!(only(told(), Some(FIRST)), [64, 60, 67]);
    assert_eq!(only(told(), Some(OTHER)), [80]);
    assert_eq!(only(told(), Some(PAD)), [40, 43]);
    assert_eq!(only(told(), Some(Track::Beat { part: 5 })), [] as [u8; 0]);
    assert_eq!(only(told(), None), [40, 64, 80, 60, 67, 43]);
    let off = told().changed(Change::Mute {
        layer: Some(0),
        muted: true,
    });
    assert_eq!(only(off.clone(), Some(FIRST)), [64, 60, 67]);
    assert_eq!(only(off, None), [40, 80, 43]);
}

#[test]
fn the_whole_song_is_heard_whole_also_after_only_one_layer() {
    let run = Order::Run {
        count_in: false,
        whole: true,
    };
    let heard = listen(told(), vec![Order::Only(Some(PAD)), run], 4);
    assert_eq!(played(&heard).0, [40, 64, 80, 60, 67, 43]);
}

fn tracks() -> impl Strategy<Value = Track> {
    prop_oneof![
        (0_usize..4).prop_map(|layer| Track::Layer { layer }),
        (0_u8..20).prop_map(|part| Track::Beat { part }),
    ]
}

fn spans() -> impl Strategy<Value = Span> {
    (tracks(), any::<i64>(), -BAR..9 * BAR, -BAR..9 * BAR, 0..9).prop_map(
        |(track, wild, from, to, kind)| {
            let to = if kind == 0 { wild } else { to };
            Span { track, from, to }
        },
    )
}

fn changes() -> impl Strategy<Value = SpanChange> {
    prop_oneof![
        spans().prop_map(|span| SpanChange::TakeAway { span }),
        (spans(), any::<i8>()).prop_map(|(span, by)| SpanChange::Higher { span, by }),
        (spans(), any::<f32>()).prop_map(|(span, by)| SpanChange::Louder { span, by }),
        (spans(), 0..BAR, any::<i64>(), 0_u8..20, any::<u8>()).prop_map(
            |(span, every, length, part, note)| SpanChange::Fill {
                span,
                every,
                length,
                part,
                note
            }
        ),
    ]
}

/// Numbers as large as a window can send.
#[test]
fn a_fill_or_a_copy_with_impossible_moments_adds_nothing_wrong() {
    let fill = |from, every| SpanChange::Fill {
        span: span(OTHER, from, i64::MAX),
        every,
        length: 80,
        part: 3,
        note: 50,
    };
    for every in [i64::MAX, i64::MAX - 1, i64::MAX / 2] {
        let filled = after(song(), fill(STEP, every));
        let at: Vec<_> = filled.layers[1].notes.iter().map(|note| note.at).collect();
        assert_eq!(at, [STEP], "every {every}");
    }
    let all = song().copied(span(FIRST, i64::MIN, i64::MAX));
    for at in [i64::MIN, i64::MAX] {
        assert_eq!(song().pasted(&all, OTHER, at).layers[1].notes, []);
    }
}

proptest! {
    #[test]
    fn after_any_changes_the_song_can_still_be_played(
        all in proptest::collection::vec((changes(), spans(), tracks(), any::<i64>()), 0..20),
    ) {
        let changed = all.into_iter().fold(song(), |song, (how, from, to, at)| {
            let clip = song.copied(from);
            after(song, how).pasted(&clip, to, at % (3 * BAR))
        });
        prop_assert!(changed.is_sound());
        prop_assert_eq!(changed.layers.len(), 2);
    }

    #[test]
    fn a_cut_that_is_put_back_is_the_same_song(from in 0..2 * BAR, to in 0..2 * BAR) {
        let cut = span(FIRST, from, to);
        let clip = song().copied(cut);
        let back = after(song(), SpanChange::TakeAway { span: cut }).pasted(&clip, FIRST, from);
        let sorted = |song: &Song| {
            let mut all = notes(song, 0);
            all.sort_unstable();
            all
        };
        prop_assert_eq!(sorted(&back), sorted(&song()));
    }
}

#[test]
fn a_fill_in_a_layer_that_waits_has_its_sound() {
    let voice = first_parts()[4];
    let waits = Song::default().changed(Change::NewSound { voice });
    let how = SpanChange::Fill {
        span: span(FIRST, 0, BAR),
        every: 4 * STEP,
        length: STEP,
        part: KEYS,
        note: 60,
    };
    let filled = after(waits, how);
    assert_eq!(filled.layers[0].notes.len(), 4);
    assert_eq!(filled.layers[0].voice(), Some(&voice));
}

#[test]
fn a_layer_that_loses_all_of_its_sounds_at_once_keeps_the_first() {
    let other = Note {
        part: 0,
        voice: first_parts()[0],
        ..note(0, 60)
    };
    let mut both = song();
    both.layers[0].notes = vec![note(0, 60), other];
    let empty = after(
        both,
        SpanChange::TakeAway {
            span: span(FIRST, 0, BAR),
        },
    );
    assert_eq!(empty.layers[0].voice(), Some(&note(0, 60).voice));
}
