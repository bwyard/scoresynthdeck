use deck_core::{Song, render};
use std::error::Error;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

/// How often the loop is played in the sound file.
const TIMES: u16 = 4;
const WAV: hound::WavSpec = hound::WavSpec {
    channels: 1,
    sample_rate: 48_000,
    bits_per_sample: 24,
    sample_format: hound::SampleFormat::Int,
};
/// The song that is being made. It is not in the list of saved songs.
const CURRENT: &str = "current";
const LOUDEST: f32 = 8_388_607.0;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// `SYNTH_DECK_FOLDER`, or a folder in Music.
pub fn folder() -> Result<PathBuf> {
    let from = |name| std::env::var_os(name).map(PathBuf::from);
    from("SYNTH_DECK_FOLDER")
        .or_else(|| {
            let home = from("USERPROFILE").or_else(|| from("HOME"))?;
            Some(home.join("Music").join("Synth Deck"))
        })
        .ok_or_else(|| "no home folder".into())
}

pub fn name_for_now() -> Result<String> {
    let seconds = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    Ok(format!("song-{seconds}"))
}

fn notes_file(folder: &Path, name: &str) -> PathBuf {
    folder.join(format!("{name}.json"))
}

fn read(file: &Path) -> Result<Song> {
    let song: Song = serde_json::from_str(&std::fs::read_to_string(file)?)?;
    song.is_sound()
        .then_some(song)
        .ok_or_else(|| "the file is damaged".into())
}

/// Keeps the song that is being made, for the next start.
pub fn keep(folder: &Path, song: &Song) -> Result<()> {
    std::fs::create_dir_all(folder)?;
    // Written beside the old one first, so that a power cut never leaves half a song.
    let new = folder.join("current.new");
    std::fs::write(&new, serde_json::to_string(song)?)?;
    Ok(std::fs::rename(new, notes_file(folder, CURRENT))?)
}

/// The song that was being made the last time.
pub fn kept(folder: &Path) -> Result<Song> {
    read(&notes_file(folder, CURRENT))
}

/// Saves a song as sound and as notes.
pub fn save(folder: &Path, name: &str, song: Song) -> Result<()> {
    std::fs::create_dir_all(folder)?;
    std::fs::write(notes_file(folder, name), serde_json::to_string(&song)?)?;
    let mut wav = hound::WavWriter::create(folder.join(format!("{name}.wav")), WAV)?;
    render(&Arc::new(song), WAV.sample_rate, TIMES)
        .into_iter()
        .try_for_each(|x| wav.write_sample((x * LOUDEST) as i32))?;
    Ok(wav.finalize()?)
}

/// The names of the saved songs, newest first.
pub fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .filter_map(|file| {
            let name = file.ok()?.file_name().into_string().ok()?;
            let name = name.strip_suffix(".json")?;
            name.starts_with("song-").then(|| name.to_owned())
        })
        .collect();
    names.sort_unstable_by(|a, b| b.cmp(a));
    names
}

pub fn open(folder: &Path, name: &str) -> Result<Song> {
    // Only names from the list, so that no other file can be asked for.
    if !names(folder).iter().any(|known| known == name) {
        return Err("that song is not there any more".into());
    }
    read(&notes_file(folder, name))
}

#[cfg(test)]
mod tests {
    use super::*;
    use deck_core::Change;

    fn beat() -> Song {
        Song::default().changed(Change::Step {
            part: 1,
            step: 0,
            note: Some(33),
        })
    }

    #[test]
    fn a_saved_song_is_listed_newest_first_and_opens_the_same() -> Result<()> {
        let place = tempfile::tempdir()?;
        let folder = place.path().join("not made yet");
        save(&folder, "song-1", Song::default())?;
        save(&folder, "song-2", beat())?;
        assert_eq!(names(&folder), ["song-2", "song-1"]);
        assert_eq!(open(&folder, "song-2")?, beat());
        Ok(())
    }

    #[test]
    fn the_sound_file_has_four_loops_that_can_be_heard() -> Result<()> {
        let place = tempfile::tempdir()?;
        save(place.path(), "song-1", beat())?;
        let mut wav = hound::WavReader::open(place.path().join("song-1.wav"))?;
        assert_eq!(wav.spec(), WAV);
        let loop_seconds = 4.8;
        let seconds = f64::from(wav.duration()) / f64::from(WAV.sample_rate);
        assert!(seconds > 4.0 * loop_seconds - 0.1, "{seconds}");
        let loudest = wav
            .samples::<i32>()
            .filter_map(std::result::Result::ok)
            .max();
        assert!(loudest > Some(100_000));
        Ok(())
    }

    #[test]
    fn the_song_being_made_is_kept_apart_from_the_saved_ones() -> Result<()> {
        let place = tempfile::tempdir()?;
        let folder = place.path().join("not made yet");
        assert!(kept(&folder).is_err());
        keep(&folder, &Song::default())?;
        keep(&folder, &beat())?;
        assert_eq!(kept(&folder)?, beat());
        assert_eq!(names(&folder), Vec::<String>::new());
        assert!(!folder.join("current.new").exists());
        Ok(())
    }

    #[test]
    fn a_missing_folder_has_no_songs() {
        assert_eq!(
            names(Path::new("there is no such folder")),
            Vec::<String>::new()
        );
    }

    #[test]
    fn only_songs_in_the_folder_can_be_opened() -> Result<()> {
        let place = tempfile::tempdir()?;
        let folder = place.path().join("songs");
        save(&folder, "song-1", beat())?;
        std::fs::copy(folder.join("song-1.json"), place.path().join("song-9.json"))?;
        assert!(open(&folder, "../song-9").is_err());
        assert!(open(&folder, "song-2").is_err());
        Ok(())
    }

    #[test]
    fn a_damaged_file_is_refused() -> Result<()> {
        let place = tempfile::tempdir()?;
        let faster = serde_json::to_string(&beat())?.replace("100.0", "9000.0");
        std::fs::write(place.path().join("song-1.json"), "{")?;
        std::fs::write(place.path().join("song-2.json"), faster)?;
        assert!(open(place.path(), "song-1").is_err());
        assert!(open(place.path(), "song-2").is_err());
        Ok(())
    }
}
