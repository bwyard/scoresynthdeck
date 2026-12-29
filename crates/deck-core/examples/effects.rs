//! Each ready effect on a pad, on drums and on a lead: how much louder it makes them, and how much of one core it
//! takes. With a folder it writes them as sound files too: `cargo run --release -p deck-core --example effects -- <folder>`.

#![allow(
    clippy::disallowed_macros,
    reason = "it tells on the screen what it found"
)]

use deck_core::{
    Alone, BLOCK, Change, Deck, Layer, Note, Order, Part, READY, RigChange, STEP, Sent, Song,
    Through, first_parts, render_sides,
};
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

const RATE: u32 = 48_000;
const TIMES: u16 = 2;
const SECONDS: u8 = 4;
const ORGAN: u8 = 9;
const KICK: u8 = 1;
const SNARE: u8 = 3;
const HAT: u8 = 6;
const WAV: hound::WavSpec = hound::WavSpec {
    channels: 2,
    sample_rate: RATE,
    bits_per_sample: 16,
    sample_format: hound::SampleFormat::Int,
};

fn with_notes(notes: impl Iterator<Item = (i64, i64, u8)>) -> Song {
    let [keys, ..] = first_parts();
    let voice = Part {
        sound: ORGAN,
        ..keys
    };
    let notes = notes.map(|(at, length, note)| Note {
        at,
        length,
        part: 0,
        note,
        velocity: 0.6,
        voice,
        extra: deck_core::Extra::default(),
    });
    let layer = Layer {
        notes: notes.collect(),
        ..Layer::default()
    };
    Song {
        layers: vec![layer],
        ..Song::default()
    }
}

fn pad() -> Song {
    let length = Song::default().length();
    with_notes([57, 60, 64].into_iter().map(|note| (0, length, note)))
}

fn lead() -> Song {
    let tune = [69, 72, 76, 74, 81, 79, 76, 72].into_iter().cycle();
    let count = Song::default().length() / (2 * STEP);
    with_notes(
        (0..count)
            .zip(tune)
            .map(|(at, note)| (at * 2 * STEP, STEP, note)),
    )
}

fn drums() -> Song {
    let song = Song::default();
    let hits = (0_u8..16)
        .step_by(4)
        .flat_map(|step| [(KICK, step), (SNARE, (step + 4) % 16), (HAT, step + 2)]);
    let changes: Vec<_> = hits
        .filter(|(part, step)| *part != SNARE || step % 8 == 4)
        .filter_map(|(part, step)| {
            Some(Change::Step {
                part,
                step,
                note: Some(song.parts.get(usize::from(part))?.note),
            })
        })
        .collect();
    changes.into_iter().fold(song, Song::changed)
}

/// All of it through this one.
fn through(song: Song, ready: u8) -> Song {
    song.changed(Change::Rig {
        rig: 0,
        how: RigChange::Ready { ready: Some(ready) },
    })
    .changed(Change::Through {
        what: Sent::Song,
        to: Through { rig: 1, share: 1.0 },
    })
}

/// Percent of a core while it plays. The best of a few, because other programs only slow it down.
fn cost(song: &Arc<Song>) -> f32 {
    let play = |_| {
        let mut deck = Deck::new(RATE, Arc::clone(song), Alone::default());
        let run = Order::Run {
            count_in: false,
            whole: false,
        };
        let mut orders = [run].into_iter();
        let mut second = vec![0.0; RATE as usize / BLOCK * BLOCK * 2];
        deck.fill(&mut second, 2, || orders.next(), |_| ());
        let begun = Instant::now();
        for _ in 0..SECONDS {
            deck.fill(&mut second, 2, || None, |_| ());
        }
        begun.elapsed().as_secs_f32() / f32::from(SECONDS) * 100.0
    };
    (0..5).map(play).fold(f32::INFINITY, f32::min)
}

fn strength(sound: &[f32]) -> f32 {
    (sound.iter().map(|x| x * x).sum::<f32>() / sound.len() as f32).sqrt()
}

fn write(folder: &Path, name: &str, sound: &[f32]) -> Result<(), hound::Error> {
    let name = name.to_lowercase().replace(' ', "-");
    let mut wav = hound::WavWriter::create(folder.join(format!("{name}.wav")), WAV)?;
    for x in sound {
        #[allow(clippy::cast_possible_truncation, reason = "it is within 16 bits")]
        wav.write_sample((x.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16)?;
    }
    wav.finalize()
}

fn main() -> Result<(), hound::Error> {
    let folder = std::env::args().nth(1);
    let folder = folder.as_deref().map(Path::new);
    if let Some(folder) = folder {
        std::fs::create_dir_all(folder)?;
    }
    for (name, song) in [("pad", pad()), ("drums", drums()), ("lead", lead())] {
        let dry = render_sides(&Arc::new(song.clone()), RATE, TIMES);
        let plain = cost(&Arc::new(song.clone()));
        if let Some(folder) = folder {
            write(folder, &format!("{name} 00 dry"), &dry)?;
        }
        println!("{name}");
        for (at, ready) in (0_u8..).zip(&READY) {
            let song = Arc::new(through(song.clone(), at));
            let sound = render_sides(&song, RATE, TIMES);
            let core = cost(&song) - plain;
            // Without what rings on after the song.
            let same = sound.get(..dry.len()).unwrap_or(&sound);
            let louder = 20.0 * (strength(same) / strength(&dry)).log10();
            println!("  {:20} {louder:+5.1} dB {core:5.2}%", ready.name);
            if let Some(folder) = folder {
                write(
                    folder,
                    &format!("{name} {:02} {}", at + 1, ready.name),
                    &sound,
                )?;
            }
        }
    }
    Ok(())
}
