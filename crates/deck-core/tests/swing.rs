//! Every second step a little late. What is heard is compared with a straight song in which somebody has
//! written every note where the swing brings it.

use deck_core::{
    Alone, Arpeggio, Arrange, BAR, BEAT, BLOCK, Change, Cut, Deck, Easy, Ending, EndingKind, Event,
    Extra, Heard, KEYS, Layer, Note, Order, Pace, Part, Play, Point, SAMPLE, STEP, Sample, Song,
    Swing, Take, Wave, first_parts, render,
};
use proptest::prelude::*;
use std::sync::Arc;

const RATE: u32 = 48_000;
/// With this one nothing falls exactly between two blocks.
const TEMPO: f32 = 97.3;

fn frames(ticks: i64) -> usize {
    (ticks as f64 / f64::from(TEMPO) / BEAT as f64 * 60.0 * f64::from(RATE)) as usize
}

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

fn song(notes: Vec<Note>) -> Song {
    let layer = Layer {
        notes,
        ..Layer::default()
    };
    Song {
        tempo: TEMPO,
        layers: vec![layer],
        ..Song::default()
    }
}

fn swung(song: &Song, amount: f32) -> Song {
    song.clone().changed(Change::Swing { amount })
}

/// Where the swing brings a tick. At full swing it brings every third one to a whole tick.
fn heard(at: i64) -> i64 {
    Swing::new(1.0)
        .map_or(0.0, |swing| swing.heard(at as f64))
        .round() as i64
}

fn written_out(notes: &[Note]) -> Vec<Note> {
    notes
        .iter()
        .map(|note| Note {
            at: heard(note.at),
            length: heard(note.at + note.length) - heard(note.at),
            ..*note
        })
        .collect()
}

fn sound(song: &Song) -> Vec<f32> {
    render(&Arc::new(song.clone()), RATE, 2)
}

fn loudest(sound: &[f32]) -> f32 {
    sound.iter().fold(0.0, |most, x| most.max(x.abs()))
}

fn whole(count_in: bool) -> Order {
    Order::Run {
        count_in,
        whole: true,
    }
}

const ROUND: Order = Order::Run {
    count_in: false,
    whole: false,
};

fn deck(song: &Song) -> Deck<Alone> {
    Deck::new(RATE, Arc::new(song.clone()), Alone::default())
}

/// What is heard while it plays, and in which block each thing begins.
fn played(
    deck: &mut Deck<Alone>,
    orders: impl IntoIterator<Item = Order>,
    ticks: i64,
) -> (Vec<f32>, Vec<(usize, Heard)>) {
    let mut orders = orders.into_iter();
    let mut sound = vec![0.0; frames(ticks) / BLOCK * BLOCK];
    let mut told = Vec::new();
    for (at, block) in sound.chunks_mut(BLOCK).enumerate() {
        deck.fill(block, 1, || orders.next(), |what| told.push((at, what)));
    }
    (sound, told)
}

fn begun(told: &[(usize, Heard)]) -> Vec<(i64, u8)> {
    let ticks = |block: usize| (block * BLOCK) as f64 / frames(BAR) as f64 * BAR as f64;
    told.iter()
        .filter_map(|(at, what)| match what {
            Heard::Loop { note, .. }
            | Heard::Live {
                event: Event::NoteOn { note, .. },
                ..
            } => Some((ticks(*at).round() as i64, *note)),
            _ => None,
        })
        .collect()
}

fn is_near(told: &[(i64, u8)], wanted: &[(i64, u8)]) {
    assert_eq!(told.len(), wanted.len(), "{told:?} is not {wanted:?}");
    for (told, wanted) in told.iter().zip(wanted) {
        let is_same = (told.0 - wanted.0).abs() <= 1 && told.1 == wanted.1;
        assert!(is_same, "{told:?} is not {wanted:?}");
    }
}

fn four_steps() -> Song {
    (0..4).fold(song(vec![]), |song, step| {
        song.changed(Change::Step {
            part: 0,
            step,
            note: Some(40 + step),
        })
    })
}

#[test]
fn every_second_step_of_the_beat_is_late() {
    let steps = |amount, second: i64| {
        let (_, told) = played(&mut deck(&swung(&four_steps(), amount)), [ROUND], BEAT);
        is_near(
            &begun(&told),
            &[(0, 40), (second, 41), (480, 42), (480 + second, 43)],
        );
    };
    steps(0.0, 240);
    steps(0.5, 280);
    steps(1.0, 320);
}

#[test]
fn the_light_of_a_step_is_on_when_its_note_is_heard() {
    let (_, told) = played(&mut deck(&swung(&four_steps(), 1.0)), [ROUND], BEAT);
    let blocks = |is: fn(&Heard) -> bool| -> Vec<usize> {
        let all = told.iter().filter(|(_, what)| is(what));
        all.map(|(at, _)| *at).collect()
    };
    let steps = blocks(|what| matches!(what, Heard::Step { .. }));
    assert_eq!(steps, blocks(|what| matches!(what, Heard::Loop { .. })));
}

#[test]
fn a_whole_song_with_an_ending_and_its_files_are_as_written_out() {
    let notes = [
        note(0, STEP, 60),
        note(STEP, STEP, 62),
        note(3 * STEP + 120, 60, 64),
        note(BAR + STEP, BAR, 65),
        note(2 * BAR - STEP, STEP, 67),
    ];
    let made = |notes| {
        let ending = Some(Ending {
            kind: EndingKind::Fade,
            beats: 3,
        });
        [
            Arrange::Copy,
            Arrange::Times { place: 1, times: 2 },
            Arrange::Ending { place: 0, ending },
        ]
        .into_iter()
        .fold(song(notes), |song, how| {
            song.changed(Change::Arrange { how })
        })
    };
    let one = swung(&made(notes.to_vec()), 1.0);
    let other = made(written_out(&notes));
    assert!(loudest(&sound(&one)) > 0.05);
    assert_eq!(sound(&one), sound(&other));
    let [stem, wanted] = [&one, &other].map(|song| sound(&song.stems()[0].song));
    assert_eq!(stem, wanted);
    for order in [
        || whole(true),
        || Order::Around { place: 0 },
        || Order::RunFrom {
            from: STEP,
            place: Some(1),
        },
    ] {
        let start = order();
        let other_start = match &start {
            Order::RunFrom { from, place } => Order::RunFrom {
                from: heard(*from),
                place: *place,
            },
            _ => order(),
        };
        let live = played(&mut deck(&one), [start], 5 * BAR);
        assert!(loudest(&live.0) > 0.05);
        assert_eq!(live.0, played(&mut deck(&other), [other_start], 5 * BAR).0);
    }
}

#[test]
fn a_recording_a_line_and_the_click_stay_where_they_are() {
    let point = |at, pitch| Point {
        at,
        pitch,
        volume: 0.8,
    };
    let line = song(vec![])
        .drawn(&[point(STEP, 60.0), point(3 * STEP, 72.0)])
        .unwrap();
    let take = Take {
        id: 1,
        ticks: 2 * BAR,
        sample_rate: RATE,
        sound: (0..frames(2 * BAR))
            .map(|at| (at as f32 * 0.05).sin() * 0.4)
            .collect(),
    };
    let sung = Layer {
        take: Some(take),
        ..Layer::default()
    };
    let layers = line.layers.iter().cloned().chain([sung]).collect();
    let both = Song { layers, ..line };
    assert!(loudest(&sound(&both)) > 0.1);
    assert_eq!(sound(&both), sound(&swung(&both, 1.0)));
    let clicks =
        |song: &Song| played(&mut deck(song), [Order::Click(true), whole(true)], 2 * BAR).0;
    let empty = song(vec![]);
    assert!(loudest(&clicks(&empty)) > 0.05);
    assert_eq!(clicks(&empty), clicks(&swung(&empty, 1.0)));
}

/// A song with a sample of so many seconds on a pad, and that pad on the second step.
fn sampled(play: Play, seconds: f32) -> Song {
    let count = (seconds * RATE as f32) as u32;
    let wave = Wave::new(
        RATE,
        (0..count)
            .map(|at| (at as f32 * 0.03).sin() * 0.5)
            .collect(),
    );
    let part = Part {
        sound: SAMPLE,
        note: 60,
        knobs: [0.0, 1.0, 0.0, 0.0],
        sample: Some(Cut {
            id: 1,
            root: 60,
            fine: 0.0,
            play,
            backwards: false,
            piece: 0,
        }),
        ..first_parts()[1]
    };
    let mut song = Song {
        bars: 1,
        samples: vec![Sample {
            id: 1,
            name: "Voice".into(),
            wave: Arc::new(wave),
            is_changed: false,
        }],
        ..song(vec![])
    };
    let pads = song.parts.split_off(2);
    song.parts.pop();
    song.parts.extend([part].into_iter().chain(pads));
    song.changed(Change::Step {
        part: 1,
        step: 1,
        note: Some(60),
    })
}

/// From the first moment that is not silent.
fn from_its_start(sound: &[f32]) -> &[f32] {
    let start = sound.iter().position(|x| *x != 0.0);
    let start = start.unwrap_or(sound.len()) / BLOCK * BLOCK;
    sound.get(start..).unwrap_or_default()
}

#[test]
fn a_sample_on_a_late_step_is_the_same_sample_only_later() {
    for play in [Play::Once, Play::Held, Play::Round, Play::Toggle] {
        // Shorter than the step, just as long as it was, and much longer.
        for seconds in [0.02, 0.13, 0.6] {
            let song = sampled(play, seconds);
            let [straight, late] =
                [0.0, 1.0].map(|amount| render(&Arc::new(swung(&song, amount)), RATE, 1));
            let [one, other] = [&straight, &late].map(|sound| from_its_start(sound));
            let moved = (straight.len() - one.len()).abs_diff(late.len() - other.len());
            assert!(moved.abs_diff(frames(80)) <= BLOCK, "{play:?}: {moved}");
            let both = one.len().min(other.len());
            assert!(loudest(&one[..both]) > 0.05);
            assert_eq!(one[..both], other[..both], "{play:?} {seconds}");
            assert!(loudest(&one[both..]).max(loudest(&other[both..])) < 1e-3);
            let recorded = Song {
                layers: song.kept(None).unwrap().1.layers,
                ..song.clone().changed(Change::Clear)
            };
            let own = render(&Arc::new(swung(&recorded, 1.0)), RATE, 1);
            assert_eq!(from_its_start(&own).len(), other.len(), "{play:?}");
        }
    }
}

#[test]
fn an_arpeggio_goes_along_while_the_song_plays_and_not_by_itself() {
    let easy = Easy {
        arpeggio: Arpeggio::Up,
        pace: Pace::Four,
        ..Easy::default()
    };
    let song = swung(&song(vec![]), 1.0).changed(Change::Easy { easy });
    let key = || {
        Order::Play(Event::NoteOn {
            part: KEYS,
            note: 60,
            velocity: 0.8,
        })
    };
    let times = |orders: Vec<Order>| begun(&played(&mut deck(&song), orders, BEAT).1);
    let at = |ticks: [i64; 4]| ticks.map(|at| (at, 60));
    is_near(&times(vec![ROUND, key()]), &at([0, 320, 480, 800]));
    is_near(&times(vec![key()]), &at([0, 240, 480, 720]));
}

#[test]
fn a_kept_loop_has_no_swing_and_takes_that_of_its_new_song() {
    let notes = vec![note(0, STEP, 60), note(STEP, STEP, 64)];
    let (_, kept) = swung(&song(notes.clone()), 1.0).kept(Some(0)).unwrap();
    assert!(!kept.has_swing());
    let new = swung(&song(vec![]), 0.5);
    let put = new.clone().with_kept(kept.clone()).unwrap();
    assert_eq!(put.swing, new.swing);
    assert_eq!(put.layers[1].notes, notes);
    let alone = new.only_kept(kept).unwrap();
    assert_eq!(sound(&alone), sound(&swung(&song(notes), 0.5)));
}

#[test]
fn a_new_song_is_straight_and_nonsense_changes_nothing() {
    let song = swung(&four_steps(), 0.3);
    assert_eq!(swung(&song, f32::NAN), song);
    assert_eq!(swung(&song, f32::INFINITY), song);
    assert_eq!(swung(&song, 9.0), swung(&song, 1.0));
    assert!(!song.changed(Change::Clear).has_swing());
}

/// Ticks that full swing brings to whole ones.
fn thirds(range: std::ops::Range<i64>) -> impl Strategy<Value = i64> {
    (range.start / 3..range.end / 3).prop_map(|at| at * 3)
}

fn notes() -> impl Strategy<Value = Vec<Note>> {
    let one = (thirds(0..2 * BAR), thirds(3..BAR), 48_u8..84);
    proptest::collection::vec(one, 1..12).prop_map(|all| {
        all.into_iter()
            .map(|(at, long, key)| note(at, long, key))
            .collect()
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    #[test]
    fn any_notes_sound_as_written_out_in_the_file_and_live_from_anywhere(
        notes in notes(),
        from in thirds(0..2 * BAR),
    ) {
        let one = swung(&song(notes.clone()), 1.0);
        let other = song(written_out(&notes));
        prop_assert_eq!(sound(&one), sound(&other));
        let live = |song: &Song, from| {
            let (sound, told) = played(&mut deck(song), [Order::RunFrom { from, place: None }], 3 * BAR);
            (sound, begun(&told))
        };
        prop_assert_eq!(live(&one, from), live(&other, heard(from)));
    }

    #[test]
    fn back_at_zero_it_is_the_old_song(notes in notes(), amount in 0.0_f32..=1.0) {
        let old = song(notes);
        let back = swung(&swung(&old, amount), 0.0);
        prop_assert_eq!(&back, &old);
        prop_assert_eq!(swung(&old, amount).layers, old.layers);
    }

    #[test]
    fn no_note_is_lost_or_comes_twice_while_the_swing_is_turned(
        notes in notes(),
        turns in proptest::collection::vec((1_usize..600, 0.0_f32..=1.0), 1..40),
    ) {
        let old = song(notes);
        let length = frames(2 * BAR) * 3 / BLOCK;
        let mut deck = deck(&old);
        let mut told = Vec::new();
        let mut run = Some(ROUND);
        let mut turned = turns.iter().cycle();
        let mut left = 0;
        for _ in 0..length {
            let turn = (left == 0).then(|| turned.next()).flatten();
            left = turn.map_or(left, |(blocks, _)| *blocks) - 1;
            let next = turn.map(|(_, amount)| Order::Song(Arc::new(swung(&old, *amount))));
            let mut orders = run.take().into_iter().chain(next);
            deck.fill(&mut [0.0; BLOCK], 1, || orders.next(), |what| {
                if let Heard::Loop { note, .. } = what {
                    told.push(note);
                }
            });
        }
        let mut wanted = old.layers[0].notes.clone();
        wanted.sort_by_key(|note| note.at);
        let round: Vec<u8> = wanted.iter().map(|note| note.note).collect();
        let all: Vec<u8> = round.iter().copied().cycle().take(told.len()).collect();
        prop_assert_eq!(&told, &all);
        // The last ones of the third round may still be about to come.
        prop_assert!(told.len() >= round.len() * 2 && told.len() <= round.len() * 3);
    }
}
