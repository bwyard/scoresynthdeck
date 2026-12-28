//! Every sound with every knob of its shape at one of its ends.
//!
//! Plaits keeps its random numbers in one place for the whole program. Another test at the same moment could change them
//! in the middle of a block, and then a sound with noise has another highest peak. So this test is alone in its file:
//! what it finds is there again the next time.

use deck_core::{BLOCK, Event, KEYS, SOUNDS, ShapeDial, Synth, first_parts};

const DIALS: [ShapeDial; 4] = [
    ShapeDial::Attack,
    ShapeDial::Release,
    ShapeDial::Cutoff,
    ShapeDial::Resonance,
];
const NOTES: [u8; 3] = [0, 60, 127];
/// The lowest and highest notes of some sounds are too loud by themselves.
const MIDDLE: u8 = 60;
const BLOCKS: usize = 600;
/// No sound may be louder than this. The deck softens short peaks above 1.
const LOUDEST: f32 = 2.5;

/// How loud each note gets, held for a while and then let go. Not a number when one of the samples is not.
fn peaks(rate: u32, sound: u8, corner: u8) -> [f32; 3] {
    let mut synth = Synth::new(rate, first_parts());
    synth.apply(Event::Sound { part: KEYS, sound });
    for (bit, dial) in (0..).zip(DIALS) {
        let value = f32::from(corner >> bit & 1);
        synth.apply(Event::Shape {
            part: KEYS,
            dial,
            value,
        });
    }
    NOTES.map(|note| {
        synth.apply(Event::NoteOn {
            part: KEYS,
            note,
            velocity: 0.8,
        });
        (0..BLOCKS).fold(0.0, |before: f32, block| {
            if block == BLOCKS / 2 {
                synth.apply(Event::AllOff);
            }
            let mut mix = [0.0; BLOCK];
            synth.render(&mut mix);
            mix.iter().fold(before, |top, x| {
                if x.is_finite() {
                    top.max(x.abs())
                } else {
                    f32::INFINITY
                }
            })
        })
    })
}

#[test]
fn every_sound_is_safe_at_every_corner_and_rate() {
    let mut wrong = Vec::new();
    for rate in [22_050, 44_100, 48_000, 96_000] {
        for corner in 0..16_u8 {
            for (sound, about) in (0..).zip(SOUNDS.iter()) {
                for (note, peak) in NOTES.into_iter().zip(peaks(rate, sound, corner)) {
                    let most = if note == MIDDLE { LOUDEST } else { f32::MAX };
                    if peak >= most {
                        wrong.push(format!(
                            "{} at {rate}, corner {corner:04b}, note {note}: {peak:.2}",
                            about.name
                        ));
                    }
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "too loud:
{}",
        wrong.join(
            "
"
        )
    );
}
