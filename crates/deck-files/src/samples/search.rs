use super::FOLDER;
use super::names::{number, parts_of, stem};
use crate::disk::Place;
use crate::sound_file;
use crate::wav;
use deck_core::Wave;
use std::cell::OnceCell;
use std::collections::BTreeMap;

/// Looks for the files of samples. Reading all of them takes a while, so that is only done when it has to be, and
/// once for everything that is looked up with the same one.
#[derive(Debug)]
pub struct Search<'a> {
    place: Place<'a>,
    names: Vec<String>,
    by_number: OnceCell<BTreeMap<u64, String>>,
}

impl<'a> Search<'a> {
    pub(super) fn new(place: Place<'a>) -> Self {
        let names = place.names().into_iter();
        Self {
            place,
            names: names.filter(|name| stem(name).is_some()).collect(),
            by_number: OnceCell::new(),
        }
    }

    fn read(&self, name: &str) -> Option<Vec<u8>> {
        let is_right_size = self.place.bytes(name).ok()? <= wav::MOST_BYTES;
        is_right_size
            .then(|| self.place.read_up_to(name, wav::MOST_BYTES).ok())
            .flatten()
    }

    fn renamed(&self, id: u64) -> Option<&String> {
        let numbered = |name: &String| Some((number(&self.read(name)?), name.clone()));
        let all = || self.names.iter().filter_map(numbered).collect();
        self.by_number.get_or_init(all).get(&id)
    }

    pub(crate) fn has(&self, id: u64) -> bool {
        let mut names = self.names.iter();
        names.any(|name| parts_of(name).is_some_and(|(_, known)| known == id))
            || self.renamed(id).is_some()
    }

    fn named(&self, id: u64) -> impl Iterator<Item = &String> {
        let is_named = move |name: &&String| parts_of(name).is_some_and(|(_, known)| known == id);
        self.names.iter().filter(is_named)
    }

    /// The file with this number, as it was when it came in.
    pub(crate) fn file(&self, id: u64) -> Option<Vec<u8>> {
        let as_it_was = |name: &String| self.read(name).filter(|file| number(file) == id);
        self.named(id)
            .find_map(as_it_was)
            .or_else(|| self.renamed(id).and_then(as_it_was))
    }

    /// What another program made of the file with this number.
    fn changed(&self, id: u64) -> Option<(Vec<u8>, Wave)> {
        self.named(id).find_map(|name| {
            let file = self.read(name)?;
            let wave = sound_file::read(&file).ok()?;
            Some((file, wave))
        })
    }

    /// The number of such a file, when the one from before is nowhere.
    pub(crate) fn new_number(&self, id: u64) -> Option<u64> {
        let changed = || self.changed(id).map(|(file, _)| number(&file));
        self.file(id).is_none().then(changed).flatten()
    }

    /// The sound with this number, and whether its file is not as it was.
    pub(super) fn find(&self, id: u64) -> Option<(Wave, bool)> {
        let wave = self.file(id).and_then(|file| sound_file::read(&file).ok());
        wave.map(|wave| (wave, false))
            .or_else(|| self.changed(id).map(|(_, wave)| (wave, true)))
    }
}

/// Looks up something for one song, or for a whole list of them.
pub fn searching<T>(place: Place, then: impl FnOnce(&Search) -> T) -> T {
    place.with_folder(FOLDER, |place| then(&Search::new(place)))
}
