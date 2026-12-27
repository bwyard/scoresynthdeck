//! Records every sound by itself, without effects: `cargo run --release --example record -- <folder>`.

#![allow(
    clippy::disallowed_macros,
    reason = "it tells on the screen what it found"
)]

use deck_core::{BLOCK, Event, KEYS, SOUNDS, Sound, Synth, first_parts};
use std::error::Error;
use std::path::{Path, PathBuf};

const RATE: u32 = 48_000;
const HELD_SECONDS: u32 = 2;
const AFTER_SECONDS: u32 = 2;
const VELOCITY: f32 = 0.8;
const PITCHES: [(&str, u8); 3] = [("C2", 36), ("C4", 60), ("C6", 84)];
/// The drums, with the note their pad plays.
const HITS: [(&str, u8); 3] = [("Kick", 33), ("Snare", 48), ("Hi-hat", 72)];
const WAV: hound::WavSpec = hound::WavSpec {
    channels: 1,
    sample_rate: RATE,
    bits_per_sample: 32,
    sample_format: hound::SampleFormat::Float,
};

fn blocks(seconds: u32) -> usize {
    (seconds * RATE) as usize / BLOCK
}

fn play(synth: &mut Synth, blocks: usize) -> Vec<f32> {
    (0..blocks)
        .flat_map(|_| {
            let mut block = [0.0; BLOCK];
            synth.render(&mut block);
            block
        })
        .collect()
}

fn recorded(number: u8, note: u8) -> Vec<f32> {
    let part = KEYS;
    let mut synth = Synth::new(RATE, first_parts());
    synth.apply(Event::Sound {
        part,
        sound: number,
    });
    synth.apply(Event::NoteOn {
        part,
        note,
        velocity: VELOCITY,
    });
    let held = play(&mut synth, blocks(HELD_SECONDS));
    synth.apply(Event::NoteOff { part, note });
    [held, play(&mut synth, blocks(AFTER_SECONDS))].concat()
}

fn write(file: &Path, sound: &[f32]) -> Result<(), hound::Error> {
    let mut wav = hound::WavWriter::create(file, WAV)?;
    sound.iter().try_for_each(|x| wav.write_sample(*x))?;
    wav.finalize()
}

fn takes(sound: &Sound) -> Vec<(&'static str, u8)> {
    let hit = HITS.iter().find(|(name, _)| *name == sound.name);
    hit.map_or_else(|| PITCHES.to_vec(), |(_, note)| vec![("hit", *note)])
}

fn main() -> Result<(), Box<dyn Error>> {
    let folder = PathBuf::from(std::env::args().nth(1).ok_or("Name a folder")?);
    std::fs::create_dir_all(&folder)?;
    println!("| File | Knobs, from 0 to 1 | Loudest |\n|---|---|---|");
    for (number, sound) in (0_u8..).zip(&SOUNDS) {
        let knobs = sound
            .dials()
            .zip(sound.knobs)
            .map(|(dial, value)| format!("{} {value}", dial.name))
            .collect::<Vec<_>>()
            .join(", ");
        for (take, note) in takes(sound) {
            let name = format!("{:02} {} {take}.wav", number + 1, sound.name);
            let heard = recorded(number, note);
            write(&folder.join(&name), &heard)?;
            let loudest = heard.iter().fold(0.0_f32, |top, x| top.max(x.abs()));
            println!("| {name} | {knobs} | {loudest:.2} |");
        }
    }
    Ok(())
}
