//! How much of one core one note takes, for every instrument.

#![allow(
    clippy::disallowed_macros,
    reason = "it tells on the screen what it found"
)]

use deck_models::{Hands, INSTRUMENTS, Note, Voice, lines};
use std::hint::black_box;
use std::time::Instant;

const SAMPLE_RATE: f32 = 48_000.0;

fn main() {
    for instrument in &INSTRUMENTS {
        let note = Note {
            hz: 220.0,
            velocity: 1.0,
            seed: 1,
            sample_rate: SAMPLE_RATE,
        };
        let hands = Hands {
            // The longest it can last. The first second is measured, and nothing is over by then.
            knobs: [0.5, 0.5, 1.0, 1.0],
            held: true,
        };
        let best = (0..5)
            .map(|_| {
                let first = Voice::start(instrument, note, hands.knobs, lines(SAMPLE_RATE));
                let begun = Instant::now();
                let last = (0..SAMPLE_RATE as u32).fold(first, |voice, _| {
                    let (voice, sound) = voice.step(hands);
                    black_box(sound);
                    voice
                });
                let spent = begun.elapsed().as_secs_f32();
                (spent, last.is_over())
            })
            .fold(
                (f32::MAX, false),
                |best, now| if now.0 < best.0 { now } else { best },
            );
        let (seconds, is_over) = best;
        let early = if is_over {
            " (over before the end)"
        } else {
            ""
        };
        println!(
            "{:14} {:5.2} ms for one second{early}",
            instrument.sound.name,
            seconds * 1e3
        );
    }
}
