//! Only for tests, of other crates too: a disk in memory, and what can be put on it. The disk can fail at any step, or
//! lose its power and forget what was not settled.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::missing_panics_doc,
    reason = "a test may stop here"
)]

use crate::disk::{Disk, NewFile, OldFile, Place};
use crate::samples::keep;
use deck_core::{Part, SAMPLE, Sample, Song, first_parts};
use std::collections::BTreeMap;
use std::io::{Cursor, Error, ErrorKind, Read, Result, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

type Names = BTreeMap<PathBuf, usize>;

/// A change of a name that a power cut can still undo.
#[derive(Clone, Debug)]
enum Renamed {
    New(PathBuf, usize),
    Moved(PathBuf, PathBuf, usize),
    Gone(PathBuf),
}

#[derive(Clone, Copy, Debug)]
pub enum Goes {
    Well,
    /// Every step from this one on fails.
    WrongFrom(usize, ErrorKind),
    /// Only this step fails.
    WrongAt(usize, ErrorKind),
    /// What is written in this step is not what arrives, and nobody says so.
    LiesAt(usize),
    /// It is full when the files in it have this many bytes.
    FullAt(u64),
}

#[derive(Clone, Debug)]
struct Inside {
    names: Names,
    settled_names: Names,
    /// What was done to the names since they were settled.
    renamed: Vec<Renamed>,
    files: Vec<Vec<u8>>,
    settled_files: BTreeMap<usize, Vec<u8>>,
    /// Files that are only there for their size.
    taken: BTreeMap<PathBuf, u64>,
    steps: usize,
    goes: Goes,
}

#[derive(Clone, Debug)]
pub struct Pretend(Arc<Mutex<Inside>>);

impl Inside {
    /// Counts a step that changes something, which may be the one that goes wrong.
    fn step(&mut self) -> Result<()> {
        let now = self.steps;
        self.steps += 1;
        match self.goes {
            Goes::WrongFrom(from, kind) if now >= from => Err(kind.into()),
            Goes::WrongAt(at, kind) if now == at => Err(kind.into()),
            _ => Ok(()),
        }
    }

    fn used(&self) -> u64 {
        let files = self.names.values().map(|at| self.files[*at].len() as u64);
        files.chain(self.taken.values().copied()).sum()
    }

    fn check_room(&self, bytes: u64) -> Result<()> {
        match self.goes {
            Goes::FullAt(most) if self.used() + bytes > most => Err(ErrorKind::StorageFull.into()),
            _ => Ok(()),
        }
    }

    fn change_name(&mut self, change: Renamed) {
        with_change(&mut self.names, &change);
        self.renamed.push(change);
    }
}

fn with_change(names: &mut Names, change: &Renamed) {
    match change {
        Renamed::New(name, file) => names.insert(name.clone(), *file),
        Renamed::Moved(from, to, file) => {
            names.remove(from);
            names.insert(to.clone(), *file)
        }
        Renamed::Gone(name) => names.remove(name),
    };
}

fn locked(inside: &Mutex<Inside>) -> MutexGuard<'_, Inside> {
    inside.lock().unwrap_or_else(PoisonError::into_inner)
}

fn missing() -> Error {
    ErrorKind::NotFound.into()
}

impl Pretend {
    pub fn empty() -> Self {
        Self::with(BTreeMap::new(), Vec::new())
    }

    fn with(names: Names, files: Vec<Vec<u8>>) -> Self {
        Self(Arc::new(Mutex::new(Inside {
            settled_names: names.clone(),
            settled_files: files.iter().cloned().enumerate().collect(),
            names,
            files,
            renamed: Vec::new(),
            taken: BTreeMap::new(),
            steps: 0,
            goes: Goes::Well,
        })))
    }

    /// The same disk, which goes on by itself.
    #[must_use]
    pub fn copy(&self) -> Self {
        Self(Arc::new(Mutex::new(locked(&self.0).clone())))
    }

    /// From now on, with the steps counted from here.
    pub fn goes(&self, goes: Goes) {
        let mut inside = locked(&self.0);
        inside.steps = 0;
        inside.goes = goes;
    }

    /// Lets everybody wait who wants something of it, as long as this is there.
    pub fn keep_waiting(&self) -> impl Drop + '_ {
        locked(&self.0)
    }

    pub fn used(&self) -> u64 {
        locked(&self.0).used()
    }

    pub fn steps(&self) -> usize {
        locked(&self.0).steps
    }

    /// Every way the disk can be after the power went off now. A name that was not settled can be the old or
    /// the new one, and a file that was not settled is cut off in the middle.
    pub fn after_a_power_cut(&self) -> Vec<Self> {
        let inside = locked(&self.0);
        let files: Vec<_> = (0..inside.files.len())
            .map(|at| {
                let half = &inside.files[at][..inside.files[at].len() / 2];
                let settled = inside.settled_files.get(&at).cloned();
                settled.unwrap_or_else(|| half.to_vec())
            })
            .collect();
        (0..1_usize << inside.renamed.len())
            .map(|kept| {
                let mut names = inside.settled_names.clone();
                for (at, change) in inside.renamed.iter().enumerate() {
                    if kept >> at & 1 == 1 {
                        with_change(&mut names, change);
                    }
                }
                Self::with(names, files.clone())
            })
            .collect()
    }
}

struct Writing {
    inside: Arc<Mutex<Inside>>,
    file: usize,
    sound: Cursor<Vec<u8>>,
}

impl Write for Writing {
    fn write(&mut self, bytes: &[u8]) -> Result<usize> {
        let mut inside = locked(&self.inside);
        let lies = matches!(inside.goes, Goes::LiesAt(at) if at == inside.steps);
        let went = inside.step();
        let went = went.and_then(|()| inside.check_room(bytes.len() as u64));
        // A disk that gets full takes the first part.
        let taken = if went.is_ok() {
            bytes.len()
        } else {
            bytes.len() / 2
        };
        let arrived = bytes[..taken].iter().map(|x| if lies { !x } else { *x });
        self.sound.write_all(&arrived.collect::<Vec<_>>())?;
        inside.files[self.file].clone_from(self.sound.get_ref());
        went.map(|()| taken)
    }

    fn flush(&mut self) -> Result<()> {
        Ok(())
    }
}

impl Seek for Writing {
    fn seek(&mut self, to: SeekFrom) -> Result<u64> {
        self.sound.seek(to)
    }
}

impl NewFile for Writing {
    fn settle(&self) -> Result<()> {
        let mut inside = locked(&self.inside);
        inside.step()?;
        let whole = inside.files[self.file].clone();
        inside.settled_files.insert(self.file, whole);
        Ok(())
    }
}

struct Reading {
    inside: Arc<Mutex<Inside>>,
    sound: Cursor<Vec<u8>>,
}

impl Read for Reading {
    fn read(&mut self, into: &mut [u8]) -> Result<usize> {
        locked(&self.inside).step()?;
        self.sound.read(into)
    }
}

impl Seek for Reading {
    fn seek(&mut self, to: SeekFrom) -> Result<u64> {
        self.sound.seek(to)
    }
}

impl Disk for Pretend {
    fn make_folder(&self, _: &Path) -> Result<()> {
        locked(&self.0).step()
    }

    fn create<'a>(&'a self, file: &Path) -> Result<Box<dyn NewFile + 'a>> {
        let mut inside = locked(&self.0);
        inside.step()?;
        inside.files.push(Vec::new());
        let at = inside.files.len() - 1;
        inside.change_name(Renamed::New(file.to_owned(), at));
        Ok(Box::new(Writing {
            inside: Arc::clone(&self.0),
            file: at,
            sound: Cursor::default(),
        }))
    }

    fn read(&self, file: &Path, most: u64) -> Result<Vec<u8>> {
        let mut inside = locked(&self.0);
        inside.step()?;
        let at = *inside.names.get(file).ok_or_else(missing)?;
        let bytes = inside.files[at].iter().copied();
        Ok(bytes
            .take(usize::try_from(most).unwrap_or(usize::MAX))
            .collect())
    }

    fn open<'a>(&'a self, file: &Path) -> Result<Box<dyn OldFile + 'a>> {
        let mut inside = locked(&self.0);
        inside.step()?;
        let at = *inside.names.get(file).ok_or_else(missing)?;
        Ok(Box::new(Reading {
            inside: Arc::clone(&self.0),
            sound: Cursor::new(inside.files[at].clone()),
        }))
    }

    fn bytes(&self, file: &Path) -> Result<u64> {
        let mut inside = locked(&self.0);
        inside.step()?;
        if let Some(bytes) = inside.taken.get(file) {
            return Ok(*bytes);
        }
        let at = *inside.names.get(file).ok_or_else(missing)?;
        Ok(inside.files[at].len() as u64)
    }

    fn rename(&self, from: &Path, to: &Path) -> Result<()> {
        let mut inside = locked(&self.0);
        inside.step()?;
        let at = *inside.names.get(from).ok_or_else(missing)?;
        inside.change_name(Renamed::Moved(from.to_owned(), to.to_owned(), at));
        Ok(())
    }

    fn settle_folder(&self, _: &Path) -> Result<()> {
        let mut inside = locked(&self.0);
        inside.step()?;
        inside.settled_names = inside.names.clone();
        inside.renamed.clear();
        Ok(())
    }

    fn remove(&self, file: &Path) -> Result<()> {
        let mut inside = locked(&self.0);
        inside.step()?;
        if inside.taken.remove(file).is_some() {
            return Ok(());
        }
        if !inside.names.contains_key(file) {
            return Err(missing());
        }
        inside.change_name(Renamed::Gone(file.to_owned()));
        Ok(())
    }

    fn take_room(&self, file: &Path, bytes: u64) -> Result<()> {
        let mut inside = locked(&self.0);
        inside.step()?;
        inside.taken.insert(file.to_owned(), bytes);
        inside.check_room(0)
    }

    fn has(&self, file: &Path) -> Result<bool> {
        let mut inside = locked(&self.0);
        inside.step()?;
        Ok(inside.names.contains_key(file) || inside.taken.contains_key(file))
    }

    fn names(&self, folder: &Path) -> Vec<String> {
        let inside = locked(&self.0);
        let here = inside
            .names
            .keys()
            .filter(|file| file.parent() == Some(folder))
            .filter_map(|file| file.strip_prefix(folder).ok());
        here.filter_map(|file| file.to_str().map(str::to_owned))
            .collect()
    }
}

/// A disk with somebody who does something just before a file is read or made.
pub struct Watched<'a, F> {
    pub disk: &'a Pretend,
    pub before: F,
}

impl<F> std::fmt::Debug for Watched<'_, F> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.disk.fmt(f)
    }
}

impl<F: Fn(&Path) + Send + Sync> Disk for Watched<'_, F> {
    fn make_folder(&self, folder: &Path) -> Result<()> {
        self.disk.make_folder(folder)
    }

    fn create<'a>(&'a self, file: &Path) -> Result<Box<dyn NewFile + 'a>> {
        (self.before)(file);
        self.disk.create(file)
    }

    fn read(&self, file: &Path, most: u64) -> Result<Vec<u8>> {
        (self.before)(file);
        self.disk.read(file, most)
    }

    fn open<'a>(&'a self, file: &Path) -> Result<Box<dyn OldFile + 'a>> {
        self.disk.open(file)
    }

    fn bytes(&self, file: &Path) -> Result<u64> {
        self.disk.bytes(file)
    }

    fn rename(&self, from: &Path, to: &Path) -> Result<()> {
        self.disk.rename(from, to)
    }

    fn settle_folder(&self, folder: &Path) -> Result<()> {
        self.disk.settle_folder(folder)
    }

    fn remove(&self, file: &Path) -> Result<()> {
        self.disk.remove(file)
    }

    fn take_room(&self, file: &Path, bytes: u64) -> Result<()> {
        self.disk.take_room(file, bytes)
    }

    fn has(&self, file: &Path) -> Result<bool> {
        self.disk.has(file)
    }

    fn names(&self, folder: &Path) -> Vec<String> {
        self.disk.names(folder)
    }
}

/// A WAV file with a tone of this many moments in it.
pub fn tone(frames: u16, pitch: f32) -> Vec<u8> {
    let mut file = std::io::Cursor::new(Vec::new());
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: 48_000,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut wav = hound::WavWriter::new(&mut file, spec).unwrap();
    for at in 0..frames {
        let x = (f32::from(at) * pitch).sin() * 16_000.0;
        wav.write_sample(x as i16).unwrap();
    }
    wav.finalize().unwrap();
    file.into_inner()
}

/// A song that plays a sample whose file is nowhere.
pub fn with_a_missing_sample() -> Song {
    let mut parts = first_parts();
    let cut = serde_json::from_str(r#"{"id":5,"root":60}"#).unwrap();
    parts[1] = Part {
        sound: SAMPLE,
        sample: Some(cut),
        ..parts[1]
    };
    Song {
        parts: parts.to_vec(),
        samples: vec![Sample {
            id: 5,
            name: "Gone".into(),
            ..Sample::default()
        }],
        ..Song::default()
    }
}

/// How many more steps of the disk it takes when there are five samples more.
pub fn steps_for_five_more(disk: &Pretend, folder: &Path, look: impl Fn(Place)) -> usize {
    let steps = |disk: &Pretend| {
        disk.goes(Goes::Well);
        look(Place::on(disk, folder));
        disk.steps()
    };
    let before = steps(disk);
    for pitch in 1_u8..=5 {
        let file = tone(100, f32::from(pitch) / 10.0);
        keep(Place::on(disk, folder), "More", &file).unwrap();
    }
    steps(disk) - before
}
