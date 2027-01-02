//! Sounds that somebody changed and kept under a name, to play them in any song.
//!
//! Each one has a small file of its own, like a kept loop, and the samples it needs are those of the drum kits. A song
//! never looks at these files: it has its own copy of all settings.

use crate::app::sampler::with_sample;
use crate::app::{App, Window, locked};
use crate::loops::in_plain_words;
use crate::shown::Dressed;
use deck_core::{KEYS, Part, Rig, Sample, Song, Strip, first_parts, sample_of, sound_at};
use deck_files::disk::Place;
use deck_files::kits::{rigs_for, samples_for, song_with};
use deck_files::samples::{self, LONGEST_NAME, Search, clean};
use deck_files::{Result, Saved, names, new_name, read_page, write_text};
use deck_recorder::Recorder;
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use ts_rs::TS;

/// Goes up with every change to the file that an older app would lose or play in another way.
const FORMAT: u32 = 4;
/// A sound whose effect is one ready one.
const RIG: u32 = 3;
/// A sound without an effect made of boxes.
const STRIP: u32 = 2;
/// A sound that the mixer does nothing to, which the versions before the mixer can use too.
const FIRST_STRIP: u32 = 1;
/// The window knows no whole numbers above this.
const MOST_ID: u64 = (1 << 53) - 1;

/// Two of them at the same moment could get the same name.
static WRITING: Mutex<()> = Mutex::new(());

/// What is in the file.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
struct Page {
    format: u32,
    title: String,
    /// A pad has a note of its own, which is part of how it sounds. The keys have none.
    #[serde(default)]
    is_from_pad: bool,
    part: Part,
    /// Those that it plays. The sound is in their own files.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    samples: Vec<Sample>,
    /// The effects of the song that it was in.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    rigs: Vec<Rig>,
}

/// A sound in the list of those that somebody kept.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct KeptSound {
    /// The number in the name of its file, which never changes.
    #[ts(type = "number")]
    pub(crate) id: u64,
    /// Empty when its file does not say.
    name: String,
    /// What it plays, as far as the file can be read.
    pub(crate) part: Option<Part>,
    /// Why it can't be used, in words.
    problem: Option<String>,
}

fn file_of(id: u64) -> String {
    format!("{}{id}", Saved::Sound.start())
}

fn id_of(name: &str) -> Option<u64> {
    let id = name.strip_prefix(Saved::Sound.start())?.parse().ok()?;
    (id <= MOST_ID && file_of(id) == name).then_some(id)
}

/// A song with only this sound in it, on the keys.
fn song_of(page: &Page) -> Option<Song> {
    let parts = first_parts().into_iter().skip(1);
    let parts = [page.part].into_iter().chain(parts).collect();
    let song = song_with(parts, page.samples.clone())?;
    let is_whole = sample_of(&page.part).is_none_or(|id| song.samples.iter().any(|it| it.id == id));
    is_whole.then_some(song)
}

fn read(place: Place, id: u64) -> Result<(Page, Song)> {
    let page: Page = read_page(place, &file_of(id), FORMAT)?;
    if sound_at(page.part.sound).is_none() {
        return Err(deck_files::TOO_NEW.into());
    }
    let song = song_of(&page).ok_or("the file is damaged")?;
    Ok((page, song))
}

fn shown(search: &Search, id: u64, page: Page, song: &Song) -> KeptSound {
    KeptSound {
        id,
        name: page.title,
        part: Some(page.part),
        problem: samples::first_missing(search, song),
    }
}

fn look(place: Place, search: &Search, id: u64) -> KeptSound {
    match read(place, id) {
        Ok((page, song)) => shown(search, id, page, &song),
        Err(problem) => KeptSound {
            id,
            name: deck_files::title_of(place, &file_of(id)).unwrap_or_default(),
            part: None,
            problem: Some(in_plain_words(problem.as_ref())),
        },
    }
}

/// All of them, by name. One that can't be used is there too, and says why.
pub fn list(place: Place) -> Vec<KeptSound> {
    let ids = names(place, Saved::Sound).into_iter();
    let mut sounds: Vec<_> = samples::searching(place, |search| {
        ids.filter_map(|name| Some(look(place, search, id_of(&name)?)))
            .collect()
    });
    sounds.sort_by_cached_key(|kept| (kept.name.to_lowercase(), kept.id));
    sounds
}

/// This name, or the same with the first number that no other sound has.
fn free_title(wanted: &str, taken: &[String]) -> String {
    let is_free = |name: &str| {
        let name = name.to_lowercase();
        !taken.iter().any(|other| other.to_lowercase() == name)
    };
    if is_free(wanted) {
        return wanted.to_owned();
    }
    let begin = match wanted.rsplit_once(' ') {
        Some((begin, number)) if number.chars().all(|it| it.is_ascii_digit()) => begin,
        _ => wanted,
    };
    let numbered = |number: u32| {
        let end = format!(" {number}");
        let room = LONGEST_NAME - end.len();
        let begin: String = begin.chars().take(room).collect();
        format!("{}{end}", begin.trim_end())
    };
    (2..u32::MAX)
        .map(numbered)
        .find(|name| is_free(name))
        .unwrap_or_else(|| wanted.to_owned())
}

/// The name for the sound with this number, or for a new one.
fn title_for(place: Place, name: &str, id: Option<u64>) -> Result<String> {
    let name = clean(name);
    if name.is_empty() {
        return Err("It needs a name first".into());
    }
    let others = list(place).into_iter().filter(|kept| Some(kept.id) != id);
    let taken: Vec<_> = others.map(|kept| kept.name).collect();
    Ok(free_title(&name, &taken))
}

fn write(place: Place, id: u64, page: Page) -> Result<KeptSound> {
    let song = song_of(&page).ok_or("no pad can play this")?;
    write_text(place, &file_of(id), &serde_json::to_string_pretty(&page)?)?;
    Ok(samples::searching(place, |search| {
        shown(search, id, page, &song)
    }))
}

/// Gives a sound another name. One that this app can't read stays as it is, or it would lose what is in it.
pub fn rename(place: Place, id: u64, name: &str) -> Result<KeptSound> {
    let _alone = locked(&WRITING);
    deck_files::check(place, Saved::Sound, &file_of(id))?;
    let page = read(place, id).map_err(|problem| in_plain_words(problem.as_ref()))?;
    let title = title_for(place, name, Some(id))?;
    write(place, id, Page { title, ..page.0 })
}

pub fn throw(place: Place, id: u64) -> Result<()> {
    deck_files::throw(place, Saved::Sound, &file_of(id))
}

/// This part with a kept sound. A pad keeps which others it stops, and the keys and pads their own notes.
fn dressed_as(part: u8, before: Part, page: &Page) -> Part {
    let kept = page.part;
    let new = match sample_of(&kept) {
        Some(id) => with_sample(part, before, id, Some(kept)),
        None => Part {
            note: before.note,
            stops: before.stops,
            ..kept
        },
    };
    let is_same_kind = page.is_from_pad && part != KEYS;
    Part {
        note: if is_same_kind { kept.note } else { new.note },
        ..new
    }
}

impl App {
    /// Keeps what the keys or a pad play now. The song stays as it is.
    pub fn keep_sound_in(&self, place: Place, part: u8, name: &str) -> Result<KeptSound> {
        let song = self.look(Recorder::to_save);
        let kept = song.parts.get(usize::from(part)).copied();
        let kept = kept.ok_or("there is no such pad")?;
        let samples = samples_for(&[kept], &song);
        let _alone = locked(&WRITING);
        place.make()?;
        let rigs = rigs_for(&[kept], &song);
        let page = Page {
            format: if kept.strip == Strip::default() {
                FIRST_STRIP
            } else if kept.strip.through.rig == 0 {
                STRIP
            } else if rigs.iter().any(Rig::needs_its_row) {
                FORMAT
            } else {
                RIG
            },
            title: title_for(place, name, None)?,
            is_from_pad: part != KEYS,
            part: Part { stops: 0, ..kept },
            samples,
            rigs,
        };
        let id = id_of(&new_name(place, Saved::Sound)?).ok_or("no name is free")?;
        write(place, id, page)
    }

    /// Gives a kept sound to the keys or a pad, which undo can take back.
    pub fn use_sound_in(
        &self,
        place: Place,
        id: u64,
        part: u8,
        window: &impl Window,
    ) -> Result<Dressed> {
        deck_files::check(place, Saved::Sound, &file_of(id))?;
        let (page, song) = read(place, id).map_err(|problem| in_plain_words(problem.as_ref()))?;
        let samples = samples::bring(place, song).samples;
        if let Some(sample) = samples.iter().find(|sample| sample.is_missing()) {
            return Err(samples::is_missing(&sample.name).into());
        }
        let before = self.look(|recorder| recorder.parts().get(usize::from(part)).copied());
        let before = before.ok_or("there is no such pad")?;
        let new = dressed_as(part, before, &page);
        Ok(self.dress_with(&[(part, new)], &samples, Some(&page.rigs), window)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use deck_core::{
        BEAT, BoxKind, Change, Event, Extra, Layer, Movement, Note, Order, RigChange, SOUNDS, Sent,
        Shape,
    };
    use deck_files::pretend::tone;
    use deck_files::pretend::{Goes, Pretend};
    use proptest::prelude::*;
    use std::cell::RefCell;
    use std::collections::BTreeSet;
    use std::fs;
    use std::io::ErrorKind;
    use std::path::Path;
    use std::sync::Arc;

    struct Nobody;

    impl Window for Nobody {
        fn tell(&self, _: &str, _: impl Serialize + Clone) {}
    }

    fn playing(part: u8, to: Part) -> App {
        let app = App::quiet();
        app.dress(&[(part, to)], &Nobody).unwrap();
        app
    }

    fn part_of(app: &App, part: u8) -> Part {
        app.look(|recorder| recorder.parts()[usize::from(part)])
    }

    /// A sound that somebody turned every knob of.
    fn turned(sound: u8) -> Part {
        Part {
            sound,
            knobs: [0.123_456_79, 0.9, 0.1, 0.7],
            volume: 0.61,
            shape: Shape {
                attack: 0.2,
                release: 0.3,
                cutoff: 0.7,
                resonance: 0.4,
            },
            movement: Movement {
                what: 0.5,
                amount: 0.6,
                speed: 0.7,
                kind: 0.9,
            },
            ..first_parts()[0]
        }
    }

    fn named(place: Place) -> Vec<(String, String)> {
        let all = list(place).into_iter();
        all.map(|kept| (kept.name, kept.problem.unwrap_or_default()))
            .collect()
    }

    fn titles(place: Place) -> Vec<String> {
        named(place).into_iter().map(|(name, _)| name).collect()
    }

    /// Two notes with this sound, as a song plays them.
    fn heard(app: &App, voice: Part) -> Vec<u32> {
        let note = |at, note| Note {
            at,
            length: BEAT,
            part: KEYS,
            note,
            velocity: 0.7,
            voice,
            extra: Extra::default(),
        };
        let layer = Layer {
            notes: vec![note(0, 45), note(BEAT, 64)],
            ..Layer::default()
        };
        let song = Song {
            layers: vec![layer],
            bars: 1,
            ..app.look(Recorder::to_save)
        };
        let sound = deck_core::render(&Arc::new(song), 24_000, 1);
        sound.into_iter().map(f32::to_bits).collect()
    }

    fn at_random(sound: u8) -> impl Strategy<Value = Part> {
        let some = || 0.0_f32..=1.0;
        let knobs = prop::array::uniform4(some());
        let [shape, movement] = [0, 1].map(|_| prop::array::uniform4(some()));
        (knobs, shape, movement, some()).prop_map(move |(knobs, shape, movement, volume)| Part {
            sound,
            knobs,
            volume,
            shape: Shape {
                attack: shape[0],
                release: shape[1],
                cutoff: shape[2],
                resonance: shape[3],
            },
            movement: Movement {
                what: movement[0],
                amount: movement[1],
                speed: movement[2],
                kind: movement[3],
            },
            ..first_parts()[0]
        })
    }

    #[test]
    fn every_synth_sounds_the_same_sample_by_sample_after_it_was_kept_and_put_back() {
        let folder = tempfile::tempdir().unwrap();
        let place: Place = folder.path().into();
        let config = ProptestConfig {
            cases: 3,
            failure_persistence: None,
            ..ProptestConfig::default()
        };
        let noisy = RefCell::new(BTreeSet::new());
        for sound in (0_u8..).take(SOUNDS.len()) {
            proptest!(config.clone(), |(part in at_random(sound))| {
                let first = playing(KEYS, part);
                let kept = first.keep_sound_in(place, KEYS, "Mine").unwrap();
                let other = App::quiet();
                other.use_sound_in(place, kept.id, KEYS, &Nobody).unwrap();
                let back = part_of(&other, KEYS);
                prop_assert_eq!(back.knobs.map(f32::to_bits), part.knobs.map(f32::to_bits));
                prop_assert_eq!(back, part);
                let before = heard(&first, part);
                let name = SOUNDS[usize::from(sound)].name;
                // Noise is different every time, so there only the settings can be compared.
                if before != heard(&first, part) {
                    noisy.borrow_mut().insert(name);
                    throw(place, kept.id).unwrap();
                    return Ok(());
                }
                prop_assert!(before == heard(&other, back), "{name} is different");
                throw(place, kept.id).unwrap();
            });
        }
        let noisy = noisy.into_inner();
        println!("only their settings were compared: {noisy:?}");
        assert!(noisy.len() < 8, "{noisy:?}");
    }

    #[test]
    fn a_kept_sound_is_in_every_song_and_a_song_has_its_own_copy() {
        let folder = tempfile::tempdir().unwrap();
        let place: Place = folder.path().into();
        let app = playing(KEYS, turned(3));
        let before = app.look(Recorder::to_save);
        let kept = app.keep_sound_in(place, KEYS, "Rusty organ").unwrap();
        assert_eq!(app.look(Recorder::to_save), before);
        assert_eq!(
            (kept.name.as_str(), kept.part),
            ("Rusty organ", Some(turned(3)))
        );

        let other = App::quiet();
        other.use_sound_in(place, kept.id, 5, &Nobody).unwrap();
        other
            .edit(Change::Step {
                part: 5,
                step: 0,
                note: Some(60),
            })
            .unwrap();
        let (name, song) = other.save_in(folder.path()).unwrap();
        rename(place, kept.id, "Another").unwrap();
        other.step(Order::Song, |recorder| {
            recorder.heard(
                None,
                Event::Knob {
                    part: 5,
                    knob: 0,
                    value: 0.9,
                },
            )
        });
        assert_eq!(list(place)[0].part, Some(turned(3)));
        throw(place, kept.id).unwrap();
        assert_eq!(list(place), []);
        assert_eq!(deck_files::open(folder.path(), &name).unwrap(), song);
        assert_eq!(song.parts[5].knobs, turned(3).knobs);
        assert!(other.use_sound_in(place, kept.id, 5, &Nobody).is_err());
        // Neither a song nor a loop.
        assert_eq!(names(place, Saved::Song), [name]);
        assert_eq!(names(place, Saved::Loop), [] as [String; 0]);
    }

    #[test]
    fn undo_brings_back_what_a_pad_played_and_a_pad_keeps_what_it_stops() {
        let folder = tempfile::tempdir().unwrap();
        let place: Place = folder.path().into();
        let from_keys = playing(KEYS, turned(3));
        let from_pad = playing(
            2,
            Part {
                note: 41,
                stops: 0b100,
                ..turned(4)
            },
        );
        let keys = from_keys.keep_sound_in(place, KEYS, "Keys").unwrap();
        let pad = from_pad.keep_sound_in(place, 2, "Pad").unwrap();
        let before = Part {
            note: 77,
            stops: 0b1001,
            ..first_parts()[4]
        };
        let app = playing(4, before);
        let now = |id| {
            app.use_sound_in(place, id, 4, &Nobody).unwrap();
            let part = part_of(&app, 4);
            (part.sound, part.note, part.stops)
        };
        assert_eq!(now(keys.id), (3, 77, 0b1001));
        assert_eq!(now(pad.id), (4, 41, 0b1001));
        app.undo(&Nobody);
        app.undo(&Nobody);
        assert_eq!(part_of(&app, 4), before);
        assert!(app.use_sound_in(place, pad.id, 99, &Nobody).is_err());
        assert!(app.keep_sound_in(place, 99, "x").is_err());
    }

    #[test]
    fn the_same_name_twice_gets_a_number() {
        let folder = tempfile::tempdir().unwrap();
        let place: Place = folder.path().into();
        let app = App::quiet();
        let keep = |name: &str| app.keep_sound_in(place, KEYS, name).unwrap();
        let first = keep(" Bass/ ");
        assert_eq!(first.name, "Bass");
        assert_eq!(keep("bass").name, "bass 2");
        assert_eq!(keep("Bass 2").name, "Bass 3");
        let long = "a".repeat(60);
        assert_eq!(keep(&long).name.len(), 40);
        let second = keep(&long).name;
        assert!(second.len() == 40 && second.ends_with("a 2"), "{second}");
        assert_eq!(rename(place, first.id, "Bass").unwrap().name, "Bass");
        assert_eq!(rename(place, first.id, "BASS 2").unwrap().name, "BASS 4");
        assert_eq!(list(place).len(), 5);
        for name in ["", " / "] {
            assert!(app.keep_sound_in(place, KEYS, name).is_err());
            assert!(rename(place, first.id, name).is_err());
        }
        assert_eq!(titles(place).len(), 5);
    }

    #[test]
    fn a_sound_keeps_its_strip_and_only_then_needs_this_version() {
        let folder = tempfile::tempdir().unwrap();
        let place: Place = folder.path().into();
        for (echo, format) in [(0.0, 1), (0.4, 2)] {
            let strip = Strip {
                echo,
                ..Strip::default()
            };
            let to = Part { strip, ..turned(3) };
            let app = playing(3, to);
            let kept = app.keep_sound_in(place, 3, "It").unwrap();
            let text = fs::read_to_string(file(folder.path(), kept.id)).unwrap();
            assert!(text.contains(&format!("\"format\": {format}")), "{text}");
            assert_eq!(text.contains("strip"), format == 2);
            let part = app.look(Recorder::to_save).parts[3];
            assert_eq!(kept.part, Some(part));
        }
        let effects = |how| Change::Effects {
            what: Sent::Part { part: 3 },
            how,
        };
        let ready = RigChange::Ready { ready: Some(0) };
        let put = RigChange::Put {
            kind_of_box: BoxKind::Filter,
        };
        for (how, format) in [(ready, 3), (put, 4)] {
            let app = playing(3, turned(3));
            app.edit(effects(how)).unwrap();
            let kept = app.keep_sound_in(place, 3, "It").unwrap();
            let text = fs::read_to_string(file(folder.path(), kept.id)).unwrap();
            assert!(text.contains(&format!("\"format\": {format}")), "{text}");
        }
    }

    fn file(folder: &Path, id: u64) -> std::path::PathBuf {
        folder.join(format!("sound-{id}.json"))
    }

    #[test]
    fn a_sound_that_can_not_be_used_is_in_the_list_and_says_why_and_can_be_thrown_away() {
        const DAMAGED: &str = "the file is damaged";
        let folder = tempfile::tempdir().unwrap();
        let place: Place = folder.path().into();
        let app = playing(KEYS, turned(3));
        let good = app.keep_sound_in(place, KEYS, "Good").unwrap();
        let text = fs::read_to_string(file(folder.path(), good.id)).unwrap();
        let changed = |old: &str, new: &str| {
            assert!(text.contains(old), "{old}");
            text.replace(old, new)
        };
        let wrong = [
            ("{ half".to_owned(), "", DAMAGED),
            (
                changed("\"format\": 1", "\"format\": 5"),
                "Good",
                deck_files::TOO_NEW,
            ),
            (
                changed("\"sound\": 3", "\"sound\": 199"),
                "Good",
                deck_files::TOO_NEW,
            ),
            (changed("0.61", "61.0"), "Good", DAMAGED),
            (changed("\"sound\": 3", "\"sound\": 255"), "Good", DAMAGED),
            (changed("\"part\"", "\"bart\""), "Good", DAMAGED),
            (
                "{\"format\":9,\"title\":\"Later\"}".to_owned(),
                "Later",
                deck_files::TOO_NEW,
            ),
        ];
        for (id, (text, ..)) in (1..).zip(&wrong) {
            fs::write(file(folder.path(), id), text).unwrap();
        }
        let all = list(place);
        assert_eq!(all.len(), wrong.len() + 1);
        let before = app.look(Recorder::to_save);
        for (id, (text, name, why)) in (1..).zip(&wrong) {
            let seen = all.iter().find(|kept| kept.id == id).unwrap();
            assert_eq!(
                (seen.name.as_str(), seen.problem.as_deref()),
                (*name, Some(*why))
            );
            assert!(app.use_sound_in(place, id, KEYS, &Nobody).is_err());
            assert!(rename(place, id, "Mine").is_err());
            assert_eq!(&fs::read_to_string(file(folder.path(), id)).unwrap(), text);
        }
        assert_eq!(app.look(Recorder::to_save), before);
        for id in (1..).take(wrong.len()) {
            throw(place, id).unwrap();
            assert!(throw(place, id).is_err());
        }
        assert_eq!(list(place), [good]);
    }

    #[test]
    fn a_file_with_another_kind_of_name_is_left_alone() {
        let folder = tempfile::tempdir().unwrap();
        let place: Place = folder.path().into();
        let kept = App::quiet().keep_sound_in(place, KEYS, "Good").unwrap();
        for name in [
            "sound-",
            "sound-07",
            "sound-x",
            "sound-99999999999999999",
            "sound-1 copy",
        ] {
            fs::write(folder.path().join(format!("{name}.json")), "{}").unwrap();
        }
        assert_eq!(list(place), [kept]);
        assert!(throw(place, 7).is_err() && rename(place, 7, "x").is_err());
    }

    #[test]
    fn a_sample_goes_along_and_one_that_is_gone_is_named() {
        let folder = tempfile::tempdir().unwrap();
        let place: Place = folder.path().into();
        let stick = folder.path().join("from a stick.wav");
        fs::write(&stick, tone(4_000, 0.05)).unwrap();
        let app = App::quiet();
        app.use_file((place, &stick), "Drip", 3, &Nobody).unwrap();
        let part = Part {
            knobs: [0.1, 0.6, 0.0, 0.4],
            note: 65,
            ..part_of(&app, 3)
        };
        app.dress(&[(3, part)], &Nobody).unwrap();
        let kept = app.keep_sound_in(place, 3, "Rain").unwrap();
        fs::remove_file(&stick).unwrap();

        let other = App::quiet();
        other.use_sound_in(place, kept.id, 3, &Nobody).unwrap();
        assert_eq!(part_of(&other, 3), part);
        let loudest = |app: &App| heard(app, part).into_iter().map(f32::from_bits);
        assert!(loudest(&other).any(|x| x.abs() > 0.05));
        assert_eq!(heard(&other, part), heard(&app, part));

        fs::remove_dir_all(folder.path().join(samples::FOLDER)).unwrap();
        let why = "Drip is missing. Open the same file again first".to_owned();
        assert_eq!(named(place), [("Rain".to_owned(), why.clone())]);
        let before = part_of(&App::quiet(), 1);
        let problem = other.use_sound_in(place, kept.id, 1, &Nobody).unwrap_err();
        assert_eq!(problem.to_string(), why);
        assert_eq!(part_of(&other, 1), before);
        // It gets another name all the same, and keeps its sample.
        assert_eq!(rename(place, kept.id, "Rain 5").unwrap().name, "Rain 5");
        fs::write(&stick, tone(4_000, 0.05)).unwrap();
        other.use_file((place, &stick), "Drip", 9, &Nobody).unwrap();
        assert_eq!(named(place), [("Rain 5".to_owned(), String::new())]);
    }

    fn on(disk: &Pretend) -> Place<'_> {
        Place::on(disk, Path::new("songs"))
    }

    type Act = fn(Place, u64) -> Result<()>;

    /// After this went wrong, now or after a power cut, every sound is as it was before or as it should be.
    fn check(what: &str, disk: &Pretend, old: &KeptSound, (act, after): (Act, &[&str])) {
        let all = list(on(disk));
        assert!(
            all.iter().all(|kept| kept.problem.is_none()),
            "{what}: {all:?}"
        );
        let now = titles(on(disk));
        assert!(now == ["Old"] || now == after, "{what}: {all:?}");
        let mut same = all.iter().filter(|kept| kept.id == old.id);
        if let Some(same) = same.next() {
            assert_eq!(same.part, old.part);
            // What was left half done is not in the way.
            act(on(disk), old.id).unwrap();
        }
    }

    #[test]
    fn a_full_disk_or_a_power_cut_at_any_step_leaves_every_older_sound_whole() {
        const KINDS: [ErrorKind; 2] = [ErrorKind::StorageFull, ErrorKind::PermissionDenied];
        let acts: [(&str, &[&str], Act); 3] = [
            ("keep", &["New", "Old"], |place, _| {
                let kept = playing(KEYS, turned(4)).keep_sound_in(place, KEYS, "New");
                kept.map(|_| ())
            }),
            ("rename", &["Other"], |place, id| {
                rename(place, id, "Other").map(|_| ())
            }),
            ("throw", &[], throw),
        ];
        let disk = Pretend::empty();
        let old = playing(KEYS, turned(3))
            .keep_sound_in(on(&disk), KEYS, "Old")
            .unwrap();
        for (what, after, act) in acts {
            let whole = disk.copy();
            whole.goes(Goes::Well);
            act(on(&whole), old.id).unwrap();
            assert_eq!(titles(on(&whole)), after, "{what}");
            let steps = whole.steps();
            assert!(steps > 1, "{what}: {steps}");
            let faults = (0..steps).flat_map(|at| {
                KINDS
                    .into_iter()
                    .flat_map(move |kind| [Goes::WrongFrom(at, kind), Goes::WrongAt(at, kind)])
            });
            for goes in faults {
                let what = format!("{what} {goes:?}");
                let disk = disk.copy();
                disk.goes(goes);
                let went = act(on(&disk), old.id);
                disk.goes(Goes::Well);
                for later in &disk.after_a_power_cut() {
                    // Nobody is told that it worked before it is safe.
                    assert!(went.is_err() || titles(on(later)) == after, "{what}");
                    check(&what, later, &old, (act, after));
                }
                check(&what, &disk, &old, (act, after));
            }
        }
    }

    #[test]
    fn two_at_the_same_moment_get_a_file_and_a_name_of_their_own() {
        let folder = tempfile::tempdir().unwrap();
        let place: Place = folder.path().into();
        std::thread::scope(|threads| {
            for _ in 0..8 {
                threads.spawn(|| {
                    App::quiet()
                        .keep_sound_in(folder.path().into(), KEYS, "One")
                        .unwrap()
                });
            }
        });
        let mut all = titles(place);
        all.sort();
        all.dedup();
        assert_eq!(all.len(), 8);
    }

    #[test]
    fn a_folder_that_can_not_be_used_is_reported() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("file");
        fs::write(&file, "in the way").unwrap();
        assert!(
            App::quiet()
                .keep_sound_in((&file).into(), KEYS, "x")
                .is_err()
        );
        assert_eq!(list((&file).into()), []);
    }
}
