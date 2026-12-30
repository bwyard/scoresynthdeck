//! The folders and sound files of this computer or deck, to pick a sample from. It only looks.

use deck_files::sound_file::ENDINGS;
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use ts_rs::TS;

/// More of them could not be found by hand, and take long to draw.
const MOST: usize = 400;
/// Sound files that can't be opened, so that nobody looks for them in vain.
const OTHERS: [&str; 5] = ["ogg", "m4a", "aac", "wma", "opus"];

/// Somewhere to begin.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export, rename = "Begin")]
pub struct Begin {
    pub name: String,
    pub path: String,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, TS)]
#[ts(export, rename = "Listed")]
#[serde(rename_all = "camelCase")]
pub struct Listed {
    /// Folders come first.
    is_file: bool,
    #[serde(skip)]
    order: String,
    name: String,
    path: String,
    #[ts(type = "number")]
    bytes: u64,
}

#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct Folder {
    name: String,
    path: String,
    /// The folder this one is in.
    up: Option<String>,
    entries: Vec<Listed>,
    /// How many more there are than are shown.
    more: usize,
    /// How many sound files there are that can't be opened.
    others: usize,
}

fn text(path: &Path) -> Option<String> {
    path.to_str().map(str::to_owned)
}

fn ending(path: &Path) -> String {
    let ending = path.extension().and_then(|ending| ending.to_str());
    ending.unwrap_or_default().to_lowercase()
}

fn name_of(path: &Path) -> String {
    let name = path.file_name().unwrap_or(path.as_os_str());
    name.to_string_lossy().into_owned()
}

fn begin(name: impl Into<String>, path: &Path) -> Option<Begin> {
    let name = name.into();
    let path = path.is_dir().then(|| text(path)).flatten()?;
    Some(Begin { name, path })
}

fn folders_in(place: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(place).into_iter().flatten().flatten();
    let mut folders: Vec<_> = entries
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    folders.sort();
    folders
}

/// USB sticks and other disks, where Linux and Windows put them.
fn disks() -> Vec<PathBuf> {
    if cfg!(windows) {
        let drives = ('D'..='Z').map(|letter| PathBuf::from(format!("{letter}:\\")));
        return drives.filter(|drive| drive.is_dir()).collect();
    }
    let user = std::env::var("USER").unwrap_or_default();
    ["/media", "/run/media"]
        .iter()
        .map(|place| Path::new(place).join(&user))
        .flat_map(|place| folders_in(&place))
        .collect()
}

/// Where somebody can begin to look. `own` is the folder of the songs.
pub fn begins(own: &Path) -> Vec<Begin> {
    let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"));
    let home = home.map(PathBuf::from);
    let inside = |name: &str| begin(name, &home.as_ref()?.join(name));
    [
        begin("Recordings of this deck", own),
        inside("Music"),
        inside("Downloads"),
        home.as_deref().and_then(|home| begin("Home", home)),
    ]
    .into_iter()
    .flatten()
    .chain(disks().iter().filter_map(|disk| begin(name_of(disk), disk)))
    .collect()
}

/// What is in a folder that can be opened. The rest is only counted.
pub fn look(folder: &Path) -> Result<Folder, String> {
    let in_words = |error: std::io::Error| format!("That folder can't be opened: {error}");
    let entries = fs::read_dir(folder).map_err(in_words)?;
    let mut others = 0;
    let mut listed: Vec<Listed> = entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let name = name_of(&path);
            if name.starts_with('.') || name.starts_with('$') {
                return None;
            }
            // This one follows a link to where it leads.
            let about = fs::metadata(&path).ok()?;
            others += usize::from(about.is_file() && OTHERS.contains(&ending(&path).as_str()));
            let is_file = about.is_file();
            let is_shown = about.is_dir() || (is_file && ENDINGS.contains(&ending(&path).as_str()));
            is_shown.then_some(())?;
            Some(Listed {
                is_file,
                order: name.to_lowercase(),
                name,
                path: text(&path)?,
                bytes: about.len(),
            })
        })
        .collect();
    listed.sort();
    let more = listed.len().saturating_sub(MOST);
    listed.truncate(MOST);
    Ok(Folder {
        name: name_of(folder),
        path: text(folder).ok_or("That folder has a name that can't be read")?,
        up: folder.parent().and_then(text),
        entries: listed,
        more,
        others,
    })
}

/// Everything in a file that somebody picked. A long one is refused before it is read.
pub fn read(file: &Path) -> Result<Vec<u8>, String> {
    let gone = |error: std::io::Error| format!("the file can't be read: {error}");
    let about = fs::metadata(file).map_err(gone)?;
    if !about.is_file() {
        return Err("this is no file".into());
    }
    if about.len() > deck_files::wav::MOST_BYTES {
        return Err(format!(
            "it is {} MB, and the most is {} MB",
            about.len() / 1_000_000,
            deck_files::wav::MOST_BYTES / 1_000_000
        ));
    }
    fs::read(file).map_err(gone)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_shows_what_can_be_opened_and_counts_the_rest() {
        let place = tempfile::tempdir().unwrap();
        for name in [
            "b.WAV",
            "a.wav",
            "c.Mp3",
            "d.flac",
            "e.aif",
            "song.ogg",
            "notes.txt",
            ".hidden.wav",
        ] {
            fs::write(place.path().join(name), b"12345").unwrap();
        }
        fs::create_dir(place.path().join("Drums")).unwrap();
        fs::create_dir(place.path().join("Bass.wav")).unwrap();
        let folder = look(place.path()).unwrap();
        let shown: Vec<_> = (folder.entries.iter())
            .map(|it| (it.name.as_str(), it.is_file))
            .collect();
        let expected = [
            ("Bass.wav", false),
            ("Drums", false),
            ("a.wav", true),
            ("b.WAV", true),
            ("c.Mp3", true),
            ("d.flac", true),
            ("e.aif", true),
        ];
        assert_eq!(shown, expected);
        assert_eq!((folder.others, folder.more), (1, 0));
        assert_eq!(
            folder.up.as_deref(),
            place.path().parent().and_then(Path::to_str)
        );
        assert_eq!(read(Path::new(&folder.entries[2].path)).unwrap(), b"12345");
    }

    #[test]
    fn a_folder_with_very_many_files_says_how_many_are_left_out() {
        let place = tempfile::tempdir().unwrap();
        for at in 0..MOST + 3 {
            fs::write(place.path().join(format!("{at}.wav")), b"").unwrap();
        }
        let folder = look(place.path()).unwrap();
        assert_eq!((folder.entries.len(), folder.more), (MOST, 3));
    }

    #[test]
    fn what_is_gone_or_no_file_says_so() {
        let place = tempfile::tempdir().unwrap();
        assert!(look(&place.path().join("gone")).is_err());
        assert!(read(&place.path().join("gone.wav")).is_err());
        assert_eq!(read(place.path()), Err("this is no file".into()));
        let long = fs::File::create(place.path().join("long.wav")).unwrap();
        long.set_len(deck_files::wav::MOST_BYTES + 1).unwrap();
        let problem = read(&place.path().join("long.wav")).unwrap_err();
        assert!(problem.contains("the most is"), "{problem}");
    }

    #[test]
    fn the_places_to_begin_are_there() {
        let place = tempfile::tempdir().unwrap();
        let begins = begins(place.path());
        assert_eq!(begins[0].name, "Recordings of this deck");
        assert!(
            begins
                .iter()
                .all(|begin| look(Path::new(&begin.path)).is_ok())
        );
    }
}
