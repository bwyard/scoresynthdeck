//! Samples in the whole instrument: how they begin and end, who stops them, and that a song always sounds the same.
#![allow(clippy::indexing_slicing)]

use deck_core::{
    Alone, BEAT, BLOCK, Change, Cut, Deck, Event, Extra, Heard, KEYS, Layer, Note, Order, Part,
    Play, SAMPLE, STEP, Sample, Song, Wave, first_parts, name_of, render,
};
use proptest::prelude::*;
use std::sync::Arc;

const RATE: u32 = 48_000;
const PAD: u8 = 3;
const ALL: [f32; 4] = [0.0, 1.0, 0.0, 0.0];

fn cut(id: u64, play: Play) -> Cut {
    Cut {
        id,
        root: 60,
        fine: 0.0,
        play,
        backwards: false,
        piece: 0,
    }
}

fn plays(id: u64, play: Play, knobs: [f32; 4]) -> Part {
    Part {
        sound: SAMPLE,
        note: 60,
        knobs,
        sample: Some(cut(id, play)),
        ..first_parts()[0]
    }
}

fn tone(hz: f32, seconds: f32) -> Vec<f32> {
    let count = (seconds * RATE as f32) as u32;
    (0..count)
        .map(|at| (at as f32 * hz * std::f32::consts::TAU / RATE as f32).sin() * 0.5)
        .collect()
}

fn sample(id: u64, sound: Vec<f32>) -> Sample {
    Sample {
        id,
        name: format!("Tone {id}"),
        wave: Arc::new(Wave::new(RATE, sound)),
        is_changed: false,
    }
}

fn song(samples: Vec<Sample>, parts: impl IntoIterator<Item = (u8, Part)>) -> Song {
    let mut song = Song {
        samples,
        ..Song::default()
    };
    for (at, part) in parts {
        song.parts[usize::from(at)] = part;
    }
    song
}

struct Hands {
    deck: Deck<Alone>,
    heard: Vec<Heard>,
}

impl Hands {
    fn new(song: Song) -> Self {
        Self {
            deck: Deck::new(RATE, Arc::new(song), Alone::default()),
            heard: Vec::new(),
        }
    }

    fn after(&mut self, orders: impl IntoIterator<Item = Order>, seconds: f32) -> Vec<f32> {
        let mut orders = orders.into_iter();
        let mut sound = vec![0.0; (seconds * RATE as f32) as usize / BLOCK * BLOCK];
        let heard = &mut self.heard;
        self.deck
            .fill(&mut sound, 1, || orders.next(), |what| heard.push(what));
        sound
    }
}

fn hit(part: u8) -> Order {
    let velocity = 0.8;
    Order::Hit { part, velocity }
}

fn lift(part: u8) -> Order {
    let velocity = 0.0;
    Order::Hit { part, velocity }
}

fn loudest(sound: &[f32]) -> f32 {
    sound.iter().fold(0.0, |top, x| top.max(x.abs()))
}

fn end(sound: &[f32]) -> f32 {
    loudest(&sound[sound.len() - RATE as usize / 20..])
}

/// How far the sound bends most between three samples, next to how much a tone bends by itself. A click
/// has a corner or a step.
fn corner(sound: &[f32]) -> f32 {
    let bend = |x: &[f32]| (x[0] - 2.0 * x[1] + x[2]).abs();
    sound.windows(3).map(bend).fold(0.0, f32::max)
}

#[test]
fn a_sample_plays_to_its_end_while_it_is_held_or_round_and_round() {
    let ways = [
        // Held for 0.3 s, and what is heard after 0.5 s and after 1.5 s of a sample of a second.
        (Play::Once, true, false),
        (Play::Held, false, false),
        (Play::Round, false, false),
        (Play::Toggle, true, true),
    ];
    for (play, soon, later) in ways {
        let mut hands = Hands::new(song(
            vec![sample(1, tone(200.0, 1.0))],
            [(PAD, plays(1, play, ALL))],
        ));
        assert!(end(&hands.after([hit(PAD)], 0.3)) > 0.05, "{play:?}");
        assert_eq!(end(&hands.after([lift(PAD)], 0.2)) > 0.05, soon, "{play:?}");
        assert_eq!(end(&hands.after([], 1.0)) > 0.05, later, "{play:?}");
        let over = hands.after([hit(PAD), lift(PAD)], 1.5);
        assert!(end(&over) < 1e-3, "{play:?}: {}", end(&over));
    }
}

#[test]
fn a_key_that_is_held_goes_round_for_as_long_as_that() {
    let part = plays(1, Play::Round, ALL);
    let mut hands = Hands::new(song(vec![sample(1, tone(200.0, 0.1))], [(KEYS, part)]));
    let on = Order::Play(Event::NoteOn {
        part: KEYS,
        note: 64,
        velocity: 0.8,
    });
    assert!(end(&hands.after([on], 5.0)) > 0.05);
    let off = Order::Play(Event::NoteOff {
        part: KEYS,
        note: 64,
    });
    assert!(end(&hands.after([off], 0.5)) < 1e-3);
}

/// How often it goes up through the middle.
fn ups(sound: &[f32]) -> usize {
    let two = sound.windows(2);
    two.filter(|two| two[0] < 0.0 && two[1] >= 0.0).count()
}

#[test]
fn a_keyboard_bends_a_sample_that_the_keys_play_and_lets_it_go_back() {
    let part = plays(1, Play::Held, ALL);
    let mut hands = Hands::new(song(vec![sample(1, tone(400.0, 4.0))], [(KEYS, part)]));
    let as_it_is = ups(&hands.after([press(60)], 0.25));
    assert!(as_it_is.abs_diff(100) <= 1, "{as_it_is}");
    for (notes, wanted) in [(12.0, 200), (-12.0, 50), (0.0, 100)] {
        hands.after([Order::Bend(notes)], 0.1);
        let found = ups(&hands.after([], 0.25));
        assert!(found.abs_diff(wanted) <= 1, "{notes} {found}");
    }
}

#[test]
fn a_pad_that_goes_on_is_told_as_one_long_note() {
    let part = plays(1, Play::Toggle, ALL);
    let mut hands = Hands::new(song(vec![sample(1, tone(200.0, 0.1))], [(PAD, part)]));
    hands.after([hit(PAD), lift(PAD)], 0.5);
    let is_off = |what: &Heard| matches!(what, Heard::Live { event: Event::NoteOff { part, .. }, .. } if *part == PAD);
    assert!(!hands.heard.iter().any(is_off));
    hands.after([hit(PAD)], 0.1);
    assert_eq!(hands.heard.iter().filter(|what| is_off(what)).count(), 1);
}

/// Whether each note of this part began or ended, in the order it was told.
fn told(hands: &Hands, part: u8) -> Vec<bool> {
    let of = |what: &Heard| match what {
        Heard::Live { event, .. } => match event {
            Event::NoteOn { part, .. } => Some((*part, true)),
            Event::NoteOff { part, .. } => Some((*part, false)),
            _ => None,
        },
        _ => None,
    };
    let all = hands.heard.iter().filter_map(of);
    all.filter(|(of, _)| *of == part)
        .map(|(_, on)| on)
        .collect()
}

fn press(note: u8) -> Order {
    Order::Play(Event::NoteOn {
        part: KEYS,
        note,
        velocity: 0.8,
    })
}

#[test]
fn whatever_ends_a_pad_or_key_that_goes_round_the_next_hit_plays_it_again() {
    const OTHER: u8 = PAD + 1;
    let round = plays(1, Play::Toggle, ALL);
    let stopping = Part {
        stops: 1 << (PAD - 1),
        ..plays(2, Play::Once, ALL)
    };
    let tuned = |part| Order::Play(Event::Tune { part, note: 62 });
    let many = || (5..17).map(hit).collect::<Vec<_>>();
    let ways = [
        (vec![], hit(PAD), PAD, vec![hit(OTHER)]),
        (vec![], hit(PAD), PAD, vec![tuned(PAD)]),
        (vec![], hit(PAD), PAD, many()),
        (vec![], press(64), KEYS, vec![tuned(KEYS)]),
        (vec![], press(64), KEYS, many()),
        (vec![Order::KeysPlay(PAD)], press(64), PAD, vec![hit(OTHER)]),
    ];
    for (at, (before, begins, part, ends)) in ways.into_iter().enumerate() {
        let samples = vec![sample(1, tone(200.0, 1.0)), sample(2, vec![0.0; 100])];
        let parts = [(KEYS, round), (PAD, round), (OTHER, stopping)];
        let mut hands = Hands::new(song(samples, parts));
        hands.after(before, 0.1);
        assert!(end(&hands.after([begins.clone()], 0.3)) > 0.05, "{at}");
        hands.after(ends, 0.3);
        assert_eq!(told(&hands, part), [true, false], "{at}");
        assert!(end(&hands.after([begins], 0.3)) > 0.05, "{at}");
        assert_eq!(told(&hands, part), [true, false, true], "{at}");
    }
}

#[test]
fn two_pads_that_stop_each_other_take_turns_within_one_moment() {
    let round = |stops| Part {
        stops,
        ..plays(1, Play::Toggle, ALL)
    };
    let (one, two) = (PAD, PAD + 1);
    let bit = |pad: u8| 1 << (pad - 1);
    let parts = [(one, round(bit(two))), (two, round(bit(one)))];
    let mut hands = Hands::new(song(vec![sample(1, tone(200.0, 1.0))], parts));
    hands.after([hit(one), hit(two), hit(one)], 0.3);
    assert_eq!(told(&hands, one), [true, false, true]);
    assert_eq!(told(&hands, two), [true, false]);
    assert!(end(&hands.after([hit(one)], 0.5)) < 1e-3);
}

#[test]
fn stop_and_a_new_way_to_play_end_what_goes_round() {
    let ends = [
        Order::Stop,
        Order::Play(Event::AllOff),
        Order::Open(Arc::default()),
        Order::Play(Event::Part {
            part: PAD,
            to: plays(1, Play::Once, ALL),
        }),
    ];
    for order in ends {
        let part = plays(1, Play::Toggle, ALL);
        let mut hands = Hands::new(song(vec![sample(1, tone(200.0, 1.0))], [(PAD, part)]));
        hands.after([hit(PAD), lift(PAD)], 0.5);
        let named = format!("{order:?}");
        assert!(end(&hands.after([order], 1.2)) < 1e-3, "{named:.60}");
    }
}

#[test]
fn a_long_recording_does_not_go_on_after_everything_has_to_end() {
    let part = plays(1, Play::Once, ALL);
    let mut hands = Hands::new(song(vec![sample(1, tone(200.0, 30.0))], [(PAD, part)]));
    assert!(end(&hands.after([hit(PAD)], 1.0)) > 0.05);
    assert!(end(&hands.after([Order::Play(Event::AllOff)], 1.2)) < 1e-3);
}

#[test]
fn no_way_to_begin_go_round_or_end_clicks() {
    // This is how much the loudest and highest of these tones bends by itself, at this volume.
    let (plain, loud) = {
        let mut hands = Hands::new(song(
            vec![sample(1, tone(200.0, 2.0))],
            [(PAD, plays(1, Play::Once, ALL))],
        ));
        let sound = hands.after([hit(PAD)], 1.0);
        (corner(&sound[4_800..]), loudest(&sound))
    };
    // A cut in the middle of the tone, at its loudest, or anywhere.
    for (start, to, back) in [
        (0.0, 1.0, 0.0),
        (0.1006, 0.9013, 0.0),
        (0.2, 0.2231, 0.0),
        (0.1, 0.8, 0.37),
    ] {
        for play in [Play::Once, Play::Held, Play::Round, Play::Toggle] {
            for backwards in [false, true] {
                let mut part = plays(1, play, [start, to, back, 0.0]);
                part.sample = part.sample.map(|cut| Cut { backwards, ..cut });
                let mut hands = Hands::new(song(
                    vec![sample(1, tone(200.0, 1.0))],
                    [
                        (PAD, part),
                        (
                            PAD + 1,
                            Part {
                                stops: 0b100,
                                ..plays(2, Play::Once, ALL)
                            },
                        ),
                    ],
                ));
                let mut all = hands.after([hit(PAD)], 2.0);
                all.extend(hands.after([lift(PAD), hit(PAD)], 0.31));
                all.extend(hands.after([hit(PAD + 1)], 0.2));
                all.extend(hands.after([hit(PAD), Order::Play(Event::AllOff)], 0.2));
                // The most is where the other pad stops it within 5 ms. A step of -48 dB would be as much.
                let bends = corner(&all);
                assert!(
                    bends < loud * 0.036,
                    "{play:?} {start} {to}: {bends} beside {plain}"
                );
            }
        }
    }
}

#[test]
fn a_loud_recording_is_about_as_loud_as_the_kick() {
    let mut kick = Hands::new(Song::default());
    let kick = loudest(&kick.after([hit(1)], 0.5));
    let whole = tone(200.0, 0.5).iter().map(|x| x * 2.0).collect();
    let part = plays(1, Play::Once, ALL);
    let mut own = Hands::new(song(vec![sample(1, whole)], [(PAD, part)]));
    let own = loudest(&own.after([hit(PAD)], 0.5));
    let decibels = 20.0 * (own / kick).log10();
    assert!(decibels.abs() < 2.0, "{decibels}");
}

#[test]
fn a_pad_stops_only_the_pads_it_should_whatever_they_play() {
    let long = |stops| Part {
        stops,
        ..plays(1, Play::Once, ALL)
    };
    let (closed, open, other) = (4, 5, 6);
    let bit = |pad: u8| 1 << (pad - 1);
    let mut hands = Hands::new(song(
        vec![sample(1, tone(300.0, 4.0)), sample(2, vec![0.0; 100])],
        [
            (
                closed,
                Part {
                    sample: Some(cut(2, Play::Once)),
                    ..long(bit(open))
                },
            ),
            (open, long(0)),
            (other, long(0)),
        ],
    ));
    assert!(end(&hands.after([hit(open)], 0.3)) > 0.05);
    assert!(end(&hands.after([hit(closed)], 0.1)) < 1e-3);
    assert!(end(&hands.after([hit(other), hit(closed)], 0.3)) > 0.05);
    // A synth can be stopped too, and be the one that stops.
    let mut parts = first_parts();
    parts[1].stops = bit(2);
    parts[2].sound = 4;
    let mut hands = Hands::new(Song {
        parts: parts.to_vec(),
        ..Song::default()
    });
    let ringing = end(&hands.after([hit(2)], 0.3));
    assert!(ringing > 0.01);
    let alone = end(&Hands::new(Song {
        parts: parts.to_vec(),
        ..Song::default()
    })
    .after([hit(1)], 1.5));
    assert!(end(&hands.after([hit(1)], 1.5)) <= alone + 1e-3);
}

fn note(at: i64, voice: Part) -> Note {
    Note {
        at,
        length: STEP,
        part: PAD,
        note: 62,
        velocity: 0.9,
        voice,
        extra: Extra::default(),
    }
}

fn full() -> Song {
    let samples = vec![sample(1, tone(220.0, 3.0)), sample(2, tone(97.0, 0.05))];
    let layer = Layer {
        notes: vec![
            note(0, plays(1, Play::Once, [0.1, 0.4, 0.0, 0.5])),
            note(BEAT, plays(2, Play::Round, ALL)),
            note(2 * BEAT, plays(1, Play::Held, ALL)),
        ],
        ..Layer::default()
    };
    let parts = [(PAD, plays(2, Play::Once, ALL))];
    let song = Song {
        layers: vec![layer],
        ..song(samples, parts)
    };
    song.changed(Change::Step {
        part: PAD,
        step: 6,
        note: Some(67),
    })
}

#[test]
fn a_song_with_samples_is_the_same_every_time() {
    let one = render(&Arc::new(full()), RATE, 2);
    assert!(loudest(&one) > 0.1);
    assert_eq!(one, render(&Arc::new(full()), RATE, 2));
}

#[test]
fn a_song_without_the_sound_of_a_sample_plays_the_rest() {
    let gone = Song {
        samples: full()
            .samples
            .into_iter()
            .map(|sample| Sample {
                wave: Arc::default(),
                ..sample
            })
            .collect(),
        ..full()
    };
    assert!(gone.is_sound());
    assert_eq!(loudest(&render(&Arc::new(gone.clone()), RATE, 1)), 0.0);
    let with_kick = gone.changed(Change::Step {
        part: 1,
        step: 0,
        note: Some(33),
    });
    assert!(loudest(&render(&Arc::new(with_kick), RATE, 1)) > 0.1);
}

#[test]
fn a_part_that_says_something_impossible_is_refused() {
    let good = plays(1, Play::Once, ALL);
    let with = |change: fn(&mut Part)| {
        let mut part = good;
        change(&mut part);
        song(Vec::new(), [(PAD, part)]).is_sound()
    };
    assert!(with(|_| {}));
    assert!(!with(|part| part.sample = None));
    assert!(!with(|part| part.sound = 3));
    assert!(!with(|part| part.sample.as_mut().unwrap().root = 200));
    assert!(!with(|part| part.sample.as_mut().unwrap().fine = f32::NAN));
}

#[test]
fn another_sound_forgets_the_sample_and_a_song_calls_it_by_its_name() {
    let part = plays(1, Play::Once, ALL);
    let parts = song(Vec::new(), [(PAD, part)]).parts.try_into().unwrap();
    let parts = deck_core::changed(
        parts,
        Event::Sound {
            part: PAD,
            sound: 3,
        },
    );
    assert_eq!(parts[usize::from(PAD)].sample, None);
    assert_eq!(name_of(&part), "Sample");
    let samples = [sample(1, Vec::new())];
    assert_eq!(deck_core::named_in(&samples, &part), "Tone 1");
    let piece = Part {
        sample: part.sample.map(|cut| Cut { piece: 4, ..cut }),
        ..part
    };
    assert_eq!(deck_core::named_in(&samples, &piece), "Tone 1 4");
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// Whatever the knobs, the key and the sound are, it stays a sound and ends.
    #[test]
    fn nothing_that_can_be_set_breaks_it(
        sound in prop::collection::vec(-1.0_f32..1.0, 0..3_000),
        rate in 1_u32..400_000,
        knobs in prop::array::uniform4(0.0_f32..=1.0),
        (key, root) in (0_u8..108, 0_u8..108),
        play in prop::sample::select(vec![Play::Once, Play::Held, Play::Round, Play::Toggle]),
        backwards: bool,
        fine in -1.0_f32..=1.0,
    ) {
        let part = Part {
            note: key,
            sample: Some(Cut { root, fine, backwards, ..cut(1, play) }),
            ..plays(1, play, knobs)
        };
        let one = Sample { wave: Arc::new(Wave::new(rate, sound)), ..sample(1, vec![]) };
        let mut hands = Hands::new(song(vec![one], [(PAD, part)]));
        let heard = hands.after([hit(PAD), lift(PAD)], 0.3);
        prop_assert!(heard.iter().all(|x| x.is_finite() && x.abs() <= 1.0));
        hands.after([Order::Stop, Order::Play(Event::AllOff)], 0.1);
        prop_assert!(end(&hands.after([], 6.0)) < 1e-3);
    }
}
