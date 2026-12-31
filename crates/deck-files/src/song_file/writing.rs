use super::{
    ABOUT, FORMAT, FrontPage, MIMETYPE, NOTES, README, README_TEXT, SongFile, Sound, TYPE, needed,
};
use crate::disk::{NewFile, Place};
use crate::recordings::{by_number, file_of};
use crate::samples::number;
use crate::saved::{Head, Result, alone};
use crate::songs::text_of;
use crate::sound_file::ending;
use deck_core::Song;
use std::collections::BTreeMap;
use std::io::{BufWriter, Write};
use std::sync::Mutex;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

const NOT_RIGHT: &str = "the new file is not right, so the old one stays";

/// A song is saved by hand and by itself, maybe at the same moment.
static WRITING: Mutex<()> = Mutex::new(());

pub(super) struct Piece {
    path: String,
    bytes: u64,
    number: u64,
}

struct Packer<'a> {
    zip: ZipWriter<BufWriter<&'a mut dyn NewFile>>,
    pieces: Vec<Piece>,
}

impl Packer<'_> {
    fn add(&mut self, path: String, how: CompressionMethod, file: &[u8]) -> Result<()> {
        let options = SimpleFileOptions::default().compression_method(how);
        self.zip.start_file(&path, options)?;
        self.zip.write_all(file)?;
        self.pieces.push(Piece {
            path,
            bytes: file.len() as u64,
            number: number(file),
        });
        Ok(())
    }
}

/// Writes a song with all its sounds into one file. `sample` gives the file of a sample as it came in, by its number.
/// A sound that nobody has does not stop it: the front page names what is missing.
pub fn write<'a>(
    place: impl Into<Place<'a>>,
    file: &str,
    name: &str,
    song: &Song,
    mut sample: impl FnMut(u64) -> Option<Vec<u8>>,
) -> Result<FrontPage> {
    let _alone = alone(&WRITING);
    let place = place.into();
    let song = song.clone().with_needed_samples();
    let new = format!("{file}.new");
    place.make()?;
    let written = place.write_checked(
        file,
        &new,
        |file| pack(file, name, &song, &mut sample),
        |(page, pieces)| check(SongFile::open(place, &new)?, page, pieces),
    );
    if written.is_err() {
        // Half a song could fill the last of the disk.
        let _ = place.remove(&new);
    }
    Ok(written?.0)
}

pub(super) fn pack(
    file: &mut dyn NewFile,
    name: &str,
    song: &Song,
    sample: &mut dyn FnMut(u64) -> Option<Vec<u8>>,
) -> Result<(FrontPage, Vec<Piece>)> {
    use CompressionMethod::{Deflated, Stored};
    let mut packer = Packer {
        zip: ZipWriter::new(BufWriter::new(file)),
        pieces: Vec::new(),
    };
    let head = Head {
        format: FORMAT,
        title: Some(name.to_owned()),
        ..Head::default()
    };
    packer.add(TYPE.into(), Stored, MIMETYPE.as_bytes())?;
    packer.add(NOTES.into(), Deflated, text_of(head, song)?.as_bytes())?;
    let takes = by_number(song.takes());
    let mut inside = BTreeMap::new();
    for sound in needed(song) {
        let file = match sound {
            Sound::Recording(id) => takes
                .get(&id)
                .filter(|take| !take.sound.is_empty())
                .map(|take| file_of(take))
                .transpose()?,
            Sound::Sample(id) => sample(id).filter(|file| number(file) == id),
        };
        if let Some(file) = file.filter(|file| file.len() as u64 <= sound.most()) {
            packer.add(sound.path(ending(&file)), Stored, &file)?;
            inside.insert(sound, file.len() as u64);
        }
    }
    // Only now it is known what is missing.
    let page = FrontPage::of(name, song, &inside);
    packer.add(ABOUT.into(), Stored, &serde_json::to_vec_pretty(&page)?)?;
    packer.add(README.into(), Stored, README_TEXT.as_bytes())?;
    packer.zip.finish()?.flush()?;
    Ok((page, packer.pieces))
}

/// The song in the file says itself what it needs, so a sound that got lost on the way in is found too.
pub(super) fn check(mut file: SongFile, page: &FrontPage, pieces: &[Piece]) -> Result<()> {
    for piece in pieces {
        let read = file.piece(&piece.path, piece.bytes)?.ok_or(NOT_RIGHT)?;
        if (read.len() as u64, number(&read)) != (piece.bytes, piece.number) {
            return Err(NOT_RIGHT.into());
        }
    }
    let (_, song) = file.notes()?;
    let missing = needed(&song).into_iter().filter(|sound| !file.has(*sound));
    if !missing.eq(page.missing.iter().map(|it| it.sound)) {
        return Err(NOT_RIGHT.into());
    }
    Ok(())
}
