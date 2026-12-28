//! A disk in memory. It can fail at any step, or lose its power and forget what was not settled.

use crate::app::locked;
use crate::disk::{Disk, NewFile};
use std::collections::BTreeMap;
use std::io::{Cursor, Error, ErrorKind, Result, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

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
}

#[derive(Clone, Debug)]
struct Inside {
    names: Names,
    settled_names: Names,
    /// What was done to the names since they were settled.
    renamed: Vec<Renamed>,
    files: Vec<Vec<u8>>,
    settled_files: BTreeMap<usize, Vec<u8>>,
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
            steps: 0,
            goes: Goes::Well,
        })))
    }

    /// The same disk, which goes on by itself.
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
        let went = inside.step();
        // A disk that gets full takes the first part.
        let taken = if went.is_ok() {
            bytes.len()
        } else {
            bytes.len() / 2
        };
        self.sound.write_all(&bytes[..taken])?;
        inside.files[self.file] = self.sound.get_ref().clone();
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

    fn bytes(&self, file: &Path) -> Result<u64> {
        let mut inside = locked(&self.0);
        inside.step()?;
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
        if !inside.names.contains_key(file) {
            return Err(missing());
        }
        inside.change_name(Renamed::Gone(file.to_owned()));
        Ok(())
    }

    fn has(&self, file: &Path) -> Result<bool> {
        let mut inside = locked(&self.0);
        inside.step()?;
        Ok(inside.names.contains_key(file))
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
