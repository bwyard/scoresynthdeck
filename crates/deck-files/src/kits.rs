//! Drum kits: what the 16 pads play, under a name.

use crate::disk::Place;
use crate::samples::{bring, clean};
use crate::saved::{Result, TOO_NEW, alone, free_file, notes_file};
use deck_core::{Part, Rig, Sample, Song, Strip, first_parts, sample_of};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

const FOLDER: &str = "kits";
/// The pads as they are in a new song. It is always there.
pub const FIRST: &str = "First kit";
const FORMAT: u32 = 4;
/// A kit in which every effect is one ready one.
const RIGS: u32 = 3;
/// A kit without effects made of boxes.
const STRIPS: u32 = 2;
/// A kit that the mixer does nothing to, which the versions before the mixer can open too.
const FIRST_STRIPS: u32 = 1;
/// A larger file is no kit.
const MOST: u64 = 1 << 20;

/// Two at the same moment would write into the same file.
static WRITING: Mutex<()> = Mutex::new(());

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct Kit {
    format: u32,
    pub pads: Vec<Part>,
    /// Those that the pads play. The sound is in their own files.
    pub samples: Vec<Sample>,
    /// The effects of the song that they were in. Each pad says which one it goes through.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rigs: Vec<Rig>,
}

fn format_of(pads: &[Part], rigs: &[Rig]) -> u32 {
    if pads.iter().all(|pad| pad.strip == Strip::default()) {
        FIRST_STRIPS
    } else if pads.iter().all(|pad| pad.strip.through.rig == 0) {
        STRIPS
    } else if rigs.iter().any(Rig::needs_its_row) {
        FORMAT
    } else {
        RIGS
    }
}

impl Kit {
    /// The pads of this song, with the samples they need.
    pub fn of(song: &Song) -> Self {
        let pads: Vec<Part> = song.parts.iter().skip(1).copied().collect();
        let rigs = rigs_for(&pads, song);
        Self {
            format: format_of(&pads, &rigs),
            samples: samples_for(&pads, song),
            rigs,
            pads,
        }
    }

    fn first() -> Self {
        Self {
            format: FIRST_STRIPS,
            pads: first_parts().into_iter().skip(1).collect(),
            samples: Vec::new(),
            rigs: Vec::new(),
        }
    }

    /// What each pad gets, by its part.
    pub fn parts(&self) -> Vec<(u8, Part)> {
        (1..).zip(self.pads.iter().copied()).collect()
    }
}

/// The samples of this song that these parts play.
pub fn samples_for(parts: &[Part], song: &Song) -> Vec<Sample> {
    let is_used = |sample: &&Sample| parts.iter().any(|part| sample_of(part) == Some(sample.id));
    song.samples.iter().filter(is_used).cloned().collect()
}

/// The effects of this song that these parts go through, each with the number it has.
pub fn rigs_for(parts: &[Part], song: &Song) -> Vec<Rig> {
    let only = Song {
        parts: parts.to_vec(),
        rigs: song.rigs.clone(),
        ..Song::default()
    };
    only.without_unused_rigs().rigs
}

/// A song in which these parts play, and nothing else. Nothing when a file says what no part can be.
pub fn song_with(parts: Vec<Part>, samples: Vec<Sample>) -> Option<Song> {
    let song = Song {
        parts,
        samples,
        ..Song::default()
    };
    song.is_sound().then(|| song.with_needed_samples())
}

/// The names of all kits. The one of a new song is the first.
pub fn names(place: Place) -> Vec<String> {
    let files = place.names_in(FOLDER);
    let mut names: Vec<String> = files
        .iter()
        .filter_map(|file| file.strip_suffix(".json"))
        .filter(|name| clean(name) == *name)
        .map(str::to_owned)
        .collect();
    names.sort_by_key(|name| name.to_lowercase());
    [FIRST.to_owned()].into_iter().chain(names).collect()
}

/// Keeps a kit. One that had this name is only replaced when somebody says so, and its file stays under another name.
pub fn keep(place: Place, name: &str, kit: &Kit, replaces: bool) -> Result<String> {
    let name = clean(name);
    if name.is_empty() {
        return Err("It needs a name first".into());
    }
    if name.eq_ignore_ascii_case(FIRST) {
        return Err(format!("{FIRST} is always the one of a new song. Take another name").into());
    }
    let text = serde_json::to_string_pretty(kit)?;
    let _alone = alone(&WRITING);
    place.make()?;
    place.with_folder(FOLDER, |place| -> Result<()> {
        place.make()?;
        let file = notes_file(&name);
        if place.has(&file)? {
            if !replaces {
                return Err("There is a kit with this name already".into());
            }
            // A copy, so that the old one is in the list until the new one is whole.
            place.copy(&file, &name_away(place, &name)?)?;
        }
        place.write(
            &file,
            "kit.new",
            |file| Ok(file.write_all(text.as_bytes())?),
        )
    })?;
    Ok(name)
}

/// For a kit that is not in the list any more. It begins with a letter that no name can have.
fn name_away(place: Place, name: &str) -> Result<String> {
    free_file(place, &format!("~{name}"))
}

/// The one of a new song has no file.
fn check(place: Place, name: &str) -> Result<()> {
    let is_there = names(place).iter().skip(1).any(|known| known == name);
    let gone = || "that kit is not there any more".into();
    is_there.then_some(()).ok_or_else(gone)
}

/// Takes a kit off the list. Its file stays.
pub fn hide(place: Place, name: &str) -> Result<()> {
    let _alone = alone(&WRITING);
    check(place, name)?;
    place.with_folder(FOLDER, |place| {
        Ok(place.rename(&notes_file(name), &name_away(place, name)?)?)
    })
}

/// A kit with the sound of its samples, as far as they are there.
pub fn open(place: Place, name: &str) -> Result<Kit> {
    if name == FIRST {
        return Ok(Kit::first());
    }
    check(place, name)?;
    let text = place.with_folder(FOLDER, |place| place.read_up_to(&notes_file(name), MOST))?;
    let kit: Kit = serde_json::from_slice(&text).map_err(|_| "its file is damaged")?;
    if kit.format > FORMAT {
        return Err(TOO_NEW.into());
    }
    let keys = first_parts().into_iter().take(1);
    let parts = keys.chain(kit.pads.iter().copied()).collect();
    let song = song_with(parts, kit.samples).ok_or("its file is damaged")?;
    let samples = bring(place, song).samples;
    Ok(Kit { samples, ..kit })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pretend::{Goes, Pretend, tone};
    use crate::samples::keep as keep_sample;
    use deck_core::{BoxKind, Change, Cut, PADS, Play, RigChange, SAMPLE, Sent};
    use std::io::ErrorKind;
    use std::path::Path;

    fn song(place: Place) -> Song {
        let kept = keep_sample(place, "Kick", &tone(300, 0.05)).unwrap();
        let mut parts = first_parts();
        parts[2] = Part {
            sound: SAMPLE,
            stops: 0b10,
            sample: Some(Cut {
                id: kept.id,
                root: 60,
                fine: 0.0,
                play: Play::Once,
                backwards: false,
                piece: 3,
            }),
            ..parts[2]
        };
        crate::samples::bring(
            place,
            Song {
                parts: parts.to_vec(),
                samples: vec![Sample {
                    id: kept.id,
                    name: kept.name,
                    ..Sample::default()
                }],
                ..Song::default()
            },
        )
    }

    #[test]
    fn a_kit_comes_back_with_its_pads_and_samples() {
        let folder = tempfile::tempdir().unwrap();
        let place: Place = folder.path().into();
        assert_eq!(names(place), [FIRST]);
        let kit = Kit::of(&song(place));
        assert_eq!(keep(place, " My/kit ", &kit, false).unwrap(), "My kit");
        assert_eq!(names(place), [FIRST, "My kit"]);
        let opened = open(place, "My kit").unwrap();
        assert_eq!(opened, kit);
        assert_eq!(opened.samples[0].wave.frames(), 300);
        assert_eq!(
            (opened.parts().len(), opened.parts()[1].1.stops),
            (PADS, 0b10)
        );
        assert_eq!(open(place, FIRST).unwrap().samples, []);
    }

    #[test]
    fn a_kit_is_never_lost() {
        let folder = tempfile::tempdir().unwrap();
        let place: Place = folder.path().into();
        let kit = Kit::of(&song(place));
        keep(place, "One", &kit, false).unwrap();
        assert!(keep(place, "One", &Kit::first(), false).is_err());
        assert_eq!(open(place, "One").unwrap(), kit);
        keep(place, "One", &Kit::first(), true).unwrap();
        assert_eq!(open(place, "One").unwrap(), Kit::first());
        hide(place, "One").unwrap();
        assert_eq!(names(place), [FIRST]);
        assert!(open(place, "One").is_err() && hide(place, "One").is_err());
        assert!(hide(place, FIRST).is_err());
        let files = std::fs::read_dir(folder.path().join(FOLDER)).unwrap();
        assert_eq!(files.count(), 2);
    }

    #[test]
    fn a_kit_keeps_its_strips_and_only_then_needs_this_version() {
        let folder = tempfile::tempdir().unwrap();
        let place: Place = folder.path().into();
        let format = |song: &Song| {
            keep(place, "One", &Kit::of(song), true).unwrap();
            assert_eq!(open(place, "One").unwrap(), Kit::of(song));
            let file = folder.path().join(FOLDER).join("One.json");
            let text = std::fs::read_to_string(file).unwrap();
            [1, 2, 3, 4].map(|format| text.contains(&format!("\"format\": {format}")))
        };
        let mut song = Song::default();
        assert_eq!(format(&song), [true, false, false, false]);
        song.parts[5].strip.place = 0.2;
        assert_eq!(format(&song), [false, true, false, false]);
        song = song.changed(Change::Rig {
            rig: 0,
            how: RigChange::Ready { ready: Some(1) },
        });
        assert_eq!(format(&song), [false, true, false, false]);
        song.parts[5].strip.through.rig = 1;
        assert_eq!(format(&song), [false, false, true, false]);
        let put = |part| Change::Effects {
            what: Sent::Part { part },
            how: RigChange::Put {
                kind_of_box: BoxKind::Filter,
            },
        };
        // The row of the keys is not in the kit.
        song = song.changed(put(0));
        assert_eq!(format(&song), [false, false, true, false]);
        song = song.changed(put(6));
        assert_eq!(format(&song), [false, false, false, true]);
    }

    #[test]
    fn a_kit_that_is_replaced_is_the_old_or_the_new_one_whatever_goes_wrong() {
        fn place(disk: &Pretend) -> Place<'_> {
            Place::on(disk, Path::new("songs"))
        }
        let old = Kit::first();
        let mut new = Kit::first();
        new.pads[0].volume = 0.25;
        let disk = Pretend::empty();
        keep(place(&disk), "One", &old, false).unwrap();
        let replace = |disk: &Pretend| keep(place(disk), "One", &new, true);
        let steps = {
            let disk = disk.copy();
            disk.goes(Goes::Well);
            replace(&disk).unwrap();
            disk.steps()
        };
        for step in 0..=steps {
            let disk = disk.copy();
            disk.goes(Goes::WrongFrom(step, ErrorKind::StorageFull));
            assert_eq!(replace(&disk).is_ok(), step == steps);
            disk.goes(Goes::Well);
            for later in disk.after_a_power_cut().into_iter().chain([disk]) {
                assert_eq!(names(place(&later)), [FIRST, "One"], "step {step}");
                let found = open(place(&later), "One").unwrap();
                assert!(
                    found == new || (step < steps && found == old),
                    "step {step}"
                );
            }
        }
    }

    #[test]
    fn a_kit_needs_a_name_of_its_own() {
        let folder = tempfile::tempdir().unwrap();
        for name in ["", " / ", "first KIT"] {
            assert!(keep(folder.path().into(), name, &Kit::first(), true).is_err());
        }
    }

    #[test]
    fn a_kit_that_can_not_be_read_says_why() {
        let folder = tempfile::tempdir().unwrap();
        let place: Place = folder.path().into();
        keep(place, "One", &Kit::first(), false).unwrap();
        let file = folder.path().join(FOLDER).join("One.json");
        let text = std::fs::read_to_string(&file).unwrap();
        for (old, new, problem) in [
            ("\"format\": 1", "\"format\": 5", "newer version"),
            ("\"volume\": 0.5", "\"volume\": 50", "damaged"),
            ("pads", "bads", "damaged"),
        ] {
            assert!(text.contains(old), "{old}");
            std::fs::write(&file, text.replace(old, new)).unwrap();
            let why = open(place, "One").unwrap_err().to_string();
            assert!(why.contains(problem), "{why}");
        }
        let missing = Kit {
            samples: vec![Sample {
                id: 5,
                name: "Gone".into(),
                ..Sample::default()
            }],
            ..Kit::of(&song(place))
        };
        keep(place, "Two", &missing, false).unwrap();
        assert_eq!(open(place, "Two").unwrap().samples, []);
    }
}
