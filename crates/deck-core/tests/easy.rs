use deck_core::{
    Alone, Arpeggio, BEAT, Change, Chord, Deck, Easy, Event, Heard, KEYS, Order, Pace, SOUNDS,
    Scale, Song, Strum,
};
use proptest::prelude::*;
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
        let orders = vec![
            Order::Run {
                count_in: false,
                whole: false,
            },
            Order::Play(on(KEYS, 60)),
        ];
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

/// A sound that goes on for as long as its key is held.
fn organ() -> Order {
    let sound = SOUNDS.iter().position(|sound| sound.name == "Organ");
    Order::Play(Event::Sound {
        part: KEYS,
        sound: sound.unwrap_or_default() as u8,
    })
}

/// How loud it still is in the last of these seconds.
fn loudness_after(deck: &mut Deck<Alone>, seconds: usize) -> f32 {
    let (sound, _) = listen(deck, vec![], RATE as usize * seconds);
    loudest(sound.split_at(RATE as usize * (seconds - 1)).1)
}

#[test]
fn a_held_chord_goes_on_until_its_key_is_let_go() {
    let mut deck = Deck::new(RATE, with(chords()), Alone::default());
    let orders = vec![organ(), Order::Play(on(KEYS, 60)), Order::Stop];
    listen(&mut deck, orders, 960);
    assert!(loudness_after(&mut deck, 4) > 0.01);
    // A keyboard may let go with a note that has no loudness.
    let silent = Event::NoteOn {
        part: KEYS,
        note: 60,
        velocity: 0.0,
    };
    listen(&mut deck, vec![Order::Play(silent)], 960);
    assert!(loudness_after(&mut deck, 4) < 1e-3);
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
            let (_, mut heard) =
                listen(&mut deck, vec![organ(), Order::Play(on(KEYS, 60))], 12_000);
            let (_, more) = listen(&mut deck, vec![end], 48_000);
            heard.extend(more);
            if is_only_a_change && easy == slow {
                // A strum goes on until its key is let go.
                assert_eq!(left(&heard), 3);
                heard.extend(listen(&mut deck, vec![Order::Play(off(KEYS, 60))], 960).1);
            }
            assert_eq!(left(&heard), 0, "{easy:?}");
            assert!(loudness_after(&mut deck, 4) < 1e-3);
        }
    }
}

fn any_way() -> impl Strategy<Value = Arc<Song>> {
    (
        prop::sample::select(vec![Chord::Off, Chord::Simple, Chord::Wide]),
        prop::sample::select(vec![Strum::Off, Strum::Quick, Strum::Slow]),
        prop::sample::select(vec![
            Arpeggio::Off,
            Arpeggio::Off,
            Arpeggio::Up,
            Arpeggio::Random,
        ]),
        prop::sample::select(vec![Scale::Every, Scale::Major]),
    )
        .prop_map(|(chord, strum, arpeggio, scale)| {
            with(Easy {
                chord,
                strum,
                arpeggio,
                scale,
                pace: Pace::Four,
                ..Easy::default()
            })
        })
}

fn any_order() -> impl Strategy<Value = Order> {
    prop_oneof![
        6 => (60_u8..68).prop_map(|note| Order::Play(on(KEYS, note))),
        4 => (60_u8..68).prop_map(|note| Order::Play(off(KEYS, note))),
        2 => any_way().prop_map(Order::Song),
        1 => any_way().prop_map(Order::Open),
        1 => any::<bool>().prop_map(|count_in| Order::Run { count_in, whole: false }),
        1 => Just(Order::Stop),
        1 => Just(Order::Play(Event::AllOff)),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    #[test]
    fn no_order_of_things_leaves_a_note_behind(
        song in any_way(),
        all in prop::collection::vec((any_order(), 0_usize..6_000), 1..30),
    ) {
        let mut deck = Deck::new(RATE, song, Alone::default());
        let mut heard = listen(&mut deck, vec![organ()], 240).1;
        for (order, frames) in all {
            heard.extend(listen(&mut deck, vec![order], frames + 240).1);
        }
        let lifts = (60..68).map(|note| Order::Play(off(KEYS, note))).collect();
        heard.extend(listen(&mut deck, [lifts, vec![Order::Stop]].concat(), 240).1);
        let sounding = live(&heard).iter().fold([false; 128], |mut sounding, event| {
            match event {
                Event::NoteOn { note, .. } => sounding[usize::from(*note)] = true,
                Event::NoteOff { note, .. } => sounding[usize::from(*note)] = false,
                _ => {}
            }
            sounding
        });
        prop_assert_eq!(sounding, [false; 128]);
        prop_assert_eq!(live(&listen(&mut deck, vec![], 24_000).1), []);
        prop_assert!(loudness_after(&mut deck, 2) < 1e-3);
    }
}
