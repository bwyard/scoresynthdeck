//! Plays a few notes with every ready-made sound of one synth, to listen to:
//! `cargo run --release --example listen -- <folder> "Big mono"`.
//!
//! Without a synth it makes one file for each group, with the sounds that show at once in it, one after another. It also
//! says how far each is from the one that is most like it, and what is in the rest of the group that is further away.

#![allow(
    clippy::disallowed_macros,
    clippy::disallowed_types,
    clippy::disallowed_methods,
    reason = "nothing plays here"
)]

mod distance;

use deck_core::{BLOCK, Event, GROUPS, Group, KEYS, Placed, Preset, SOUNDS, Synth, first_parts};
use distance::{Heard, between, heard};
use std::error::Error;
use std::path::{Path, PathBuf};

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

fn write(file: &Path, sound: impl IntoIterator<Item = f32>) -> Result<(), hound::Error> {
    let mut wav = hound::WavWriter::create(file, WAV)?;
    for x in sound {
        // As the deck does, so that nothing is cut off.
        wav.write_sample((x.tanh() * f32::from(i16::MAX)) as i16)?;
    }
    wav.finalize()
}

/// One key for all sounds of a group, held long enough to hear how it goes on.
fn one_note(group: &str) -> Notes {
    match group {
        "Bass" => &[(0.0, 1.0, &[36])],
        "Drums" => &[(0.0, 0.2, &[60])],
        _ => &[(0.0, 1.0, &[60])],
    }
}

struct Told {
    placed: Placed,
    heard: Heard,
    /// The starter that is most like it, and how far that is.
    nearest: (&'static str, f32),
}

fn tell(group: &Group) -> Vec<Told> {
    let all: Vec<_> = group
        .placed()
        .map(|placed| {
            let sound = played(placed.preset, one_note(group.name));
            (placed, heard(&sound, RATE as f32))
        })
        .collect();
    let told = all.iter().map(|(placed, heard)| {
        let nearest = all
            .iter()
            .filter(|(other, _)| other.is_starter && other.preset.name != placed.preset.name)
            .map(|(other, is_heard)| (other.preset.name, between(heard, is_heard)))
            .min_by(|(_, a), (_, b)| a.total_cmp(b))
            .unwrap_or(("nothing", f32::INFINITY));
        Told {
            placed: *placed,
            heard: heard.clone(),
            nearest,
        }
    });
    told.collect()
}

fn starters(folder: &Path) -> Result<(), Box<dyn Error>> {
    for group in GROUPS {
        let file = folder.join(format!("{}.wav", group.name));
        let shown = group.placed().filter(|placed| placed.is_starter);
        write(
            &file,
            shown.flat_map(|placed| played(placed.preset, phrase(group.name))),
        )?;
        println!(
            "
{}",
            file.display()
        );
        let mut told = tell(&group);
        told.sort_by(|a, b| {
            let order = b.placed.is_starter.cmp(&a.placed.is_starter);
            order.then(a.nearest.1.total_cmp(&b.nearest.1))
        });
        for Told {
            placed,
            heard,
            nearest: (name, far),
        } in &told
        {
            let again = played(placed.preset, one_note(group.name));
            let itself = between(heard, &self::heard(&again, RATE as f32));
            let mark = if placed.is_starter { "*" } else { " " };
            println!(
                "{mark} {far:5.1} dB  {} ({}), next to {name}. {itself:.1} from itself",
                placed.preset.name, placed.family
            );
        }
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut asked = std::env::args().skip(1);
    let folder = PathBuf::from(asked.next().ok_or("Name a folder")?);
    std::fs::create_dir_all(&folder)?;
    let Some(synth) = asked.next() else {
        return starters(&folder);
    };
    for group in GROUPS {
        for preset in group.presets() {
            let made_by = SOUNDS.get(usize::from(preset.sound));
            if made_by.is_none_or(|sound| sound.name != synth) {
                continue;
            }
            let file = folder.join(format!("{synth} - {} - {}.wav", group.name, preset.name));
            write(&file, played(preset, phrase(group.name)))?;
            println!("{}", file.display());
        }
    }
    Ok(())
}
