//! The samples that are kept beside the songs: a copy of every file that is used, and a list with their names. No file
//! is ever deleted, and one that is kept never changes.

use crate::disk::Place;
use crate::files::Result;
use crate::sound_file::{self, ENDINGS};
use crate::wav;
use deck_core::{MOST_FRAMES_IN_A_SONG, Part, Sample, Song, Wave, sample_of};
use serde::{Deserialize, Serialize};
use std::cell::OnceCell;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

pub const FOLDER: &str = "samples";
const LIST: &str = "samples.json";
const NEW_LIST: &str = "samples.new";
/// Enough for tens of thousands of samples.
const MOST_LIST: u64 = 16 << 20;
/// Letters of a name. More do not fit on the screen.
pub const LONGEST_NAME: usize = 40;
const DIGITS: usize = 14;

/// Two windows or threads could change the list at the same moment, and one of the changes would be lost.
static WRITING: Mutex<()> = Mutex::new(());

/// A sample in the list, and how it is played when somebody picks it.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct Kept {
    pub id: u64,
    pub name: String,
    /// It was taken off the list. Songs still use it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part: Option<Part>,
    /// Where the sound is in the file, from 0 to 1, until somebody says how it is played.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub between: Option<(f32, f32)>,
}

#[derive(Debug, Default, Deserialize, Serialize)]
struct List {
    samples: Vec<Kept>,
}

/// A number worked out from everything in a file, so that the same file has the same one wherever it is. It is below
/// 2^53, because the window knows no whole numbers above that. It must never change, or songs lose their samples.
pub fn number(file: &[u8]) -> u64 {
    const PRIME: u64 = 0x9e37_79b9_7f4a_7c15;
    let mix = |sum: u64, word: u64| {
        let sum = (sum ^ word).wrapping_mul(PRIME);
        sum ^ (sum >> 32)
    };
    let (words, rest) = file.as_chunks::<8>();
    let sum = words
        .iter()
        .map(|word| u64::from_le_bytes(*word))
        .chain(rest.iter().map(|byte| u64::from(*byte)))
        .fold(file.len() as u64, mix);
    mix(sum, PRIME) >> 11
}

/// A name that fits on the screen and in the name of a file.
pub fn clean(name: &str) -> String {
    let is_fine = |letter: char| letter.is_alphanumeric() || " -_+#&'!,()".contains(letter);
    let fine: String = name
        .chars()
        .map(|letter| if is_fine(letter) { letter } else { ' ' })
        .collect();
    let words: Vec<&str> = fine.split_whitespace().collect();
    let name: String = words.join(" ").chars().take(LONGEST_NAME).collect();
    name.trim_end().to_owned()
}

fn named(name: &str) -> String {
    let name = clean(name);
    if name.is_empty() {
        "Sample".into()
    } else {
        name
    }
}

fn file_name(name: &str, id: u64, file: &[u8]) -> String {
    let ending = sound_file::ending(file);
    format!("{} {id:0DIGITS$x}.{ending}", named(name))
}

/// A name without its ending, if that is one of a sound file.
fn stem(file: &str) -> Option<&str> {
    let (stem, ending) = file.rsplit_once('.')?;
    let is_sound = ENDINGS
        .iter()
        .any(|known| ending.eq_ignore_ascii_case(known));
    is_sound.then_some(stem)
}

/// The name and the number of a file in the folder, if it has both.
fn parts_of(file: &str) -> Option<(&str, u64)> {
    let (name, digits) = stem(file)?.rsplit_once(' ')?;
    let is_number = digits.len() == DIGITS;
    let id = u64::from_str_radix(is_number.then_some(digits)?, 16).ok()?;
    Some((name, id))
}

/// The list as it was written, or nothing when it has to be made again.
fn written(place: Place) -> Option<List> {
    let list: List = serde_json::from_slice(&place.read_up_to(LIST, MOST_LIST).ok()?).ok()?;
    let is_sound = |kept: &Kept| (kept.part).is_none_or(|part| sample_of(&part) == Some(kept.id));
    let samples = list.samples.into_iter().map(|kept| Kept {
        part: kept.part.filter(|_| is_sound(&kept)),
        between: (kept.between).filter(|(from, to)| (0.0..*to).contains(from) && *to <= 1.0),
        ..kept
    });
    Some(List {
        samples: samples.collect(),
    })
}

/// Everything that is kept, with the files that came into the folder in another way.
fn all(place: Place) -> Vec<Kept> {
    let List { mut samples } = written(place).unwrap_or_default();
    let mut names = place.names();
    names.sort();
    for (name, id) in names.iter().filter_map(|file| parts_of(file)) {
        if !samples.iter().any(|kept| kept.id == id) {
            samples.push(Kept {
                id,
                name: name.into(),
                hidden: false,
                part: None,
                between: None,
            });
        }
    }
    samples
}

/// The samples in the list, by name.
pub fn list(place: Place) -> Vec<Kept> {
    let samples = place.with_folder(FOLDER, all);
    let mut shown: Vec<Kept> = samples.into_iter().filter(|kept| !kept.hidden).collect();
    shown.sort_by_key(|kept| kept.name.to_lowercase());
    shown
}

fn write_list(place: Place, samples: Vec<Kept>) -> Result<()> {
    let text = serde_json::to_string_pretty(&List { samples })?;
    if place.has(LIST)? && written(place).is_none() {
        place.rename(LIST, &free(place, "samples-damaged")?)?;
    }
    place.write(LIST, NEW_LIST, |file| Ok(file.write_all(text.as_bytes())?))
}

/// The first name like this that nothing has.
pub fn free(place: Place, begin: &str) -> Result<String> {
    (1..u32::MAX)
        .map(|at| format!("{begin}-{at}.json"))
        .find_map(|name| match place.has(&name) {
            Ok(true) => None,
            Ok(false) => Some(Ok(name)),
            Err(error) => Some(Err(error.into())),
        })
        .unwrap_or_else(|| Err("no name is free".into()))
}

/// The first name like this, with a number, that no sample has. One that was taken off the list still has its name.
pub fn next_name(place: Place, begin: &str) -> String {
    let known = place.with_folder(FOLDER, all);
    let is_free = |name: &String| !known.iter().any(|kept| kept.name == *name);
    (1..u32::MAX)
        .map(|at| format!("{begin} {at}"))
        .find(is_free)
        .unwrap_or_else(|| begin.to_owned())
}

/// Keeps a copy of a file, and puts it in the list. The name it has there already stays.
pub fn keep(place: Place, name: &str, file: &[u8]) -> Result<Kept> {
    let _alone = WRITING.lock().unwrap_or_else(PoisonError::into_inner);
    let id = number(file);
    place.make()?;
    place.with_folder(FOLDER, |place| {
        place.make()?;
        let is_there = |known: &String| {
            parts_of(known).is_some_and(|(_, known)| known == id)
                && place
                    .read_up_to(known, wav::MOST_BYTES)
                    .is_ok_and(|bytes| bytes == file)
        };
        if !place.names().iter().any(is_there) {
            let new = file_name(name, id, file);
            place.write(&new, &format!("{id:x}.new"), |copy| copy.write_all(file))?;
        }
        let mut samples = all(place);
        let known = samples.iter_mut().find(|kept| kept.id == id);
        let kept = match known {
            Some(kept) => {
                if kept.hidden {
                    kept.name = named(name);
                }
                kept.hidden = false;
                kept.clone()
            }
            None => return Err("the copy is not there".into()),
        };
        write_list(place, samples)?;
        Ok(kept)
    })
}

/// Changes what the list says of one sample.
pub fn change(place: Place, id: u64, change: impl Fn(Kept) -> Kept) -> Result<Kept> {
    let _alone = WRITING.lock().unwrap_or_else(PoisonError::into_inner);
    place.with_folder(FOLDER, |place| {
        let samples: Vec<Kept> = all(place)
            .into_iter()
            .map(|kept| if kept.id == id { change(kept) } else { kept })
            .collect();
        let changed = samples.iter().find(|kept| kept.id == id).cloned();
        write_list(place, samples)?;
        changed.ok_or_else(|| "that sample is not there any more".into())
    })
}

pub fn rename(place: Place, id: u64, name: &str) -> Result<Kept> {
    let name = named(name);
    change(place, id, |kept| Kept {
        name: name.clone(),
        ..kept
    })
}

/// Looks for the files of samples. Reading all of them takes a while, so that is only done when it has to be, and
/// once for everything that is looked up with the same one.
pub struct Search<'a> {
    place: Place<'a>,
    names: Vec<String>,
    by_number: OnceCell<BTreeMap<u64, String>>,
}

impl<'a> Search<'a> {
    fn new(place: Place<'a>) -> Self {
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

    fn has(&self, id: u64) -> bool {
        let mut names = self.names.iter();
        names.any(|name| parts_of(name).is_some_and(|(_, known)| known == id))
            || self.renamed(id).is_some()
    }

    /// The sound with this number, and whether its file is not as it was.
    fn find(&self, id: u64) -> Option<(Wave, bool)> {
        let is_named = |name: &&String| parts_of(name).is_some_and(|(_, known)| known == id);
        let named = || self.names.iter().filter(is_named);
        let as_it_was = |name: &String| {
            let file = self.read(name)?;
            let is_same = number(&file) == id;
            is_same.then(|| sound_file::read(&file).ok()).flatten()
        };
        named()
            .find_map(as_it_was)
            .or_else(|| self.renamed(id).and_then(as_it_was))
            .map(|wave| (wave, false))
            .or_else(|| {
                let changed = named().find_map(|name| sound_file::read(&self.read(name)?).ok());
                changed.map(|wave| (wave, true))
            })
    }
}

/// Looks up something for one song, or for a whole list of them.
pub fn searching<T>(place: Place, then: impl FnOnce(&Search) -> T) -> T {
    place.with_folder(FOLDER, |place| then(&Search::new(place)))
}

/// Gives a song its sound for every sample, as far as it is there and fits.
pub fn bring(place: Place, song: Song) -> Song {
    bring_beside(place, song, &[])
}

/// The same, but what another song has already is not read again.
pub fn bring_beside(place: Place, song: Song, known: &[Sample]) -> Song {
    if song.samples.is_empty() {
        return song;
    }
    place.with_folder(FOLDER, |place| {
        let search = Search::new(place);
        let mut room = MOST_FRAMES_IN_A_SONG;
        let known = |id| {
            let mut whole = known.iter().filter(|it| !it.is_missing() && !it.is_changed);
            let sample = whole.find(|it| it.id == id)?;
            Some((Arc::clone(&sample.wave), false))
        };
        let read = |id| {
            let (wave, is_changed) = search.find(id)?;
            Some((Arc::new(wave), is_changed))
        };
        let samples = song.samples.iter().map(|sample| {
            let found = known(sample.id)
                .or_else(|| read(sample.id))
                .filter(|(wave, _)| wave.frames() <= room);
            let (wave, is_changed) = found.unwrap_or_default();
            room -= wave.frames();
            Sample {
                wave,
                is_changed,
                ..sample.clone()
            }
        });
        Song {
            samples: samples.collect(),
            ..song.clone()
        }
    })
}

/// Why something can't be used that needs a sample.
pub fn is_missing(name: &str) -> String {
    format!("{name} is missing. Open the same file again first")
}

/// The same for the first sample of a song whose file is not there. It reads no sound unless it has to look for it.
pub fn first_missing(search: &Search, song: &Song) -> Option<String> {
    let gone = song.samples.iter().find(|sample| !search.has(sample.id));
    gone.map(|sample| is_missing(&sample.name))
}

/// One sample of the list, with its sound.
pub fn open(place: Place, id: u64) -> Result<(Kept, Sample)> {
    let kept = place.with_folder(FOLDER, all);
    let kept = kept.into_iter().find(|kept| kept.id == id);
    let kept = kept.ok_or("that sample is not there any more")?;
    let found = searching(place, |search| search.find(id));
    let (wave, is_changed) = found.ok_or("its file is not there any more")?;
    let sample = Sample {
        id,
        name: kept.name.clone(),
        wave: Arc::new(wave),
        is_changed,
    };
    Ok((kept, sample))
}

fn listed(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [one] => (*one).to_owned(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}

/// What somebody has to know about the samples of a song that was opened.
pub fn news(song: &Song) -> Option<String> {
    let of = |is: fn(&Sample) -> bool| -> Vec<&str> {
        let samples = song.samples.iter().filter(|sample| is(sample));
        samples.map(|sample| sample.name.as_str()).collect()
    };
    let missing = of(Sample::is_missing);
    let changed = of(|sample| sample.is_changed);
    let missing = (!missing.is_empty()).then(|| {
        let it = if missing.len() == 1 {
            "it is"
        } else {
            "they are"
        };
        format!(
            "Missing: {}. Its notes stay, without sound. Open the same file again and {it} back",
            listed(&missing)
        )
    });
    let changed = (!changed.is_empty()).then(|| {
        format!(
            "Changed by another program: {}. It plays as it is now",
            listed(&changed)
        )
    });
    let news: Vec<String> = missing.into_iter().chain(changed).collect();
    (!news.is_empty()).then(|| news.join(". "))
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::pretend_disk::{Goes, Pretend};
    use deck_core::{Cut, SAMPLE, first_parts};
    use std::io::ErrorKind;
    use std::path::Path;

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

    /// A song whose first pad plays this.
    fn song_with(kept: &Kept) -> Song {
        let mut parts = first_parts();
        parts[1].sound = SAMPLE;
        parts[1].sample = Some(Cut {
            id: kept.id,
            root: 60,
            fine: 0.0,
            play: deck_core::Play::Once,
            backwards: false,
            piece: 0,
        });
        Song {
            parts: parts.to_vec(),
            samples: vec![Sample {
                id: kept.id,
                name: kept.name.clone(),
                ..Sample::default()
            }],
            ..Song::default()
        }
    }

    fn on_disk(test: impl Fn(Place)) {
        let folder = tempfile::tempdir().unwrap();
        test(folder.path().into());
        let disk = Pretend::empty();
        test(Place::on(&disk, Path::new("songs")));
    }

    fn copies(place: Place) -> Vec<String> {
        let mut names = place.names_in(FOLDER);
        names.retain(|name| name.to_lowercase().ends_with(".wav"));
        names
    }

    fn raw(place: Place, name: &str, file: &[u8]) {
        place.with_folder(FOLDER, |place| {
            let done: std::io::Result<()> = place.write(name, "x.new", |new| new.write_all(file));
            done.unwrap();
        });
    }

    /// The numbers are in the songs that people have.
    #[test]
    fn the_number_of_a_file_never_changes() {
        assert_eq!(number(b""), 0x001b_e885_a442_218e);
        assert_eq!(number(b"a sample, and more"), 0x000f_c785_8d73_ab3a);
        assert!(number(&[0xff; 99]) < 1 << 53);
    }

    #[test]
    fn files_that_differ_have_other_numbers() {
        let file = tone(400, 0.05);
        let mut known = std::collections::BTreeSet::from([number(&file), number(&file[1..])]);
        for at in 0..file.len() {
            let mut other = file.clone();
            other[at] ^= 1;
            assert!(known.insert(number(&other)), "{at}");
        }
    }

    #[test]
    fn a_name_fits_on_the_screen_and_on_every_disk() {
        for (name, wanted) in [
            ("Kick", "Kick"),
            ("  Big   Kick\n", "Big Kick"),
            ("../../etc/passwd", "etc passwd"),
            ("C:\\Kick?*.x", "C Kick x"),
            ("Bäss 2", "Bäss 2"),
            ("***", ""),
        ] {
            assert_eq!(clean(name), wanted);
        }
        assert_eq!(clean(&"long ".repeat(20)).chars().count(), 39);
        assert_eq!(parts_of(&file_name("...", 7, b"")), Some(("Sample", 7)));
    }

    #[test]
    fn a_file_is_copied_once_and_the_same() {
        on_disk(|place| {
            let file = tone(300, 0.05);
            let first = keep(place, "Kick", &file).unwrap();
            let again = keep(place, "Another name", &file).unwrap();
            assert_eq!(first, again);
            assert_eq!(copies(place), [file_name("Kick", first.id, &file)]);
            let copy = place.with_folder(FOLDER, |it| it.read(&file_name("Kick", first.id, &file)));
            assert_eq!(copy.unwrap(), file);
            keep(place, "Bass", &tone(300, 0.02)).unwrap();
            let names: Vec<_> = list(place).into_iter().map(|kept| kept.name).collect();
            assert_eq!(names, ["Bass", "Kick"]);
        });
    }

    #[test]
    fn what_is_taken_off_the_list_stays_for_songs_and_can_come_back() {
        on_disk(|place| {
            let file = tone(300, 0.05);
            let kept = keep(place, "Kick", &file).unwrap();
            let hide = |kept| Kept {
                hidden: true,
                ..kept
            };
            change(place, kept.id, hide).unwrap();
            assert_eq!(list(place), []);
            assert!(!bring(place, song_with(&kept)).samples[0].is_missing());
            assert_eq!(keep(place, "Kick again", &file).unwrap().name, "Kick again");
            assert_eq!((list(place).len(), copies(place).len()), (1, 1));
        });
    }

    #[test]
    fn a_new_name_and_settings_are_kept() {
        on_disk(|place| {
            let kept = keep(place, "Kick", &tone(300, 0.05)).unwrap();
            let part = song_with(&kept).parts[1];
            let set = |kept| Kept {
                part: Some(part),
                ..kept
            };
            change(place, kept.id, set).unwrap();
            rename(place, kept.id, " Boom / ").unwrap();
            let (now, sample) = open(place, kept.id).unwrap();
            assert_eq!((now.name.as_str(), now.part), ("Boom", Some(part)));
            assert_eq!((sample.name.as_str(), sample.wave.frames()), ("Boom", 300));
            assert!(rename(place, 5, "x").is_err() && open(place, 5).is_err());
        });
    }

    #[test]
    fn a_song_finds_its_sample_under_another_name() {
        on_disk(|place| {
            let kept = keep(place, "Kick", &tone(300, 0.05)).unwrap();
            for name in [
                format!("My kick {:014x}.wav", kept.id),
                "Whatever.WAV".into(),
            ] {
                let old = copies(place).remove(0);
                place.with_folder(FOLDER, |it| it.rename(&old, &name).unwrap());
                let song = bring(place, song_with(&kept));
                assert_eq!(song.samples[0].wave.frames(), 300, "{name}");
                assert!(!song.samples[0].is_changed && news(&song).is_none());
            }
        });
    }

    #[test]
    fn a_missing_sample_is_named_and_comes_back_with_its_file() {
        on_disk(|place| {
            let file = tone(300, 0.05);
            let kept = Kept {
                id: number(&file),
                name: "Kick".into(),
                hidden: false,
                part: None,
                between: None,
            };
            let song = bring(place, song_with(&kept));
            assert!(song.samples[0].is_missing());
            assert!(news(&song).unwrap().contains("Missing: Kick."));
            assert_eq!(song.samples.len(), 1);
            keep(place, "Any name", &file).unwrap();
            assert!(news(&bring(place, song)).is_none());
        });
    }

    #[test]
    fn a_changed_file_plays_as_it_is_and_says_so() {
        on_disk(|place| {
            let kept = keep(place, "Kick", &tone(300, 0.05)).unwrap();
            let name = file_name("Kick", kept.id, b"");
            raw(place, &name, &tone(200, 0.07));
            let song = bring(place, song_with(&kept));
            assert_eq!(song.samples[0].wave.frames(), 200);
            assert!(
                news(&song)
                    .unwrap()
                    .contains("Changed by another program: Kick")
            );
            raw(place, &name, b"nothing that plays");
            assert!(bring(place, song_with(&kept)).samples[0].is_missing());
            // The right one is there again beside it.
            keep(place, "Kick", &tone(300, 0.05)).unwrap();
            let song = bring(place, song_with(&kept));
            assert_eq!((song.samples[0].wave.frames(), news(&song)), (300, None));
        });
    }

    #[test]
    fn a_damaged_list_is_made_again_and_stays_beside_the_new_one() {
        on_disk(|place| {
            keep(place, "Kick", &tone(300, 0.05)).unwrap();
            raw(place, LIST, b"{ half a li");
            assert_eq!(list(place)[0].name, "Kick");
            keep(place, "Bass", &tone(300, 0.02)).unwrap();
            assert_eq!(list(place).len(), 2);
            let old = place.with_folder(FOLDER, |place| place.read("samples-damaged-1.json"));
            assert_eq!(old.unwrap(), b"{ half a li");
        });
    }

    #[test]
    fn more_than_fits_in_memory_stays_out() {
        on_disk(|place| {
            let kept = keep(place, "Kick", &tone(300, 0.05)).unwrap();
            let mut song = song_with(&kept);
            let one = song.samples[0].clone();
            song.samples.push(one);
            let song = bring(place, song);
            assert!(song.samples.iter().all(|sample| !sample.is_missing()));
        });
    }

    fn place(disk: &Pretend) -> Place<'_> {
        Place::on(disk, Path::new("songs"))
    }

    /// Whatever goes wrong while a file is kept, there is never a broken copy that counts as the sample, and the
    /// next time it works.
    #[test]
    fn a_disk_that_fails_at_any_step_leaves_nothing_wrong() {
        let (one, two) = (tone(300, 0.05), tone(300, 0.02));
        let start = Pretend::empty();
        let first = keep(place(&start), "Kick", &one).unwrap();
        let counted = start.copy();
        counted.goes(Goes::Well);
        keep(place(&counted), "Bass", &two).unwrap();
        for step in 0..counted.steps() {
            for goes in [
                Goes::WrongAt(step, ErrorKind::StorageFull),
                Goes::WrongFrom(step, ErrorKind::Other),
            ] {
                let disk = start.copy();
                disk.goes(goes);
                let kept = keep(place(&disk), "Bass", &two);
                disk.goes(Goes::Well);
                for later in disk.after_a_power_cut().into_iter().chain([disk]) {
                    let place = place(&later);
                    assert!(!bring(place, song_with(&first)).samples[0].is_missing());
                    if let Ok(kept) = &kept {
                        assert!(news(&bring(place, song_with(kept))).is_none(), "{goes:?}");
                    }
                    assert!(
                        list(place).iter().any(|kept| kept.name == "Kick"),
                        "{goes:?}"
                    );
                    let again = keep(place, "Bass", &two).unwrap();
                    assert!(news(&bring(place, song_with(&again))).is_none(), "{goes:?}");
                }
            }
        }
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

    /// Its copy is the same file, so it is as small as it was, and another program can open it too.
    #[test]
    fn an_mp3_and_a_flac_are_kept_as_they_are_and_found_again() {
        use crate::sound_file::tones::{FLAC, MP3};
        on_disk(|place| {
            for (file, ending) in [(MP3, "mp3"), (FLAC, "flac")] {
                let kept = keep(place, "Tone", file).unwrap();
                assert_eq!(keep(place, "Again", file).unwrap(), kept);
                let name = format!("Tone {:014x}.{ending}", kept.id);
                let read = |name: &str| place.with_folder(FOLDER, |place| place.read(name));
                assert_eq!(read(&name).unwrap(), file);
                let is_there = |place| {
                    let song = bring(place, song_with(&kept));
                    let wave = &song.samples[0].wave;
                    let missing = searching(place, |search| first_missing(search, &song));
                    (wave.frames(), missing, news(&song))
                };
                assert_eq!(is_there(place), (22_050, None, None));
                place.with_folder(FOLDER, |place| {
                    place.rename(&name, &format!("x.{ending}")).unwrap();
                });
                assert_eq!(is_there(place), (22_050, None, None));
            }
            assert_eq!(list(place).len(), 2);
        });
    }
}
