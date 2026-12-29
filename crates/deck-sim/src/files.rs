use crate::disk::{NewFile, Place};
use crate::samples;
use deck_core::{Layer, Sample, Song, Take, render, render_sides};
use serde::de::DeserializeOwned;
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
const FORMAT: u32 = 8;
/// A song without the second lot of sounds of Score and without effects made of boxes, in which nobody typed the name of
/// a part and no knob turns by itself.
const CHANCE: u32 = 7;
/// A song in which every note always plays, with the pitch it was made with.
const MIXER: u32 = 6;
/// A song in which the mixer does nothing, every note of the beat is on one of the 16 steps, and no layers belong
/// together.
const SAMPLES: u32 = 5;
/// A song without samples, and without pads that stop others. It can have new synths, which an older app does not
/// have either.
///
/// Loops with a length of their own and our own synths share this number, so they have to be released together:
/// a version with only one of them would open a song with the other, and call it damaged.
const LEVELS: u32 = 4;
/// A song without anything that came after the groups of sounds.
const GROUPS: u32 = 3;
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

pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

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
#[derive(Default, Deserialize, Serialize)]
pub struct Head {
    #[serde(default)]
    pub format: u32,
    /// The saved song that the one being made belongs to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    saved_as: Option<String>,
    /// What a kept loop or sound is called.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// What a file is of, which is how its name begins.
#[derive(Clone, Copy)]
pub enum Saved {
    Song,
    Loop,
    Sound,
}

impl Saved {
    pub fn start(self) -> &'static str {
        match self {
            Self::Song => "song-",
            Self::Loop => "loop-",
            Self::Sound => "sound-",
        }
    }

    fn gone(self) -> &'static str {
        match self {
            Self::Song => "that song is not there any more",
            Self::Loop => "that loop is not there any more",
            Self::Sound => "that sound is not there any more",
        }
    }

    fn has(self, name: &str) -> bool {
        name.starts_with(self.start())
            && Path::new(name).file_name().is_some_and(|file| file == name)
    }
}

/// Whether something in a list of names can be the name of one of these.
pub fn is_name(kind: Saved, name: &str) -> bool {
    kind.has(name)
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

/// A name that nothing has yet. It is the time in seconds, or the next one that is free.
pub fn new_name<'a>(place: impl Into<Place<'a>>, kind: Saved) -> Result<String> {
    free_name(place.into(), kind.start(), Duration::as_secs)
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

pub(crate) fn notes_file(name: &str) -> String {
    format!("{name}.json")
}

fn take_file(take: &Take) -> String {
    format!("microphone-{}.wav", take.id)
}

/// The oldest format that keeps everything in this song.
fn format_of(song: &Song) -> u32 {
    if song.has_second_lot() || song.has_own_names() || song.has_sweeps() || !song.has_no_rigs() {
        FORMAT
    } else if song.has_extras() {
        CHANCE
    } else if !song.has_first_mixer() || song.has_hits_between() || song.has_layers_together() {
        MIXER
    } else if !song.has_no_samples() {
        SAMPLES
    } else if !song.has_first_levels()
        || !song.has_first_sounds()
        || song.has_only_here()
        || song.has_rounds()
        || song.has_endings()
        || song.has_swing()
    {
        LEVELS
    } else if !song.has_first_mix() {
        GROUPS
    } else if song.is_arranged() {
        FIRST_MIX
    } else {
        ONE_LOOP
    }
}

fn write_notes(place: Place, name: &str, song: &Song, head: Head) -> Result<()> {
    let head = Head {
        format: format_of(song),
        ..head
    };
    let text = serde_json::to_string(&Page { head, song })?;
    if text.len() as u64 > MOST_NOTES {
        return Err(format!("the song is larger than {} MB", MOST_NOTES >> 20).into());
    }
    write_text(place, name, &text)
}

/// Writes one of the files that are listed. The one it takes the place of stays until it is whole.
pub fn write_text(place: Place, name: &str, text: &str) -> Result<()> {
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

pub const TOO_NEW: &str = "it was made with a newer version of Synth Deck";

/// What is in a file and in its head, unless its format is newer than this app knows.
pub fn read_page<T: DeserializeOwned>(place: Place, name: &str, newest: u32) -> Result<(Head, T)> {
    let text = String::from_utf8(place.read_up_to(&notes_file(name), MOST_NOTES)?)?;
    let head: Head = serde_json::from_str(&text)?;
    if head.format > newest {
        return Err(TOO_NEW.into());
    }
    Ok((head, serde_json::from_str(&text)?))
}

/// A song without what the microphone heard and without its samples, which are in other files.
fn read_notes(place: Place, name: &str) -> Result<(Head, Song)> {
    let (head, song): (Head, Song) = read_page(place, name, FORMAT)?;
    if !song.is_sound() {
        return Err("the file is damaged".into());
    }
    Ok((head, song))
}

/// The samples in `known` are not read again.
fn with_sounds(place: Place, song: Song, known: &[Sample]) -> Song {
    let sounds = take_sounds(place, &song);
    let song = song.with_all_layers(|layer| Layer {
        take: layer.take.map(|take| Take {
            sound: sounds.get(&take.id).cloned().unwrap_or_default(),
            ..take
        }),
        ..layer
    });
    samples::bring_beside(place, song, known)
}

fn read(place: Place, name: &str, known: &[Sample]) -> Result<(Song, Option<String>)> {
    let (head, song) = read_notes(place, name)?;
    let saved_as = head.saved_as.filter(|name| Saved::Song.has(name));
    Ok((with_sounds(place, song, known), saved_as))
}

fn belonging_to(saved_as: Option<&str>) -> Head {
    Head {
        saved_as: saved_as.map(str::to_owned),
        ..Head::default()
    }
}

/// Keeps the song that is being made, for the next start, and also where it is saved.
pub fn keep<'a>(place: impl Into<Place<'a>>, song: &Song, saved_as: Option<&str>) -> Result<()> {
    let place = place.into();
    place.make()?;
    write_takes(place, song)?;
    write_notes(place, CURRENT, song, belonging_to(saved_as))?;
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
    read(place.into(), CURRENT, &[])
}

/// Puts a song in the list of saved ones.
pub fn save<'a>(place: impl Into<Place<'a>>, name: &str, song: &Song) -> Result<()> {
    let place = place.into();
    place.make()?;
    write_takes(place, song)?;
    write_notes(place, name, song, Head::default())
}

/// Puts a loop in the list of kept ones, and gives the name of its file.
pub fn save_loop<'a>(place: impl Into<Place<'a>>, title: String, song: &Song) -> Result<String> {
    let place = place.into();
    place.make()?;
    let name = new_name(place, Saved::Loop)?;
    write_takes(place, song)?;
    let head = Head {
        title: Some(title),
        ..Head::default()
    };
    write_notes(place, &name, song, head)?;
    Ok(name)
}

/// What a kept loop is called, and the loop without what the microphone heard.
pub fn look_at_loop<'a>(place: impl Into<Place<'a>>, name: &str) -> Result<(String, Song)> {
    let (head, song) = read_notes(place.into(), name)?;
    Ok((head.title.unwrap_or_default(), song))
}

/// What the file of a loop or sound says it is called, also when the rest can't be read.
pub fn title_of(place: Place, name: &str) -> Option<String> {
    let text = place.read_up_to(&notes_file(name), MOST_NOTES).ok()?;
    serde_json::from_slice::<Head>(&text).ok()?.title
}

/// Whether the file of every recording in it is there, and is one.
pub fn has_recordings(place: Place, song: &Song) -> bool {
    /// Enough to see what kind of file it is, and how long.
    const HEAD: u64 = 4_096;
    let mut takes = song.all_layers().filter_map(|layer| layer.take.as_ref());
    takes.all(|take| {
        let head = place.begin_of(&take_file(take), HEAD).unwrap_or_default();
        hound::WavReader::new(&head[..]).is_ok_and(|file| file.duration() > 0)
    })
}

/// Only names from the list, so that no other file can be asked for.
pub fn check(place: Place, kind: Saved, name: &str) -> Result<()> {
    let is_there = names(place, kind).iter().any(|known| known == name);
    is_there.then_some(()).ok_or_else(|| kind.gone().into())
}

/// Takes a loop or sound out of the list for good. Its recordings and samples stay, because songs may have them too.
pub fn throw(place: Place, kind: Saved, name: &str) -> Result<()> {
    check(place, kind, name)?;
    Ok(place.remove(&notes_file(name))?)
}

pub fn open_loop<'a>(place: impl Into<Place<'a>>, name: &str) -> Result<Song> {
    let place = place.into();
    check(place, Saved::Loop, name)?;
    let song = with_sounds(place, look_at_loop(place, name)?.1, &[]);
    let is_gone = |take: &Take| take.sound.is_empty();
    if song
        .all_layers()
        .any(|layer| layer.take.as_ref().is_some_and(is_gone))
    {
        return Err("its recording is gone".into());
    }
    if let Some(sample) = song.samples.iter().find(|sample| sample.is_missing()) {
        let name = &sample.name;
        return Err(samples::is_missing(name).into());
    }
    Ok(song)
}

/// Whether its sound file would not get too long.
pub fn check_length(song: &Song) -> Result<()> {
    if song.minutes(TIMES) > MOST_MINUTES {
        return Err(format!("longer than {MOST_MINUTES} minutes. The song itself is kept").into());
    }
    Ok(())
}

/// What a sound file of this song has in it. With sides it has two numbers for every moment.
pub fn sound_of(song: Song, has_sides: bool) -> Vec<f32> {
    let make = if has_sides { render_sides } else { render };
    make(&Arc::new(song), WAV.sample_rate, TIMES)
}

pub fn write_sound(file: &mut dyn NewFile, has_sides: bool, sound: &[f32]) -> Result<()> {
    let channels = if has_sides { 2 } else { 1 };
    let sound = sound.iter().map(|x| (x * LOUDEST) as i32);
    write_wav(file, hound::WavSpec { channels, ..WAV }, sound)
}

/// Makes the sound file of a saved song. The one from before stays until the new one is whole. It has two
/// channels when something comes from only one side.
pub fn save_sound<'a>(place: impl Into<Place<'a>>, name: &str, song: Song) -> Result<()> {
    check_length(&song)?;
    let has_sides = song.has_sides();
    let sound = sound_of(song, has_sides);
    let file = format!("{name}.wav");
    let new = format!("{file}.new");
    place
        .into()
        .write(&file, &new, |file| write_sound(file, has_sides, &sound))
}

/// The names of all saved ones, newest first.
pub fn names<'a>(place: impl Into<Place<'a>>, kind: Saved) -> Vec<String> {
    let mut names: Vec<String> = place
        .into()
        .names()
        .iter()
        .filter_map(|file| {
            let name = file.strip_suffix(".json")?;
            kind.has(name).then(|| name.to_owned())
        })
        .collect();
    names.sort_unstable_by(|a, b| b.cmp(a));
    names
}

#[cfg(test)]
pub fn open<'a>(place: impl Into<Place<'a>>, name: &str) -> Result<Song> {
    open_beside(place.into(), name, &[])
}

/// Opens a song while another one is still there. Samples that both have are in the memory once.
pub fn open_beside(place: Place, name: &str, known: &[Sample]) -> Result<Song> {
    check(place, Saved::Song, name)?;
    Ok(read(place, name, known)?.0)
}

/// A saved song without what the microphone heard and without its samples.
pub fn look_at_song(place: Place, name: &str) -> Result<Song> {
    check(place, Saved::Song, name)?;
    Ok(read_notes(place, name)?.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use deck_core::{
        Alone, Arpeggio, Arrange, Change, Chord, Deck, Easy, EffectDial, Effects, Ending,
        EndingKind, Event, Extra, Levels, Mix, MixDial, MixerDial, Movement, Note, NoteChange,
        Order, Output, OwnName, Pace, Part, RigChange, SOUNDS, STEP, Scale, SectionName, Sent,
        Shape, ShapeDial, Solo, SoundGroup, Source, Speakers, Strip, StripDial, Strum, SweepDial,
        Through, When, changed, first_parts,
    };
    use std::sync::atomic::{AtomicBool, Ordering};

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
        assert_eq!(names(&folder, Saved::Song), ["song-2", "song-1"]);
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

    /// What plays is a song and a hand, each with noise of its own.
    #[test]
    fn a_sound_file_is_the_same_while_something_else_plays() -> Result<()> {
        let named = |name| SOUNDS.iter().position(|sound| sound.name == name);
        let noisy = |name| -> Result<Song> {
            let sound = named(name).ok_or("no such sound")? as u8;
            let mut song = beat().changed(Change::Step {
                part: 1,
                step: 8,
                note: Some(60),
            });
            song.parts = changed(first_parts(), Event::Sound { part: 1, sound }).to_vec();
            Ok(song)
        };
        let place = tempfile::tempdir()?;
        let song = noisy("Wind")?;
        let other = Arc::new(noisy("Rain")?);
        save_sound(place.path(), "alone", song.clone())?;

        let (begun, is_over) = (AtomicBool::new(false), AtomicBool::new(false));
        std::thread::scope(|threads| {
            threads.spawn(|| {
                let mut deck = Deck::new(48_000, other, Alone::default());
                let hand = Event::NoteOn {
                    part: 1,
                    note: 50,
                    velocity: 0.8,
                };
                let run = Order::Run {
                    count_in: false,
                    whole: false,
                };
                let mut orders = [run, Order::Play(hand)].into_iter();
                while !is_over.load(Ordering::Acquire) {
                    deck.fill(&mut [0.0; 480], 1, || orders.next(), |_| {});
                    begun.store(true, Ordering::Release);
                }
            });
            while !begun.load(Ordering::Acquire) {
                std::thread::yield_now();
            }
            let went = save_sound(place.path(), "together", song);
            is_over.store(true, Ordering::Release);
            went
        })?;
        let read = |name: &str| std::fs::read(place.path().join(name));
        assert!(read("alone.wav")? == read("together.wav")?, "not the same");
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
        assert_eq!(names(&folder, Saved::Song), Vec::<String>::new());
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
        assert_eq!(names(place.path(), Saved::Song), ["song-1"]);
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
    fn a_split_that_needs_to_be_known_gets_a_new_format_and_any_other_keeps_its_own() -> Result<()>
    {
        let place = tempfile::tempdir()?;
        let read = || std::fs::read_to_string(place.path().join("song-1.json"));
        let add = |part, at| {
            let how = NoteChange::Add {
                layer: 0,
                at,
                length: 240,
                part,
                note: 64,
            };
            Change::Note { how }
        };
        // At the start of the second bar the two sounds begin the other way round.
        let notes = [add(0, 0), add(1, 240), add(1, 3840), add(0, 3840)];
        let edits = [Change::NewLayer].into_iter().chain(notes);
        let song = edits.fold(beat(), Song::changed);
        save(place.path(), "song-1", &song)?;
        let format = |text: &str| -> Result<Option<u64>> {
            let saved: serde_json::Value = serde_json::from_str(text)?;
            Ok(saved["format"].as_u64())
        };
        let before = read()?;
        assert!(!before.contains("together") && format(&before)? < Some(6));
        // Two sounds after each other need nothing of each other.
        let easy = [Change::NewLayer, add(0, 0), add(1, 240)];
        let easy = easy.into_iter().fold(beat(), Song::changed);
        let easy = easy.changed(Change::Split { layer: 0 });
        assert_eq!(easy.layers.len(), 2);
        save(place.path(), "song-1", &easy)?;
        assert_eq!(format(&read()?)?, format(&before)?);
        let split = song.changed(Change::Split { layer: 0 });
        assert_eq!(split.layers.len(), 2);
        save(place.path(), "song-1", &split)?;
        assert_eq!(open(place.path(), "song-1")?, split);
        let mut saved: serde_json::Value = serde_json::from_str(&read()?)?;
        assert_eq!(saved["format"], 6);
        // Without it every note is still there.
        for layer in saved["layers"].as_array_mut().unwrap() {
            assert!(layer.as_object_mut().unwrap().remove("together").is_some());
        }
        std::fs::write(place.path().join("song-1.json"), saved.to_string())?;
        let without = open(place.path(), "song-1")?;
        let notes = |song: &Song| {
            song.layers
                .iter()
                .map(|it| it.notes.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(notes(&without), notes(&split));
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
    fn a_place_that_is_different_is_saved_with_its_voice_and_only_then_needs_the_newest_version()
    -> Result<()> {
        let place = tempfile::tempdir()?;
        let read = || std::fs::read_to_string(place.path().join("song-1.json"));
        let arrange = |song: Song, how| {
            song.clone()
                .changed(Change::Arrange { how })
                .followed_from(&song)
        };
        let twice = arrange(sung(), Arrange::Again { section: 0 });
        save(place.path(), "song-1", &twice)?;
        assert!(read()?.contains("\"format\":2") && !read()?.contains("\"id\":1,\"muted"));
        let here = arrange(twice.clone(), Arrange::Here { place: 1 });
        save(place.path(), "song-1", &here)?;
        assert!(read()?.contains("\"format\":4"));
        let opened = open(place.path(), "song-1")?;
        assert_eq!(opened, here);
        let voices = opened.all_layers().filter(|layer| {
            layer
                .take
                .as_ref()
                .is_some_and(|take| !take.sound.is_empty())
        });
        assert_eq!(voices.count(), 2);
        // Both places have the same recording, so there is one file of it.
        assert_eq!(takes_in(place.path())?, 1);
        std::fs::write(
            place.path().join("song-1.json"),
            read()?.replace("\"of\":0", "\"of\":9"),
        )?;
        assert!(open(place.path(), "song-1").is_err());
        assert_eq!(arrange(here, Arrange::AsElsewhere), twice);
        Ok(())
    }

    fn takes_in(folder: &Path) -> Result<usize> {
        let names = std::fs::read_dir(folder)?
            .flatten()
            .map(|entry| entry.file_name());
        Ok(names
            .filter(|name| name.to_string_lossy().starts_with("microphone-"))
            .count())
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
            extra: Extra::default(),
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
        assert_eq!(names(place.path(), Saved::Song), ["song-1"]);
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
            sample: None,
            stops: 0,
            strip: Strip::default(),
        };
        let note = Note {
            at: 480,
            length: 100,
            part: 1,
            note: 40,
            velocity: 0.5,
            voice: part,
            extra: Extra::default(),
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
                ..Layer::default()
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
        assert_eq!(names(folder, Saved::Song), Vec::<String>::new());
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
            names(Path::new("there is no such folder"), Saved::Song),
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
            extra: Extra::default(),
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
    fn the_swing_is_saved_and_older_songs_have_none() -> Result<()> {
        let place = tempfile::tempdir()?;
        let song = beat().changed(Change::Swing { amount: 0.5 });
        save(place.path(), "song-1", &song)?;
        assert_eq!(open(place.path(), "song-1")?, song);
        let file = place.path().join("song-1.json");
        let text = std::fs::read_to_string(&file)?;
        assert!(text.contains("\"swing\":0.5"));
        std::fs::write(&file, text.replace("\"swing\":0.5", "\"swing\":1.5"))?;
        assert!(open(place.path(), "song-1").is_err());
        save(place.path(), "song-2", &beat())?;
        let old = std::fs::read_to_string(place.path().join("song-2.json"))?;
        assert!(!old.contains("swing"));
        assert!(!open(place.path(), "song-2")?.has_swing());
        Ok(())
    }

    #[test]
    fn a_triplet_in_the_beat_is_saved_and_only_then_an_older_app_can_not_open_it() -> Result<()> {
        let place = tempfile::tempdir()?;
        let file = place.path().join("song-1.json");
        save(place.path(), "song-1", &beat())?;
        let old = std::fs::read_to_string(&file)?;
        assert!(old.contains("\"format\":1") && !old.contains("between"));
        let song = beat().changed(Change::Hit {
            part: 1,
            at: 160,
            note: Some(35),
        });
        save(place.path(), "song-1", &song)?;
        assert_eq!(open(place.path(), "song-1")?, song);
        let text = std::fs::read_to_string(&file)?;
        assert!(text.contains("\"format\":6"));
        // In a part that is not open too.
        let copied = song.changed(Change::Arrange { how: Arrange::Copy });
        save(
            place.path(),
            "song-2",
            &copied.clone().changed(Change::Hit {
                part: 1,
                at: 160,
                note: None,
            }),
        )?;
        let text = std::fs::read_to_string(place.path().join("song-2.json"))?;
        assert!(text.contains("\"format\":6"));
        let wrong = std::fs::read_to_string(&file)?.replace("\"at\":160", "\"at\":161");
        std::fs::write(&file, wrong)?;
        assert!(open(place.path(), "song-1").is_err());
        Ok(())
    }

    #[test]
    fn how_often_a_step_plays_is_saved_and_only_then_an_older_app_can_not_open_it() -> Result<()> {
        let place = tempfile::tempdir()?;
        let file = place.path().join("song-1.json");
        let text_of = |song: &Song| -> Result<String> {
            save(place.path(), "song-1", song)?;
            assert_eq!(open(place.path(), "song-1")?, *song);
            Ok(std::fs::read_to_string(&file)?)
        };
        let note = Note {
            at: 0,
            length: STEP,
            part: 0,
            note: 60,
            velocity: 0.8,
            voice: beat().parts[0],
            extra: Extra::default(),
        };
        let layers = vec![Layer {
            notes: vec![note],
            ..Layer::default()
        }];
        let song = Song { layers, ..beat() };
        let old = text_of(&song)?;
        assert!(!old.contains("extra") && !old.contains("special"));
        assert!(!old.contains("\"format\":7"));
        let of = |chance| Change::Note {
            how: NoteChange::Chance {
                layer: 0,
                index: 0,
                chance,
            },
        };
        let in_layer = song.changed(of(50));
        let text = text_of(&in_layer)?;
        assert!(text.contains("\"format\":7") && text.contains("\"extra\":{\"chance\":50}"));
        // Always is as before, to the last letter.
        let back = in_layer.changed(of(100));
        assert_eq!(text_of(&back)?, old);
        let part = 1;
        let in_beat = beat().changed(Change::Note {
            how: NoteChange::HitChance {
                part,
                at: 0,
                chance: 25,
            },
        });
        assert!(in_beat.has_extras());
        // In a part that is not open too.
        let copied = in_beat.changed(Change::Arrange { how: Arrange::Copy });
        let without = copied.changed(Change::Step {
            part,
            step: 0,
            note: None,
        });
        assert_eq!(without.special, []);
        let text = text_of(&without)?;
        assert!(text.contains("\"format\":7"));
        std::fs::write(&file, text.replace("\"chance\":25", "\"chance\":0"))?;
        assert!(open(place.path(), "song-1").is_err());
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

    fn number_of(sound: &str) -> Result<u8> {
        let at = deck_core::SOUNDS.iter().position(|one| one.name == sound);
        Ok(u8::try_from(at.ok_or("no such sound")?)?)
    }

    /// So a later version can do more to each sound, and the songs of this one stay as they are.
    #[test]
    fn what_a_song_does_not_say_of_the_mixer_changes_nothing() -> Result<()> {
        let strip: Strip = serde_json::from_str(r#"{"echo": 0.5}"#)?;
        let rest = Strip::default();
        assert_eq!(strip, Strip { echo: 0.5, ..rest });
        let mut old = serde_json::to_value(Song::default())?;
        old.as_object_mut().and_then(|song| {
            song.insert("mixer".into(), serde_json::json!({ "isMakingRoom": true }))
        });
        let song: Song = serde_json::from_value(old)?;
        assert!(song.mixer.is_making_room);
        assert_eq!(song.mixer.room.to_bits(), 0.5_f32.to_bits());
        Ok(())
    }

    #[test]
    fn a_song_says_nothing_of_the_mixer_until_it_is_used() -> Result<()> {
        let place = tempfile::tempdir()?;
        let written = |song: &Song| -> Result<String> {
            save(place.path(), "song-1", song)?;
            assert_eq!(open(place.path(), "song-1")?, *song);
            Ok(std::fs::read_to_string(place.path().join("song-1.json"))?)
        };
        let plain = Song {
            layers: vec![sung().layers.remove(0)],
            ..Song::default()
        };
        let text = written(&plain)?;
        assert!(
            !["strip", "mixer", "quiet"]
                .iter()
                .any(|word| text.contains(word))
        );
        assert!(!text.contains("\"format\":6"));
        let mut pad = plain.clone();
        pad.parts.iter_mut().skip(4).take(1).for_each(|part| {
            part.strip.echo = 0.7;
        });
        let [mut voice, ..] = first_parts();
        voice.strip.reverb = 0.7;
        let mut note = plain.clone();
        note.layers.push(Layer {
            notes: vec![Note {
                at: 0,
                length: 100,
                part: 0,
                note: 60,
                velocity: 0.5,
                voice,
                extra: Extra::default(),
            }],
            ..Layer::default()
        });
        let changed = [
            Change::Strip {
                layer: 0,
                dial: StripDial::Reverb,
                value: 0.1,
            },
            Change::Mixer {
                dial: MixerDial::Room,
                value: 0.3,
            },
            Change::Off { part: 2, off: true },
            Change::MakeRoom { on: true },
        ];
        let changed = changed.map(|change| plain.clone().changed(change));
        for song in changed.iter().chain([&pad, &note]) {
            assert!(written(song)?.contains("\"format\":6"));
        }
        let solo = plain.soloed(Solo::Part { part: 1 });
        save(place.path(), "song-1", &solo)?;
        assert_eq!(open(place.path(), "song-1")?.mixer, Song::default().mixer);
        Ok(())
    }

    #[test]
    fn a_song_with_effects_made_of_boxes_keeps_all_of_them_and_needs_this_version() -> Result<()> {
        let place = tempfile::tempdir()?;
        let ready = |rig, ready| Change::Rig {
            rig,
            how: RigChange::Ready { ready: Some(ready) },
        };
        let sent = |what, rig| Change::Through {
            what,
            to: Through { rig, share: 0.7 },
        };
        let group = SoundGroup::Two;
        let ways = [
            Sent::Part { part: 3 },
            Sent::Layer { layer: 0 },
            Sent::Group { group },
            Sent::Song,
        ];
        let first = Song {
            layers: vec![sung().layers.remove(0)],
            ..Song::default()
        };
        for what in ways {
            let song = first.clone().changed(ready(0, 0)).changed(ready(1, 11));
            let to = Through { rig: 1, share: 0.4 };
            let how = RigChange::GoOn { to };
            let song = song
                .changed(sent(what, 2))
                .changed(Change::Rig { rig: 1, how });
            assert_eq!(song.rigs[1].next(), to);
            assert!(!song.has_no_rigs() && song.rigs.len() == 2);
            save(place.path(), "song-1", &song)?;
            let text = std::fs::read_to_string(place.path().join("song-1.json"))?;
            assert!(text.contains("\"format\":8"), "{text}");
            assert_eq!(open(place.path(), "song-1")?, song);
        }
        Ok(())
    }

    /// Otherwise it would say that the file is damaged.
    #[test]
    fn with_a_new_synth_an_older_version_says_that_the_song_is_too_new() -> Result<()> {
        let place = tempfile::tempdir()?;
        let has_format = |song: &Song, format: &str| -> Result<bool> {
            save(place.path(), "song-1", song)?;
            assert_eq!(open(place.path(), "song-1")?, *song);
            let text = std::fs::read_to_string(place.path().join("song-1.json"))?;
            Ok(text.contains(format))
        };
        let new = number_of("Big mono")?;
        let in_every_part = |sound| {
            let song = Song::default();
            let parts = song.parts.iter().map(|part| Part { sound, ..*part });
            Song {
                parts: parts.collect(),
                ..song
            }
        };
        assert!(has_format(&in_every_part(new - 1), "\"format\":1")?);
        for sound in [new, number_of("BeepBox FM")?] {
            assert!(has_format(&in_every_part(sound), "\"format\":4")?);
        }
        let last = u8::try_from(deck_core::SOUNDS.len() - 1)?;
        for sound in [number_of("Stab")?, last] {
            assert!(has_format(&in_every_part(sound), "\"format\":8")?);
        }
        let mut played = sung();
        let [first, ..] = first_parts();
        let layer = played.layers.first_mut().ok_or("no layer")?;
        layer.notes.push(Note {
            at: 0,
            length: 10,
            part: 0,
            note: 60,
            velocity: 0.5,
            voice: Part {
                sound: new,
                ..first
            },
            extra: Extra::default(),
        });
        assert!(has_format(&played, "\"format\":4")?);
        // As the own sound of one note, and next to what a format before it was for.
        let note = played.layers[0].notes.last_mut().ok_or("no note")?;
        note.voice.sound = last;
        assert!(has_format(&played, "\"format\":8")?);
        let note = played.layers[0].notes.last_mut().ok_or("no note")?;
        note.extra.chance = 50;
        assert!(has_format(&played, "\"format\":8")?);
        let note = played.layers[0].notes.last_mut().ok_or("no note")?;
        note.voice.sound = new;
        assert!(has_format(&played, "\"format\":7")?);
        Ok(())
    }

    #[test]
    fn new_synths_in_loops_of_different_lengths_sound_the_same_when_opened_again() -> Result<()> {
        let place = tempfile::tempdir()?;
        let [first, ..] = first_parts();
        let looped = |name, note: u8, bars| {
            let sound = number_of(name)?;
            let voice = Part { sound, ..first };
            // Two notes at once, and one that begins before the other ends.
            let notes = [(0, 0), (0, 7), (deck_core::BEAT, 3)].map(|(at, above)| Note {
                at,
                length: 2 * deck_core::BEAT,
                part: 0,
                note: note + above,
                velocity: 0.8,
                voice,
                extra: Extra::default(),
            });
            Ok::<_, Box<dyn Error>>(Layer {
                notes: notes.into(),
                bars,
                ..Layer::default()
            })
        };
        let layers = vec![
            looped("Big mono", 36, Some(1))?,
            looped("Warm poly", 60, None)?,
            Layer {
                when: When::LastBar,
                ..looped("Pocket chip", 72, Some(3))?
            },
        ];
        let song = Song {
            bars: 4,
            layers,
            ..beat()
        }
        .changed(Change::Arrange {
            how: Arrange::Ending {
                place: 0,
                ending: Some(Ending {
                    kind: EndingKind::Silence,
                    beats: 1,
                }),
            },
        });
        let sound = |song: &Song| render(&Arc::new(song.clone()), 48_000, 1);
        let before = sound(&song);
        for layer in 0..3 {
            let mut without = song.clone();
            without.layers.remove(layer);
            assert_ne!(sound(&without), before, "layer {layer} is not heard");
            let mut once = song.clone();
            once.layers[layer].bars = None;
            assert_eq!(sound(&once) == before, layer == 1, "layer {layer}");
        }
        save(place.path(), "song-1", &song)?;
        let opened = open(place.path(), "song-1")?;
        assert_eq!(opened, song);
        assert_eq!(sound(&opened), before);

        // The same for one of them that is kept and put in another song.
        let (title, kept) = song.kept(Some(2)).ok_or("nothing is kept")?;
        let name = save_loop(place.path(), title, &kept)?;
        let text = std::fs::read_to_string(place.path().join(notes_file(&name)))?;
        assert!(text.contains("\"format\":4"));
        let with = |kept| sound(&beat().with_kept(kept).unwrap_or_default());
        assert_eq!(with(open_loop(place.path(), &name)?), with(kept));
        Ok(())
    }

    #[test]
    fn a_volume_is_saved_and_only_then_an_older_version_refuses_the_song() -> Result<()> {
        let place = tempfile::tempdir()?;
        let written = |song: &Song| -> Result<String> {
            save(place.path(), "song-1", song)?;
            assert_eq!(open(place.path(), "song-1")?, *song);
            Ok(std::fs::read_to_string(place.path().join("song-1.json"))?)
        };
        let loudness = |layer, volume| Change::Loudness { layer, volume };
        let mute = |layer| Change::Mute { layer, muted: true };
        let round = Change::Round {
            layer: 0,
            bars: Some(1),
        };
        let fade = Ending {
            kind: EndingKind::Fade,
            beats: 4,
        };
        let ending = |ending| Change::Arrange {
            how: Arrange::Ending { place: 0, ending },
        };
        let when = |layer, when| Change::When { layer, when };
        assert!(sung().bars > 1);
        for change in [
            loudness(Some(0), 0.4),
            loudness(None, 1.5),
            mute(None),
            round,
            ending(Some(fade)),
            when(Some(0), When::LastBar),
            when(None, When::NotLastBar),
            Change::Swing { amount: 0.5 },
        ] {
            let song = sung()
                .changed(change)
                .changed(Change::Arrange { how: Arrange::Copy });
            assert!(written(&song)?.contains("\"format\":4"));
        }
        let as_before = sung()
            .changed(loudness(Some(0), 0.4))
            .changed(loudness(Some(0), 1.0))
            .changed(ending(Some(fade)))
            .changed(ending(None))
            .changed(Change::Swing { amount: 0.5 })
            .changed(Change::Swing { amount: 0.0 })
            .changed(when(Some(0), When::LastBar))
            .changed(when(Some(0), When::Always))
            .changed(mute(Some(0)));
        let text = written(&as_before)?;
        assert!(text.contains("\"format\":1") && !text.contains("volume\":1"));
        assert!(!text.contains("\"beat\"") && !text.contains("ending"));
        Ok(())
    }

    #[test]
    fn a_song_with_a_move_says_so_and_opens_as_it_was() -> Result<()> {
        let place = tempfile::tempdir()?;
        let dial = SweepDial::Shape {
            dial: ShapeDial::Cutoff,
        };
        let echo = SweepDial::Effect {
            dial: EffectDial::Echo,
        };
        let slow = |dial| Change::Sweep {
            layer: None,
            dial,
            from: 0.2,
            to: 0.9,
            bars: 2,
        };
        let song = beat().changed(slow(dial)).changed(slow(echo));
        save(place.path(), "song-1", &song)?;
        let file = place.path().join("song-1.json");
        let text = std::fs::read_to_string(&file)?;
        assert!(text.contains("\"format\":8") && text.contains("\"sweep\""));
        assert_eq!(open(place.path(), "song-1")?, song);
        // Without its moves it is a song as before.
        let layers = (0..2).map(|_| Change::RemoveLayer { layer: 0 });
        let song = layers.fold(song, Song::changed);
        save(place.path(), "song-1", &song)?;
        let text = std::fs::read_to_string(&file)?;
        assert!(text.contains("\"format\":1") && !text.contains("sweep"));
        Ok(())
    }

    #[test]
    fn an_own_name_of_a_part_is_saved_and_a_ready_one_needs_no_newer_version() -> Result<()> {
        let place = tempfile::tempdir()?;
        let named = |name| {
            sung().changed(Change::Arrange {
                how: Arrange::Name { name: Some(name) },
            })
        };
        let written = |song: &Song| -> Result<String> {
            save(place.path(), "song-1", song)?;
            Ok(std::fs::read_to_string(place.path().join("song-1.json"))?)
        };
        assert!(written(&named(SectionName::Verse))?.contains("\"name\":\"Verse\""));
        assert!(!written(&named(SectionName::Verse))?.contains("\"format\":8"));
        let hook = named(SectionName::Own(OwnName::try_from("Hook 2".to_owned())?));
        let text = written(&hook)?;
        assert!(text.contains("\"format\":8") && text.contains("{\"Own\":\"Hook 2\"}"));
        let opened = open(place.path(), "song-1")?;
        assert!(opened.sections().eq(hook.sections()));
        let file = place.path().join("song-1.json");
        std::fs::write(&file, text.replace("Hook 2", ""))?;
        assert!(open(place.path(), "song-1").is_err());
        Ok(())
    }

    #[test]
    fn a_song_from_a_newer_version_is_refused_and_left_whole() -> Result<()> {
        let place = tempfile::tempdir()?;
        let file = place.path().join("song-1.json");
        save(place.path(), "song-1", &beat())?;
        let text = std::fs::read_to_string(&file)?;
        let newer = text.replace("\"format\":1", &format!("\"format\":{}", FORMAT + 1));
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
            write_notes(
                place.path().into(),
                CURRENT,
                &beat(),
                belonging_to(Some(name)),
            )?;
            assert_eq!(kept(place.path())?.1, None, "{name}");
        }
        Ok(())
    }

    #[test]
    fn two_songs_in_the_same_second_get_different_names() -> Result<()> {
        let place = tempfile::tempdir()?;
        for _ in 0..3 {
            save(place.path(), &new_name(place.path(), Saved::Song)?, &beat())?;
        }
        assert_eq!(names(place.path(), Saved::Song).len(), 3);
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
