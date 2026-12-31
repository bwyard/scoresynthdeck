use super::{ABOUT, FORMAT, FrontPage, Kind, MIMETYPE, NOTES, Sound, TYPE, needed};
use crate::disk::{OldFile, Place};
use crate::recordings::sound_in;
use crate::samples::number;
use crate::saved::{MOST_NOTES, Result, TOO_NEW, parts_of};
use crate::songs::{playable, with_takes};
use crate::sound_file;
use deck_core::{MOST_FRAMES_IN_A_SONG, Sample, Song, Wave};
use std::cell::Cell;
use std::collections::BTreeMap;
use std::fmt;
use std::io::{BufReader, Error, Read, Seek, SeekFrom};
use std::rc::Rc;
use std::sync::Arc;
use zip::ZipArchive;
use zip::result::ZipError;

/// More needs another kind of zip, and does not fit on every card.
const MOST_BYTES: u64 = 2 << 30;
const MOST_PIECES: usize = 2_000;
/// The list at the end of the file, for many more pieces than that.
const MOST_LIST: u64 = 4 << 20;
const MOST_ABOUT: u64 = 1 << 20;

const DAMAGED: &str = "it is damaged";
const GONE: &str = "it is not in the file";
const NO_ROOM: &str = "there is no room for it in the memory";

/// The zip crate reads the whole list before anybody can ask how long it is.
struct Measured<'a> {
    file: BufReader<Box<dyn OldFile + 'a>>,
    left: Rc<Cell<u64>>,
}

impl Read for Measured<'_> {
    fn read(&mut self, into: &mut [u8]) -> std::io::Result<usize> {
        let most = usize::try_from(self.left.get()).unwrap_or(usize::MAX);
        if most == 0 && !into.is_empty() {
            return Err(Error::other(DAMAGED));
        }
        let most = most.min(into.len());
        let read = self.file.read(into.get_mut(..most).unwrap_or_default())?;
        self.left.set(self.left.get() - read as u64);
        Ok(read)
    }
}

impl Seek for Measured<'_> {
    fn seek(&mut self, to: SeekFrom) -> std::io::Result<u64> {
        self.file.seek(to)
    }
}

/// A sound of a song that could not be read, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Silent {
    pub sound: Sound,
    pub name: Option<String>,
    pub why: String,
}

#[derive(Clone, Debug)]
pub struct Opened {
    pub name: String,
    pub song: Song,
    pub silent: Vec<Silent>,
}

/// A song file from anybody. Nothing in it is ever written to the disk under a name that it gives.
pub struct SongFile<'a>(ZipArchive<Measured<'a>>);

impl fmt::Debug for SongFile<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SongFile")
            .field("pieces", &self.0.len())
            .finish_non_exhaustive()
    }
}

fn why(error: ZipError) -> Box<dyn std::error::Error> {
    match error {
        ZipError::Io(error) if error.raw_os_error().is_some() => error.into(),
        _ => DAMAGED.into(),
    }
}

pub(super) fn check_size(bytes: u64, pieces: usize) -> Result<()> {
    if bytes > MOST_BYTES {
        return Err(format!("it is larger than {} GB", MOST_BYTES >> 30).into());
    }
    if pieces > MOST_PIECES {
        return Err(format!("it has more than {MOST_PIECES} files in it").into());
    }
    Ok(())
}

impl<'a> SongFile<'a> {
    pub fn open(place: impl Into<Place<'a>>, file: &str) -> Result<Self> {
        let place = place.into();
        let bytes = place.bytes(file)?;
        check_size(bytes, 0)?;
        let left = Rc::new(Cell::new(MOST_LIST));
        let mut zip = ZipArchive::new(Measured {
            file: BufReader::new(place.open(file)?),
            left: Rc::clone(&left),
        })
        .map_err(why)?;
        check_size(bytes, zip.len())?;
        left.set(u64::MAX);
        // Also finds two pieces with one name and pieces that lie on each other.
        zip.validate_header_consistency().map_err(why)?;
        let mut file = Self(zip);
        let kind = file.piece(TYPE, MIMETYPE.len() as u64).ok().flatten();
        if kind.as_deref() != Some(MIMETYPE.as_bytes()) {
            return Err("it is not a song file".into());
        }
        Ok(file)
    }

    /// One of the files inside, if it is there, but not one that is larger than this.
    pub(super) fn piece(&mut self, path: &str, most: u64) -> Result<Option<Vec<u8>>> {
        let piece = match self.0.by_name(path) {
            Err(ZipError::FileNotFound) => return Ok(None),
            piece => piece.map_err(why)?,
        };
        let mut bytes = Vec::new();
        piece
            .take(most + 1)
            .read_to_end(&mut bytes)
            .map_err(|error| why(error.into()))?;
        if bytes.len() as u64 > most {
            return Err("it is too large".into());
        }
        Ok(Some(bytes))
    }

    fn path_of(&self, sound: Sound) -> Option<String> {
        let is_there = |path: &String| self.0.index_for_name(path).is_some();
        sound.paths().into_iter().find(is_there)
    }

    pub fn has(&self, sound: Sound) -> bool {
        self.path_of(sound).is_some()
    }

    fn bytes_of(&self, sound: Sound) -> Option<u64> {
        let at = self.0.index_for_name(&self.path_of(sound)?)?;
        Some(self.0.by_index_data(at).ok()?.size())
    }

    /// The file of one sound, byte for byte as it was put in.
    pub fn sound(&mut self, sound: Sound) -> Result<Vec<u8>> {
        let path = self.path_of(sound).ok_or(GONE)?;
        let file = self.piece(&path, sound.most())?.ok_or(GONE)?;
        match sound {
            Sound::Sample(id) if number(&file) != id => Err(DAMAGED.into()),
            _ => Ok(file),
        }
    }

    fn written_page(&mut self) -> Option<FrontPage> {
        let text = self.piece(ABOUT, MOST_ABOUT).ok().flatten()?;
        FrontPage::read(&text)
    }

    /// What is in it, without the song. Without a front page it is made again. Of a file from a newer app there is only
    /// the summary.
    pub fn front_page(&mut self) -> Result<FrontPage> {
        if let Some(page) = self.written_page() {
            return Ok(page);
        }
        let (name, song) = self.notes()?;
        let sounds = needed(&song).into_iter();
        let inside = sounds.filter_map(|sound| Some((sound, self.bytes_of(sound)?)));
        Ok(FrontPage::of(&name, &song, &inside.collect()))
    }

    /// The name and the song, without any sound.
    pub(super) fn notes(&mut self) -> Result<(String, Song)> {
        if let Some(page) = self.written_page() {
            if page.is_too_new() {
                return Err(TOO_NEW.into());
            }
            if page.summary.kind != Kind::Song {
                return Err("it is not a song".into());
            }
        }
        let text = self.piece(NOTES, MOST_NOTES)?.ok_or("it has no notes")?;
        let (head, song) = playable(parts_of(&text, FORMAT)?)?;
        Ok((head.title.unwrap_or_default(), song))
    }

    fn recording(&mut self, id: u64) -> Result<Arc<[f32]>> {
        let file = self.sound(Sound::Recording(id))?;
        Ok(sound_in(&file).ok_or(DAMAGED)?.into())
    }

    fn sample(&mut self, id: u64, room: usize) -> Result<Arc<Wave>> {
        let wave = sound_file::read(&self.sound(Sound::Sample(id))?)?;
        if wave.frames() > room {
            return Err(NO_ROOM.into());
        }
        Ok(Arc::new(wave))
    }

    /// The song with its sounds. It also opens when some of them are missing or damaged, and names those.
    pub fn song(&mut self) -> Result<Opened> {
        let (name, song) = self.notes()?;
        let mut recordings = BTreeMap::new();
        let mut samples: Vec<Sample> = Vec::new();
        let mut silent = Vec::new();
        let mut room = MOST_FRAMES_IN_A_SONG;
        for sound in needed(&song) {
            let name = sound.name_in(&song);
            let read = match sound {
                Sound::Recording(id) => self.recording(id).map(|heard| {
                    recordings.insert(id, heard);
                }),
                Sound::Sample(id) => self.sample(id, room).map(|wave| {
                    room -= wave.frames();
                    samples.push(Sample {
                        id,
                        name: name.clone().unwrap_or_default(),
                        wave,
                        is_changed: false,
                    });
                }),
            };
            if let Err(error) = read {
                let why = error.to_string();
                silent.push(Silent { sound, name, why });
            }
        }
        Ok(Opened {
            name,
            song: with_takes(song, &recordings).with_samples(&samples),
            silent,
        })
    }
}
