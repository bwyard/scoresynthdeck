//! Makes a few recordings with the deck itself, and plays them as samples: `cargo run --release --example samples -- <folder>`.
#![allow(
    clippy::disallowed_macros,
    reason = "it tells on the screen what it made"
)]

use deck_core::{
    Alone, BLOCK, Cut, Deck, END, Event, KEYS, Order, Part, Play, SAMPLE, START, Sample, Song,
    Wave, first_parts, hits,
};
use std::error::Error;
use std::path::{Path, PathBuf};
use std::sync::Arc;

const RATE: u32 = 48_000;
const ROOT: u8 = 60;
const WAV: hound::WavSpec = hound::WavSpec {
    channels: 1,
    sample_rate: RATE,
    bits_per_sample: 24,
    sample_format: hound::SampleFormat::Int,
};
const LOUDEST: f32 = 8_388_607.0;
/// The pads of a new song with a kick, a snare and a hi-hat.
const DRUMS: [u8; 3] = [1, 3, 5];

/// What is done, and at which second.
type Moment = (f32, Order);

fn key(from: f32, to: f32, note: u8) -> [Moment; 2] {
    let part = KEYS;
    let on = Event::NoteOn {
        part,
        note,
        velocity: 0.8,
    };
    [
        (from, Order::Play(on)),
        (to, Order::Play(Event::NoteOff { part, note })),
    ]
}

fn hit(at: f32, part: u8) -> [Moment; 2] {
    let strong = Order::Hit {
        part,
        velocity: 0.8,
    };
    let let_go = Order::Hit {
        part,
        velocity: 0.0,
    };
    [(at, strong), (at + 0.05, let_go)]
}

fn played(song: Song, mut moments: Vec<Moment>, seconds: f32) -> Vec<f32> {
    moments.sort_by(|(a, _), (b, _)| a.total_cmp(b));
    let mut moments = moments.into_iter().peekable();
    let mut deck = Deck::new(RATE, Arc::new(song), Alone::default());
    let mut now = 0.0;
    let mut sound = Vec::new();
    while now < seconds {
        let mut block = [0.0; BLOCK];
        deck.fill(
            &mut block,
            1,
            || {
                moments
                    .next_if(|(at, _)| *at <= now)
                    .map(|(_, order)| order)
            },
            |_| (),
        );
        sound.extend(block);
        now += BLOCK as f32 / RATE as f32;
    }
    sound
}

fn sampler(play: Play, knobs: [f32; 4]) -> Part {
    let [keys, ..] = first_parts();
    Part {
        sound: SAMPLE,
        note: ROOT,
        knobs,
        volume: 0.8,
        sample: Some(Cut {
            id: 1,
            root: ROOT,
            fine: 0.0,
            play,
            backwards: false,
            piece: 0,
        }),
        ..keys
    }
}

fn with(wave: &Arc<Wave>, parts: impl IntoIterator<Item = (u8, Part)>) -> Song {
    let sample = Sample {
        id: 1,
        name: "Recording".into(),
        wave: Arc::clone(wave),
        is_changed: false,
    };
    let mut song = Song {
        samples: vec![sample],
        ..Song::default()
    };
    for (at, part) in parts {
        if let Some(place) = song.parts.get_mut(usize::from(at)) {
            *place = part;
        }
    }
    song
}

fn write(folder: &Path, name: &str, sound: &[f32]) -> Result<(), hound::Error> {
    let mut wav = hound::WavWriter::create(folder.join(name), WAV)?;
    for x in sound {
        #[allow(clippy::cast_possible_truncation, reason = "it is within 24 bits")]
        wav.write_sample((x.clamp(-1.0, 1.0) * LOUDEST) as i32)?;
    }
    println!("{name}: {:.1} s", sound.len() as f32 / RATE as f32);
    wav.finalize()
}

/// Two bars of drums, as somebody would record them.
fn beat() -> Vec<f32> {
    let [kick, snare, hat] = DRUMS;
    let eighth = 0.25;
    let rows: [(u8, &[u8]); 3] = [
        (kick, &[0, 3, 5, 8, 11]),
        (snare, &[2, 6, 10, 14, 15]),
        (hat, &[1, 4, 7, 9, 12, 13]),
    ];
    let moments = rows
        .iter()
        .flat_map(|(pad, steps)| steps.iter().map(|step| (*pad, *step)))
        .flat_map(|(pad, step)| hit(f32::from(step) * eighth, pad))
        .collect();
    played(Song::default(), moments, 16.0 * eighth)
}

fn main() -> Result<(), Box<dyn Error>> {
    let folder = PathBuf::from(std::env::args().nth(1).ok_or("Name a folder")?);
    std::fs::create_dir_all(&folder)?;

    let tone = played(Song::default(), key(0.0, 1.0, ROOT).into(), 1.5);
    write(&folder, "1 a recording of one note.wav", &tone)?;
    let tone = Arc::new(Wave::new(RATE, tone));
    let melody = [48, 55, 60, 64, 67, 72, 76, 84];
    let moments = (0_u8..)
        .zip(melody)
        .flat_map(|(at, note)| key(f32::from(at) * 0.5, f32::from(at) * 0.5 + 0.45, note))
        .collect();
    let keys = sampler(Play::Held, [0.0, 1.0, 0.0, 0.2]);
    write(
        &folder,
        "2 that note over the keys.wav",
        &played(with(&tone, [(KEYS, keys)]), moments, 4.5),
    )?;
    let round = sampler(Play::Round, [0.1, 0.5, 0.2, 0.3]);
    let chord = [48, 55, 64]
        .into_iter()
        .flat_map(|note| key(0.0, 5.0, note))
        .collect();
    write(
        &folder,
        "3 it goes round while a chord is held.wav",
        &played(with(&tone, [(KEYS, round)]), chord, 6.0),
    )?;

    let beat = beat();
    write(&folder, "4 a recording of drums.wav", &beat)?;
    let wave = Wave::new(RATE, beat);
    let starts = hits(&wave, (0.0, 1.0), 0.5);
    println!("It has 16 hits, and {} were found", starts.len());
    let wave = Arc::new(wave);
    let ends = starts.iter().skip(1).copied().chain([1.0]);
    let all_pads = u16::MAX;
    let pads = (1..=16)
        .zip(starts.iter().copied().zip(ends))
        .map(|(pad, (from, to))| {
            let mut part = sampler(Play::Once, [0.0; 4]);
            part.stops = all_pads;
            for (knob, value) in [(START, from), (END, to)] {
                if let Some(place) = part.knobs.get_mut(knob) {
                    *place = value;
                }
            }
            (pad, part)
        });
    let order = [1, 3, 3, 6, 1, 1, 7, 12, 1, 4, 3, 6, 9, 15, 16, 16];
    let moments = (0_u8..)
        .zip(order)
        .flat_map(|(at, pad)| hit(f32::from(at) * 0.2, pad))
        .collect();
    write(
        &folder,
        "5 its pieces in another order and faster.wav",
        &played(with(&wave, pads), moments, 3.6),
    )?;
    let mut backwards = sampler(Play::Once, [0.0, 1.0, 0.0, 0.2]);
    if let Some(cut) = &mut backwards.sample {
        cut.backwards = true;
    }
    write(
        &folder,
        "6 the drums backwards.wav",
        &played(with(&wave, [(1, backwards)]), hit(0.0, 1).into(), 4.2),
    )?;
    Ok(())
}
