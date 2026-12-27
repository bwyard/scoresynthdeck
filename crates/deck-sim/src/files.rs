use crate::disk::{NewFile, Place};
use deck_core::{Layer, Song, Take, render, render_sides};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::error::Error;
use std::io::{BufWriter, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// How often a loop is played in the sound file. A song with parts is played once.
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
/// Goes up with every change to the file that an older app would lose. The first versions wrote no number.
const FORMAT: u32 = 3;
/// A song whose groups of sounds are as they begin, which the versions before the groups can open too.
const FIRST_MIX: u32 = 2;
/// The same with only one loop, which the versions before the parts can open too.
const ONE_LOOP: u32 = 1;

/// A larger file would fill the memory of a deck. No song that somebody made is near it: 80 000 notes fit in.
const MOST_NOTES: u64 = 32 << 20;
/// The longest round of the loop is 48 seconds, which is 74 MB from the best microphone.
const MOST_SOUND: u64 = 128 << 20;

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

/// What stands in the file next to the song.
#[derive(Deserialize, Serialize)]
struct Head {
    #[serde(default)]
    format: u32,
    /// The saved song that the one being made belongs to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    saved_as: Option<String>,
}

#[derive(Serialize)]
struct Page<'a> {
    #[serde(flatten)]
    head: Head,
    #[serde(flatten)]
    song: &'a Song,
}

/// All of a sound file is in memory while it is made. An hour would take 700 MB, and twice that when left
/// and right differ.
const MOST_MINUTES: f64 = 30.0;

/// A name that no song has yet. It is the time in seconds, or the next one that is free.
pub fn new_name<'a>(place: impl Into<Place<'a>>) -> Result<String> {
    free_name(place.into(), "song-", Duration::as_secs)
}

fn free_name(place: Place, begin: &str, count: fn(&Duration) -> u64) -> Result<String> {
    let now = count(&SystemTime::now().duration_since(UNIX_EPOCH)?);
    (now..u64::MAX)
        .map(|number| format!("{begin}{number}"))
        // One that can't be looked at may be there.
        .find_map(|name| match place.has(&notes_file(&name)) {
            Ok(true) => None,
            Ok(false) => Some(Ok(name)),
            Err(error) => Some(Err(error.into())),
        })
        .unwrap_or_else(|| Err("no name is free".into()))
}

fn is_song(name: &str) -> bool {
    name.starts_with("song-") && Path::new(name).file_name().is_some_and(|file| file == name)
}

fn notes_file(name: &str) -> String {
    format!("{name}.json")
}

fn take_file(take: &Take) -> String {
    format!("microphone-{}.wav", take.id)
}

/// The oldest format that keeps everything in this song.
fn format_of(song: &Song) -> u32 {
    if !song.has_first_mix() {
        FORMAT
    } else if song.is_arranged() {
        FIRST_MIX
    } else {
        ONE_LOOP
    }
}

fn write_notes(place: Place, name: &str, song: &Song, saved_as: Option<&str>) -> Result<()> {
    let head = Head {
        format: format_of(song),
        saved_as: saved_as.map(str::to_owned),
    };
    let text = serde_json::to_string(&Page { head, song })?;
    if text.len() as u64 > MOST_NOTES {
        return Err(format!("the song is larger than {} MB", MOST_NOTES >> 20).into());
    }
    place.write(&notes_file(name), &format!("{name}.new"), |file| {
        Ok(file.write_all(text.as_bytes())?)
    })
}

/// Writes sound into a file, a piece at a time.
fn write_wav<S: hound::Sample>(
    file: &mut dyn NewFile,
    spec: hound::WavSpec,
    sound: impl IntoIterator<Item = S>,
) -> Result<()> {
    let mut wav = hound::WavWriter::new(BufWriter::new(file), spec)?;
    sound.into_iter().try_for_each(|x| wav.write_sample(x))?;
    Ok(wav.finalize()?)
}

/// Writes what the microphone heard, unless that was done before. A recording never changes.
fn write_takes(place: Place, song: &Song) -> Result<()> {
    let _alone = WRITING_TAKES.lock().unwrap_or_else(PoisonError::into_inner);
    let takes = song.all_layers().filter_map(|layer| layer.take.as_ref());
    for take in takes.filter(|take| !take.sound.is_empty()) {
        let file = take_file(take);
        if place.has(&file)? {
            continue;
        }
        let new = format!("microphone-{}.new", take.id);
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: take.sample_rate,
            bits_per_sample: TAKE_BITS,
            sample_format: hound::SampleFormat::Float,
        };
        place.write(&file, &new, |file| {
            write_wav(file, spec, take.sound.iter().copied())
        })?;
    }
    Ok(())
}

fn sound_in(file: &[u8]) -> std::result::Result<Vec<f32>, hound::Error> {
    hound::WavReader::new(file)?.into_samples().collect()
}

/// What a take sounds like, or why it is silent.
fn take_sound(place: Place, take: &Take) -> std::result::Result<Vec<f32>, String> {
    let file = place.read_up_to(&take_file(take), MOST_SOUND);
    let file = file.map_err(|error| match error.kind() {
        ErrorKind::NotFound => "its file is gone".into(),
        _ => error.to_string(),
    })?;
    sound_in(&file)
        .ok()
        .filter(|sound| !sound.is_empty() && sound.iter().all(|x| x.is_finite()))
        .ok_or_else(|| "its file is damaged".into())
}

/// The sound of every take, by its number. A copied part has the same ones, which are read once. Without
/// its file a take is silent, so that the rest of the song still opens.
fn take_sounds(place: Place, song: &Song) -> BTreeMap<u64, Arc<[f32]>> {
    let takes = song.all_layers().filter_map(|layer| layer.take.as_ref());
    let takes: BTreeMap<_, _> = takes.map(|take| (take.id, take)).collect();
    let read = |take| take_sound(place, take).unwrap_or_default().into();
    takes
        .into_iter()
        .map(|(id, take)| (id, read(take)))
        .collect()
}

/// How many recordings of an open song are silent, and why.
pub fn silent<'a>(place: impl Into<Place<'a>>, song: &Song) -> Option<String> {
    let place = place.into();
    let takes = song.all_layers().filter_map(|layer| layer.take.as_ref());
    let empty = takes.filter(|take| take.sound.is_empty());
    let empty: BTreeMap<_, _> = empty.map(|take| (take.id, take)).collect();
    let problems = empty
        .into_values()
        .filter_map(|take| take_sound(place, take).err());
    let problems: Vec<_> = problems.collect();
    let why = problems.first()?;
    Some(match problems.len() {
        1 => format!("A recording in this song is silent: {why}"),
        count => format!("{count} recordings in this song are silent: {why}"),
    })
}

fn read(place: Place, name: &str) -> Result<(Song, Option<String>)> {
    let text = String::from_utf8(place.read_up_to(&notes_file(name), MOST_NOTES)?)?;
    let Head { format, saved_as } = serde_json::from_str(&text)?;
    if format > FORMAT {
        return Err("it was made with a newer version of Synth Deck".into());
    }
    let song: Song = serde_json::from_str(&text)?;
    if !song.is_sound() {
        return Err("the file is damaged".into());
    }
    let sounds = take_sounds(place, &song);
    let song = song.with_all_layers(|layer| Layer {
        take: layer.take.map(|take| Take {
            sound: sounds.get(&take.id).cloned().unwrap_or_default(),
            ..take
        }),
        ..layer
    });
    Ok((song, saved_as.filter(|name| is_song(name))))
}

/// Keeps the song that is being made, for the next start, and also where it is saved.
pub fn keep<'a>(place: impl Into<Place<'a>>, song: &Song, saved_as: Option<&str>) -> Result<()> {
    let place = place.into();
    place.make()?;
    write_takes(place, song)?;
    write_notes(place, CURRENT, song, saved_as)?;
    saved_as.map_or(Ok(()), |name| save(place, name, song))
}

/// Moves a song that can't be read out of the way of the next one, so that it is not lost. Gives its new name.
pub fn set_aside<'a>(place: impl Into<Place<'a>>) -> Result<String> {
    let place = place.into();
    let begin = format!("{CURRENT}-damaged-");
    let aside = notes_file(&free_name(place, &begin, Duration::as_secs)?);
    place.rename(&notes_file(CURRENT), &aside)?;
    Ok(aside)
}

/// Whether there is a song of the last time, also when it can't be read. What nobody can look at may be there.
pub fn has_kept<'a>(place: impl Into<Place<'a>>) -> bool {
    place.into().has(&notes_file(CURRENT)).unwrap_or(true)
}

/// The song that was being made the last time, and where it is saved.
pub fn kept<'a>(place: impl Into<Place<'a>>) -> Result<(Song, Option<String>)> {
    read(place.into(), CURRENT)
}

/// Puts a song in the list of saved ones.
pub fn save<'a>(place: impl Into<Place<'a>>, name: &str, song: &Song) -> Result<()> {
    let place = place.into();
    place.make()?;
    write_takes(place, song)?;
    write_notes(place, name, song, None)
}

/// Makes the sound file of a saved song. The one from before stays until the new one is whole. It has two
/// channels when something comes from only one side.
pub fn save_sound<'a>(place: impl Into<Place<'a>>, name: &str, song: Song) -> Result<()> {
    if song.minutes(TIMES) > MOST_MINUTES {
        return Err(format!("longer than {MOST_MINUTES} minutes. The song itself is kept").into());
    }
    let (channels, sound) = if song.has_sides() {
        (2, render_sides(&Arc::new(song), WAV.sample_rate, TIMES))
    } else {
        (1, render(&Arc::new(song), WAV.sample_rate, TIMES))
    };
    let file = format!("{name}.wav");
    let spec = hound::WavSpec { channels, ..WAV };
    let sound = sound.into_iter().map(|x| (x * LOUDEST) as i32);
    let new = format!("{file}.new");
    place
        .into()
        .write(&file, &new, |file| write_wav(file, spec, sound))
}

/// The names of the saved songs, newest first.
pub fn names<'a>(place: impl Into<Place<'a>>) -> Vec<String> {
    let mut names: Vec<String> = place
        .into()
        .names()
        .iter()
        .filter_map(|file| {
            let name = file.strip_suffix(".json")?;
            is_song(name).then(|| name.to_owned())
        })
        .collect();
    names.sort_unstable_by(|a, b| b.cmp(a));
    names
}

pub fn open<'a>(place: impl Into<Place<'a>>, name: &str) -> Result<Song> {
    let place = place.into();
    // Only names from the list, so that no other file can be asked for.
    if !names(place).iter().any(|known| known == name) {
        return Err("that song is not there any more".into());
    }
    Ok(read(place, name)?.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use deck_core::{
        Arpeggio, Arrange, Change, Chord, Easy, Effects, Levels, Mix, MixDial, Movement, Note,
        NoteChange, Output, Pace, Part, Scale, SectionName, Shape, SoundGroup, Source, Speakers,
        Strum,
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
        save(&folder, "song-1", &Song::default())?;
        save(&folder, "song-2", &beat())?;
        assert_eq!(names(&folder), ["song-2", "song-1"]);
        assert_eq!(open(&folder, "song-2")?, beat());
        Ok(())
    }

    #[test]
    fn the_sound_file_has_four_loops_that_can_be_heard() -> Result<()> {
        let place = tempfile::tempdir()?;
        save_sound(place.path(), "song-1", beat())?;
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

    const LEFT: Output = Output {
        group: SoundGroup::One,
        speakers: Speakers::Left,
    };

    #[test]
    fn the_sound_file_has_two_sides_when_something_comes_from_only_one() -> Result<()> {
        let place = tempfile::tempdir()?;
        let source = Source::Beat;
        let output = LEFT;
        save_sound(
            place.path(),
            "song-1",
            beat().changed(Change::Output { source, output }),
        )?;
        save_sound(place.path(), "song-2", beat())?;
        let read = |name: &str| -> Result<(u16, Vec<i32>)> {
            let mut wav = hound::WavReader::open(place.path().join(name))?;
            let sound = wav.samples().collect::<std::result::Result<_, _>>()?;
            Ok((wav.spec().channels, sound))
        };
        let (channels, wide) = read("song-1.wav")?;
        let (one, both) = read("song-2.wav")?;
        assert_eq!((channels, one), (2, 1));
        assert!(wide.iter().step_by(2).eq(both.iter()));
        assert!(wide.iter().skip(1).step_by(2).all(|x| *x == 0));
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
                .map(|_| threads.spawn(|| write_takes(place.path().into(), &song).is_ok()))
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
        keep(&folder, &Song::default(), None)?;
        keep(&folder, &beat(), None)?;
        assert_eq!(kept(&folder)?.0, beat());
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
        let takes = song.all_layers().filter_map(|layer| layer.take.as_ref());
        takes.flat_map(|take| take.sound.to_vec()).collect()
    }

    #[test]
    fn what_the_microphone_heard_is_saved_with_the_song() -> Result<()> {
        let place = tempfile::tempdir()?;
        save(place.path(), "song-1", &sung())?;
        assert_eq!(heard(&open(place.path(), "song-1")?), [0.25, -0.5]);
        keep(place.path(), &sung(), None)?;
        assert_eq!(heard(&kept(place.path())?.0), [0.25, -0.5]);
        assert_eq!(names(place.path()), ["song-1"]);
        Ok(())
    }

    #[test]
    fn a_song_is_saved_with_all_its_parts_and_what_was_sung_in_them() -> Result<()> {
        let place = tempfile::tempdir()?;
        let arrange = |how| Change::Arrange { how };
        let name = Some(SectionName::Chorus);
        let song = sung()
            .changed(arrange(Arrange::Copy))
            .changed(arrange(Arrange::Name { name }))
            .changed(Change::Bars { bars: 4 })
            .changed(arrange(Arrange::Times { place: 0, times: 3 }))
            .changed(arrange(Arrange::Open { section: 0 }));
        save(place.path(), "song-1", &song)?;
        let opened = open(place.path(), "song-1")?;
        assert_eq!(opened, song);
        assert_eq!(heard(&opened), [0.25, -0.5, 0.25, -0.5]);
        Ok(())
    }

    #[test]
    fn an_empty_layer_is_saved_as_any_other_and_makes_a_sound_file() -> Result<()> {
        let place = tempfile::tempdir()?;
        let song = beat().changed(Change::NewLayer);
        keep(place.path(), &song, Some("song-1"))?;
        assert_eq!(open(place.path(), "song-1")?, song);
        assert_eq!(kept(place.path())?.0, song);
        save_sound(place.path(), "song-1", song)?;
        assert!(place.path().join("song-1.wav").exists());
        // This is all that a layer had in the first version, which can still read it.
        let text = std::fs::read_to_string(place.path().join("song-1.json"))?;
        let saved: serde_json::Value = serde_json::from_str(&text)?;
        assert_eq!(
            saved["layers"],
            serde_json::json!([{ "muted": false, "notes": [] }])
        );
        assert_ne!(saved["format"], 2);
        Ok(())
    }

    #[test]
    fn a_new_layer_beside_the_first_group_is_saved_with_its_group_and_its_notes() -> Result<()> {
        let place = tempfile::tempdir()?;
        let add = NoteChange::Add {
            layer: 0,
            at: 240,
            length: 240,
            part: 0,
            note: 64,
        };
        let song = [
            Change::Output {
                source: Source::Keys,
                output: LEFT,
            },
            Change::NewLayer,
            Change::Note { how: add },
        ]
        .into_iter()
        .fold(beat(), Song::changed);
        save(place.path(), "song-1", &song)?;
        let opened = open(place.path(), "song-1")?;
        assert_eq!(opened, song);
        assert_eq!(opened.layers[0].output, LEFT);
        assert_eq!(opened.layers[0].notes.len(), 1);
        let text = std::fs::read_to_string(place.path().join("song-1.json"))?;
        assert!(text.contains("\"format\":3"));
        Ok(())
    }

    #[test]
    fn only_a_song_with_parts_needs_a_newer_version() -> Result<()> {
        let place = tempfile::tempdir()?;
        let format = |song: &Song| -> Result<bool> {
            save(place.path(), "song-1", song)?;
            let text = std::fs::read_to_string(place.path().join("song-1.json"))?;
            Ok(text.contains("\"format\":2"))
        };
        assert!(!format(&beat())?);
        assert!(format(
            &beat().changed(Change::Arrange { how: Arrange::Copy })
        )?);
        Ok(())
    }

    #[test]
    fn a_song_is_saved_with_its_groups_places_and_sliders() -> Result<()> {
        let place = tempfile::tempdir()?;
        let output = LEFT;
        let to = |source| Change::Output { source, output };
        let slide = |dial, value| Change::Mix { dial, value };
        let mut song = sung();
        for change in [
            to(Source::Layer { layer: 0 }),
            Change::Arrange { how: Arrange::Copy },
            to(Source::Beat),
            to(Source::Keys),
            to(Source::Theremin),
            slide(MixDial::Fade, 0.1),
            slide(MixDial::One, 0.2),
            slide(MixDial::Two, 0.3),
        ] {
            song = song.changed(change);
        }
        save(place.path(), "song-1", &song)?;
        let opened = open(place.path(), "song-1")?;
        assert_eq!(opened, song);
        let levels = Levels {
            fade: 0.1,
            one: 0.2,
            two: 0.3,
        };
        let mix = Mix {
            levels,
            beat: LEFT,
            keys: LEFT,
            theremin: LEFT,
        };
        assert_eq!(opened.mix, mix);
        assert!(opened.all_layers().all(|layer| layer.output == LEFT));
        let text = std::fs::read_to_string(place.path().join("song-1.json"))?;
        assert!(text.contains("\"format\":3"));
        std::fs::write(
            place.path().join("song-1.json"),
            text.replace("\"fade\":0.1", "\"fade\":1.1"),
        )?;
        assert!(open(place.path(), "song-1").is_err());
        Ok(())
    }

    #[test]
    fn a_song_that_never_used_the_groups_is_written_as_before() -> Result<()> {
        let place = tempfile::tempdir()?;
        save(place.path(), "song-1", &sung())?;
        let text = std::fs::read_to_string(place.path().join("song-1.json"))?;
        assert!(text.contains("\"format\":1"));
        assert!(!text.contains("mix") && !text.contains("output"));
        Ok(())
    }

    #[test]
    fn a_song_opens_without_a_recording_that_is_gone() -> Result<()> {
        let place = tempfile::tempdir()?;
        save(place.path(), "song-1", &sung())?;
        std::fs::write(place.path().join("microphone-5.wav"), "no sound")?;
        let song = open(place.path(), "song-1")?;
        assert_eq!((song.layers.len(), heard(&song)), (1, vec![]));
        Ok(())
    }

    #[test]
    fn a_recording_that_can_not_be_read_is_told_with_the_reason() -> Result<()> {
        let place = tempfile::tempdir()?;
        let file = place.path().join("microphone-5.wav");
        save(place.path(), "song-1", &sung())?;
        let told = || -> Result<Option<String>> {
            let place = place.path();
            Ok(silent(place, &open(place, "song-1")?))
        };
        assert_eq!(told()?, None);
        std::fs::write(&file, "no sound")?;
        let begins = "A recording in this song is silent: ";
        assert_eq!(told()?, Some(format!("{begins}its file is damaged")));
        std::fs::remove_file(&file)?;
        assert_eq!(told()?, Some(format!("{begins}its file is gone")));
        // It has no bytes in it, but it says that it is this long.
        std::fs::File::create(&file)?.set_len(MOST_SOUND + 1)?;
        let why = "the file is larger than 128 MB";
        assert_eq!(told()?, Some(format!("{begins}{why}")));
        Ok(())
    }

    #[test]
    fn many_silent_recordings_are_counted_and_a_copied_one_only_once() {
        let layer = |id| Layer {
            take: Some(Take {
                id,
                ticks: 100,
                sample_rate: 8_000,
                sound: Arc::from([]),
            }),
            ..Layer::default()
        };
        let song = Song {
            layers: vec![layer(1), layer(2), layer(1)],
            ..Song::default()
        };
        let told = silent(Path::new("there is no such folder"), &song);
        let wanted = "2 recordings in this song are silent: its file is gone";
        assert_eq!(told.as_deref(), Some(wanted));
    }

    #[test]
    fn a_song_that_is_too_large_is_not_opened_and_not_written_and_says_why() -> Result<()> {
        let place = tempfile::tempdir()?;
        let text = serde_json::to_string(&beat())?;
        let spaces = " ".repeat(MOST_NOTES as usize);
        std::fs::write(place.path().join("song-1.json"), text + &spaces)?;
        let problem = open(place.path(), "song-1").err().map(|e| e.to_string());
        assert_eq!(problem.as_deref(), Some("the file is larger than 32 MB"));

        let part = Song::default().parts[0];
        let note = |at| Note {
            at,
            length: 1,
            part: 0,
            note: 60,
            velocity: 0.5,
            voice: part,
        };
        let song = Song {
            layers: vec![Layer {
                notes: (0..250_000).map(note).collect(),
                ..Layer::default()
            }],
            ..Song::default()
        };
        let problem = save(place.path(), "song-2", &song).err();
        let problem = problem.map(|e| e.to_string());
        assert_eq!(problem.as_deref(), Some("the song is larger than 32 MB"));
        assert_eq!(names(place.path()), ["song-1"]);
        Ok(())
    }

    /// A song as the first version wrote it, before shapes, movement, effects, help and lines.
    fn oldest() -> serde_json::Value {
        let part = serde_json::json!({
            "sound": 3, "knobs": [0.1, 0.2, 0.3, 0.4], "note": 40, "volume": 0.6
        });
        let mut steps = vec![vec![None; 16]; 17];
        steps[2][5] = Some(40);
        serde_json::json!({
            "tempo": 125.0,
            "bars": 4,
            "parts": vec![part.clone(); 17],
            "steps": steps,
            "layers": [{
                "muted": true,
                "notes": [{
                    "at": 480, "length": 100, "part": 1, "note": 40, "velocity": 0.5, "voice": part
                }]
            }]
        })
    }

    #[test]
    fn a_song_from_the_first_version_opens_with_everything_in_it() -> Result<()> {
        let place = tempfile::tempdir()?;
        std::fs::write(place.path().join("song-1.json"), oldest().to_string())?;
        let song = open(place.path(), "song-1")?;
        let part = Part {
            sound: 3,
            knobs: [0.1, 0.2, 0.3, 0.4],
            note: 40,
            volume: 0.6,
            shape: Shape::default(),
            movement: Movement::default(),
        };
        let note = Note {
            at: 480,
            length: 100,
            part: 1,
            note: 40,
            velocity: 0.5,
            voice: part,
        };
        let mut steps = Song::default().steps;
        steps[2][5] = Some(40);
        let wanted = Song {
            tempo: 125.0,
            bars: 4,
            parts: vec![part; 17],
            steps,
            layers: vec![Layer {
                muted: true,
                notes: vec![note],
                take: None,
                lines: vec![],
                output: Output::default(),
            }],
            effects: Effects::default(),
            easy: Easy::default(),
            ..Song::default()
        };
        assert_eq!(song, wanted);
        // Everything is at full, from both speakers, as it was then.
        assert!(song.has_first_mix() && !song.has_sides());
        assert_eq!(song.mix.levels, Levels::default());
        Ok(())
    }

    /// A folder in the place of the new file stops the writing, like a full disk does.
    #[test]
    fn a_song_that_can_not_be_written_leaves_the_old_one_whole() -> Result<()> {
        let place = tempfile::tempdir()?;
        let folder = place.path();
        keep(folder, &beat(), None)?;
        save(folder, "song-1", &beat())?;
        for name in ["current.new", "song-1.new"] {
            std::fs::create_dir(folder.join(name))?;
        }
        assert!(keep(folder, &sung(), None).is_err());
        assert!(save(folder, "song-1", &sung()).is_err());
        assert_eq!(kept(folder)?.0, beat());
        assert_eq!(open(folder, "song-1")?, beat());
        Ok(())
    }

    #[test]
    fn a_folder_that_can_not_be_made_is_reported() -> Result<()> {
        let place = tempfile::tempdir()?;
        let folder = place.path().join("a file");
        std::fs::write(&folder, "")?;
        assert!(keep(&folder, &beat(), None).is_err());
        assert!(save(&folder, "song-1", &beat()).is_err());
        Ok(())
    }

    #[test]
    fn a_song_is_not_written_down_without_its_recording() -> Result<()> {
        let place = tempfile::tempdir()?;
        let folder = place.path();
        std::fs::create_dir(folder.join("microphone-5.new"))?;
        assert!(save(folder, "song-1", &sung()).is_err());
        assert!(keep(folder, &sung(), None).is_err());
        assert_eq!(names(folder), Vec::<String>::new());
        assert!(kept(folder).is_err());
        Ok(())
    }

    #[test]
    fn a_recording_that_is_gone_from_memory_does_not_replace_its_file() -> Result<()> {
        let place = tempfile::tempdir()?;
        let folder = place.path();
        save(folder, "song-1", &sung())?;
        let mut silent = sung();
        silent.layers[0].take = silent.layers[0].take.take().map(|take| Take {
            sound: vec![].into(),
            ..take
        });
        keep(folder, &silent, None)?;
        assert_eq!(heard(&open(folder, "song-1")?), [0.25, -0.5]);
        std::fs::remove_file(folder.join("microphone-5.wav"))?;
        keep(folder, &silent, None)?;
        assert!(!folder.join("microphone-5.wav").exists());
        Ok(())
    }

    #[test]
    fn a_recording_with_impossible_numbers_is_silent() -> Result<()> {
        let place = tempfile::tempdir()?;
        let mut song = sung();
        song.layers[0].take = song.layers[0].take.take().map(|take| Take {
            sound: vec![0.5, f32::NAN].into(),
            ..take
        });
        save(place.path(), "song-1", &song)?;
        assert_eq!(heard(&open(place.path(), "song-1")?), Vec::<f32>::new());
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
        save(&folder, "song-1", &beat())?;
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
        save(place.path(), "song-1", &song)?;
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
        save(place.path(), "song-1", &song)?;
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
        save(place.path(), "song-1", &song)?;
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
        save(place.path(), "song-1", &song)?;
        assert_eq!(open(place.path(), "song-1")?, song);
        let part = format!(",\"easy\":{}", serde_json::to_string(&easy)?);
        let old = serde_json::to_string(&song)?.replace(&part, "");
        assert!(!old.contains("easy"));
        std::fs::write(place.path().join("song-2.json"), old)?;
        assert_eq!(open(place.path(), "song-2")?, beat());
        Ok(())
    }

    #[test]
    fn a_song_from_a_newer_version_is_refused_and_left_whole() -> Result<()> {
        let place = tempfile::tempdir()?;
        let file = place.path().join("song-1.json");
        save(place.path(), "song-1", &beat())?;
        let text = std::fs::read_to_string(&file)?;
        let newer = text.replace("\"format\":1", "\"format\":4");
        assert_ne!(text, newer);
        std::fs::write(&file, &newer)?;
        let problem = open(place.path(), "song-1").err().map(|e| e.to_string());
        assert!(problem.is_some_and(|text| text.contains("newer version")));
        assert_eq!(std::fs::read_to_string(&file)?, newer);
        Ok(())
    }

    #[test]
    fn a_saved_song_that_is_being_made_keeps_its_changes_in_both_places() -> Result<()> {
        let place = tempfile::tempdir()?;
        keep(place.path(), &beat(), Some("song-1"))?;
        assert_eq!(kept(place.path())?, (beat(), Some("song-1".into())));
        assert_eq!(open(place.path(), "song-1")?, beat());
        Ok(())
    }

    #[test]
    fn a_song_only_ever_saves_itself_as_a_song_in_the_folder() -> Result<()> {
        let place = tempfile::tempdir()?;
        for name in ["../song-1", "song-/../../x", "settings"] {
            write_notes(place.path().into(), CURRENT, &beat(), Some(name))?;
            assert_eq!(kept(place.path())?.1, None, "{name}");
        }
        Ok(())
    }

    #[test]
    fn two_songs_in_the_same_second_get_different_names() -> Result<()> {
        let place = tempfile::tempdir()?;
        for _ in 0..3 {
            save(place.path(), &new_name(place.path())?, &beat())?;
        }
        assert_eq!(names(place.path()).len(), 3);
        Ok(())
    }

    #[test]
    fn a_sound_file_that_can_not_be_made_leaves_the_old_one() -> Result<()> {
        let place = tempfile::tempdir()?;
        save_sound(place.path(), "song-1", beat())?;
        let sound = std::fs::read(place.path().join("song-1.wav"))?;
        std::fs::create_dir(place.path().join("song-1.wav.new"))?;
        assert!(save_sound(place.path(), "song-1", Song::default()).is_err());
        assert_eq!(std::fs::read(place.path().join("song-1.wav"))?, sound);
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
