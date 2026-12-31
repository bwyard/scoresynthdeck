//! The disk that songs and settings are on. A test can give another one, on which anything can go wrong.

use std::fmt::Debug;
use std::fs::File;
use std::io::{Error, ErrorKind, Read, Result, Seek, Write};
use std::path::{Path, PathBuf};

/// Only small files are copied: settings and lists.
const MOST_COPIED: u64 = 64 << 20;

/// A file that is being written.
pub trait NewFile: Write + Seek {
    /// Waits until a power cut can't take away what is in it.
    fn settle(&self) -> Result<()>;
}

/// A file that is read a piece at a time.
pub trait OldFile: Read + Seek + Send {}

impl<T: Read + Seek + Send> OldFile for T {}

pub trait Disk: Debug + Send + Sync {
    fn make_folder(&self, folder: &Path) -> Result<()>;
    fn create<'a>(&'a self, file: &Path) -> Result<Box<dyn NewFile + 'a>>;
    /// At most so many bytes, from the beginning.
    fn read(&self, file: &Path, most: u64) -> Result<Vec<u8>>;
    fn open<'a>(&'a self, file: &Path) -> Result<Box<dyn OldFile + 'a>>;
    /// How long a file is.
    fn bytes(&self, file: &Path) -> Result<u64>;
    /// Gives a file another name, in the place of what had it. There is never a moment without either.
    fn rename(&self, from: &Path, to: &Path) -> Result<()>;
    /// Waits until a power cut can't take away the names in a folder.
    fn settle_folder(&self, folder: &Path) -> Result<()>;
    fn remove(&self, file: &Path) -> Result<()>;
    /// Makes a file of this size that nobody reads, so that others can't have the room.
    fn take_room(&self, file: &Path, bytes: u64) -> Result<()>;
    fn has(&self, file: &Path) -> Result<bool>;
    /// Of everything in a folder. One that is not there has none.
    fn names(&self, folder: &Path) -> Vec<String>;
}

impl NewFile for File {
    fn settle(&self) -> Result<()> {
        self.sync_all()
    }
}

/// The disk of this computer or deck.
#[derive(Clone, Copy, Debug)]
pub struct Computer;

impl Disk for Computer {
    fn make_folder(&self, folder: &Path) -> Result<()> {
        std::fs::create_dir_all(folder)
    }

    fn create<'a>(&'a self, file: &Path) -> Result<Box<dyn NewFile + 'a>> {
        Ok(Box::new(File::create(file)?))
    }

    fn read(&self, file: &Path, most: u64) -> Result<Vec<u8>> {
        let mut bytes = Vec::new();
        File::open(file)?.take(most).read_to_end(&mut bytes)?;
        Ok(bytes)
    }

    fn open<'a>(&'a self, file: &Path) -> Result<Box<dyn OldFile + 'a>> {
        Ok(Box::new(File::open(file)?))
    }

    fn bytes(&self, file: &Path) -> Result<u64> {
        Ok(std::fs::metadata(file)?.len())
    }

    fn rename(&self, from: &Path, to: &Path) -> Result<()> {
        std::fs::rename(from, to)
    }

    #[cfg(unix)]
    fn settle_folder(&self, folder: &Path) -> Result<()> {
        File::open(folder)?.sync_all()
    }

    /// Windows does not open a folder as a file.
    #[cfg(not(unix))]
    fn settle_folder(&self, _: &Path) -> Result<()> {
        Ok(())
    }

    fn remove(&self, file: &Path) -> Result<()> {
        std::fs::remove_file(file)
    }

    /// A file that only says how long it is takes no room on many disks.
    fn take_room(&self, file: &Path, bytes: u64) -> Result<()> {
        let mut file = File::create(file)?;
        std::io::copy(&mut std::io::repeat(1).take(bytes), &mut file).map(drop)
    }

    fn has(&self, file: &Path) -> Result<bool> {
        file.try_exists()
    }

    fn names(&self, folder: &Path) -> Vec<String> {
        std::fs::read_dir(folder)
            .into_iter()
            .flatten()
            .filter_map(|file| file.ok()?.file_name().into_string().ok())
            .collect()
    }
}

/// A folder on a disk.
#[derive(Clone, Copy, Debug)]
pub struct Place<'a> {
    folder: &'a Path,
    disk: &'a dyn Disk,
}

impl<'a> From<&'a Path> for Place<'a> {
    fn from(folder: &'a Path) -> Self {
        Self {
            folder,
            disk: &Computer,
        }
    }
}

impl<'a> From<&'a PathBuf> for Place<'a> {
    fn from(folder: &'a PathBuf) -> Self {
        folder.as_path().into()
    }
}

#[cfg(any(test, feature = "pretend"))]
impl<'a> Place<'a> {
    pub fn on(disk: &'a dyn Disk, folder: &'a Path) -> Self {
        Self { folder, disk }
    }

    pub fn read(self, name: &str) -> Result<Vec<u8>> {
        self.read_up_to(name, u64::MAX - 1)
    }
}

impl<'a> Place<'a> {
    /// For a file that is too large for the memory.
    pub fn open(self, name: &str) -> Result<Box<dyn OldFile + 'a>> {
        self.disk.open(&self.folder.join(name))
    }
}

impl Place<'_> {
    pub fn make(self) -> Result<()> {
        self.disk.make_folder(self.folder)
    }

    /// A whole file, but not one that is larger than this. It would fill the memory.
    pub fn read_up_to(self, name: &str, most: u64) -> Result<Vec<u8>> {
        let bytes = self.disk.read(&self.folder.join(name), most + 1)?;
        if bytes.len() as u64 > most {
            let problem = format!("the file is larger than {} MB", most >> 20);
            return Err(Error::new(ErrorKind::FileTooLarge, problem));
        }
        Ok(bytes)
    }

    /// The first bytes of a file, when they are enough to know what it is.
    pub fn begin_of(self, name: &str, most: u64) -> Result<Vec<u8>> {
        self.disk.read(&self.folder.join(name), most)
    }

    pub fn bytes(self, name: &str) -> Result<u64> {
        self.disk.bytes(&self.folder.join(name))
    }

    /// Does something in a folder inside this one.
    pub fn with_folder<T>(self, name: &str, then: impl FnOnce(Place) -> T) -> T {
        then(Place {
            folder: &self.folder.join(name),
            disk: self.disk,
        })
    }

    pub fn has(self, name: &str) -> Result<bool> {
        self.disk.has(&self.folder.join(name))
    }

    pub fn names(self) -> Vec<String> {
        self.disk.names(self.folder)
    }

    pub fn names_in(self, folder: &str) -> Vec<String> {
        self.disk.names(&self.folder.join(folder))
    }

    pub fn rename(self, from: &str, to: &str) -> Result<()> {
        let [from, to] = [from, to].map(|name| self.folder.join(name));
        self.disk.rename(&from, &to)?;
        if let Some(folder) = to.parent().filter(|folder| *folder != self.folder) {
            self.disk.settle_folder(folder)?;
        }
        self.disk.settle_folder(self.folder)
    }

    /// Keeps what is in a file under another name too, before something else takes its place.
    pub fn copy(self, from: &str, to: &str) -> Result<()> {
        let bytes = self.read_up_to(from, MOST_COPIED)?;
        self.write(to, &format!("{to}.new"), |file| file.write_all(&bytes))
    }

    /// Takes a file away for good.
    pub fn remove(self, name: &str) -> Result<()> {
        self.disk.remove(&self.folder.join(name))?;
        self.disk.settle_folder(self.folder)
    }

    pub fn take_room(self, name: &str, bytes: u64) -> Result<()> {
        self.disk.take_room(&self.folder.join(name), bytes)
    }

    /// Writes a file beside the one it takes the place of. A full disk or a power cut leaves the old one whole.
    pub fn write<E: From<std::io::Error>>(
        self,
        name: &str,
        beside: &str,
        write: impl FnOnce(&mut dyn NewFile) -> std::result::Result<(), E>,
    ) -> std::result::Result<(), E> {
        self.write_checked(name, beside, write, |()| Ok(()))
    }

    /// The same, but the new file only takes the place of the old one when `check` finds nothing wrong with it.
    pub fn write_checked<T, E: From<std::io::Error>>(
        self,
        name: &str,
        beside: &str,
        write: impl FnOnce(&mut dyn NewFile) -> std::result::Result<T, E>,
        check: impl FnOnce(&T) -> std::result::Result<(), E>,
    ) -> std::result::Result<T, E> {
        let mut file = self.disk.create(&self.folder.join(beside))?;
        let written = write(&mut *file)?;
        file.flush()?;
        file.settle()?;
        drop(file);
        check(&written)?;
        self.rename(beside, name)?;
        Ok(written)
    }
}

/// The pretend disk has to do the same as a real one, or the tests with it say nothing.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::pretend::Pretend;
    use std::io::SeekFrom;

    fn on_both(test: impl Fn(&dyn Disk, &Path)) {
        let place = tempfile::tempdir().unwrap();
        test(&Computer, &place.path().join("songs"));
        test(&Pretend::empty(), Path::new("songs"));
    }

    fn text(place: Place, name: &str, text: &str) -> Result<()> {
        place.write(name, "new", |file| file.write_all(text.as_bytes()))
    }

    #[test]
    fn a_file_is_there_whole_after_it_was_written_and_nothing_else_is() {
        on_both(|disk, folder| {
            let place = Place::on(disk, folder);
            assert_eq!(place.names(), Vec::<String>::new());
            assert!(!place.has("a").unwrap());
            let missing = place.read("a").map_err(|error| error.kind());
            assert_eq!(missing, Err(ErrorKind::NotFound));
            place.make().unwrap();
            place.make().unwrap();
            text(place, "a", "one").unwrap();
            text(place, "b", "two").unwrap();
            text(place, "a", "three").unwrap();
            assert_eq!(place.read("a").unwrap(), b"three");
            assert_eq!(place.read("b").unwrap(), b"two");
            assert_eq!(place.bytes("a").unwrap(), 5);
            assert!(place.bytes("c").is_err());
            place.with_folder("more", |inside| {
                inside.make().unwrap();
                text(inside, "c", "four").unwrap();
                assert_eq!(inside.names(), ["c"]);
            });
            assert!(place.has("a").unwrap() && !place.has("new").unwrap());
            let mut names = place.names();
            names.sort();
            names.retain(|name| name.len() == 1);
            assert_eq!(names, ["a", "b"]);
        });
    }

    #[test]
    fn a_file_that_was_not_finished_leaves_the_old_one() {
        on_both(|disk, folder| {
            let place = Place::on(disk, folder);
            place.make().unwrap();
            text(place, "a", "one").unwrap();
            let problem = place.write("a", "new", |file| {
                file.write_all(b"half")?;
                Err(std::io::Error::from(ErrorKind::StorageFull))
            });
            assert_eq!(problem.unwrap_err().kind(), ErrorKind::StorageFull);
            assert_eq!(place.read("a").unwrap(), b"one");
            text(place, "a", "two").unwrap();
            assert_eq!(place.read("a").unwrap(), b"two");
        });
    }

    #[test]
    fn a_file_that_does_not_pass_its_check_leaves_the_old_one() {
        on_both(|disk, folder| {
            let place = Place::on(disk, folder);
            place.make().unwrap();
            text(place, "a", "one").unwrap();
            let checked = |is_fine: bool| {
                place.write_checked(
                    "a",
                    "new",
                    |file| file.write_all(b"two"),
                    |()| {
                        assert_eq!(place.read("new")?, b"two");
                        assert_eq!(place.read("a")?, b"one");
                        is_fine.then_some(()).ok_or(ErrorKind::InvalidData.into())
                    },
                )
            };
            assert_eq!(checked(false).unwrap_err().kind(), ErrorKind::InvalidData);
            assert_eq!(place.read("a").unwrap(), b"one");
            checked(true).unwrap();
            assert_eq!(place.read("a").unwrap(), b"two");
        });
    }

    #[test]
    fn a_piece_of_a_file_is_read_without_the_rest() {
        on_both(|disk, folder| {
            let place = Place::on(disk, folder);
            place.make().unwrap();
            text(place, "a", "one two").unwrap();
            let mut file = place.open("a").unwrap();
            let mut piece = [0; 3];
            file.seek(SeekFrom::End(-3)).unwrap();
            file.read_exact(&mut piece).unwrap();
            assert_eq!(&piece, b"two");
            let missing = place.open("b").map(|_| ()).map_err(|error| error.kind());
            assert_eq!(missing, Err(ErrorKind::NotFound));
        });
    }

    #[test]
    fn a_name_moves_and_takes_the_place_of_another() {
        on_both(|disk, folder| {
            let place = Place::on(disk, folder);
            place.make().unwrap();
            text(place, "a", "one").unwrap();
            text(place, "b", "two").unwrap();
            place.rename("a", "b").unwrap();
            assert_eq!(place.names(), ["b"]);
            assert_eq!(place.read("b").unwrap(), b"one");
            let missing = place.rename("a", "c").map_err(|error| error.kind());
            assert_eq!(missing, Err(ErrorKind::NotFound));
        });
    }

    #[test]
    fn a_copy_is_there_beside_the_first_one() {
        on_both(|disk, folder| {
            let place = Place::on(disk, folder);
            place.make().unwrap();
            text(place, "a", "one").unwrap();
            place.copy("a", "b").unwrap();
            text(place, "a", "two").unwrap();
            assert_eq!(place.read("a").unwrap(), b"two");
            assert_eq!(place.read("b").unwrap(), b"one");
            assert!(place.copy("c", "d").is_err());
        });
    }

    #[test]
    fn what_is_taken_away_is_gone_and_the_rest_stays() {
        on_both(|disk, folder| {
            let place = Place::on(disk, folder);
            place.make().unwrap();
            text(place, "a", "one").unwrap();
            text(place, "b", "two").unwrap();
            assert_eq!(place.begin_of("b", 2).unwrap(), b"tw");
            place.remove("a").unwrap();
            assert_eq!(place.names(), ["b"]);
            let missing = place.remove("a").map_err(|error| error.kind());
            assert_eq!(missing, Err(ErrorKind::NotFound));
        });
    }

    #[test]
    fn room_is_taken_until_its_file_is_removed() {
        on_both(|disk, folder| {
            let place = Place::on(disk, folder);
            place.make().unwrap();
            place.take_room("room", 300_000).unwrap();
            assert_eq!(place.bytes("room").unwrap(), 300_000);
            place.remove("room").unwrap();
            assert!(!place.has("room").unwrap());
        });
    }

    /// A sound file gets its length written at its beginning when it is done.
    #[test]
    fn something_can_be_written_over_the_beginning() {
        on_both(|disk, folder| {
            let place = Place::on(disk, folder);
            place.make().unwrap();
            let written: Result<()> = place.write("a", "new", |file| {
                file.write_all(b"0000 sound")?;
                file.seek(SeekFrom::Start(1))?;
                file.write_all(b"12")?;
                file.seek(SeekFrom::End(0))?;
                file.write_all(b"!")
            });
            written.unwrap();
            assert_eq!(place.read("a").unwrap(), b"0120 sound!");
        });
    }
}
