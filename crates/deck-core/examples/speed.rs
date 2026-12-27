//! How much of one core one note and twelve at once take, for every sound. The best of a few tries.

use deck_core::{BLOCK, Event, KEYS, SOUNDS, Synth, first_parts};
use std::ops::Range;
use std::time::Instant;

const TRIES: u8 = 5;

/// Per cent of the time there is for it.
fn share(sound: u8, notes: Range<u8>) -> f32 {
    let mut synth = Synth::new(48_000, first_parts());
    synth.apply(Event::Sound { part: KEYS, sound });
    for note in notes {
        synth.apply(Event::NoteOn {
            part: KEYS,
            note,
            velocity: 0.8,
        });
    }
    let begun = Instant::now();
    for _ in 0..48_000 / BLOCK {
        synth.render(&mut [0.0; BLOCK]);
    }
    begun.elapsed().as_secs_f32() * 100.0
}

fn main() {
    println!("{:16} One note  Twelve", "");
    for (number, sound) in (0_u8..).zip(&SOUNDS) {
        let [one, twelve] = [48..49, 48..60].map(|notes| {
            let tries = (0..TRIES).map(|_| share(number, notes.clone()));
            tries.fold(f32::INFINITY, f32::min)
        });
        println!("{:16} {one:7.2}% {twelve:6.1}%", sound.name);
    }
}
