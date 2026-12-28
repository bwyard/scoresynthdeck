//! Layers that go round by themselves, such as one bar of bass under four bars of piano.

use deck_core::{
    Arrange, BAR, BEAT, Change, Extra, Layer, Line, Note, NoteChange, Point, STEP, Song, Span,
    SpanChange, Take, Track, first_parts, render,
};
use proptest::prelude::*;
use std::sync::Arc;

const RATE: u32 = 48_000;
/// At 240 beats in a minute.
const FRAMES_IN_A_BAR: usize = RATE as usize;

fn note(at: i64, length: i64, note: u8) -> Note {
    Note {
        at,
        length,
        part: 0,
        note,
        velocity: 0.7,
        voice: first_parts()[0],
        extra: Extra::default(),
    }
}

fn song(bars: u8, layers: Vec<Layer>) -> Song {
    Song {
        tempo: 240.0,
        bars,
        layers,
        ..Song::default()
    }
}

fn with_notes(notes: Vec<Note>, bars: Option<u8>) -> Layer {
    Layer {
        notes,
        bars,
        ..Layer::default()
    }
}

fn hum(bars: u8, sample: impl Fn(usize) -> f32) -> Take {
    Take {
        id: 1,
        ticks: i64::from(bars) * BAR,
        sample_rate: RATE,
        sound: (0..usize::from(bars) * FRAMES_IN_A_BAR)
            .map(sample)
            .collect(),
    }
}

fn sung(take: Take, bars: Option<u8>) -> Layer {
    Layer {
        take: Some(take),
        bars,
        ..Layer::default()
    }
}

fn sound(song: &Song) -> Vec<f32> {
    render(&Arc::new(song.clone()), RATE, 1)
}

fn round(song: &Song, layer: usize, bars: Option<u8>) -> Song {
    song.clone().changed(Change::Round { layer, bars })
}

/// The same notes as somebody would write them for the whole part.
fn written_out(notes: &[Note], bars: u8, part: u8) -> Vec<Note> {
    let [round, end] = [bars, part].map(|bars| i64::from(bars) * BAR);
    let rounds = (0..).map(|nth| nth * round).take_while(|at| *at < end);
    rounds
        .flat_map(|begin| {
            notes.iter().map(move |note| Note {
                at: begin + note.at,
                length: note.length.min(round),
                ..*note
            })
        })
        .filter(|note| note.at < end)
        .collect()
}

#[test]
fn a_bar_of_beat_and_a_bar_of_bass_go_round_under_four_bars() {
    let bass = vec![note(0, STEP, 40), note(6 * STEP, STEP, 43)];
    let piano = vec![note(0, BAR, 60), note(3 * BAR, BAR, 64)];
    let made = |bass| {
        let layers = vec![bass, with_notes(piano.clone(), None)];
        song(4, layers).changed(Change::Step {
            part: 1,
            step: 4,
            note: Some(40),
        })
    };
    let short = made(with_notes(bass.clone(), Some(1)));
    let long = made(with_notes(written_out(&bass, 1, 4), None));
    assert_eq!(sound(&short), sound(&long));
    assert_ne!(sound(&short), sound(&made(with_notes(bass, None))));
}

#[test]
fn three_bars_over_four_begin_again_with_the_part() {
    let notes = vec![
        note(0, STEP, 60),
        note(BAR, STEP, 64),
        note(2 * BAR, STEP, 67),
    ];
    let out = written_out(&notes, 3, 4);
    assert_eq!(
        out.iter().map(|note| note.at / BAR).collect::<Vec<_>>(),
        [0, 1, 2, 3]
    );
    let short = song(4, vec![with_notes(notes, Some(3))]);
    let long = song(4, vec![with_notes(out, None)]);
    let twice = |song: &Song| {
        let song = song.clone().changed(Change::Arrange {
            how: Arrange::Times { place: 0, times: 2 },
        });
        sound(&song)
    };
    assert_eq!(twice(&short), twice(&long));
}

#[test]
fn a_note_that_is_longer_than_its_round_never_piles_up() {
    let held = |bars, length| song(4, vec![with_notes(vec![note(0, length, 60)], bars)]);
    assert_eq!(sound(&held(Some(1), 4 * BAR)), sound(&held(Some(1), BAR)));
}

#[test]
fn a_voice_goes_round_too_and_has_the_same_sound_every_time() {
    let wave = |frame: usize| (frame as f32 * 0.05).sin() * 0.4;
    let heard = sound(&song(4, vec![sung(hum(1, wave), Some(1))]));
    let bar = |nth: usize| &heard[nth * FRAMES_IN_A_BAR + 2_000..][..40_000];
    let loudest = bar(3).iter().fold(0.0_f32, |most, x| most.max(x.abs()));
    assert!(loudest > 0.15, "{loudest}");
    for nth in 1..4 {
        let is_same = bar(0)
            .iter()
            .zip(bar(nth))
            .all(|(a, b)| (a - b).abs() < 1e-3);
        assert!(is_same, "round {nth}");
    }
    let once = sound(&song(4, vec![sung(hum(1, wave), None)]));
    assert!(
        once[FRAMES_IN_A_BAR + 2_000..]
            .iter()
            .all(|x| x.abs() < 1e-3)
    );
}

/// The largest step from one sample to the next, with a voice of four bars that gets louder and louder. So its
/// end is far from its beginning.
fn roughest(part: u8, bars: Option<u8>) -> f32 {
    let end = 4.0 * FRAMES_IN_A_BAR as f32;
    let voice = hum(4, |frame| 0.1 + 0.8 * frame as f32 / end);
    let song = song(part, vec![sung(voice, bars)]);
    let heard = render(&Arc::new(song), RATE, 2);
    // Without its very first and last moment, where a real voice is silent.
    let end = usize::from(part) * 2 * FRAMES_IN_A_BAR - 1_000;
    let steps = heard.iter().zip(heard.iter().skip(1));
    steps
        .take(end)
        .skip(1_000)
        .map(|(one, next)| (next - one).abs())
        .fold(0.0, f32::max)
}

#[test]
fn a_voice_that_is_cut_off_by_its_round_does_not_click() {
    for bars in [1, 2, 3] {
        let rough = roughest(4, Some(bars));
        assert!(rough < 0.01, "{bars}: {rough}");
    }
}

#[test]
fn a_voice_that_is_longer_than_its_part_does_not_click() {
    let rough = roughest(2, None);
    assert!(rough < 0.01, "{rough}");
}

fn line(from: i64, to: i64, pitch: f32) -> Option<Line> {
    let point = |at| Point {
        at,
        pitch,
        volume: 0.5,
    };
    Line::drawn(&[point(from), point(to)], BAR)
}

#[test]
fn a_line_of_the_theremin_goes_round_and_is_rubbed_out_in_every_round() {
    let short = |bars: Option<u8>| {
        let layer = Layer::default().with_line(line(0, 2 * BEAT, 60.0).unwrap());
        song(2, vec![Layer { bars, ..layer }])
    };
    let is_heard = |song: &Song, beat: usize| {
        let frame = beat * FRAMES_IN_A_BAR / 4 + 6_000;
        sound(song)[frame..][..4_000].iter().any(|x| x.abs() > 0.01)
    };
    let beats = |song: &Song| [0, 1, 2, 4, 5, 6].map(|beat| is_heard(song, beat));
    assert_eq!(
        beats(&short(Some(1))),
        [true, true, false, true, true, false]
    );
    assert_eq!(
        beats(&short(None)),
        [true, true, false, false, false, false]
    );
    let rubbed = short(Some(1)).changed(Change::Erase {
        from: BAR + BEAT,
        to: 2 * BAR,
    });
    assert_eq!(beats(&rubbed), [true, false, false, true, false, false]);
    let all = short(Some(1)).changed(Change::Erase {
        from: 0,
        to: 2 * BAR,
    });
    assert_eq!(all.layers, []);
}

#[test]
fn a_drawing_for_the_whole_part_gets_a_layer_of_its_own() {
    let layer = Layer {
        bars: Some(1),
        ..Layer::default().with_line(line(0, BEAT, 60.0).unwrap())
    };
    let point = |at| Point {
        at,
        pitch: 70.0,
        volume: 0.5,
    };
    let drawn = song(2, vec![layer.clone()])
        .drawn(&[point(BAR), point(2 * BAR)])
        .unwrap();
    assert_eq!(drawn.layers.len(), 2);
    assert_eq!(drawn.layers[0], layer);
    assert_eq!(drawn.layers[1].bars, None);
}

#[test]
fn what_is_after_the_end_of_a_round_is_silent_and_comes_back() {
    let notes = vec![note(0, STEP, 60), note(2 * BAR, STEP, 64)];
    let long = song(4, vec![with_notes(notes.clone(), None)]);
    let short = round(&long, 0, Some(1));
    assert_eq!(short.layers[0].notes, notes);
    assert_eq!(round(&short, 0, None), long);
    let short_sound = sound(&short);
    let once = song(4, vec![with_notes(written_out(&notes[..1], 1, 4), None)]);
    assert_eq!(short_sound, sound(&once));
}

#[test]
fn a_layer_is_never_longer_than_its_part() {
    let first = song(4, vec![with_notes(vec![note(0, STEP, 60)], None)]);
    let bars = |song: &Song| song.layers[0].bars;
    for (wanted, is) in [
        (Some(0), Some(1)),
        (Some(3), Some(3)),
        (Some(4), None),
        (Some(255), None),
        (None, None),
    ] {
        assert_eq!(bars(&round(&first, 0, wanted)), is, "{wanted:?}");
    }
    assert_eq!(round(&first, 7, Some(1)), first);
    // The part gets shorter and longer again. The layer still knows its own length.
    let three = round(&first, 0, Some(3));
    let shorter = three.clone().changed(Change::Bars { bars: 2 });
    let plain = first.clone().changed(Change::Bars { bars: 2 });
    assert_eq!(sound(&shorter), sound(&plain));
    assert_eq!(shorter.changed(Change::Bars { bars: 4 }), three);
}

#[test]
fn a_note_can_only_be_put_where_it_is_heard() {
    let short = song(4, vec![with_notes(vec![note(0, STEP, 60)], Some(1))]);
    let change = |how| short.clone().changed(Change::Note { how });
    let add = |at, length| {
        change(NoteChange::Add {
            layer: 0,
            at,
            length,
            part: 0,
            note: 70,
        })
    };
    assert_eq!(add(BAR, STEP), short);
    assert_eq!(add(BAR - 1, 9 * BAR).layers[0].notes[1].length, BAR);
    let moved = |at| {
        change(NoteChange::Move {
            layer: 0,
            index: 0,
            at,
        })
    };
    assert_eq!(moved(BAR), short);
    assert_eq!(moved(BAR - 1).layers[0].notes[0].at, BAR - 1);
    let longer = change(NoteChange::Length {
        layer: 0,
        index: 0,
        length: 3 * BAR,
    });
    assert_eq!(longer.layers[0].notes[0].length, BAR);
    let track = Track::Layer { layer: 0 };
    let filled = short.clone().changed(Change::Notes {
        how: SpanChange::Fill {
            span: Span {
                track,
                from: 0,
                to: 4 * BAR,
            },
            every: BEAT,
            length: STEP,
            part: 0,
            note: 72,
        },
    });
    assert_eq!(filled.layers[0].notes.len(), 1 + 4);
    let clip = short.copied(Span {
        track,
        from: 0,
        to: BAR,
    });
    assert_eq!(short.clone().pasted(&clip, track, 2 * BAR), short);
}

#[test]
fn a_layer_with_impossible_bars_is_refused() {
    let with = |bars| song(4, vec![with_notes(vec![], bars)]);
    assert!(with(Some(8)).is_sound() && with(None).is_sound());
    assert!(!with(Some(0)).is_sound() && !with(Some(9)).is_sound());
}

fn notes(bars: u8) -> impl Strategy<Value = Vec<Note>> {
    let at = 0..i64::from(bars) * BAR;
    let one = (at, 1..5 * BAR, 40_u8..80).prop_map(|(at, length, pitch)| note(at, length, pitch));
    proptest::collection::vec(one, 1..5)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    #[test]
    fn a_layer_sounds_as_if_it_were_written_out(
        (bars, notes) in (1_u8..4).prop_flat_map(|bars| (Just(bars), notes(bars))),
        part in 1_u8..5,
        volume in 0.0_f32..2.0,
    ) {
        let made = |notes, bars| song(part, vec![Layer { volume, ..with_notes(notes, bars) }]);
        let short = made(notes.clone(), Some(bars));
        // A layer that is as long as its part is one without a length of its own.
        let out = made(written_out(&notes, bars.min(part), part), None);
        prop_assert_eq!(sound(&short), sound(&out));
        prop_assert!(short.is_sound());
    }
}
