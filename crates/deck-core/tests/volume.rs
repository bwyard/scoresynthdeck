//! The volume of everything that is heard.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use deck_core::{Alone, Change, Deck, EffectDial, Event, KEYS, Layer, Order, Song, Take, render};
use std::collections::VecDeque;
use std::sync::Arc;

const RATE: u32 = 48_000;
const SECOND: usize = RATE as usize;

fn press(note: u8) -> Order {
    Order::Play(Event::NoteOn {
        part: KEYS,
        note,
        velocity: 0.8,
    })
}

const RUN: Order = Order::Run {
    count_in: false,
    whole: false,
};
const HAND: Order = Order::Play(Event::Theremin {
    pitch: 67.0,
    volume: 0.8,
});

/// A beat and a recording, with echo and reverb.
fn song() -> Song {
    let take = Take {
        id: 1,
        ticks: 5_000,
        sample_rate: RATE,
        sound: (0..90_000).map(|n| (n as f32 * 0.03).sin() * 0.4).collect(),
    };
    let layer = Layer {
        take: Some(take),
        ..Layer::default()
    };
    let with_layer = Song {
        layers: vec![layer],
        ..Song::default()
    };
    [
        Change::Step {
            part: 1,
            step: 0,
            note: Some(33),
        },
        Change::Effect {
            dial: EffectDial::Echo,
            value: 0.6,
        },
        Change::Effect {
            dial: EffectDial::Reverb,
            value: 0.5,
        },
    ]
    .into_iter()
    .fold(with_layer, Song::changed)
}

fn deck() -> Deck<Alone> {
    Deck::new(RATE, Arc::new(song()), Alone::default())
}

fn next<const N: usize>(deck: &mut Deck<Alone>, frames: usize, orders: [Order; N]) -> Vec<f32> {
    let mut orders = VecDeque::from(orders);
    let mut sound = vec![0.0; frames * 2];
    deck.fill(&mut sound, 2, || orders.pop_front(), |_| {});
    sound
}

/// The song with a key and the theremin on top, and the click too.
fn everything(mut deck: Deck<Alone>) -> Vec<f32> {
    next(&mut deck, SECOND * 2, [RUN, press(60), HAND])
}

/// Bit for bit. It does not print all the numbers when they are not.
fn is_same(one: &[f32], other: &[f32]) -> bool {
    let bits = |sound: &[f32]| sound.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    bits(one) == bits(other)
}

fn loudest(sound: &[f32]) -> f32 {
    sound.iter().fold(0.0, |top, x| top.max(x.abs()))
}

#[test]
fn at_full_it_changes_not_one_bit() {
    let untouched = everything(deck());
    assert!(is_same(&untouched, &everything(deck().at_volume(1.0))));
    let mut told = deck();
    let told = next(
        &mut told,
        SECOND * 2,
        [Order::Volume(1.0), RUN, press(60), HAND],
    );
    assert!(is_same(&untouched, &told));
}

#[test]
fn it_turns_down_everything_alike_and_before_the_limiter() {
    let full = everything(deck());
    let half = everything(deck().at_volume(0.5));
    assert!(loudest(&full) > 0.3);
    // The limiter is a tanh. Behind it, a half would be a half of every sample.
    let furthest = full.iter().zip(&half).fold(0.0_f32, |most, (full, half)| {
        most.max((full.atanh() * 0.5 - half.atanh()).abs())
    });
    assert!(furthest < 1e-4, "{furthest}");
}

#[test]
fn at_nothing_it_is_silent_and_the_song_goes_on() {
    let mut deck = deck();
    next(&mut deck, SECOND, [RUN, press(60), HAND]);
    next(&mut deck, SECOND / 10, [Order::Volume(0.0)]);
    let silent = next(&mut deck, SECOND, []);
    assert!(silent.iter().all(|x| *x == 0.0));
    assert!(deck.position().unwrap() > 0);
    next(&mut deck, SECOND / 10, [Order::Volume(1.0)]);
    assert!(loudest(&next(&mut deck, SECOND, [])) > 0.1);
}

#[test]
fn moving_it_never_clicks_and_is_done_soon() {
    let steepest = |sound: &[f32]| {
        let left: Vec<f32> = sound.iter().step_by(2).copied().collect();
        left.windows(2)
            .fold(0.0_f32, |most, two| most.max((two[1] - two[0]).abs()))
    };
    let mut deck = Deck::new(RATE, Arc::default(), Alone::default());
    // A low tone has gentle slopes, which hide nothing.
    let low = Event::Theremin {
        pitch: 48.0,
        volume: 0.8,
    };
    next(&mut deck, SECOND, [Order::Play(low)]);
    let steady = steepest(&next(&mut deck, SECOND / 2, []));
    for volume in [0.0, 1.0, 0.3, 0.9, 0.0, 1.0] {
        let moving = next(&mut deck, SECOND / 10, [Order::Volume(volume)]);
        let most = steepest(&moving);
        assert!(most < steady * 1.3, "to {volume}: {most} and not {steady}");
        let arrived = loudest(&next(&mut deck, SECOND / 10, []));
        assert_eq!(arrived > 0.0, volume > 0.0);
    }
}

#[test]
fn what_is_no_number_changes_nothing_and_too_much_is_full() {
    let wanted = everything(deck());
    assert!(is_same(&wanted, &everything(deck().at_volume(f32::NAN))));
    assert!(is_same(&wanted, &everything(deck().at_volume(9.0))));
    let mut told = deck();
    let told = next(
        &mut told,
        SECOND * 2,
        [Order::Volume(f32::INFINITY), RUN, press(60), HAND],
    );
    assert!(is_same(&wanted, &told));
}

#[test]
fn another_song_and_the_sound_file_leave_it_alone() {
    let mut deck = deck().at_volume(0.0);
    let opened = next(
        &mut deck,
        SECOND,
        [Order::Open(Arc::new(song())), RUN, press(60)],
    );
    assert_eq!(loudest(&opened), 0.0);
    // The file only gets the song, which knows nothing of the volume.
    assert!(loudest(&render(&Arc::new(song()), RATE, 1)) > 0.1);
}
