use super::reading::DAMAGED;
use crate::disk::OldFile;
use std::io::{BufReader, Error, Read, Seek, SeekFrom};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// The zip crate reads the whole list before anybody can ask how long it is.
pub(super) struct Measured<'a> {
    pub(super) file: BufReader<Box<dyn OldFile + 'a>>,
    pub(super) left: Arc<AtomicU64>,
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
