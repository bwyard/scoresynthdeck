use super::Pretend;
use crate::disk::{Disk, NewFile, OldFile};
use std::io::Result;
use std::path::Path;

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
