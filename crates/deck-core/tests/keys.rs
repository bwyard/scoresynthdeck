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

#[test]
fn a_pad_plays_the_note_it_was_given_and_the_held_one_ends() {
    let mut deck = Deck::new(48_000, Arc::default(), Alone::default());
    let tune = |note| Order::Play(Event::Tune { part: 3, note });
    let mut sound = |orders: Vec<Order>| {
        let mut orders = orders.into_iter();
        let mut notes = vec![];
        let mut output = vec![0.0; 96_000];
        deck.fill(
            &mut output,
            1,
            || orders.next(),
            |what| {
                if let Heard::Live {
                    event: Event::NoteOn { note, .. },
                    ..
                } = what
                {
                    notes.push(note);
                }
            },
        );
        let end = output.iter().skip(90_000);
        (notes, end.fold(0.0_f32, |most, x| most.max(x.abs())))
    };
    // An organ goes on for as long as it is held.
    let organ = Order::Play(Event::Sound { part: 3, sound: 9 });
    let (notes, held) = sound(vec![organ, tune(50), hit(3, 0.8)]);
    assert_eq!(notes, [50]);
    assert!(held > 0.01, "{held}");
    let (_, after) = sound(vec![tune(52)]);
    assert!(after < 0.01, "{after}");
    // A note that does not exist changes nothing.
    assert_eq!(sound(vec![tune(200), hit(3, 0.8)]).0, [52]);
}
