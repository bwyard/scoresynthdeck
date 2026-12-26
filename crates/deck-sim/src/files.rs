use deck_core::{Layer, Song, Take, render};
use std::error::Error;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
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
const TAKE_BITS: u16 = 32;
const LOUDEST: f32 = 8_388_607.0;

/// The song is saved by hand and by itself, maybe at the same moment.
static WRITING_TAKES: Mutex<()> = Mutex::new(());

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

fn take_file(folder: &Path, take: &Take) -> PathBuf {
    folder.join(format!("microphone-{}.wav", take.id))
}

/// Writes what the microphone heard, unless that was done before. A recording never changes.
fn write_takes(folder: &Path, song: &Song) -> Result<()> {
    let _alone = WRITING_TAKES.lock().unwrap_or_else(PoisonError::into_inner);
    let takes = song.layers.iter().filter_map(|layer| layer.take.as_ref());
    for take in takes.filter(|take| !take.sound.is_empty()) {
        let file = take_file(folder, take);
        if file.exists() {
            continue;
        }
        let new = file.with_extension("new");
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: take.sample_rate,
            bits_per_sample: TAKE_BITS,
            sample_format: hound::SampleFormat::Float,
        };
        let mut wav = hound::WavWriter::create(&new, spec)?;
        take.sound.iter().try_for_each(|x| wav.write_sample(*x))?;
        wav.finalize()?;
        std::fs::rename(new, file)?;
    }
    Ok(())
}

fn take_sound(file: &Path) -> Result<Vec<f32>> {
    let sound: std::result::Result<Vec<f32>, _> =
        hound::WavReader::open(file)?.into_samples().collect();
    let sound = sound?;
    sound
        .iter()
        .all(|x| x.is_finite())
        .then_some(sound)
        .ok_or_else(|| "the recording is damaged".into())
}

/// The take with its sound. Without its file it is silent, so that the rest of the song still opens.
fn with_sound(folder: &Path, take: &Take) -> Take {
    Take {
        sound: take_sound(&take_file(folder, take))
            .unwrap_or_default()
            .into(),
        ..take.clone()
    }
}

fn read(folder: &Path, name: &str) -> Result<Song> {
    let song: Song = serde_json::from_str(&std::fs::read_to_string(notes_file(folder, name))?)?;
    if !song.is_sound() {
        return Err("the file is damaged".into());
    }
    let layers = song.layers.into_iter().map(|layer| Layer {
        take: layer.take.map(|take| with_sound(folder, &take)),
        ..layer
    });
    Ok(Song {
        layers: layers.collect(),
        ..song
    })
}

/// Keeps the song that is being made, for the next start.
pub fn keep(folder: &Path, song: &Song) -> Result<()> {
    std::fs::create_dir_all(folder)?;
    write_takes(folder, song)?;
    // Written beside the old one first, so that a power cut never leaves half a song.
    let new = folder.join("current.new");
    std::fs::write(&new, serde_json::to_string(song)?)?;
    Ok(std::fs::rename(new, notes_file(folder, CURRENT))?)
}

/// The song that was being made the last time.
pub fn kept(folder: &Path) -> Result<Song> {
    read(folder, CURRENT)
}

/// Saves a song as sound and as notes.
pub fn save(folder: &Path, name: &str, song: Song) -> Result<()> {
    std::fs::create_dir_all(folder)?;
    write_takes(folder, &song)?;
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
    read(folder, name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use deck_core::{
        Arpeggio, Change, Chord, Easy, Effects, Movement, Note, Pace, Scale, Shape, Strum,
    };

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
    fn a_recording_can_be_written_twice_at_the_same_moment() -> Result<()> {
        let place = tempfile::tempdir()?;
        let take = Take {
            id: 5,
            ticks: 100,
            sample_rate: 8_000,
            sound: vec![0.25; 100_000].into(),
        };
        let song = Song {
            layers: vec![Layer {
                muted: false,
                notes: vec![],
                take: Some(take),
                ..Layer::default()
            }],
            ..Song::default()
        };
        let went_well = std::thread::scope(|threads| {
            let writers: Vec<_> = (0..8)
                .map(|_| threads.spawn(|| write_takes(place.path(), &song).is_ok()))
                .collect();
            writers
                .into_iter()
                .all(|writer| writer.join().unwrap_or(false))
        });
        assert!(went_well);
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

    fn sung() -> Song {
        let take = Take {
            id: 5,
            ticks: 100,
            sample_rate: 44_100,
            sound: vec![0.25, -0.5].into(),
        };
        let layer = Layer {
            take: Some(take),
            ..Layer::default()
        };
        Song {
            layers: vec![layer],
            ..Song::default()
        }
    }

    fn heard(song: &Song) -> Vec<f32> {
        let takes = song.layers.iter().filter_map(|layer| layer.take.as_ref());
        takes.flat_map(|take| take.sound.to_vec()).collect()
    }

    #[test]
    fn what_the_microphone_heard_is_saved_with_the_song() -> Result<()> {
        let place = tempfile::tempdir()?;
        save(place.path(), "song-1", sung())?;
        assert_eq!(heard(&open(place.path(), "song-1")?), [0.25, -0.5]);
        keep(place.path(), &sung())?;
        assert_eq!(heard(&kept(place.path())?), [0.25, -0.5]);
        assert_eq!(names(place.path()), ["song-1"]);
        Ok(())
    }

    #[test]
    fn a_song_opens_without_a_recording_that_is_gone() -> Result<()> {
        let place = tempfile::tempdir()?;
        save(place.path(), "song-1", sung())?;
        std::fs::write(place.path().join("microphone-5.wav"), "no sound")?;
        let song = open(place.path(), "song-1")?;
        assert_eq!((song.layers.len(), heard(&song)), (1, vec![]));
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

    fn shaped(shape: Shape) -> Song {
        let mut song = beat();
        song.parts[1].shape = shape;
        let note = Note {
            at: 0,
            length: 100,
            part: 1,
            note: 33,
            velocity: 0.5,
            voice: song.parts[1],
        };
        Song {
            layers: vec![Layer {
                notes: vec![note],
                ..Layer::default()
            }],
            ..song
        }
    }

    #[test]
    fn a_song_is_saved_with_its_shapes() -> Result<()> {
        let place = tempfile::tempdir()?;
        let song = shaped(Shape {
            attack: 0.1,
            release: 0.2,
            cutoff: 0.3,
            resonance: 0.4,
        });
        save(place.path(), "song-1", song.clone())?;
        assert_eq!(open(place.path(), "song-1")?, song);
        Ok(())
    }

    #[test]
    fn a_song_from_before_there_were_shapes_still_opens() -> Result<()> {
        let place = tempfile::tempdir()?;
        let song = shaped(Shape::default());
        let shape = format!(",\"shape\":{}", serde_json::to_string(&Shape::default())?);
        let old = serde_json::to_string(&song)?.replace(&shape, "");
        assert!(!old.contains("shape"));
        std::fs::write(place.path().join("song-1.json"), old)?;
        assert_eq!(open(place.path(), "song-1")?, song);
        Ok(())
    }

    #[test]
    fn the_movement_is_saved_and_older_songs_have_none() -> Result<()> {
        let place = tempfile::tempdir()?;
        let movement = Movement {
            what: 0.1,
            amount: 0.2,
            speed: 0.3,
            kind: 0.4,
        };
        let mut song = beat();
        song.parts[1].movement = movement;
        save(place.path(), "song-1", song.clone())?;
        assert_eq!(open(place.path(), "song-1")?, song);
        let part = |movement| {
            serde_json::Result::Ok(format!(
                ",\"movement\":{}",
                serde_json::to_string(&movement)?
            ))
        };
        let old = serde_json::to_string(&song)?
            .replace(&part(movement)?, "")
            .replace(&part(Movement::default())?, "");
        assert!(!old.contains("movement"));
        std::fs::write(place.path().join("song-2.json"), old)?;
        assert_eq!(open(place.path(), "song-2")?, beat());
        Ok(())
    }

    #[test]
    fn the_effects_are_saved_and_older_songs_have_none() -> Result<()> {
        let place = tempfile::tempdir()?;
        let effects = Effects {
            echo: 0.1,
            echo_time: 0.2,
            reverb: 0.3,
            room: 0.4,
        };
        let song = Song { effects, ..beat() };
        save(place.path(), "song-1", song.clone())?;
        assert_eq!(open(place.path(), "song-1")?, song);
        let part = format!(",\"effects\":{}", serde_json::to_string(&effects)?);
        let old = serde_json::to_string(&song)?.replace(&part, "");
        assert!(!old.contains("effects"));
        std::fs::write(place.path().join("song-2.json"), old)?;
        assert_eq!(open(place.path(), "song-2")?, beat());
        Ok(())
    }

    #[test]
    fn how_the_keys_are_played_is_saved_and_older_songs_have_no_help() -> Result<()> {
        let place = tempfile::tempdir()?;
        let easy = Easy {
            scale: Scale::Ryukyu,
            home: 9,
            chord: Chord::Wide,
            strum: Strum::Slow,
            arpeggio: Arpeggio::UpDown,
            pace: Pace::Three,
        };
        let song = beat().changed(Change::Easy { easy });
        save(place.path(), "song-1", song.clone())?;
        assert_eq!(open(place.path(), "song-1")?, song);
        let part = format!(",\"easy\":{}", serde_json::to_string(&easy)?);
        let old = serde_json::to_string(&song)?.replace(&part, "");
        assert!(!old.contains("easy"));
        std::fs::write(place.path().join("song-2.json"), old)?;
        assert_eq!(open(place.path(), "song-2")?, beat());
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
