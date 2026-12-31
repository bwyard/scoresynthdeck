use super::front_page::{Inside, readable, sample_names};
use super::notes::{self, Notes, head_of};
use super::{
    ABOUT, FORMAT, FrontPage, Kind, Limits, MIMETYPE, NOTES, README, Sound, TYPE, USUAL, needed,
};
use crate::disk::{OldFile, Place};
use crate::recordings::{by_number, sound_in};
use crate::samples::number;
use crate::saved::{MOST_NOTES, Result, TOO_NEW};
use crate::songs::with_takes;
use crate::sound_file;
use deck_core::{MOST_FRAMES, Sample, Song, Wave};
use std::collections::BTreeMap;
use std::fmt;
use std::io::{BufReader, Error, Read, Seek, SeekFrom};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use zip::ZipArchive;
use zip::read::{ZipFile, ZipFileEntry};
use zip::result::ZipError;

/// The list at the end of the file, for many more pieces than that.
const MOST_LIST: u64 = 4 << 20;
const MOST_ABOUT: u64 = 1 << 20;

const DAMAGED: &str = "it is damaged";
const TOO_LARGE: &str = "it is too large";
const GONE: &str = "it is not in the file";
pub(crate) const NO_ROOM: &str = "there is no room for it in the memory";

/// A wave has the sound at half its rate too, and at a quarter and so on.
const BYTES_OF_A_FRAME: usize = 2 * size_of::<f32>();

/// The zip crate reads the whole list before anybody can ask how long it is.
struct Measured<'a> {
    file: BufReader<Box<dyn OldFile + 'a>>,
    left: Arc<AtomicU64>,
}

impl Read for Measured<'_> {
    fn read(&mut self, into: &mut [u8]) -> std::io::Result<usize> {
        let most = usize::try_from(self.left.load(Relaxed)).unwrap_or(usize::MAX);
        if most == 0 && !into.is_empty() {
            return Err(Error::other(DAMAGED));
        }
        let most = most.min(into.len());
        let read = self.file.read(into.get_mut(..most).unwrap_or_default())?;
        self.left.fetch_sub(read as u64, Relaxed);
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
    /// There is something in the file that this app does not know. Written again, a line of the notes would be lost.
    pub has_unknown: bool,
}

/// What is left of the memory for the sounds of a song. As soon as one does not fit, there is none for the others.
struct Room(u64);

impl Room {
    fn take(&mut self, bytes: u64) -> Result<()> {
        let left = self.0.checked_sub(bytes);
        self.0 = left.unwrap_or(0);
        left.map(|_| ()).ok_or_else(|| NO_ROOM.into())
    }
}

/// A song file from anybody. Nothing in it is ever written to the disk under a name that it gives.
pub struct SongFile<'a> {
    zip: ZipArchive<Measured<'a>>,
    limits: Limits,
}

impl fmt::Debug for SongFile<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SongFile")
            .field("pieces", &self.zip.len())
            .finish_non_exhaustive()
    }
}

fn why(error: ZipError) -> Box<dyn std::error::Error> {
    match error {
        ZipError::Io(error) if error.raw_os_error().is_some() => error.into(),
        _ => DAMAGED.into(),
    }
}

impl<'a> SongFile<'a> {
    pub fn open(place: impl Into<Place<'a>>, file: &str) -> Result<Self> {
        Self::open_within(place.into(), file, USUAL)
    }

    pub(super) fn open_within(place: Place<'a>, file: &str, limits: Limits) -> Result<Self> {
        let bytes = place.bytes(file)?;
        let left = Arc::new(AtomicU64::new(MOST_LIST));
        let mut zip = ZipArchive::new(Measured {
            file: BufReader::new(place.open(file)?),
            left: Arc::clone(&left),
        })
        .map_err(why)?;
        limits.check(bytes, zip.len())?;
        left.store(u64::MAX, Relaxed);
        // Also finds two pieces with one name and pieces that lie on each other.
        zip.validate_header_consistency().map_err(why)?;
        let mut file = Self { zip, limits };
        let kind = file.piece(TYPE, MIMETYPE.len() as u64).ok().flatten();
        if kind.as_deref() != Some(MIMETYPE.as_bytes()) {
            return Err("it is not a song file".into());
        }
        Ok(file)
    }

    /// One of the files inside, if it is there, but not one that is larger than this.
    pub(super) fn piece(&mut self, path: &str, most: u64) -> Result<Option<Vec<u8>>> {
        let piece = match self.zip.by_name(path) {
            Err(ZipError::FileNotFound) => return Ok(None),
            piece => piece.map_err(why)?,
        };
        let mut bytes = Vec::new();
        piece
            .take(most + 1)
            .read_to_end(&mut bytes)
            .map_err(|error| why(error.into()))?;
        if bytes.len() as u64 > most {
            return Err(TOO_LARGE.into());
        }
        Ok(Some(bytes))
    }

    /// One of the files inside as it is in the zip, which may be damaged.
    pub(super) fn raw(&mut self, path: &str) -> Result<ZipFile<'_, impl Read>> {
        let at = self.zip.index_for_name(path).ok_or(GONE)?;
        self.zip.by_index_raw(at).map_err(why)
    }

    /// How large that is, and a number worked out from it.
    pub(super) fn raw_number(&mut self, path: &str, most: u64) -> Result<(u64, u64)> {
        let mut bytes = Vec::new();
        self.raw(path)?.take(most + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > most {
            return Err(TOO_LARGE.into());
        }
        Ok((bytes.len() as u64, number(&bytes)))
    }

    /// Whether nothing in it is cut off or damaged.
    pub(super) fn is_whole(&mut self) -> bool {
        let mut pieces = 0..self.zip.len();
        let is_read = |at| {
            let piece = self.zip.by_index(at).ok();
            piece.is_some_and(|mut it| std::io::copy(&mut it, &mut std::io::sink()).is_ok())
        };
        pieces.all(is_read) && self.notes().is_ok()
    }

    /// Files inside that no song of this app has.
    pub(super) fn unknown(&self) -> Vec<String> {
        let ours = [TYPE, ABOUT, NOTES, README];
        let pieces = (0..self.zip.len()).filter_map(|at| self.zip.by_index_data(at).ok());
        let files = pieces.filter(ZipFileEntry::is_file);
        let names = files.filter_map(|piece| Some(piece.name().ok()?.into_owned()));
        names
            .filter(|name| !ours.contains(&name.as_str()) && Sound::at(name).is_none())
            .collect()
    }

    pub(super) fn path_of(&self, sound: Sound) -> Option<String> {
        let is_there = |path: &String| self.zip.index_for_name(path).is_some();
        sound.paths().into_iter().find(is_there)
    }

    pub fn has(&self, sound: Sound) -> bool {
        self.path_of(sound).is_some()
    }

    /// What the zip says, which can be more than there is.
    fn bytes_of(&self, sound: Sound) -> Option<u64> {
        let at = self.zip.index_for_name(&self.path_of(sound)?)?;
        Some(self.zip.by_index_data(at).ok()?.size())
    }

    /// How much larger it is when it is unpacked.
    fn growth_of(&self, sound: Sound) -> Option<u64> {
        let at = self.zip.index_for_name(&self.path_of(sound)?)?;
        let piece = self.zip.by_index_data(at).ok()?;
        Some(
            piece
                .size()
                .min(sound.most())
                .saturating_sub(piece.compressed_size()),
        )
    }

    /// The first of these that would be silent, because the memory has no room for it. It reads samples only when there
    /// may be too much of them.
    pub(crate) fn first_without_room(&mut self, sounds: &[Sound]) -> Option<Sound> {
        let most = |sound: &Sound| {
            let bytes = self.bytes_of(*sound).unwrap_or(0).min(sound.most());
            // Every other kind of file can have a long sound in few bytes.
            let is_wav = self.path_of(*sound).is_some_and(|it| it.contains(".wav"));
            let frames = if is_wav { bytes } else { u64::MAX };
            match sound {
                Sound::Recording(_) => self.growth_of(*sound).unwrap_or(0),
                Sound::Sample(_) => {
                    bytes + frames.min(MOST_FRAMES as u64) * BYTES_OF_A_FRAME as u64
                }
            }
        };
        if sounds.iter().map(most).sum::<u64>() <= self.limits.memory {
            return None;
        }
        let mut room = Room(self.limits.memory);
        let mut is_out = |sound: &Sound| {
            let read = match *sound {
                Sound::Recording(_) => room.take(self.growth_of(*sound).unwrap_or(0)),
                Sound::Sample(id) => self.sample(id, &mut room).map(drop),
            };
            read.is_err_and(|why| why.to_string() == NO_ROOM)
        };
        sounds.iter().copied().find(|it| is_out(it))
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
        let Notes { title, song, .. } = self.notes()?;
        let inside = needed(&song)?.into_iter().map(|sound| {
            let is_damaged = false;
            let inside = self.bytes_of(sound);
            (sound, inside.map(|bytes| Inside { bytes, is_damaged }))
        });
        Ok(FrontPage::of(&title, &song, &inside.collect()))
    }

    fn text_of_notes(&mut self) -> Result<Vec<u8>> {
        Ok(self.piece(NOTES, MOST_NOTES)?.ok_or("it has no notes")?)
    }

    fn check_page(&mut self) -> Result<()> {
        match self.written_page() {
            Some(page) if page.is_too_new() => Err(TOO_NEW.into()),
            Some(page) if page.summary.kind != Kind::Song => Err("it is not a song".into()),
            _ => Ok(()),
        }
    }

    /// Whether this app may write another file in its place. Damaged notes are no reason against it.
    pub(crate) fn check_replaceable(&mut self) -> Result<()> {
        self.check_page()?;
        let head = self.text_of_notes().and_then(|text| head_of(&text));
        if head.is_ok_and(|head| head.format > FORMAT) {
            return Err(TOO_NEW.into());
        }
        Ok(())
    }

    /// The name and the song, without any sound.
    pub(crate) fn notes(&mut self) -> Result<Notes> {
        self.check_page()?;
        notes::read(&self.text_of_notes()?)
    }

    fn recording(&mut self, id: u64, room: &mut Room) -> Result<Arc<[f32]>> {
        let it = Sound::Recording(id);
        room.take(self.growth_of(it).unwrap_or(0))?;
        let file = self.sound(it)?;
        let sound = sound_in(&file).ok_or(DAMAGED)?;
        // One with fewer bits than the app itself writes gets larger here too.
        room.take(size_of_val(&*sound).saturating_sub(file.len()) as u64)?;
        Ok(sound.into())
    }

    fn wave(&mut self, id: u64, known: &[Sample], room: &mut Room) -> Result<Arc<Wave>> {
        let is_it = |it: &&Sample| it.id == id && !it.is_missing() && !it.is_changed;
        let known = known
            .iter()
            .find(is_it)
            .filter(|_| self.has(Sound::Sample(id)));
        let Some(Sample { wave, .. }) = known else {
            return self.sample(id, room);
        };
        room.take((wave.frames() * BYTES_OF_A_FRAME) as u64)?;
        Ok(Arc::clone(wave))
    }

    fn sample(&mut self, id: u64, room: &mut Room) -> Result<Arc<Wave>> {
        let it = Sound::Sample(id);
        // Unpacking takes memory too, also when nothing good comes out.
        room.take(self.bytes_of(it).unwrap_or(0).min(it.most()))?;
        let file = self.sound(it)?;
        let wave = sound_file::read(&file);
        // Nobody says how much was unpacked before it went wrong.
        let frames = wave.as_ref().map_or(MOST_FRAMES, Wave::frames);
        room.take((frames * BYTES_OF_A_FRAME) as u64)?;
        Ok(Arc::new(wave?))
    }

    /// What the song has without its sound gets it from here, as far as it is here.
    pub(crate) fn fill(&mut self, song: Song) -> Song {
        let mut room = Room(self.limits.memory);
        let is_wanted = |sample: &&Sample| sample.is_missing() || sample.is_changed;
        let wanted: Vec<_> = song.samples.iter().filter(is_wanted).cloned().collect();
        let samples = wanted.into_iter().filter_map(|sample| {
            Some(Sample {
                wave: self.sample(sample.id, &mut room).ok()?,
                is_changed: false,
                ..sample
            })
        });
        let samples: Vec<_> = samples.collect();
        let takes = by_number(song.takes()).into_iter();
        let takes = takes.map(|(id, take)| {
            let sound = Arc::clone(&take.sound);
            let is_silent = sound.is_empty();
            let read = is_silent.then(|| self.recording(id, &mut room).ok());
            (id, read.flatten().unwrap_or(sound))
        });
        let takes = takes.collect();
        with_takes(song, &takes).with_samples(&samples)
    }

    /// The song with its sounds. It also opens when some of them are missing or damaged, and names those.
    pub fn song(&mut self) -> Result<Opened> {
        self.song_beside(&[])
    }

    /// The same, but what another song has already is not read again.
    pub(crate) fn song_beside(&mut self, known: &[Sample]) -> Result<Opened> {
        let Notes {
            title,
            song,
            has_unknown,
        } = self.notes()?;
        let mut recordings = BTreeMap::new();
        let mut samples: Vec<Sample> = Vec::new();
        let mut silent = Vec::new();
        let mut room = Room(self.limits.memory);
        let names = sample_names(&song);
        for sound in needed(&song)? {
            let name = match sound {
                Sound::Recording(_) => None,
                Sound::Sample(id) => names.get(&id).cloned(),
            };
            let read = match sound {
                Sound::Recording(id) => self.recording(id, &mut room).map(|heard| {
                    recordings.insert(id, heard);
                }),
                Sound::Sample(id) => self.wave(id, known, &mut room).map(|wave| {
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
            name: readable(&title),
            song: with_takes(song, &recordings).with_samples(&samples),
            silent,
            has_unknown: has_unknown || !self.unknown().is_empty(),
        })
    }
}
