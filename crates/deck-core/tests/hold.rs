//! The pedal that lets notes sound on.
#![allow(clippy::unwrap_used)]

use deck_core::{Alone, Deck, Event, Heard, KEYS, Order};
use std::collections::VecDeque;
use std::sync::Arc;

fn deck() -> Deck<Alone> {
    Deck::new(48_000, Arc::default(), Alone::default())
}

fn key(note: u8, velocity: f32) -> Order {
    Order::Play(Event::NoteOn {
        part: KEYS,
        note,
        velocity,
    })
}

fn up(note: u8) -> Order {
    let part = KEYS;
    Order::Play(Event::NoteOff { part, note })
}

/// The notes that begin (true) and end while it obeys.
fn told<const N: usize>(deck: &mut Deck<Alone>, orders: [Order; N]) -> Vec<(u8, u8, bool)> {
    let mut orders = VecDeque::from(orders);
    let mut told = Vec::new();
    deck.fill(
        &mut [0.0; 480],
        1,
        || orders.pop_front(),
        |what| {
            if let Heard::Live { event, .. } = what {
                match event {
                    Event::NoteOn { part, note, .. } => told.push((part, note, true)),
                    Event::NoteOff { part, note } => told.push((part, note, false)),
                    _ => {}
                }
            }
        },
    );
    told
}

#[test]
fn a_key_that_is_let_go_ends_with_the_pedal() {
    let mut deck = deck();
    let began = told(&mut deck, [Order::Hold(true), key(60, 0.8), key(64, 0.8)]);
    assert_eq!(began, [(KEYS, 60, true), (KEYS, 64, true)]);
    // A keyboard can also let go with a note without any force.
    assert_eq!(told(&mut deck, [up(60), key(64, 0.0)]), []);
    let ended = told(&mut deck, [Order::Hold(false)]);
    assert_eq!(ended, [(KEYS, 60, false), (KEYS, 64, false)]);
    assert_eq!(told(&mut deck, [Order::Hold(false)]), []);
}

#[test]
fn a_key_that_is_still_down_goes_on_after_the_pedal() {
    let mut deck = deck();
    told(&mut deck, [Order::Hold(true), key(60, 0.8)]);
    assert_eq!(told(&mut deck, [Order::Hold(false)]), []);
    assert_eq!(told(&mut deck, [up(60)]), [(KEYS, 60, false)]);
}

#[test]
fn a_key_that_is_pressed_again_begins_again() {
    let mut deck = deck();
    told(&mut deck, [Order::Hold(true), key(60, 0.8), up(60)]);
    let again = told(&mut deck, [key(60, 0.5)]);
    assert_eq!(again, [(KEYS, 60, false), (KEYS, 60, true)]);
    // It is down now, so the pedal does not end it.
    assert_eq!(told(&mut deck, [Order::Hold(false)]), []);
    assert_eq!(told(&mut deck, [up(60)]), [(KEYS, 60, false)]);
}

#[test]
fn it_ends_what_a_key_began_also_when_the_keys_play_a_pad_now() {
    let mut deck = deck();
    told(
        &mut deck,
        [Order::Hold(true), Order::KeysPlay(3), key(60, 0.8), up(60)],
    );
    let ended = told(&mut deck, [Order::KeysPlay(KEYS), Order::Hold(false)]);
    assert_eq!(ended, [(3, 60, false)]);
}

#[test]
fn nothing_is_left_after_another_song() {
    let mut deck = deck();
    told(&mut deck, [Order::Hold(true), key(60, 0.8), up(60)]);
    told(&mut deck, [Order::Open(Arc::default())]);
    assert_eq!(told(&mut deck, [Order::Hold(false)]), []);
}
