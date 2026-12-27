//! Another device says how fast the song goes. What could go wrong, and the test that would show it:
//!
//! 1. Without another device something sounds different: `at_the_same_speed_it_sounds_exactly_the_same`
//! 2. A note is lost or comes twice while the speed changes: `every_note_comes_once_at_any_speed`
//! 3. It says another place than what is heard: `the_pieces_say_where_every_frame_is`
//! 4. It begins at another place than the other device: `it_begins_where_the_other_device_is`
//! 5. A push is not in what it says: `the_pieces_say_how_far_a_pushed_song_is`
//! 6. The next song goes at its own speed for a moment: `the_next_song_goes_at_the_speed_of_the_other_device_at_once`
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::float_cmp)]

use deck_core::{
    Alone, Arrange, BAR, BEAT, Change, Deck, Heard, Led, Order, Passed, STEP, Song, Swing,
};
use proptest::prelude::*;
use std::sync::Arc;

const RATE: u32 = 48_000;

/// A note on every step of every bar, in as many parts as there are numbers of bars.
fn song(bars: &[u8], swing: f32) -> Song {
    let steps = (0..16).map(|step| Change::Step {
        part: 0,
        step,
        note: Some(40 + step),
    });
    let first = Song {
        tempo: 240.0,
        bars: bars[0],
        swing: Swing::new(swing).unwrap(),
        ..Song::default()
    };
    let first = steps.fold(first, Song::changed);
    bars[1..].iter().fold(first, |song, bars| {
        let how = Arrange::Copy;
        song.changed(Change::Arrange { how })
            .changed(Change::Bars { bars: *bars })
    })
}

fn deck(song: &Song) -> Deck<Alone> {
    Deck::new(RATE, Arc::new(song.clone()), Alone::default())
}

const fn run(count_in: bool, whole: bool) -> Order {
    Order::Run { count_in, whole }
}

fn led(speed: f64) -> Led {
    Led {
        speed,
        tempo: speed as f32,
    }
}

/// The sound, the notes and the pieces of a deck that is asked for so many frames each time.
fn play(
    deck: &mut Deck<Alone>,
    order: Order,
    turns: impl IntoIterator<Item = (usize, Option<Led>)>,
) -> (Vec<f32>, Vec<u8>, Vec<Passed>) {
    let mut order = Some(order);
    let (mut all, mut notes, mut pieces) = (Vec::new(), Vec::new(), Vec::new());
    for (frames, led) in turns {
        deck.follow(led);
        let mut sound = vec![0.0; frames];
        deck.fill(
            &mut sound,
            1,
            || order.take(),
            |what| {
                if let Heard::Loop { note, .. } = what {
                    notes.push(note);
                }
            },
        );
        pieces.extend(deck.passed().iter().map(|piece| Passed {
            at: piece.at + all.len(),
            ..*piece
        }));
        all.extend(sound);
    }
    (all, notes, pieces)
}

#[test]
fn at_the_same_speed_it_sounds_exactly_the_same() {
    let song = song(&[1, 2], 0.6);
    let with = |led| play(&mut deck(&song), run(true, true), [(480, led); 300]).0;
    let own = with(None);
    assert!(own.iter().any(|x| x.abs() > 0.1));
    assert_eq!(own, with(Some(led(240.0))));
    assert_ne!(own, with(Some(led(239.0))));
    // A speed that is none changes nothing.
    assert_eq!(own, with(Some(led(f64::NAN))));
    assert_eq!(own, with(Some(led(0.0))));
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    #[test]
    fn every_note_comes_once_at_any_speed(
        speeds in prop::collection::vec(30.0..300.0, 200..400),
        swing in 0.0_f32..1.0,
        frames in 100_usize..900,
        whole in any::<bool>(),
    ) {
        let turns = speeds.iter().map(|speed| (frames, Some(led(*speed))));
        let song = song(&[1, 2], swing);
        let (_, notes, pieces) = play(&mut deck(&song), run(false, whole), turns);
        let wanted: Vec<u8> = (0..16).map(|step| 40 + step).cycle().take(notes.len()).collect();
        prop_assert_eq!(&notes, &wanted);
        let end = pieces.iter().filter_map(|piece| piece.until).next_back().unwrap();
        let steps = (0_i64..10_000).take_while(|step| song.swing.heard((step * STEP) as f64) < end).count();
        prop_assert!(whole && notes.len() == 48 || steps.abs_diff(notes.len()) <= 1);
    }

    #[test]
    fn the_pieces_say_where_every_frame_is(
        turns in prop::collection::vec((1_usize..4_096, 60.0..240.0), 60..120),
        count_in in any::<bool>(),
    ) {
        let turns = turns.into_iter().map(|(frames, speed)| (frames, Some(led(speed))));
        let (sound, _, pieces) = play(&mut deck(&song(&[1, 1], 0.0)), run(count_in, true), turns);
        let mut frame = 0;
        let mut now = Some(if count_in { -BAR as f64 } else { 0.0 });
        for piece in &pieces {
            prop_assert_eq!((piece.at, piece.from), (frame, now));
            frame += piece.frames;
            if let (Some(from), Some(until)) = (piece.from, piece.until) {
                prop_assert!((until - from - piece.frames as f64 * piece.ticks_per_frame).abs() < 1e-6);
            }
            now = piece.until;
        }
        prop_assert!((sound.len()..sound.len() + 240).contains(&frame));
        let last = pieces.iter().filter_map(|piece| piece.from).next_back().unwrap();
        prop_assert!(now.is_some() || (last <= 2.0 * BAR as f64 && last > 2.0 * BAR as f64 - 30.0));
    }

    #[test]
    fn it_begins_where_the_other_device_is(at in 0_i64..60 * 24, swing in 0.0_f32..1.0) {
        // The other device is at one of its ticks, 24 in a beat.
        let heard = (at * BEAT / 24) as f64;
        let bars = [1_i64, 2, 1];
        let song = song(&bars.map(|bars| bars as u8), swing);
        let song = song.changed(Change::Arrange { how: Arrange::Times { place: 1, times: 3 } });
        for whole in [false, true] {
            let begin = song.begin_at(heard, whole);
            let Some((from, place, began)) = begin else {
                prop_assert!(whole && heard >= 8.0 * BAR as f64);
                continue;
            };
            prop_assert_eq!(place.is_some(), whole);
            let (_, _, pieces) = play(&mut deck(&song), Order::RunFrom { from, place }, [(10, None)]);
            let first = pieces[0].from.unwrap() + if whole { 0.0 } else { began as f64 };
            prop_assert!((first - heard).abs() < 2.0, "{first} and not {heard}");
            let told = song.begins_at(from, place);
            prop_assert!((told - pieces[0].from.unwrap()).abs() < 1e-6);
        }
    }
}

/// Pushed one way, not at all, and the other way, for half a minute each.
#[test]
fn the_pieces_say_how_far_a_pushed_song_is() {
    let song = song(&[1], 0.0);
    let mut deck = deck(&song);
    let mut now = 0.0;
    for (push, speed) in [(1.0, 249.6), (0.0, 240.0), (-1.0, 230.4)] {
        let mut orders = vec![Order::Push(push), run(false, false)];
        if now > 0.0 {
            orders.pop();
        }
        orders.reverse();
        let begun = now;
        for _ in 0..3_000 {
            deck.fill(&mut [0.0; 480], 1, || orders.pop(), |_| {});
            for piece in deck.passed() {
                assert_eq!(piece.from, Some(now));
                now = piece.until.unwrap();
                let passed = piece.frames as f64 * piece.ticks_per_frame;
                assert!((now - piece.from.unwrap() - passed).abs() < 1e-6);
            }
        }
        let beats = (now - begun) / BEAT as f64;
        assert!((beats - speed / 2.0).abs() < 1e-3, "{beats} at {speed}");
    }
}

#[test]
fn a_push_does_nothing_while_another_device_says_the_speed() {
    let song = song(&[1, 2], 0.6);
    let with = |push| {
        let mut deck = deck(&song);
        play(&mut deck, Order::Push(push), [(480, None)]);
        play(&mut deck, run(true, true), [(480, Some(led(200.0))); 200]).0
    };
    assert_eq!(with(0.0), with(1.0));
}

#[test]
fn the_next_song_goes_at_the_speed_of_the_other_device_at_once() {
    let next = Song {
        tempo: 60.0,
        ..song(&[1], 0.0)
    };
    let ready = Order::Ready(Some((1, Arc::new(next))));
    let mut orders = vec![Order::NextSong(true), run(false, false), ready];
    let mut deck = deck(&song(&[1], 0.0));
    deck.follow(Some(led(200.0)));
    let mut changed = 0;
    // One bar takes 57600 frames, and all of it is asked for at once.
    deck.fill(
        &mut vec![0.0; 60_000],
        1,
        || orders.pop(),
        |what| changed += usize::from(matches!(what, Heard::Changed { .. })),
    );
    assert_eq!(changed, 1);
    let mut rest = [0.0; 4_800];
    deck.fill(&mut rest, 1, || None, |_| {});
    let speed = |piece: &Passed| piece.ticks_per_frame * f64::from(RATE) * 60.0 / BEAT as f64;
    assert!(!deck.passed().is_empty());
    for piece in deck.passed() {
        assert!((speed(piece) - 200.0).abs() < 1e-6, "{piece:?}");
    }
}
