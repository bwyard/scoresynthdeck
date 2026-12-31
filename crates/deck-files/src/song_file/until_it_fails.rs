use crate::disk::NewFile;
use std::io::{self, Seek, SeekFrom, Write};

/// A `ZipWriter` goes on after a failure, and would write the end of a zip after half a file.
pub(super) struct UntilItFails<'a>(pub(super) Option<&'a mut dyn NewFile>);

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
