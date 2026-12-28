//! Whether the sound still has time enough. How fast a computer is does not count: everything is compared with a
//! sum that takes as long as it takes there, and the best of a few turns counts, so other work does not matter.
//!
//! It only says something about the normal build (`cargo test --release`), because the limits are from there. In
//! a debug build it is left out, and with other release settings it fails and says why.
//!
//! The real deck is slower than a PC. `cargo run --release --example speed` measures it there.

#![allow(
    clippy::disallowed_macros,
    clippy::indexing_slicing,
    reason = "a test may write and may fail. Only the sound thread may not"
)]

use deck_core::{
    Alone, Change, Deck, Effects, Event, Extra, KEYS, Layer, Note, Order, STEP, Song, StripDial,
    changed, first_parts,
};
use std::collections::VecDeque;
use std::hint::black_box;
use std::sync::Arc;
use std::time::{Duration, Instant};

const RATE: u32 = 48_000;
const TURNS: usize = 7;
/// The sound that takes the most time.
const ORGAN: u8 = 9;

/// Only products and sums, because every system has its own sine, and one can take twice as long as another.
fn sum() -> f32 {
    (0..RATE * 20).fold(0.0_f32, |sum, at| {
        let x = (at % 97) as f32 * 0.01 - sum * 1e-3;
        sum * 0.999 + x * (1.0 - x * x * (0.166 - x * x * 0.008))
    })
}

fn time(work: impl FnOnce()) -> Duration {
    let begun = Instant::now();
    work();
    begun.elapsed()
}

/// How many times as long as the sum this takes.
fn compared(mut work: impl FnMut()) -> f64 {
    let turns: Vec<_> = (0..TURNS)
        .map(|_| {
            let sum = time(|| {
                black_box(sum());
            });
            (sum, time(&mut work))
        })
        .collect();
    let least = |of: fn(&(Duration, Duration)) -> Duration| turns.iter().map(of).min();
    let [sum, work] = [least(|it| it.0), least(|it| it.1)].map(Option::unwrap_or_default);
    work.as_secs_f64() / sum.as_secs_f64()
}

/// A second of the loop, with this many keys held down.
fn play(song: &Arc<Song>, keys: u8) {
    let sounds = (0..17).map(|part| Event::Sound { part, sound: ORGAN });
    let keys = (0..keys).map(|key| Event::NoteOn {
        part: KEYS,
        note: 40 + key,
        velocity: 0.8,
    });
    let run = Order::Run {
        count_in: false,
        whole: false,
    };
    let mut orders: VecDeque<_> = sounds.chain(keys).map(Order::Play).chain([run]).collect();
    let mut deck = Deck::new(RATE, Arc::clone(song), Alone::default());
    let mut sound = [0.0; 960];
    for _ in 0..100 {
        deck.fill(&mut sound, 2, || orders.pop_front(), |_| {});
    }
    black_box(sound);
}

/// Two seconds, with another song in the second one while everything of the first still rings.
fn change(song: &Arc<Song>) {
    let run = Order::Run {
        count_in: false,
        whole: false,
    };
    let ready = Order::Ready(Some((1, Arc::clone(song))));
    let mut orders: VecDeque<_> = (0..12)
        .map(|key| {
            Order::Play(Event::NoteOn {
                part: KEYS,
                note: 40 + key,
                velocity: 0.8,
            })
        })
        .chain([run, ready])
        .collect();
    let mut deck = Deck::new(RATE, Arc::clone(song), Alone::default());
    let mut sound = [0.0; 960];
    let mut longest = [Duration::ZERO; 2];
    for at in 0..200 {
        if at == 50 {
            orders.push_back(Order::NextSong(true));
        }
        let took = time(|| deck.fill(&mut sound, 2, || orders.pop_front(), |_| {}));
        longest[at / 100] = longest[at / 100].max(took);
    }
    let [before, after] = longest;
    println!("the longest hundredth of a second took {before:?}, and with the change {after:?}");
    black_box(sound);
}

/// It begins at a bar, and this one has the shortest there is.
fn with_long_echoes(song: &Song) -> Arc<Song> {
    let sounds = (0..17).fold(song.clone(), |mut song, part| {
        song.parts[part].sound = ORGAN;
        song.parts[part].shape.release = 1.0;
        song
    });
    Arc::new(Song {
        tempo: 240.0,
        effects: Effects {
            echo: 1.0,
            reverb: 1.0,
            room: 1.0,
            ..Effects::default()
        },
        ..sounds
    })
}

/// Every part at once, over and over.
fn busy() -> Arc<Song> {
    let step = |at: u8| Change::Step {
        part: at % 17,
        step: at / 17 * 2,
        note: Some(48 + at % 17),
    };
    Arc::new((0..17 * 8).map(step).fold(Song::default(), Song::changed))
}

/// The same, with everything that the mixer can do.
fn mixed() -> Arc<Song> {
    let part = |part, dial| Event::Strip {
        part,
        dial,
        value: 0.7,
    };
    let dials = [StripDial::Place, StripDial::Echo, StripDial::Reverb];
    let strips = (0..17).flat_map(|at| dials.map(|dial| part(at, dial)));
    let song = Song::clone(&busy()).changed(Change::MakeRoom { on: true });
    Arc::new(Song {
        parts: strips.fold(first_parts(), changed).to_vec(),
        ..song
    })
}

fn with_notes(count: i64) -> Arc<Song> {
    let song = Song::default();
    let voice = first_parts()[0];
    let note = |at: i64| Note {
        // Far behind the loop, so that they cost time and are never played.
        at: STEP * 16 * 100 + at,
        length: STEP,
        part: 0,
        note: 60,
        velocity: 0.5,
        voice,
        extra: Extra::default(),
    };
    let layer = Layer {
        notes: (0..count).map(note).collect(),
        ..Layer::default()
    };
    Arc::new(Song {
        layers: vec![layer],
        ..song
    })
}

/// Many sounds in one layer, two of them at every moment and not always in the same order.
fn with_sounds() -> Song {
    let mut song = Song::clone(&with_notes(4_000));
    let number = |x: i64| u8::try_from(x).unwrap_or(0);
    for (place, note) in (0_i64..).zip(&mut song.layers[0].notes) {
        let moment = place / 2;
        let is_other = place % 2 != moment % 2;
        let sound = (moment + i64::from(is_other)) % 64;
        note.at = STEP * 16 * 100 + moment;
        note.part = number(sound % 16);
        note.voice.sound = number(sound / 16);
    }
    song
}

/// Settings that make a release build quicker to build and its sound slower.
const OTHER_SETTINGS: [Option<&str>; 3] = [
    option_env!("CARGO_PROFILE_RELEASE_LTO"),
    option_env!("CARGO_PROFILE_RELEASE_CODEGEN_UNITS"),
    option_env!("CARGO_PROFILE_RELEASE_OPT_LEVEL"),
];

/// One test, because two at once would slow each other down.
#[test]
#[cfg_attr(debug_assertions, ignore = "it needs the normal build: --release")]
fn the_sound_is_not_slower_than_it_was() {
    assert!(
        OTHER_SETTINGS.iter().all(Option::is_none),
        "not measured: it needs the normal build, without CARGO_PROFILE_RELEASE settings"
    );
    // About twice what the slowest turn took on Windows and Linux, also while the computer was busy.
    let all = [
        ("the heaviest song", busy(), 12, 90.0),
        ("the heaviest song in the mixer", mixed(), 12, 100.0),
        ("10 000 notes", with_notes(10_000), 0, 7.0),
    ];
    for (name, song, keys, most) in all {
        let took = compared(|| play(&song, keys));
        println!("{name}: {took:.3} times the sum");
        assert!(took < most, "{name}: {took:.3} times the sum");
    }
    // A split song looks through the same notes, and once through the order that they had.
    let whole = with_sounds();
    let split = whole.clone().changed(Change::Split { layer: 0 });
    assert_eq!(split.layers.len(), 64);
    let [whole, split] = [whole, split].map(|song| {
        let song = Arc::new(song);
        compared(|| play(&song, 0))
    });
    println!("64 sounds: {whole:.3} times the sum in one layer, {split:.3} times when split");
    assert!(
        split < whole * 4.0,
        "{split:.3} times the sum when split, {whole:.3} before"
    );
    let song = with_long_echoes(&busy());
    let took = compared(|| change(&song));
    println!("a change of songs: {took:.3} times the sum");
    assert!(took < 150.0, "a change of songs: {took:.3} times the sum");
}
