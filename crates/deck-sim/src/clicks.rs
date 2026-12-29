//! Which buttons somebody used, for test sessions. The window only sends this while it was asked to.
//! It has the names of controls that we made up ourselves. Nothing that somebody played, named or typed is in it, and
//! it only goes to one file on this computer.

use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::{Error, ErrorKind, Result, Write};
use std::path::Path;
use ts_rs::TS;

const FILE: &str = "click-notes.jsonl";
/// About eight thousand presses, which is a few hours. After that nothing more is written.
const MOST: u64 = 1 << 20;
/// Our own names are all shorter. A longer text would be something else, so it is not written.
const LONGEST: usize = 60;

/// How something was pressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub enum ClickBy {
    Touch,
    Arrows,
    Key,
    Midi,
}

/// One press, or some of the same right after each other.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ClickNote {
    /// In milliseconds since 1970.
    #[ts(type = "number")]
    pub at: u64,
    pub page: String,
    /// The control. For an arrow it is the one that the frame came to.
    pub name: String,
    pub by: ClickBy,
    /// Which arrow it was, and whether it was held.
    pub arrow: Option<String>,
    /// Whether anything happened.
    pub did: bool,
    pub times: u32,
}

/// Where the notes are.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct ClickFile {
    pub path: String,
    #[ts(type = "number")]
    pub bytes: u64,
}

fn bytes(folder: &Path) -> Result<u64> {
    match fs::metadata(folder.join(FILE)) {
        Ok(about) => Ok(about.len()),
        Err(problem) if problem.kind() == ErrorKind::NotFound => Ok(0),
        Err(problem) => Err(problem),
    }
}

pub fn look(folder: &Path) -> Result<ClickFile> {
    Ok(ClickFile {
        path: folder.join(FILE).display().to_string(),
        bytes: bytes(folder)?,
    })
}

/// Adds these to the file. Says whether there was still room for them.
pub fn note(folder: &Path, notes: &[ClickNote]) -> Result<bool> {
    let is_ours = |text: &str| text.chars().count() <= LONGEST;
    let are_ours = |note: &ClickNote| {
        is_ours(&note.page) && is_ours(&note.name) && note.arrow.as_deref().is_none_or(is_ours)
    };
    if !notes.iter().all(are_ours) {
        return Err(Error::new(ErrorKind::InvalidInput, "a name is too long"));
    }
    let lines = notes.iter().map(serde_json::to_string);
    let text: String = lines.map(|line| Ok(line? + "\n")).collect::<Result<_>>()?;
    if bytes(folder)? + text.len() as u64 > MOST {
        return Ok(false);
    }
    fs::create_dir_all(folder)?;
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(folder.join(FILE))?;
    file.write_all(text.as_bytes())?;
    Ok(true)
}

pub fn throw_away(folder: &Path) -> Result<()> {
    match fs::remove_file(folder.join(FILE)) {
        Err(problem) if problem.kind() != ErrorKind::NotFound => Err(problem),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn press(name: &str) -> ClickNote {
        ClickNote {
            at: 1_766_000_000_000,
            page: "Main".into(),
            name: name.into(),
            by: ClickBy::Touch,
            arrow: None,
            did: true,
            times: 1,
        }
    }

    fn text(folder: &Path) -> String {
        fs::read_to_string(folder.join(FILE)).unwrap_or_default()
    }

    #[test]
    fn every_press_is_a_line_below_the_last_one() -> Result<()> {
        let place = tempfile::tempdir()?;
        let folder = place.path().join("not there yet");
        assert_eq!(look(&folder)?.bytes, 0);
        assert!(note(&folder, &[press("Shape")])?);
        assert!(note(&folder, &[press("Layers"), press("Undo")])?);
        let text = text(&folder);
        let lines: Vec<ClickNote> = text
            .lines()
            .map(serde_json::from_str)
            .collect::<serde_json::Result<_>>()?;
        assert_eq!(lines, [press("Shape"), press("Layers"), press("Undo")]);
        assert_eq!(look(&folder)?.bytes, text.len() as u64);
        Ok(())
    }

    #[test]
    fn nothing_is_written_when_it_is_full() -> Result<()> {
        let place = tempfile::tempdir()?;
        let many = vec![press("Shape"); 1_000];
        let rounds = (0..20)
            .take_while(|_| note(place.path(), &many).is_ok_and(|had_room| had_room))
            .count();
        assert!((3..20).contains(&rounds), "{rounds} rounds");
        let before = look(place.path())?.bytes;
        assert!(before <= MOST);
        assert!(!note(place.path(), &many)?);
        assert_eq!(look(place.path())?.bytes, before);
        Ok(())
    }

    #[test]
    fn a_text_that_is_not_one_of_our_names_is_refused() -> Result<()> {
        let place = tempfile::tempdir()?;
        let long = "x".repeat(LONGEST + 1);
        let notes = [press("Shape"), press(&long)];
        assert!(note(place.path(), &notes).is_err());
        assert_eq!(text(place.path()), "");
        let more = json!({ "at": 1, "page": "Main", "name": "Shape", "by": "touch", "arrow": null, "did": true, "times": 1, "song": "Mine" });
        assert!(serde_json::from_value::<ClickNote>(more).is_err());
        Ok(())
    }

    #[test]
    fn only_the_notes_are_thrown_away() -> Result<()> {
        let place = tempfile::tempdir()?;
        fs::write(place.path().join("song-1.json"), "{}")?;
        throw_away(place.path())?;
        note(place.path(), &[press("Shape")])?;
        throw_away(place.path())?;
        assert_eq!(look(place.path())?.bytes, 0);
        assert!(place.path().join("song-1.json").exists());
        Ok(())
    }
}
