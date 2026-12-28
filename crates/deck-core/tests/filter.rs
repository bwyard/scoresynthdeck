//! The filter of a part takes away what is high, for every sound.
//!
//! Plaits has one source of noise for all that plays at once. So this is alone in its file: with another test beside it,
//! the noise would be different every time.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use deck_core::{BLOCK, Event, KEYS, SOUNDS, ShapeDial, Synth, first_parts};
use mi_plaits_dsp::utils::random;

const RATE: u32 = 48_000;
const NOISES: u32 = 6;

/// How much is high in a second of this sound, with the filter there.
fn highs(sound: u8, cutoff: f32, noise: u32) -> f32 {
    random::seed(noise);
    let mut synth = Synth::new(RATE, first_parts());
    let press = Event::NoteOn {
        part: KEYS,
        note: 60,
        velocity: 0.8,
    };
    let dial = Event::Shape {
        part: KEYS,
        dial: ShapeDial::Cutoff,
        value: cutoff,
    };
    for event in [Event::Sound { part: KEYS, sound }, dial, press] {
        synth.apply(event);
    }
    let mut heard = vec![0.0; RATE as usize / BLOCK * BLOCK];
    heard.chunks_mut(BLOCK).for_each(|block| {
        synth.render(block.try_into().unwrap());
    });
    let changes = heard.windows(2).map(|two| (two[1] - two[0]).powi(2));
    changes.sum::<f32>() / RATE as f32
}

#[test]
fn the_filter_takes_away_what_is_high() {
    for (sound, about) in (0..).zip(&SOUNDS) {
        for noise in 0..NOISES {
            let [open, half, closed] = [1.0, 0.4, 0.0].map(|value| highs(sound, value, noise));
            assert!(half < open, "{} {noise}: {open} {half}", about.name);
            assert!(
                closed < open * 0.02,
                "{} {noise}: {open} {closed}",
                about.name
            );
        }
    }
}
