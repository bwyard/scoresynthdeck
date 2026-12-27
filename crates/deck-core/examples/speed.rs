//! How much of one core one and twelve notes at once take, for every sound and for a sample. The best of a
//! few tries.

#![allow(
    clippy::disallowed_macros,
    reason = "it tells on the screen what it found"
)]

use deck_core::{
    Alone, BLOCK, Cut, Deck, Event, KEYS, Order, Part, Play, SAMPLE, SOUNDS, Sample, Song, Wave,
    first_parts,
};
use std::sync::Arc;
use std::time::Instant;

const RATE: u32 = 48_000;
const ROOT: u8 = 60;
const TRIES: u8 = 5;

fn seconds_for(part: Part, samples: Vec<Sample>, notes: u8) -> f32 {
    let mut song = Song {
        samples,
        ..Song::default()
    };
    if let Some(keys) = song.parts.get_mut(usize::from(KEYS)) {
        *keys = part;
    }
    let mut deck = Deck::new(RATE, Arc::new(song), Alone::default());
    let mut keys = (ROOT..ROOT + notes).map(|note| {
        Order::Play(Event::NoteOn {
            part: KEYS,
            note,
            velocity: 0.8,
        })
    });
    let mut second = vec![0.0; RATE as usize / BLOCK * BLOCK];
    let begun = Instant::now();
    deck.fill(&mut second, 1, || keys.next(), |_| ());
    begun.elapsed().as_secs_f32()
}

fn noise() -> Sample {
    let mut now = 1_u32;
    let sound = (0..RATE * 2)
        .map(|_| {
            now = now.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (now >> 16) as f32 / 65_536.0 - 0.5
        })
        .collect();
    Sample {
        id: 1,
        name: "Noise".into(),
        wave: Arc::new(Wave::new(RATE, sound)),
        is_changed: false,
    }
}

fn tell(name: &str, part: Part, samples: &[Sample]) {
    let [one, twelve] = [1, 12].map(|notes| {
        let tries = (0..TRIES).map(|_| seconds_for(part, samples.to_vec(), notes) * 100.0);
        tries.fold(f32::INFINITY, f32::min)
    });
    println!("{name:16} {one:5.2}% {twelve:5.2}%");
}

fn main() {
    let [keys, ..] = first_parts();
    println!("{:16} {:>6} {:>6}", "", "1 note", "12");
    for (number, sound) in (0_u8..).zip(&SOUNDS) {
        let part = Part {
            sound: number,
            knobs: sound.knobs,
            ..keys
        };
        tell(sound.name, part, &[]);
    }
    let part = Part {
        sound: SAMPLE,
        knobs: [0.0, 1.0, 0.0, 0.2],
        sample: Some(Cut {
            id: 1,
            root: ROOT,
            fine: 0.0,
            play: Play::Round,
            backwards: false,
            piece: 0,
        }),
        ..keys
    };
    tell("A sample", part, &[noise()]);
}
