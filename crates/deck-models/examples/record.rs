//! Writes a few notes of every instrument to WAV files, to listen to:
//! `cargo run --release -p deck-models --example record -- some/folder`

#![allow(
    clippy::disallowed_macros,
    reason = "it tells on the screen what it found"
)]

use deck_models::{INSTRUMENTS, Note, Player};
use std::path::PathBuf;

const SAMPLE_RATE: u32 = 48_000;
/// An A, a C sharp, an E and the next A.
const TUNE: [f32; 4] = [220.0, 277.18, 329.63, 440.0];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let folder = PathBuf::from(std::env::args().nth(1).ok_or("Which folder?")?);
    std::fs::create_dir_all(&folder)?;
    let format = hound::WavSpec {
        channels: 1,
        sample_rate: SAMPLE_RATE,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut held = vec![0.0; SAMPLE_RATE as usize * 8 / 10];
    let mut after = vec![0.0; SAMPLE_RATE as usize * 3 / 10];
    for instrument in &INSTRUMENTS {
        let mut player = Player::new(SAMPLE_RATE as f32);
        let file = folder.join(format!("{}.wav", instrument.sound.name));
        let mut file = hound::WavWriter::create(file, format)?;
        for (seed, hz) in (1..).zip(TUNE) {
            let note = Note {
                hz,
                velocity: 0.8,
                seed,
                sample_rate: SAMPLE_RATE as f32,
            };
            player.start(instrument, note, instrument.sound.knobs);
            player.fill(&mut held);
            player.release();
            player.fill(&mut after);
            for x in held.iter().chain(&after) {
                file.write_sample((x * 32_767.0) as i16)?;
            }
        }
        file.finalize()?;
    }
    Ok(())
}
