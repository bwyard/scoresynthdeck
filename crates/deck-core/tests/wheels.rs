//! The pitch and Mod of a keyboard.
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::float_cmp)]

use deck_core::{
    Alone, Change, Deck, Event, Extra, KEYS, Layer, Movement, MovementDial, Note, Order, Output,
    Part, SOUNDS, STEP, Song, Strip, StripDial, first_parts, render,
};
use std::collections::VecDeque;
use std::f32::consts::{PI, TAU};
use std::sync::Arc;

const RATE: u32 = 48_000;

fn deck(sound: u8) -> Deck<Alone> {
    let mut deck = Deck::new(RATE, Arc::default(), Alone::default());
    listen(&mut deck, [pick(sound)], 0.01);
    deck
}

fn pick(sound: u8) -> Order {
    Order::Play(Event::Sound { part: KEYS, sound })
}

fn key(note: u8) -> Order {
    Order::Play(Event::NoteOn {
        part: KEYS,
        note,
        velocity: 0.8,
    })
}

fn listen<const N: usize>(deck: &mut Deck<Alone>, orders: [Order; N], seconds: f32) -> Vec<f32> {
    let mut orders = VecDeque::from(orders);
    let mut out = vec![0.0; (seconds * RATE as f32) as usize];
    deck.fill(&mut out, 1, || orders.pop_front(), |_| {});
    out
}

/// How strong each pitch is, two for every note, up to so many Hz.
fn pitches(sound: &[f32], count: u16) -> Vec<f32> {
    let size = sound.len() as f32;
    let strong = |at: u16| {
        let hz = 55.0 * (f32::from(at) / 24.0).exp2();
        let turn = TAU * hz / RATE as f32;
        let (re, im) = (0_u16..).zip(sound).fold((0.0, 0.0), |(re, im), (n, x)| {
            let window = (PI * f32::from(n) / size).sin();
            let angle = (turn * f32::from(n)) % TAU;
            (re + x * window * angle.cos(), im + x * window * angle.sin())
        });
        re.hypot(im)
    };
    (0..count).map(strong).collect()
}

/// From 0 for nothing in common to 1 for the same.
fn alike(a: &[f32], b: &[f32]) -> f32 {
    let sum = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(a, b)| (a * b).sqrt()).sum::<f32>();
    sum(a, b) / (sum(a, a) * sum(b, b)).sqrt()
}

/// They have hardly any pitch, so a bend changes little of them.
const NOISE: [&str; 19] = [
    "Wind",
    "Rain",
    "Clap",
    "Machine hat",
    "Open machine hat",
    "Crash cymbal",
    "Ride cymbal",
    "Shaker",
    "Tambourine",
    "Dusty clap",
    "Dry maracas",
    "Whispering hat",
    "Noise",
    "Cabasa",
    "Shekere",
    "Sandpaper",
    "Breaking sticks",
    "Step in snow",
    "Step on gravel",
];
/// It has a pitch, but nearly all of it is over by the time that the others are measured. So it is measured from its start.
const OVER_SOON: &str = "Wooden rim";

#[test]
fn every_sound_bends_to_the_note_that_is_meant() {
    for (number, sound) in (0_u8..).zip(&SOUNDS) {
        let play = |note: u8, first: f32, then: f32| {
            let mut deck = deck(number);
            let begins = listen(&mut deck, [Order::Bend(first), key(note)], 0.03);
            let goes_on = listen(&mut deck, [Order::Bend(then)], 0.2);
            if sound.name == OVER_SOON {
                begins
            } else {
                goes_on
            }
        };
        let low = play(60, 0.0, 0.0);
        let lasts = low.iter().rev().take(480).any(|x| x.abs() > 0.01);
        let (low, high) = (pitches(&low, 160), pitches(&play(64, 0.0, 0.0), 160));
        let held = lasts.then(|| play(60, 0.0, 4.0));
        for bent in std::iter::once(play(60, 4.0, 4.0)).chain(held) {
            let bent = pitches(&bent, 160);
            let (near, far) = (alike(&bent, &high), alike(&bent, &low));
            let has_pitch = !NOISE.contains(&sound.name);
            assert!(near > 0.7, "{} {near}", sound.name);
            assert!(
                !has_pitch || near > far + 0.02,
                "{} {near} {far}",
                sound.name
            );
        }
    }
}

#[test]
fn mod_can_be_heard_with_every_sound() {
    let loudness = |sound: &[f32]| sound.iter().map(|x| x * x).sum::<f32>().sqrt();
    for (number, sound) in (0_u8..).zip(&SOUNDS) {
        let play = |how: f32| {
            let mut deck = deck(number);
            listen(&mut deck, [Order::Mod(how), key(60)], 0.3)
        };
        let (still, moved) = (play(0.0), play(1.0));
        let change: Vec<f32> = still.iter().zip(&moved).map(|(a, b)| a - b).collect();
        let share = loudness(&change) / loudness(&still);
        assert!(share > 0.02, "{} {share}", sound.name);
    }
}

const PAD: u8 = 1;
const ORGAN: u8 = 9;
/// Long enough that nothing of a note is left.
const GONE: f32 = 3.0;

fn up(note: u8) -> Order {
    let part = KEYS;
    Order::Play(Event::NoteOff { part, note })
}

fn hit(part: u8, velocity: f32) -> Order {
    Order::Hit { part, velocity }
}

/// Two decks that do the same, but on the first one somebody bends and presses Mod before it.
fn both<const N: usize>(orders: &[Order; N]) -> [Vec<f32>; 2] {
    [[2.0, 1.0], [0.0; 2]].map(|[bend, how]| {
        let mut deck = deck(ORGAN);
        let wheels = [Order::Bend(bend), Order::Mod(how)];
        listen(&mut deck, wheels, 0.01);
        listen(&mut deck, orders.clone(), GONE)
    })
}

#[test]
fn what_is_held_bends_too_and_a_note_after_it_is_exactly_as_ever() {
    for (number, sound) in (0_u8..).zip(&SOUNDS) {
        let play = |bend: f32, how: f32| {
            let mut deck = deck(number);
            listen(&mut deck, [key(60)], 0.1);
            let held = listen(&mut deck, [Order::Bend(bend), Order::Mod(how)], 0.3);
            listen(&mut deck, [Order::Bend(0.0), Order::Mod(0.0), up(60)], 25.0);
            (held, listen(&mut deck, [key(64)], 0.3))
        };
        let (still, after_still) = play(0.0, 0.0);
        let (bent, after_bent) = play(2.0, 0.0);
        // A short drum is over by then.
        let is_heard = still.iter().any(|x| x.abs() > 1e-3);
        assert!(!is_heard || still != bent, "{}", sound.name);
        assert_eq!(after_still, after_bent, "{}", sound.name);
        let (_, after_mod) = play(0.0, 1.0);
        assert_eq!(after_still, after_mod, "{}", sound.name);
    }
}

#[test]
fn only_what_the_keys_play_is_changed() {
    let [bent, still] = both(&[key(60)]);
    assert_ne!(bent, still);
    let [bent, still] = both(&[hit(PAD, 0.8)]);
    assert_eq!(bent, still, "a pad that is hit");
    // The keys play the pad now, and somebody bends it.
    let on_a_pad = |bend: f32| {
        let mut deck = deck(ORGAN);
        listen(&mut deck, [Order::KeysPlay(PAD), Order::Bend(bend)], 0.01);
        listen(&mut deck, [key(60)], 0.2)
    };
    assert_ne!(on_a_pad(2.0), on_a_pad(0.0));
}

fn recorded() -> Arc<Song> {
    let voice = first_parts()[usize::from(KEYS)];
    let note = |at: i64| Note {
        at: at * STEP,
        length: STEP * 3,
        part: KEYS,
        note: 60,
        velocity: 0.8,
        voice,
        extra: Extra::default(),
    };
    Arc::new(Song {
        bars: 1,
        layers: vec![Layer {
            notes: [0, 4, 8].map(note).to_vec(),
            ..Layer::default()
        }],
        ..Song::default()
    })
}

#[test]
fn what_was_recorded_stays_as_it_was_played() {
    let run = Order::Run {
        count_in: false,
        whole: false,
    };
    let play = |bend: f32| {
        let mut deck = Deck::new(RATE, recorded(), Alone::default());
        let orders = [Order::Bend(bend), Order::Mod(bend / 2.0), run.clone()];
        listen(&mut deck, orders, 2.0)
    };
    let still = play(0.0);
    assert!(still.iter().any(|x| x.abs() > 0.05));
    assert_eq!(play(2.0), still);
}

#[test]
fn panic_another_sound_another_part_and_another_song_set_them_back() {
    let next = |number: u64| Some((number, recorded()));
    let ways: [(&str, Vec<Order>); 7] = [
        ("panic", vec![Order::Panic]),
        ("another sound", vec![pick(4)]),
        ("another part", vec![Order::KeysPlay(PAD)]),
        (
            "there and back",
            vec![Order::KeysPlay(PAD), Order::KeysPlay(KEYS)],
        ),
        ("opened", vec![Order::Open(recorded())]),
        (
            "the next song",
            vec![Order::Ready(next(1)), Order::NextSong(true)],
        ),
        (
            "two songs on",
            vec![Order::Ready(next(1)), Order::NextSong(true)],
        ),
    ];
    for (name, orders) in ways {
        let play = |wheels: [f32; 2]| {
            let mut deck = deck(ORGAN);
            listen(
                &mut deck,
                [Order::Bend(wheels[0]), Order::Mod(wheels[1])],
                0.01,
            );
            for order in orders.clone() {
                listen(&mut deck, [order], 0.1);
            }
            if name == "two songs on" {
                listen(&mut deck, [Order::Bend(0.0), Order::Bend(wheels[0])], 0.1);
                listen(
                    &mut deck,
                    [Order::Stop, Order::Ready(next(2)), Order::NextSong(true)],
                    0.1,
                );
            }
            // It comes back slowly, and that is not heard any more.
            let back = [Order::Bend(wheels[0] / 2.0)];
            listen(&mut deck, back, 0.1);
            let after = listen(&mut deck, [key(60)], 0.2);
            listen(&mut deck, [Order::Bend(0.0), Order::Bend(1.0)], 0.1);
            (after, listen(&mut deck, [key(65)], 0.2))
        };
        let (still, _) = play([0.0; 2]);
        let (after, again) = play([2.0, 1.0]);
        assert_eq!(after, still, "{name}");
        // Once it was let go, it bends again.
        assert_eq!(again, play([0.0; 2]).1, "{name}");
        assert_ne!(again[..], still[..], "{name}");
    }
}

#[test]
fn a_change_of_a_knob_does_not_let_go() {
    let play = |value: f32| {
        let mut deck = deck(4);
        let knob = |value| {
            Order::Play(Event::Knob {
                part: KEYS,
                knob: 0,
                value,
            })
        };
        listen(&mut deck, [Order::Bend(value), knob(0.7)], 0.01);
        listen(&mut deck, [key(60)], 0.2)
    };
    assert_ne!(play(2.0), play(0.0));
}

/// The biggest step from one sample to the next.
fn roughest(sound: &[f32]) -> f32 {
    sound
        .windows(2)
        .fold(0.0, |most, two| most.max((two[1] - two[0]).abs()))
}

#[test]
fn nothing_clicks_however_quickly_they_move() {
    for (number, sound) in (0_u8..).zip(&SOUNDS) {
        let play = |[first, second, third]: [[f32; 2]; 3]| {
            let mut deck = deck(number);
            listen(&mut deck, [key(60)], 0.2);
            let turned = [first, second, third].map(|[bend, how]| {
                roughest(&listen(
                    &mut deck,
                    [Order::Bend(bend), Order::Mod(how)],
                    0.1,
                ))
            });
            turned.into_iter().fold(0.0, f32::max)
        };
        let still = [[0.0; 2], [2.0, 1.0], [-2.0, 1.0], [0.0, 1.0]].map(|at| play([at; 3]));
        let usual = still.into_iter().fold(0.0, f32::max);
        let moving = play([[2.0, 1.0], [-2.0, 0.0], [0.0; 2]]);
        assert!(moving <= usual * 1.4, "{} {moving} {usual}", sound.name);
    }
}

#[test]
fn the_ends_of_the_keyboard_can_be_bent_as_far_as_it_goes() {
    for number in 0..SOUNDS.len() as u8 {
        for (note, bend) in [(0, -12.0), (127, 12.0), (0, 12.0), (127, -12.0)] {
            let mut deck = deck(number);
            let sound = listen(
                &mut deck,
                [Order::Bend(bend), Order::Mod(1.0), key(note)],
                0.2,
            );
            assert!(
                sound.iter().all(|x| x.abs() <= 1.0),
                "{number} {note} {bend}"
            );
        }
    }
}

#[test]
fn mod_makes_the_movement_of_a_sound_more() {
    let play = |how: f32| {
        let mut deck = deck(ORGAN);
        let amount = Order::Play(Event::Movement {
            part: KEYS,
            dial: MovementDial::Amount,
            value: 0.2,
        });
        assert!(Movement::default().amount < 0.2);
        listen(&mut deck, [amount, Order::Mod(how), key(60)], 0.5)
    };
    assert_ne!(play(1.0), play(0.0));
}

/// The keys as the mixer can have them: to the right, softer, and with echo and reverb of their own.
fn mixed(deck: &mut Deck<Alone>) {
    let part = KEYS;
    let strip = |dial, value| Order::Play(Event::Strip { part, dial, value });
    let orders = [
        strip(StripDial::Place, 0.9),
        strip(StripDial::Echo, 0.5),
        strip(StripDial::Reverb, 0.5),
        Order::Play(Event::Volume { part, value: 0.3 }),
    ];
    listen(deck, orders, 0.05);
}

#[test]
fn a_sound_with_its_own_place_level_echo_and_reverb_bends_and_stays_there() {
    let play = |note: u8, bend: f32| {
        let mut deck = deck(ORGAN);
        // What the mixer does while it is bent does not let go of it.
        listen(&mut deck, [Order::Bend(bend)], 0.01);
        mixed(&mut deck);
        let mut orders = VecDeque::from([key(note)]);
        let mut both = vec![0.0; 2 * RATE as usize / 5];
        deck.fill(&mut both, 2, || orders.pop_front(), |_| {});
        [0, 1].map(|side| {
            both.iter()
                .skip(side)
                .step_by(2)
                .copied()
                .collect::<Vec<f32>>()
        })
    };
    let strength = |sound: &[f32]| sound.iter().map(|x| x * x).sum::<f32>().sqrt();
    let [_, low] = play(60, 0.0);
    let [_, high] = play(64, 0.0);
    let [left, right] = play(60, 4.0);
    let (near, far) = (
        alike(&pitches(&right, 160), &pitches(&high, 160)),
        alike(&pitches(&right, 160), &pitches(&low, 160)),
    );
    assert!(near > 0.95 && near > far + 0.2, "{near} {far}");
    assert!(strength(&left) < strength(&right) * 0.6);
    let louder = strength(&right) / strength(&high);
    assert!((0.9..1.1).contains(&louder), "{louder}");
}

#[test]
fn a_layer_with_its_own_mix_stays_as_it_was_played_also_when_it_is_split() {
    let mut song = Song::clone(&recorded());
    let organ = Part {
        sound: ORGAN,
        knobs: SOUNDS[usize::from(ORGAN)].knobs,
        ..first_parts()[usize::from(KEYS)]
    };
    let first = song.layers[0].notes.clone();
    let others = first.iter().map(|note| Note {
        at: note.at + STEP * 2,
        voice: organ,
        ..*note
    });
    song.layers[0].notes.extend(others);
    song.layers[0].volume = 0.4;
    song.layers[0].strip = Strip {
        place: 0.8,
        echo: 0.4,
        reverb: 0.4,
        ..Strip::default()
    };
    let split = song.clone().changed(Change::Split { layer: 0 });
    assert_eq!(split.layers.len(), 2);
    for song in [song, split].map(Arc::new) {
        let play = |bend: f32, note: Option<u8>| {
            let mut deck = Deck::new(RATE, Arc::clone(&song), Alone::default());
            let run = Order::Run {
                count_in: false,
                whole: false,
            };
            listen(
                &mut deck,
                [run, Order::Bend(bend), Order::Mod(bend / 2.0)],
                0.1,
            );
            let first = note.map_or(Order::Click(true), key);
            listen(&mut deck, [first], 1.5)
        };
        assert_eq!(play(2.0, None), play(0.0, None));
        // What somebody plays to it does bend.
        assert_ne!(play(2.0, Some(67)), play(0.0, Some(67)));
    }
}

#[test]
fn a_note_of_the_song_that_is_tried_does_not_bend() {
    let play = |bend: f32| {
        let mut deck = Deck::new(RATE, recorded(), Alone::default());
        let note = recorded().layers[0].notes[0];
        listen(&mut deck, [Order::Bend(bend)], 0.01);
        listen(
            &mut deck,
            [Order::Hear(note, Output::default().into())],
            0.3,
        )
    };
    let still = play(0.0);
    assert!(still.iter().any(|x| x.abs() > 0.01));
    assert_eq!(play(2.0), still);
}

const RUN: Order = Order::Run {
    count_in: false,
    whole: false,
};

#[test]
fn play_from_the_start_sounds_as_the_file_while_somebody_bends_and_after() {
    let file = render(&recorded(), RATE, 1);
    let play = |before: &[Order]| {
        let mut deck = Deck::new(RATE, recorded(), Alone::default());
        listen(&mut deck, [Order::Click(false)], 0.01);
        for order in before {
            listen(&mut deck, [order.clone()], 0.4);
        }
        listen(&mut deck, [], GONE);
        listen(&mut deck, [RUN], 2.0)
    };
    let (bend, mods) = (Order::Bend(2.0), Order::Mod(1.0));
    let ways = [
        vec![bend.clone(), mods.clone()],
        // The song was bent over by a key, and something of that is left in a voice.
        vec![bend.clone(), mods.clone(), key(60), up(60)],
        vec![RUN, bend.clone(), mods, key(60), up(60), Order::Stop],
        vec![RUN, bend, key(60), up(60), Order::Bend(0.0), Order::Stop],
    ];
    for (at, way) in ways.iter().enumerate() {
        assert_eq!(play(way)[..], file[..RATE as usize * 2], "{at}");
    }
}

#[test]
fn a_key_that_is_held_stays_bent_when_the_song_begins_again() {
    let play = |note: u8, bend: f32, runs: bool| {
        let mut deck = deck(ORGAN);
        let begin = |deck: &mut _| {
            listen(deck, [if runs { RUN } else { Order::Click(false) }], 0.1);
            pitches(&listen(deck, [], 0.2), 160)
        };
        listen(
            &mut deck,
            [Order::Click(false), Order::Bend(bend), key(note)],
            0.3,
        );
        let bent = begin(&mut deck);
        // The second Play finds the voices that the first one left.
        begin(&mut deck);
        listen(&mut deck, [Order::Bend(0.0)], 0.1);
        (bent, begin(&mut deck))
    };
    let (high, low) = (play(64, 0.0, false).0, play(60, 0.0, false).0);
    let (bent, back) = play(60, 4.0, true);
    assert!(alike(&bent, &high) > 0.98, "{}", alike(&bent, &high));
    assert!(alike(&back, &low) > 0.98, "{}", alike(&back, &low));
    assert!(alike(&bent, &low) < 0.5);
}
