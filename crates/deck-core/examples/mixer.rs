//! How much of one core the mixer takes: 16 pads, the keys and 8 layers at once, all of them with everything
//! that it can do. The best of a few tries.

#![allow(
    clippy::disallowed_macros,
    reason = "it tells on the screen what it found"
)]

use deck_core::{
    Alone, BAR, BLOCK, Change, Deck, Event, KEYS, Layer, MixerDial, Note, Order, Song, Strip, Take,
    Through, first_parts,
};
use std::sync::Arc;
use std::time::Instant;

const RATE: u32 = 48_000;
const TRIES: u8 = 7;
const SECONDS: u32 = 4;
const ORGAN: u8 = 9;
const PADS: u8 = 16;
/// Four of notes and four of recordings.
const HALF: u8 = 4;

const ALL_ON: Strip = Strip {
    place: 0.7,
    echo: 0.4,
    reverb: 0.4,
    through: Through { rig: 0, share: 1.0 },
};
const ONLY_PLACES: Strip = Strip {
    echo: 0.0,
    reverb: 0.0,
    ..ALL_ON
};

/// Three notes that are held, on an organ.
fn chord(first: u8) -> Layer {
    let [voice, ..] = first_parts();
    let note = |at: u8| Note {
        at: 0,
        length: BAR * 2,
        part: KEYS,
        note: 40 + first * 7 + at * 4,
        velocity: 0.6,
        voice: deck_core::Part {
            sound: ORGAN,
            ..voice
        },
        extra: deck_core::Extra::default(),
    };
    Layer {
        notes: (0..3).map(note).collect(),
        ..Layer::default()
    }
}

fn recording(id: u64) -> Layer {
    let frames = RATE * 24 / 5;
    let sound = (0..frames).map(|at| (at * 37 % 200) as f32 / 1000.0 - 0.1);
    Layer {
        take: Some(Take {
            id,
            ticks: BAR * 2,
            sample_rate: RATE,
            sound: sound.collect(),
        }),
        ..Layer::default()
    }
}

fn song(strip: Strip, whole: &[Change]) -> Arc<Song> {
    let layers = (0..HALF)
        .map(chord)
        .chain((0..u64::from(HALF)).map(recording))
        .map(|layer| Layer { strip, ..layer });
    let mut song = Song {
        layers: layers.collect(),
        ..Song::default()
    };
    for part in &mut song.parts {
        part.strip = strip;
    }
    // Every pad, four times in a bar.
    let steps = (1..=PADS).flat_map(|part| {
        [0, 4, 8, 12].map(|step| Change::Step {
            part,
            step,
            note: Some(36 + part),
        })
    });
    let steps: Vec<_> = steps.chain(whole.iter().copied()).collect();
    Arc::new(steps.into_iter().fold(song, Song::changed))
}

fn share_of_a_core(song: &Arc<Song>) -> f32 {
    let mut deck = Deck::new(RATE, Arc::clone(song), Alone::default());
    let held = [60, 64, 67, 71].map(|note| {
        Order::Play(Event::NoteOn {
            part: KEYS,
            note,
            velocity: 0.8,
        })
    });
    let run = Order::Run {
        count_in: false,
        whole: false,
    };
    let mut orders = held.into_iter().chain([run]);
    let mut second = vec![0.0; RATE as usize / BLOCK * BLOCK * 2];
    let begun = Instant::now();
    for _ in 0..SECONDS {
        deck.fill(&mut second, 2, || orders.next(), |_| ());
    }
    begun.elapsed().as_secs_f32() / SECONDS as f32 * 100.0
}

fn tell(name: &str, song: &Arc<Song>) {
    let tries = (0..TRIES).map(|_| share_of_a_core(song));
    println!("{name:44} {:5.2}%", tries.fold(f32::INFINITY, f32::min));
}

fn main() {
    let whole = [
        Change::Mixer {
            dial: MixerDial::Room,
            value: 0.8,
        },
        Change::MakeRoom { on: true },
    ];
    tell("Nothing in the mixer", &song(Strip::default(), &[]));
    tell("The place of all", &song(ONLY_PLACES, &[]));
    tell("The same, with echo and reverb of all", &song(ALL_ON, &[]));
    tell("The same, with room for the kick", &song(ALL_ON, &whole));
}
