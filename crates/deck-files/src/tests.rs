//! Songs on the disk, in every form they ever had.

mod export;
mod one_file;
mod recordings;
mod saving;
mod versions;

use crate::notes::FORMAT;
use crate::older::save_as_before as save;
use crate::recordings::{MOST_SOUND, silent, write_takes};
use crate::saved::{MOST_NOTES, notes_file};
use crate::wav::WAV;
use crate::*;
use deck_core::{
    Alone, Arpeggio, Arrange, Change, Chord, Deck, Easy, EffectDial, Effects, Ending, EndingKind,
    Event, Extra, Layer, Levels, Mix, MixDial, MixerDial, Movement, Note, NoteChange, Order,
    Output, OwnName, Pace, Part, RigChange, SOUNDS, STEP, Scale, SectionName, Sent, Shape,
    ShapeDial, Solo, Song, SoundGroup, Source, Speakers, Strip, StripDial, Strum, SweepDial, Take,
    Through, When, changed, first_parts, render,
};
use std::error::Error;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

fn beat() -> Song {
    Song::default().changed(Change::Step {
        part: 1,
        step: 0,
        note: Some(33),
    })
}

const LEFT: Output = Output {
    group: SoundGroup::One,
    speakers: Speakers::Left,
};

fn sung() -> Song {
    let take = Take {
        id: 5,
        ticks: 100,
        sample_rate: 44_100,
        sound: vec![0.25, -0.5].into(),
    };
    let layer = Layer {
        take: Some(take),
        ..Layer::default()
    };
    Song {
        layers: vec![layer],
        ..Song::default()
    }
}

/// The song that was being made, and where it is saved.
fn last(place: &Path) -> Result<(Song, Option<String>)> {
    let last = kept(place)?;
    Ok((last.opened.song, last.saved_as))
}

fn heard(song: &Song) -> Vec<f32> {
    song.takes().flat_map(|take| take.sound.to_vec()).collect()
}

fn takes_in(folder: &Path) -> Result<usize> {
    let names = std::fs::read_dir(folder)?
        .flatten()
        .map(|entry| entry.file_name());
    Ok(names
        .filter(|name| name.to_string_lossy().starts_with("microphone-"))
        .count())
}

/// A song as the first version wrote it, before shapes, movement, effects, help and lines.
fn oldest() -> serde_json::Value {
    let part = serde_json::json!({
        "sound": 3, "knobs": [0.1, 0.2, 0.3, 0.4], "note": 40, "volume": 0.6
    });
    let mut steps = vec![vec![None; 16]; 17];
    steps[2][5] = Some(40);
    serde_json::json!({
        "tempo": 125.0,
        "bars": 4,
        "parts": vec![part.clone(); 17],
        "steps": steps,
        "layers": [{
            "muted": true,
            "notes": [{
                "at": 480, "length": 100, "part": 1, "note": 40, "velocity": 0.5, "voice": part
            }]
        }]
    })
}

fn shaped(shape: Shape) -> Song {
    let mut song = beat();
    song.parts[1].shape = shape;
    let note = Note {
        at: 0,
        length: 100,
        part: 1,
        note: 33,
        velocity: 0.5,
        voice: song.parts[1],
        extra: Extra::default(),
    };
    Song {
        layers: vec![Layer {
            notes: vec![note],
            ..Layer::default()
        }],
        ..song
    }
}

fn number_of(sound: &str) -> Result<u8> {
    let at = deck_core::SOUNDS.iter().position(|one| one.name == sound);
    Ok(u8::try_from(at.ok_or("no such sound")?)?)
}
