//! Songs that have to sound as they did. A sample of every 2 ms is kept in a file, so another note, moment,
//! loudness, sound or effect shows.
//!
//! The same song gives exactly the same sound every time on one computer. Between computers the last digits
//! differ, because each has its own sine and power of, so the files allow for a little.
//!
//! When a song has to sound different from now on: `KNOWN_SOUNDS=write cargo test --release --test known`, and
//! listen to what changed before it is kept.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::cast_precision_loss
)]
#![allow(
    clippy::disallowed_methods,
    clippy::disallowed_macros,
    reason = "a test may write and use files. Only the sound thread may not"
)]

use deck_core::{
    Alone, Arrange, BEAT, Change, Deck, EffectDial, Layer, Movement, Note, Order, Output, Point,
    STEP, Shape, Song, SoundGroup, Source, Speakers, Take, render_sides,
};
use std::path::PathBuf;
use std::sync::Arc;

const RATE: u32 = 48_000;
const SECOND: usize = RATE as usize;
/// Left and right.
const SIDES: usize = 2;
/// Not a whole number of milliseconds, so that it does not always meet a wave at the same place.
const EVERY: usize = 97;
/// How far a sample may be from what is in the file. Windows and Linux differ by less than its last digit.
const NEAR: f32 = 0.000_5;

// All of these are without noise, which is different every time.
const FM_KEYS: u8 = 1;
const CLASSIC: u8 = 4;
const STRINGS: u8 = 7;
const ORGAN: u8 = 9;
const SUPERSAW: u8 = 24;
const HOUSE_PIANO: u8 = 30;
const MACHINE_KICK: u8 = 34;
const COWBELL: u8 = 39;
const ROUND_TOM: u8 = 44;

/// The usual song with these sounds in the first parts.
fn with_sounds(sounds: &[u8]) -> Song {
    let song = Song::default();
    let parts = (song.parts.iter().enumerate())
        .map(|(at, part)| deck_core::Part {
            sound: sounds.get(at).copied().unwrap_or(part.sound),
            ..*part
        })
        .collect();
    Song { parts, ..song }
}

fn after(song: Song, changes: impl IntoIterator<Item = Change>) -> Song {
    changes.into_iter().fold(song, Song::changed)
}

fn step(part: u8, step: u8, note: u8) -> Change {
    let note = Some(note);
    Change::Step { part, step, note }
}

fn effect(dial: EffectDial, value: f32) -> Change {
    Change::Effect { dial, value }
}

fn layer(song: &Song, part: u8, notes: &[(i64, i64, u8)]) -> Layer {
    let note = |&(at, length, note): &(i64, i64, u8)| Note {
        at: at * STEP,
        length: length * STEP,
        part,
        note,
        velocity: 0.7,
        voice: song.parts[usize::from(part)],
    };
    Layer {
        notes: notes.iter().map(note).collect(),
        ..Layer::default()
    }
}

/// A beat with echo and a room.
fn beat() -> Song {
    let kick = [0, 6, 8].map(|at| step(1, at, 36));
    let tom = [4, 12, 13].map(|at| step(2, at, 48));
    let bell = (0..16).step_by(2).map(|at| step(3, at, 72));
    let sounds = with_sounds(&[ORGAN, MACHINE_KICK, ROUND_TOM, COWBELL]);
    let effects = [
        effect(EffectDial::Echo, 0.5),
        effect(EffectDial::Reverb, 0.4),
        Change::Tempo { tempo: 124.0 },
        Change::Bars { bars: 1 },
    ];
    after(
        sounds,
        kick.into_iter().chain(tom).chain(bell).chain(effects),
    )
}

/// Chords over a bass, with a shape and a movement of their own.
fn chords() -> Song {
    let mut song = with_sounds(&[STRINGS, SUPERSAW, FM_KEYS, HOUSE_PIANO]);
    song.parts[0].shape = Shape {
        attack: 0.6,
        cutoff: 0.6,
        ..song.parts[0].shape
    };
    song.parts[1].movement = Movement {
        amount: 0.5,
        speed: 0.6,
        ..song.parts[1].movement
    };
    let layers = [
        (
            0,
            &[(0, 8, 60), (0, 8, 64), (0, 8, 67), (8, 8, 65), (8, 8, 69)][..],
        ),
        (1, &[(0, 6, 36), (8, 6, 41)]),
        (2, &[(2, 2, 84), (6, 1, 79), (10, 2, 81)]),
        (3, &[(4, 2, 72), (12, 2, 76)]),
    ];
    let layers = layers.map(|(part, notes)| layer(&song, part, notes));
    let layers = layers.to_vec();
    Song {
        layers,
        bars: 1,
        ..song
    }
}

/// Two parts, two groups with a side each, a line for the theremin and something from the microphone.
fn song() -> Song {
    let song = with_sounds(&[CLASSIC, MACHINE_KICK]);
    let take = Take {
        id: 1,
        ticks: BEAT * 4,
        sample_rate: 8_000,
        sound: (0..16_000_u16)
            .map(|at| (f32::from(at) * 0.17).sin() * 0.3)
            .collect(),
    };
    let from_microphone = Layer {
        take: Some(take),
        ..Layer::default()
    };
    let point = |at, pitch| Point {
        at,
        pitch,
        volume: 0.6,
    };
    let song = Song {
        layers: vec![
            layer(&song, 0, &[(0, 3, 48), (4, 3, 55), (8, 6, 52)]),
            from_microphone,
        ],
        bars: 1,
        ..song
    };
    let song = song
        .drawn(&[point(0, 67.0), point(BEAT * 3, 74.0)])
        .unwrap();
    let side = |group, speakers| Output { group, speakers };
    after(
        song,
        [
            step(1, 0, 36),
            Change::Output {
                source: Source::Layer { layer: 0 },
                output: side(SoundGroup::One, Speakers::Left),
            },
            Change::Output {
                source: Source::Beat,
                output: side(SoundGroup::Two, Speakers::Right),
            },
            Change::Arrange { how: Arrange::Copy },
            step(1, 8, 40),
            Change::Tempo { tempo: 150.0 },
        ],
    )
}

fn all() -> [(&'static str, Song); 3] {
    [("beat", beat()), ("chords", chords()), ("song", song())]
}

fn heard(song: &Song) -> Vec<f32> {
    render_sides(&Arc::new(song.clone()), RATE, 1)
}

fn file(name: &str) -> PathBuf {
    let tests = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/known");
    tests.join(format!("{name}.txt"))
}

/// What is kept of it: left and right of one frame in every line.
fn kept(sound: &[f32]) -> Vec<[f32; SIDES]> {
    let (frames, _) = sound.as_chunks();
    frames.iter().step_by(EVERY).copied().collect()
}

fn written(kept: &[[f32; SIDES]]) -> String {
    let lines = kept
        .iter()
        .map(|[left, right]| format!("{left:.4} {right:.4}\n"));
    lines.collect()
}

fn read(text: &str) -> Vec<[f32; SIDES]> {
    let number = |text: &str| text.parse::<f32>().unwrap();
    let line = |line: &str| {
        let (left, right) = line.split_once(' ').unwrap();
        [number(left), number(right)]
    };
    text.lines().map(line).collect()
}

/// The first moment where they differ, and the most that they do.
fn difference(one: &[[f32; SIDES]], other: &[[f32; SIDES]]) -> (Option<usize>, f32) {
    let apart =
        |(a, b): (&[f32; SIDES], &[f32; SIDES])| (a[0] - b[0]).abs().max((a[1] - b[1]).abs());
    let all: Vec<f32> = one.iter().zip(other).map(apart).collect();
    let most = all.iter().copied().fold(0.0, f32::max);
    (all.iter().position(|x| *x > NEAR), most)
}

#[test]
fn known_songs_sound_as_they_did() {
    let is_written_anew = std::env::var_os("KNOWN_SOUNDS").is_some();
    for (name, song) in all() {
        let now = kept(&heard(&song));
        if is_written_anew {
            std::fs::create_dir_all(file(name).parent().unwrap()).unwrap();
            std::fs::write(file(name), written(&now)).unwrap();
        }
        let before = read(&std::fs::read_to_string(file(name)).unwrap());
        assert_eq!(now.len(), before.len(), "{name} is longer or shorter");
        let (first, most) = difference(&now, &before);
        let second = first.map(|at| (at * EVERY) as f32 / RATE as f32);
        if second.is_some() {
            println!(
                "What {name} is now:
{}",
                written(&now)
            );
        }
        assert!(
            second.is_none(),
            "{name} differs from {second:?} s on, by {most}"
        );
        println!("{name}: at most {most} from what is kept");
    }
}

/// The file with the sound, and what comes out of the speakers however it is asked for.
#[test]
fn a_known_song_is_the_same_every_time_to_the_last_bit() {
    for (name, song) in all() {
        let sound = heard(&song);
        assert!(sound == heard(&song), "{name} differs by itself");
        let live = |frames: usize| {
            let mut deck = Deck::new(RATE, Arc::new(song.clone()), Alone::default());
            let mut orders = [
                Order::Click(false),
                Order::Run {
                    count_in: false,
                    whole: true,
                },
            ]
            .into_iter();
            let mut sound = vec![0.0; SECOND * SIDES];
            for part in sound.chunks_mut(frames * SIDES) {
                deck.fill(part, SIDES, || orders.next(), |_| {});
            }
            sound
        };
        assert!(live(480) == live(1_024), "{name} depends on the sound card");
    }
}

/// The largest step from one sample to the next. A click is one that the sound itself never makes.
fn steepest(sound: &[f32]) -> f32 {
    let step = |frames: &[f32]| (frames[0] - frames[SIDES]).abs();
    sound.windows(SIDES + 1).map(step).fold(0.0, f32::max)
}

#[test]
fn known_songs_stay_within_their_limits() {
    // The bright bells of the chords go up and down this fast by themselves, for as long as they sound.
    let most = [0.1, 0.7, 0.2];
    for ((name, song), most) in all().into_iter().zip(most) {
        let sound = heard(&song);
        let loudest = sound.iter().fold(0.0_f32, |most, x| most.max(x.abs()));
        let power = sound.iter().map(|x| x * x).sum::<f32>() / sound.len() as f32;
        let level = 10.0 * power.log10();
        // What stays on one side of zero wears a speaker out, and nobody hears it.
        let aside = (sound.chunks(SECOND * SIDES))
            .map(|second| (second.iter().sum::<f32>() / second.len() as f32).abs())
            .fold(0.0, f32::max);
        let steepest = steepest(&sound);
        println!("{name}: loudest {loudest}, {level} dB, {aside} aside, steepest {steepest}");
        assert!((0.2..0.98).contains(&loudest), "{name}: loudest {loudest}");
        assert!((-30.0..-8.0).contains(&level), "{name}: {level} dB");
        assert!(aside < 0.01, "{name}: {aside} aside");
        assert!(steepest < most, "{name}: a step of {steepest}");
        let end = &sound[sound.len() - SIDES * 48..];
        assert!(end.iter().all(|x| x.abs() < 0.01), "{name} is cut off");
    }
}
