use deck_core::{Song, render};
use std::error::Error;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

/// How often the loop is played in the sound file.
const TIMES: u16 = 4;
const SAMPLE_RATE: u32 = 48_000;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// `SYNTH_DECK_FOLDER`, or a folder in Music.
fn folder() -> Result<PathBuf> {
    if let Some(chosen) = std::env::var_os("SYNTH_DECK_FOLDER") {
        return Ok(PathBuf::from(chosen));
    }
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .ok_or("no home folder")?;
    Ok(PathBuf::from(home).join("Music").join("Synth Deck"))
}

/// Saves a song as sound and as notes, and gives its name.
pub fn save(song: Song) -> Result<String> {
    let folder = folder()?;
    std::fs::create_dir_all(&folder)?;
    let seconds = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let name = format!("song-{seconds}");
    std::fs::write(
        folder.join(format!("{name}.json")),
        serde_json::to_string(&song)?,
    )?;
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: SAMPLE_RATE,
        bits_per_sample: 24,
        sample_format: hound::SampleFormat::Int,
    };
    let mut wav = hound::WavWriter::create(folder.join(format!("{name}.wav")), spec)?;
    for x in render(&Arc::new(song), SAMPLE_RATE, TIMES) {
        wav.write_sample((x * 8_388_607.0) as i32)?;
    }
    wav.finalize()?;
    Ok(name)
}

/// The names of the saved songs, newest first.
pub fn names() -> Vec<String> {
    let files = folder()
        .ok()
        .and_then(|folder| std::fs::read_dir(folder).ok());
    let mut names: Vec<String> = files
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

pub fn open(name: &str) -> Result<Song> {
    if !names().iter().any(|known| known == name) {
        return Err("that song is not there any more".into());
    }
    let song: Song = serde_json::from_str(&std::fs::read_to_string(
        folder()?.join(format!("{name}.json")),
    )?)?;
    if song.is_sound() {
        Ok(song)
    } else {
        Err("the file is damaged".into())
    }
}
