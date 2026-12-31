use super::front_page::Inside;
use super::{
    ABOUT, FrontPage, Limits, MIMETYPE, NOTES, README, README_TEXT, SongFile, Sound, TYPE, USUAL,
    needed, notes,
};
use crate::disk::{NewFile, Place};
use crate::recordings::{by_number, file_of};
use crate::samples::number;
use crate::saved::{Result, alone};
use crate::sound_file::ending;
use deck_core::Song;
use std::collections::BTreeMap;
use std::io::{self, BufWriter, Seek, SeekFrom, Write};
use std::sync::Mutex;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

const NOT_RIGHT: &str = "the new file is not right, so the old one stays";
/// For everything together that this app does not know.
const MOST_UNKNOWN: u64 = 64 << 20;

/// A song is saved by hand and by itself, maybe at the same moment.
static WRITING: Mutex<()> = Mutex::new(());

pub(super) struct Piece {
    path: String,
    bytes: u64,
    number: u64,
    /// It came from the old file without being unpacked, and is compared in the same way.
    is_raw: bool,
}

/// A `ZipWriter` goes on after a failure, and would write the end of a zip after half a file.
struct UntilItFails<'a>(Option<&'a mut dyn NewFile>);

impl UntilItFails<'_> {
    fn try_to<T>(&mut self, act: impl FnOnce(&mut dyn NewFile) -> io::Result<T>) -> io::Result<T> {
        let file = self.0.as_deref_mut();
        let done = act(file.ok_or_else(|| io::Error::other("it failed before"))?);
        let goes_on = |why: &io::Error| why.kind() == io::ErrorKind::Interrupted;
        if done.as_ref().is_err_and(|why| !goes_on(why)) {
            self.0 = None;
        }
        done
    }
}

impl Write for UntilItFails<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.try_to(|file| file.write(bytes))
    }

    fn flush(&mut self) -> io::Result<()> {
        self.try_to(|file| file.flush())
    }
}

impl Seek for UntilItFails<'_> {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        self.try_to(|file| file.seek(to))
    }
}

struct Packer<'a> {
    zip: ZipWriter<BufWriter<UntilItFails<'a>>>,
    pieces: Vec<Piece>,
    limits: Limits,
}

impl Packer<'_> {
    fn note(&mut self, path: String, (bytes, number): (u64, u64), is_raw: bool) -> Result<()> {
        self.pieces.push(Piece {
            path,
            bytes,
            number,
            is_raw,
        });
        let all = self.pieces.iter().map(|piece| piece.bytes).sum();
        self.limits.check(all, self.pieces.len())
    }

    fn last_bytes(&self) -> u64 {
        self.pieces.last().map_or(0, |piece| piece.bytes)
    }

    fn add(&mut self, path: String, how: CompressionMethod, file: &[u8]) -> Result<()> {
        self.note(path.clone(), (file.len() as u64, number(file)), false)?;
        let options = SimpleFileOptions::default().compression_method(how);
        self.zip.start_file(path, options)?;
        Ok(self.zip.write_all(file)?)
    }

    fn copy(&mut self, old: &mut SongFile, from: &str, to: String, most: u64) -> Result<()> {
        self.note(to.clone(), old.raw_number(from, most)?, true)?;
        Ok(self.zip.raw_copy_file_rename(old.raw(from)?, to)?)
    }
}

/// Writes a new song with all its sounds into one file, and never over another one. `sound` gives the file of a
/// sample as it came in, and that of a recording when the song has it without its sound. A sound that nobody has does not
/// stop it: the front page names what is missing.
pub fn write_new<'a>(
    place: impl Into<Place<'a>>,
    file: &str,
    name: &str,
    song: &Song,
    mut sound: impl FnMut(Sound) -> Option<Vec<u8>>,
) -> Result<FrontPage> {
    let _alone = alone(&WRITING);
    let place = place.into();
    if place.has(file)? {
        return Err("there is a song with that name already".into());
    }
    save(place, file, (name, song), None, &mut sound, USUAL)
}

/// The same for a song that has a file already, which the new one takes the place of. What only the old one has comes
/// along: sounds that nobody else has, also damaged ones, and what this app does not know.
pub fn write_over<'a>(
    place: impl Into<Place<'a>>,
    file: &str,
    name: &str,
    song: &Song,
    mut sound: impl FnMut(Sound) -> Option<Vec<u8>>,
) -> Result<FrontPage> {
    let _alone = alone(&WRITING);
    let place = place.into();
    let old = place
        .has(file)?
        .then(|| old_file(place, file))
        .transpose()?;
    save(place, file, (name, song), old, &mut sound, USUAL)
}

/// What is left of a file that was being written. When the song has a whole one it goes, and when it is whole itself it
/// becomes a song. Otherwise it stays.
pub(crate) fn tidy_one(
    place: Place,
    new: &str,
    free: impl FnOnce() -> Result<String>,
) -> Result<()> {
    let _alone = alone(&WRITING);
    let is_whole = |file: &str| SongFile::open(place, file).is_ok_and(|mut it| it.is_whole());
    let file = new.strip_suffix(".new").unwrap_or(new);
    if !place.has(new)? {
        return Ok(());
    }
    if is_whole(file) {
        place.remove(new)?;
    } else if is_whole(new) {
        let to = if place.has(file)? {
            free()?
        } else {
            file.to_owned()
        };
        place.rename(new, &to)?;
    }
    Ok(())
}

fn old_file<'a>(place: Place<'a>, file: &str) -> Result<SongFile<'a>> {
    let old = SongFile::open(place, file).and_then(|mut old| {
        old.check_replaceable()?;
        Ok(old)
    });
    old.map_err(|why| format!("the file that is there stays: {why}").into())
}

/// A name that leads nowhere else when another program unpacks the file.
fn is_safe(name: &str) -> bool {
    !name.contains(['\\', ':']) && name.split('/').all(|step| !["", ".", ".."].contains(&step))
}

pub(super) fn save(
    place: Place,
    file: &str,
    (name, song): (&str, &Song),
    old: Option<SongFile>,
    sound: &mut dyn FnMut(Sound) -> Option<Vec<u8>>,
    limits: Limits,
) -> Result<FrontPage> {
    let song = song.clone().with_needed_samples();
    let new = format!("{file}.new");
    place.make()?;
    let written = place.write_checked(
        file,
        &new,
        |file| pack(file, (name, &song), old, sound, limits),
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
    (name, song): (&str, &Song),
    mut old: Option<SongFile>,
    sound: &mut dyn FnMut(Sound) -> Option<Vec<u8>>,
    limits: Limits,
) -> Result<(FrontPage, Vec<Piece>)> {
    use CompressionMethod::{Deflated, Stored};
    let mut packer = Packer {
        zip: ZipWriter::new(BufWriter::new(UntilItFails(Some(file)))),
        pieces: Vec::new(),
        limits,
    };
    let needed = needed(song)?;
    packer.add(TYPE.into(), Stored, MIMETYPE.as_bytes())?;
    let text = notes::write(name.to_owned(), song)?;
    packer.add(NOTES.into(), Deflated, text.as_bytes())?;
    let takes = by_number(song.takes());
    let heard = |it: Sound| match it {
        Sound::Recording(id) => takes.get(&id).filter(|take| !take.sound.is_empty()),
        Sound::Sample(_) => None,
    };
    let mut inside = BTreeMap::new();
    for it in needed {
        let is_whole = |file: &Vec<u8>| it.is_whole(file);
        let whole = (heard(it).map(|take| file_of(take)).transpose()?)
            .filter(is_whole)
            .or_else(|| sound(it).filter(is_whole))
            .or_else(|| old.as_mut()?.sound(it).ok().filter(is_whole));
        let damaged = old.as_mut().and_then(|old| Some((old.path_of(it)?, old)));
        let is_damaged = whole.is_none() && damaged.is_some();
        if let Some(file) = whole {
            packer.add(it.path(ending(&file)), Stored, &file)?;
        } else if let Some((path, old)) = damaged {
            packer.copy(old, &path, path.replace('\\', "/"), it.most())?;
        } else {
            inside.insert(it, None);
            continue;
        }
        let bytes = packer.last_bytes();
        inside.insert(it, Some(Inside { bytes, is_damaged }));
    }
    if let Some(old) = &mut old {
        let mut room = MOST_UNKNOWN;
        for path in old.unknown().into_iter().filter(|path| is_safe(path)) {
            packer.copy(old, &path, path.clone(), room)?;
            room -= packer.last_bytes();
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
        let read = if piece.is_raw {
            file.raw_number(&piece.path, piece.bytes)?
        } else {
            let read = file.piece(&piece.path, piece.bytes)?.ok_or(NOT_RIGHT)?;
            (read.len() as u64, number(&read))
        };
        if read != (piece.bytes, piece.number) {
            return Err(NOT_RIGHT.into());
        }
    }
    let song = file.notes()?.song;
    let missing = needed(&song)?.into_iter().filter(|sound| !file.has(*sound));
    if !missing.eq(page.missing.iter().map(|it| it.sound)) {
        return Err(NOT_RIGHT.into());
    }
    Ok(())
}
