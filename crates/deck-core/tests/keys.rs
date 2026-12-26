//! Which part the piano keys play, and which note a pad plays when it is hit.

use deck_core::{Alone, Deck, Event, Heard, KEYS, Order, first_parts};
use std::sync::Arc;

fn on(note: u8) -> Order {
    Order::Play(Event::NoteOn {
        part: KEYS,
        note,
        velocity: 0.8,
    })
}

fn off(note: u8) -> Order {
    Order::Play(Event::NoteOff { part: KEYS, note })
}

fn hit(part: u8, velocity: f32) -> Order {
    Order::Hit { part, velocity }
}

/// What begins and ends, as `(begins, part, note)`.
fn played(orders: Vec<Order>) -> Vec<(bool, u8, u8)> {
    let mut deck = Deck::new(48_000, Arc::default(), Alone::default());
    let mut orders = orders.into_iter();
    let mut all = vec![];
    deck.fill(
        &mut [0.0; 480],
        1,
        || orders.next(),
        |what| {
            all.extend(match what {
                Heard::Live {
                    event: Event::NoteOn { part, note, .. },
                    ..
                } => Some((true, part, note)),
                Heard::Live {
                    event: Event::NoteOff { part, note },
                    ..
                } => Some((false, part, note)),
                _ => None,
            });
        },
    );
    all
}

#[test]
fn the_keys_play_the_part_that_was_asked_for() {
    let orders = vec![
        Order::KeysPlay(3),
        on(60),
        off(60),
        Order::KeysPlay(KEYS),
        on(62),
    ];
    let wanted = [(true, 3, 60), (false, 3, 60), (true, KEYS, 62)];
    assert_eq!(played(orders), wanted);
}

#[test]
fn a_key_that_is_down_ends_the_part_it_began() {
    let orders = vec![
        on(60),
        Order::KeysPlay(3),
        on(64),
        Order::KeysPlay(5),
        off(64),
        off(60),
    ];
    let wanted = [
        (true, KEYS, 60),
        (true, 3, 64),
        (false, 3, 64),
        (false, KEYS, 60),
    ];
    assert_eq!(played(orders), wanted);
}

#[test]
fn the_same_key_twice_leaves_nothing_sounding() {
    let orders = vec![
        Order::KeysPlay(3),
        on(60),
        Order::KeysPlay(5),
        on(60),
        off(60),
    ];
    let wanted = [(true, 3, 60), (false, 3, 60), (true, 5, 60), (false, 5, 60)];
    assert_eq!(played(orders), wanted);
}

#[test]
fn a_part_that_is_not_there_changes_nothing() {
    assert_eq!(
        played(vec![Order::KeysPlay(99), on(60)]),
        [(true, KEYS, 60)]
    );
    assert_eq!(played(vec![hit(99, 1.0)]), []);
}

#[test]
fn a_pad_that_is_hit_plays_its_own_note() {
    for (part, settings) in (0_u8..).zip(first_parts()).skip(1) {
        let wanted = [(true, part, settings.note), (false, part, settings.note)];
        assert_eq!(played(vec![hit(part, 1.0), hit(part, 0.0)]), wanted);
    }
}
