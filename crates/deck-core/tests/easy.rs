use deck_core::{
    Alone, Arpeggio, BEAT, Change, Chord, Deck, Easy, Event, Heard, KEYS, Order, Pace, Scale, Song,
    Strum,
};
use std::collections::VecDeque;
use std::sync::Arc;

const RATE: u32 = 48_000;
const VELOCITY: f32 = 0.8;

fn on(part: u8, note: u8) -> Event {
    Event::NoteOn {
        part,
        note,
        velocity: VELOCITY,
    }
}

fn off(part: u8, note: u8) -> Event {
    Event::NoteOff { part, note }
}

fn with(easy: Easy) -> Arc<Song> {
    Arc::new(Song::default().changed(Change::Easy { easy }))
}

fn chords() -> Easy {
    Easy {
        scale: Scale::Major,
        chord: Chord::Simple,
        ..Easy::default()
    }
}

fn listen(deck: &mut Deck<Alone>, orders: Vec<Order>, frames: usize) -> (Vec<f32>, Vec<Heard>) {
    let mut orders = VecDeque::from(orders);
    let mut heard = Vec::new();
    let mut sound = vec![0.0; frames];
    deck.fill(
        &mut sound,
        1,
        || orders.pop_front(),
        |what| heard.push(what),
    );
    (sound, heard)
}

fn live(heard: &[Heard]) -> Vec<Event> {
    heard
        .iter()
        .filter_map(|what| match what {
            Heard::Live { event, .. } => Some(*event),
            _ => None,
        })
        .collect()
}

fn loudest(sound: &[f32]) -> f32 {
    sound.iter().fold(0.0, |top, x| top.max(x.abs()))
}

#[test]
fn one_key_plays_a_chord_and_says_which_key_it_was() {
    let mut deck = Deck::new(RATE, with(chords()), Alone::default());
    let (sound, heard) = listen(&mut deck, vec![Order::Play(on(KEYS, 60))], 9_600);
    assert_eq!(live(&heard), [60, 64, 67].map(|note| on(KEYS, note)));
    assert!(heard.contains(&Heard::Key { note: 60 }));
    assert!(loudest(&sound) > 0.02);
    let (_, heard) = listen(&mut deck, vec![Order::Play(off(KEYS, 60))], 9_600);
    assert_eq!(live(&heard), [60, 64, 67].map(|note| off(KEYS, note)));
}

#[test]
fn the_pads_play_their_own_note() {
    let mut deck = Deck::new(RATE, with(chords()), Alone::default());
    let orders = vec![Order::Play(on(9, 41)), Order::Play(off(9, 41))];
    let (_, heard) = listen(&mut deck, orders, 960);
    assert_eq!(live(&heard), [on(9, 41), off(9, 41)]);
}

#[test]
fn as_it_begins_the_keys_play_their_own_notes() {
    let orders = || {
        [60, 61, 73]
            .into_iter()
            .flat_map(|note| [on(KEYS, note), off(KEYS, note)])
            .map(Order::Play)
            .collect::<Vec<_>>()
    };
    let mut deck = Deck::new(RATE, Arc::default(), Alone::default());
    let (_, heard) = listen(&mut deck, orders(), 960);
    let wanted: Vec<_> = [60, 61, 73]
        .into_iter()
        .flat_map(|note| [on(KEYS, note), off(KEYS, note)])
        .collect();
    assert_eq!(live(&heard), wanted);
}

#[test]
fn an_arpeggio_keeps_the_time_of_the_song() {
    let easy = Easy {
        arpeggio: Arpeggio::Up,
        pace: Pace::Four,
        ..chords()
    };
    for rate in [44_100, 48_000] {
        let mut deck = Deck::new(rate, with(easy), Alone::default());
        let orders = vec![Order::Run { count_in: false }, Order::Play(on(KEYS, 60))];
        let (_, heard) = listen(&mut deck, orders, rate as usize * 2);
        let begun: Vec<i64> = heard
            .iter()
            .filter_map(|what| match what {
                Heard::Live {
                    at,
                    event: Event::NoteOn { .. },
                } => *at,
                _ => None,
            })
            .collect();
        // Two seconds at 100 beats per minute.
        assert_eq!(begun.len(), 14, "{begun:?}");
        for (step, at) in (0_i64..).zip(&begun) {
            assert!((at - step * BEAT / 4).abs() <= 1, "{begun:?}");
        }
        let (_, heard) = listen(
            &mut deck,
            vec![Order::Stop, Order::Play(off(KEYS, 60))],
            960,
        );
        assert!(live(&heard).len() <= 1);
        let (_, heard) = listen(&mut deck, vec![], rate as usize);
        assert_eq!(live(&heard), []);
    }
}

/// How many notes were begun and not ended.
fn left(heard: &[Heard]) -> i32 {
    live(heard)
        .iter()
        .map(|event| match event {
            Event::NoteOn { .. } => 1,
            Event::NoteOff { .. } => -1,
            _ => 0,
        })
        .sum()
}

#[test]
fn everything_ends_with_all_off_another_song_and_another_way_to_play() {
    let slow = Easy {
        strum: Strum::Slow,
        ..chords()
    };
    let walking = Easy {
        arpeggio: Arpeggio::UpDown,
        ..chords()
    };
    let ends = || {
        [
            Order::Play(Event::AllOff),
            Order::Open(Arc::default()),
            Order::Song(with(Easy {
                arpeggio: Arpeggio::Off,
                ..walking
            })),
        ]
    };
    for easy in [slow, walking] {
        for end in ends() {
            let is_only_a_change = matches!(end, Order::Song(_));
            let mut deck = Deck::new(RATE, with(easy), Alone::default());
            let (_, mut heard) = listen(&mut deck, vec![Order::Play(on(KEYS, 60))], 12_000);
            let (_, more) = listen(&mut deck, vec![end], 48_000);
            heard.extend(more);
            if is_only_a_change && easy == slow {
                // A strum goes on until its key is let go.
                assert_eq!(left(&heard), 3);
                heard.extend(listen(&mut deck, vec![Order::Play(off(KEYS, 60))], 960).1);
            }
            assert_eq!(left(&heard), 0, "{easy:?}");
            let (sound, _) = listen(&mut deck, vec![], RATE as usize * 12);
            assert!(loudest(&sound[RATE as usize * 11..]) < 1e-3);
        }
    }
}
