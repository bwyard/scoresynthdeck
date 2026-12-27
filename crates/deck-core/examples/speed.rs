//! How much of one core twelve notes at once take, for every sound.

#![allow(
    clippy::disallowed_macros,
    reason = "it tells on the screen what it found"
)]

use deck_core::{BLOCK, Event, KEYS, SOUNDS, Synth, first_parts};
use std::time::Instant;

fn main() {
    for (number, sound) in (0_u8..).zip(&SOUNDS) {
        let mut synth = Synth::new(48_000, first_parts());
        synth.apply(Event::Sound {
            part: KEYS,
            sound: number,
        });
        for note in 48..60 {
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
        println!(
            "{:16} {:5.1}%",
            sound.name,
            begun.elapsed().as_secs_f32() * 100.0
        );
    }
}
