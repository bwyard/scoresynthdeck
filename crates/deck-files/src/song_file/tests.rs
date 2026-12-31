mod formats;
mod front_page;
mod memory;
mod replacing;
mod strange;
mod writing;

use super::notes::MOST_LAYERS;
use super::writing::{check, pack, save as save_within};
use super::*;
use crate::disk::Place;
use crate::pretend::{Goes, Pretend, tone};
use crate::recordings::file_of;
use crate::samples::number;
use crate::saved::{Result, TOO_NEW};
use crate::sound_file::{self, tones};
use deck_core::{
    Arrange, Change, Cut, Extra, Layer, Note, Part, SAMPLE, Sample, Take, first_parts, render,
};
use proptest::prelude::*;
use std::collections::BTreeMap;
use std::io::{Cursor, ErrorKind, Read, Write};
use std::path::Path;
use std::sync::Arc;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

const FILE: &str = "a.synthdeck";
const DAMAGED: &str = "it is damaged";

type Files = BTreeMap<u64, Vec<u8>>;
pub(crate) type Pieces = Vec<(String, Vec<u8>)>;

fn playing(id: u64) -> Part {
    let cut = Cut {
        id,
        root: 60,
        fine: 0.0,
        play: deck_core::Play::Once,
        backwards: false,
        piece: 0,
    };
    Part {
        sound: SAMPLE,
        sample: Some(cut),
        ..first_parts()[1]
    }
}

fn layer(id: u64, take: Option<Take>, muted: bool) -> Layer {
    let note = Note {
        at: 0,
        length: 240,
        part: 1,
        note: 60,
        velocity: 0.5,
        voice: playing(id),
        extra: Extra::default(),
    };
    Layer {
        muted,
        notes: vec![note],
        take,
        ..Layer::default()
    }
}

fn take(id: u64, sound: &[f32]) -> Take {
    Take {
        id,
        ticks: 960,
        sample_rate: 44_100,
        sound: sound.into(),
    }
}

fn sampled(name: &str, file: &[u8]) -> Sample {
    Sample {
        id: number(file),
        name: name.into(),
        wave: Arc::new(sound_file::read(file).unwrap()),
        is_changed: false,
    }
}

/// One sample is only on a pad that nothing plays, one in a layer that is off and one in a part that is not open. Each
/// part has a recording of its own.
fn song_with(files: [&[u8]; 3]) -> (Song, Files) {
    let [on_pad, off, elsewhere] = files.map(number);
    let mut parts = first_parts();
    parts[1] = playing(on_pad);
    let arrange = |how| Change::Arrange { how };
    let first = Song {
        parts: parts.to_vec(),
        layers: vec![layer(elsewhere, Some(take(5, &[0.25, -0.5, 1.5])), false)],
        ..Song::default()
    };
    let mut song = first.changed(arrange(Arrange::Copy));
    song.layers = vec![layer(off, Some(take(6, &[0.1, -0.7])), true)];
    song.samples = ["Pad", "Off", "Elsewhere"]
        .iter()
        .zip(files)
        .map(|(name, file)| sampled(name, file))
        .collect();
    let files = files.map(|file| (number(file), file.to_vec()));
    (song, files.into())
}

fn full() -> (Song, Files) {
    song_with([&tone(300, 0.05), tones::MP3, tones::FLAC])
}

fn small() -> (Song, Files) {
    song_with([&tone(100, 0.05), &tone(90, 0.03), &tone(80, 0.02)])
}

fn on(disk: &Pretend) -> Place<'_> {
    Place::on(disk, Path::new("songs"))
}

fn from(files: &Files) -> impl FnMut(Sound) -> Option<Vec<u8>> {
    |sound| match sound {
        Sound::Recording(_) => None,
        Sound::Sample(id) => files.get(&id).cloned(),
    }
}

fn save(disk: &Pretend, name: &str, (song, files): &(Song, Files)) -> Result<FrontPage> {
    write_over(on(disk), FILE, name, song, from(files))
}

fn bytes_with(name: &str, song: &(Song, Files)) -> Vec<u8> {
    let disk = Pretend::empty();
    let page = save(&disk, name, song).unwrap();
    assert_eq!(page.missing, []);
    on(&disk).read(FILE).unwrap()
}

fn disk_with(bytes: &[u8]) -> Pretend {
    let disk = Pretend::empty();
    let done: std::io::Result<()> = on(&disk).write(FILE, "new", |file| file.write_all(bytes));
    done.unwrap();
    disk
}

fn try_open(bytes: &[u8]) -> std::result::Result<Opened, String> {
    let disk = disk_with(bytes);
    let mut file = SongFile::open(on(&disk), FILE).map_err(|error| error.to_string())?;
    file.song().map_err(|error| error.to_string())
}

fn page_of(bytes: &[u8]) -> Result<FrontPage> {
    let disk = disk_with(bytes);
    SongFile::open(on(&disk), FILE)?.front_page()
}

pub(crate) fn unpacked(bytes: &[u8]) -> Pieces {
    let mut zip = ZipArchive::new(Cursor::new(bytes)).unwrap();
    (0..zip.len())
        .map(|at| {
            let mut piece = zip.by_index(at).unwrap();
            let mut inside = Vec::new();
            piece.read_to_end(&mut inside).unwrap();
            (piece.name().unwrap().into_owned(), inside)
        })
        .collect()
}

pub(crate) fn packed(pieces: &[(String, Vec<u8>)]) -> Vec<u8> {
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for (path, inside) in pieces {
        zip.start_file(path, options).unwrap();
        zip.write_all(inside).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn with_piece(bytes: &[u8], path: &str, inside: Option<&[u8]>) -> Vec<u8> {
    let mut pieces = unpacked(bytes);
    pieces.retain(|(name, _)| name != path);
    pieces.extend(inside.map(|inside| (path.to_owned(), inside.to_vec())));
    packed(&pieces)
}

fn replaced(bytes: &[u8], from: &[u8], to: &[u8]) -> Vec<u8> {
    let mut bytes = bytes.to_vec();
    let places: Vec<usize> = (0..bytes.len())
        .filter(|at| bytes[*at..].starts_with(from))
        .collect();
    assert_ne!(places, Vec::<usize>::new());
    for at in places {
        bytes[at..at + to.len()].copy_from_slice(to);
    }
    bytes
}

fn waves(song: &Song) -> Vec<(u64, Arc<deck_core::Wave>)> {
    let samples = song.samples.iter();
    samples.map(|it| (it.id, Arc::clone(&it.wave))).collect()
}

fn heard(song: &Song) -> Vec<Vec<f32>> {
    song.takes().map(|take| take.sound.to_vec()).collect()
}

fn opened(disk: &Pretend) -> Opened {
    SongFile::open(on(disk), FILE).unwrap().song().unwrap()
}
