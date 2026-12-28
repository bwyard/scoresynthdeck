//! The songs of a show and their order, in one small file beside the songs.

use crate::disk::Place;
use crate::files::{self, Result, Saved};
use crate::samples::{self, Search};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::ErrorKind;

const NAME: &str = "show";
const FILE: &str = "show.json";
const FORMAT: u32 = 1;
/// More than anybody plays in one night.
pub const MOST: usize = 100;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct List {
    /// The names of saved songs. One can be in it more than once.
    pub songs: Vec<String>,
    /// Whether the next song begins by itself where one ends.
    pub by_itself: bool,
}

impl Default for List {
    fn default() -> Self {
        Self {
            songs: Vec::new(),
            by_itself: true,
        }
    }
}

#[derive(Serialize)]
struct Page<'a> {
    format: u32,
    #[serde(flatten)]
    list: &'a List,
}

/// The list of the last time. Without its file it is empty. When that can't be read it is empty too, and this says
/// why.
pub fn read(place: Place) -> (List, Option<String>) {
    match files::read_page::<List>(place, NAME, |format| format <= FORMAT) {
        Ok((_, list)) => (kept(list), None),
        Err(problem) => {
            let is_missing = problem
                .downcast_ref::<std::io::Error>()
                .is_some_and(|error| error.kind() == ErrorKind::NotFound);
            let told = format!("The list of the show can't be read: {problem}");
            (List::default(), (!is_missing).then_some(told))
        }
    }
}

fn kept(list: List) -> List {
    let songs = list.songs.into_iter();
    List {
        songs: songs
            .filter(|name| files::is_name(Saved::Song, name))
            .take(MOST)
            .collect(),
        ..list
    }
}

/// The old list stays until the new one is whole. One that can't be read is moved out of the way, and not lost.
pub fn write(place: Place, list: &List) -> Result<()> {
    place.make()?;
    if place.has(FILE)? && read(place).1.is_some() {
        place.rename(FILE, &samples::free(place, "show-damaged")?)?;
    }
    let format = FORMAT;
    let text = serde_json::to_string(&Page { format, list })?;
    files::write_text(place, NAME, &text)
}

/// What is wrong with a song of the show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wrong {
    /// It can't be played at all.
    pub is_out: bool,
    pub why: String,
}

/// What is wrong with these songs, by their names.
pub fn wrong_in(place: Place, songs: &[String]) -> BTreeMap<String, Wrong> {
    samples::searching(place, |search| {
        let mut wrong = BTreeMap::new();
        for name in songs {
            if !wrong.contains_key(name)
                && let Some(why) = wrong_with(place, search, name)
            {
                wrong.insert(name.clone(), why);
            }
        }
        wrong
    })
}

/// Looks at a song before the show. It reads its notes, and only whether the files of its recordings and samples are
/// there.
fn wrong_with(place: Place, search: &Search, name: &str) -> Option<Wrong> {
    let missing = match files::look_at_song(place, name) {
        Ok(song) if !files::has_recordings(place, &song) => {
            Some("a recording in it is gone".to_owned())
        }
        Ok(song) => samples::first_missing(search, &song),
        Err(problem) => {
            let why = problem.to_string();
            return Some(Wrong { is_out: true, why });
        }
    };
    missing.map(|why| Wrong { is_out: false, why })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pretend_disk::{Goes, Pretend};
    use crate::samples::tests::{steps_for_five_more, with_a_missing_sample};
    use deck_core::{Layer, Song, Take};
    use std::path::Path;

    fn list(songs: &[&str]) -> List {
        List {
            songs: songs.iter().map(|name| (*name).to_owned()).collect(),
            by_itself: false,
        }
    }

    #[test]
    fn the_list_is_there_the_next_time_and_empty_at_first() {
        let place = tempfile::tempdir().unwrap();
        let folder = place.path().join("not made yet");
        assert_eq!(read((&folder).into()), (List::default(), None));
        let songs = list(&["song-2", "song-1", "song-2"]);
        write((&folder).into(), &songs).unwrap();
        assert_eq!(read((&folder).into()), (songs, None));
        assert!(
            files::names(&folder, Saved::Song).is_empty(),
            "it is no song"
        );
    }

    #[test]
    fn only_names_of_songs_are_taken_from_the_file() {
        let place = tempfile::tempdir().unwrap();
        let text = r#"{"format":1,"songs":["../song-1","song-1","current","song-2/../x"]}"#;
        std::fs::write(place.path().join(FILE), text).unwrap();
        let found = read(place.path().into()).0;
        assert_eq!(
            (found.songs, found.by_itself),
            (vec!["song-1".into()], true)
        );
    }

    #[test]
    fn a_list_that_can_not_be_read_says_so_and_is_kept_beside_the_next_one() {
        for text in ["{ half", "", r#"{"format":2,"songs":[]}"#] {
            let place = tempfile::tempdir().unwrap();
            std::fs::write(place.path().join(FILE), text).unwrap();
            let (found, problem) = read(place.path().into());
            assert!(found.songs.is_empty() && problem.is_some(), "{text}");
            write(place.path().into(), &list(&["song-1"])).unwrap();
            assert_eq!(read(place.path().into()), (list(&["song-1"]), None));
            let aside = std::fs::read_to_string(place.path().join("show-damaged-1.json"));
            assert_eq!(aside.unwrap(), text);
        }
    }

    #[test]
    fn after_a_power_cut_at_any_step_it_is_the_old_list_or_the_new_one() {
        fn place(disk: &Pretend) -> Place<'_> {
            Place::on(disk, Path::new("songs"))
        }
        let disk = Pretend::empty();
        let [old, new] = [list(&["song-1"]), list(&["song-2", "song-3"])];
        write(place(&disk), &old).unwrap();
        let steps = {
            let disk = disk.copy();
            disk.goes(Goes::Well);
            write(place(&disk), &new).unwrap();
            disk.steps()
        };
        for cut in 0..=steps {
            let disk = disk.copy();
            disk.goes(Goes::WrongFrom(cut, ErrorKind::Other));
            assert_eq!(write(place(&disk), &new).is_ok(), cut == steps);
            for later in disk.after_a_power_cut() {
                let (found, problem) = read(place(&later));
                assert_eq!(problem, None);
                assert!(found == new || (cut < steps && found == old), "step {cut}");
            }
        }
    }

    #[test]
    fn samples_are_looked_for_once_for_the_whole_show() {
        let folder = Path::new("songs");
        let more = |songs: u8| {
            let disk = Pretend::empty();
            let names: Vec<_> = (0..songs).map(|at| format!("song-{at}")).collect();
            for name in &names {
                files::save(Place::on(&disk, folder), name, &with_a_missing_sample()).unwrap();
            }
            steps_for_five_more(&disk, folder, |place| {
                assert_eq!(wrong_in(place, &names).len(), names.len());
            })
        };
        assert_eq!(more(1), more(20));
    }

    #[test]
    fn a_song_that_is_gone_or_damaged_is_told_and_one_without_its_recording_too() {
        let folder = tempfile::tempdir().unwrap();
        let place: Place = folder.path().into();
        let take = Take {
            id: 5,
            ticks: 100,
            sample_rate: 8_000,
            sound: vec![0.5; 800].into(),
        };
        let sung = Song {
            layers: vec![Layer {
                take: Some(take),
                ..Layer::default()
            }],
            ..Song::default()
        };
        files::save(place, "song-1", &sung).unwrap();
        let wrong_with = |place, name: &str| wrong_in(place, &[name.to_owned()]).remove(name);
        assert_eq!(wrong_with(place, "song-1"), None);
        std::fs::remove_file(folder.path().join("microphone-5.wav")).unwrap();
        assert!(!wrong_with(place, "song-1").unwrap().is_out);
        assert!(wrong_with(place, "song-2").unwrap().is_out);
        std::fs::write(folder.path().join("song-3.json"), "{ half").unwrap();
        assert!(wrong_with(place, "song-3").unwrap().is_out);
    }
}
