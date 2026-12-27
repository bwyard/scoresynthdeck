//! How long one voice takes to make a second of sound.

#![allow(
    clippy::disallowed_macros,
    reason = "it tells on the screen what it found"
)]

use deck_synths::{BLOCK, KINDS, KNOBS, Kind, Note, Voice};
use std::hint::black_box;
use std::time::Instant;

const RATE: u16 = 48_000;
const TRIES: u8 = 20;

fn milliseconds(kind: Kind, knobs: [f32; KNOBS]) -> f64 {
    let note = Note {
        hz: 220.0,
        velocity: 0.8,
        glide: 0.0,
        seed: 1,
    };
    let mut voice = Voice::new(f32::from(RATE)).play(kind, note);
    let begun = Instant::now();
    for _ in 0..usize::from(RATE) / BLOCK {
        let mut out = [0.0; BLOCK];
        voice = voice.render(black_box(knobs), &mut out);
        black_box(out);
    }
    begun.elapsed().as_secs_f64() * 1000.0
}

fn quickest(kind: Kind, knobs: [f32; KNOBS]) -> f64 {
    (0..TRIES)
        .map(|_| milliseconds(kind, knobs))
        .fold(f64::INFINITY, f64::min)
}

fn main() {
    println!("Milliseconds for a second of sound, with the first knobs and with all of them up");
    for kind in KINDS {
        let sound = kind.sound();
        println!(
            "{:12} {:6.2} {:6.2}",
            sound.name,
            quickest(kind, sound.knobs),
            quickest(kind, [1.0; KNOBS])
        );
    }
}
