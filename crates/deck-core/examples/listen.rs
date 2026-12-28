//! Plays a few notes with every ready-made sound of one synth, to listen to:
//! `cargo run --release --example listen -- <folder> "Big mono"`.

#![allow(
    clippy::disallowed_macros,
    clippy::disallowed_types,
    clippy::disallowed_methods,
    reason = "nothing plays here"
)]

use deck_core::{BLOCK, Event, GROUPS, KEYS, Preset, SOUNDS, Synth, first_parts};
use std::error::Error;
use std::path::PathBuf;

const RATE: u32 = 48_000;
const WAV: hound::WavSpec = hound::WavSpec {
    channels: 1,
    sample_rate: RATE,
    bits_per_sample: 16,
    sample_format: hound::SampleFormat::Int,
};

/// Seconds, how long the keys are held, and the keys.
type Notes = &'static [(f32, f32, &'static [u8])];

const LOW: Notes = &[
    (0.0, 0.2, &[33]),
    (0.25, 0.2, &[33]),
    (0.5, 0.3, &[45]),
    (0.75, 0.5, &[43]),
    (1.25, 0.2, &[36]),
    (1.5, 0.3, &[40]),
    (1.75, 1.2, &[33]),
];
const SOLO: Notes = &[
    (0.0, 0.5, &[57]),
    (0.45, 0.3, &[64]),
    (0.7, 0.9, &[69]),
    (1.5, 0.3, &[67]),
    (1.75, 0.3, &[64]),
    (2.0, 1.2, &[72]),
];
const CHORDS: Notes = &[
    (0.0, 1.4, &[57, 60, 64, 69]),
    (1.5, 1.4, &[53, 60, 65, 69]),
    (3.0, 2.0, &[52, 59, 64, 67]),
];
const HITS: Notes = &[
    (0.0, 0.1, &[60]),
    (0.5, 0.1, &[60]),
    (1.0, 0.1, &[48]),
    (1.5, 0.4, &[72]),
];

fn phrase(group: &str) -> Notes {
    match group {
        "Bass" => LOW,
        "Leads" => SOLO,
        "Drums" | "Effects" => HITS,
        _ => CHORDS,
    }
}

fn played(preset: &Preset, notes: Notes) -> Vec<f32> {
    let mut synth = Synth::new(RATE, first_parts());
    synth.apply(Event::Ready {
        part: KEYS,
        sound: preset.sound,
        knobs: preset.knobs,
        shape: preset.shape,
    });
    let block_of = |seconds: f32| (seconds * RATE as f32) as usize / BLOCK;
    let end = notes
        .iter()
        .map(|(at, held, _)| at + held)
        .fold(0.0, f32::max);
    (0..block_of(end + 1.5))
        .flat_map(|block| {
            for (at, held, keys) in notes {
                for note in *keys {
                    let (part, note) = (KEYS, *note);
                    if block == block_of(*at) {
                        synth.apply(Event::NoteOn {
                            part,
                            note,
                            velocity: 0.8,
                        });
                    }
                    if block == block_of(at + held) {
                        synth.apply(Event::NoteOff { part, note });
                    }
                }
            }
            let mut out = [0.0; BLOCK];
            synth.render(&mut out);
            out
        })
        .collect()
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut asked = std::env::args().skip(1);
    let folder = PathBuf::from(asked.next().ok_or("Name a folder")?);
    let synth = asked.next().ok_or("Name a synth")?;
    std::fs::create_dir_all(&folder)?;
    for group in GROUPS {
        for preset in group.presets {
            let made_by = SOUNDS.get(usize::from(preset.sound));
            if made_by.is_none_or(|sound| sound.name != synth) {
                continue;
            }
            let file = folder.join(format!("{synth} - {} - {}.wav", group.name, preset.name));
            let mut wav = hound::WavWriter::create(&file, WAV)?;
            for x in played(preset, phrase(group.name)) {
                // As the deck does, so that nothing is cut off.
                wav.write_sample((x.tanh() * f32::from(i16::MAX)) as i16)?;
            }
            wav.finalize()?;
            println!("{}", file.display());
        }
    }
    Ok(())
}
