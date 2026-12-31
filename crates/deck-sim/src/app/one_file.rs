use super::news::Window;
use super::record::tests as pad;
use super::restoring::{came_over, coming_over};
use super::{App, locked};
use crate::contract::{ask, window};
use deck_core::{Arrange, Change, KEYS, Layer, Note, Part, Sample, Song, Take, render};
use deck_files::disk::Place;
use deck_files::pretend::{Pretend, Watched, tone};
use deck_files::song_file::{SongFile, Sound, write_new};
use deck_files::{CameOver, samples};
use deck_files::{Saved, names, open, save_as_before};
use deck_recorder::Recorder;
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::thread::sleep;
use std::time::{Duration, Instant};

const MP3: &[u8] = include_bytes!("../../../deck-files/src/tones/tone.mp3");
const FLAC: &[u8] = include_bytes!("../../../deck-files/src/tones/tone.flac");

struct Nobody;

impl Window for Nobody {
    fn tell(&self, _: &str, _: impl Serialize + Clone) {}
}

fn song_of(app: &App) -> Song {
    app.look(Recorder::to_save)
}

/// Puts a file on a pad, and gives the pad with its sample.
fn use_sound(app: &App, folder: &Path, name: &str, sound: &[u8], part: u8) -> (Part, Sample) {
    let file = folder.join(format!("{name} from a stick"));
    std::fs::write(&file, sound).unwrap();
    app.use_file((folder.into(), &file), name, part, &Nobody)
        .unwrap();
    std::fs::remove_file(&file).unwrap();
    let song = song_of(app);
    let part = song.parts[usize::from(part)];
    let id = part.sample.unwrap().id;
    let sample = song.samples.iter().find(|it| it.id == id);
    (part, sample.unwrap().clone())
}

fn playing(voice: Part) -> Layer {
    let note = serde_json::from_value(json!({
        "at": 0, "length": 960, "part": KEYS, "note": 60, "velocity": 0.6, "voice": voice
    }));
    Layer {
        notes: vec![note.unwrap()] as Vec<Note>,
        ..Layer::default()
    }
}

fn sung(id: u64, pitch: f32) -> Layer {
    let sound = (0..8_000).map(|at| 0.3 * (at as f32 * pitch).sin());
    let take = Take {
        id,
        ticks: 1_920,
        sample_rate: 8_000,
        sound: sound.collect(),
    };
    Layer {
        take: Some(take),
        ..Layer::default()
    }
}

/// Every way a sound can come into a song, with one sound for each.
fn full(folder: &Path) -> App {
    let place = || Place::from(folder);
    let other = App::quiet();
    use_sound(&other, folder, "Snare", &tone(3_000, 0.11), 6);
    other.keep_kit(place(), "My kit", false).unwrap();
    other.go_on_with(Song {
        layers: vec![sung(21, 0.2)],
        ..Song::default()
    });
    let kept = other.keep_loop_in(folder, Some(0)).unwrap();
    let kept = serde_json::to_value(kept).unwrap();

    let app = App::quiet_in(folder);
    app.open_kit(place(), "My kit", &Nobody).unwrap();
    let (loud, one) = use_sound(&app, folder, "Loud", MP3, 3);
    let (off, two) = use_sound(&app, folder, "Off", FLAC, 3);
    let (waits, three) = use_sound(&app, folder, "Waits", &tone(5_000, 0.09), 3);
    use_sound(&app, folder, "Kick", &tone(4_000, 0.05), 1);
    pad::hears(&pad::open(&app, 3), &pad::hit(2_000.0));
    pad::finish(&app, folder).unwrap();
    app.put_loop_in(folder, kept["name"].as_str().unwrap())
        .unwrap();

    let mut song = song_of(&app).with_samples(&[one, two, three]);
    song.layers.push(sung(22, 0.3));
    song.layers.push(Layer {
        muted: true,
        ..playing(off)
    });
    let mut song = song.changed(Change::Arrange { how: Arrange::Copy });
    song.layers = vec![playing(loud), sung(23, 0.4)];
    app.go_on_with(song.changed(Change::NewSound { voice: waits }));
    app
}

/// The song, and the same with every pad hit, all layers on and a note in each that waits for one.
fn heard(song: &Song) -> [Vec<f32>; 2] {
    let hit = |song: Song, part: u8| {
        song.changed(Change::Step {
            part,
            step: part % 16,
            note: Some(60),
        })
    };
    let all = song.clone().with_all_layers(|layer| Layer {
        muted: false,
        ..match layer.sound {
            Some(voice) if layer.notes.is_empty() => playing(voice),
            _ => layer,
        }
    });
    let all = (1..17).fold(all, hit);
    [song.clone(), all].map(|song| render(&Arc::new(song), 48_000, 1))
}

fn sounds_as(app: &App, before: &[Vec<f32>; 2]) -> bool {
    heard(&song_of(app)) == *before
}

fn file(name: &str) -> String {
    format!("{name}.{}", deck_files::song_file::ENDING)
}

fn told(app: &App, command: &str, details: &Value) -> Value {
    let (_built, window) = window(app);
    ask(&window, command, details).unwrap()
}

/// Only this file is there, and an app that never saw the song.
fn elsewhere(from: &Path, name: &str) -> (tempfile::TempDir, App) {
    let folder = tempfile::tempdir().unwrap();
    std::fs::copy(from.join(file(name)), folder.path().join(file(name))).unwrap();
    let app = App::quiet_in(folder.path());
    (folder, app)
}

fn opened(app: &App, name: &str) -> Value {
    assert_eq!(told(app, "songs", &json!({})), json!([name]));
    told(app, "open", &json!({ "name": name }))["trouble"].clone()
}

/// The same file, but this sound was never in it.
fn without(folder: &Path, name: &str, gone: Sound) -> tempfile::TempDir {
    let mut old = SongFile::open(folder, &file(name)).unwrap();
    let song = old.song().unwrap().song.with_all_layers(|mut layer| {
        if let Some(take) = &mut layer.take
            && gone == Sound::Recording(take.id)
        {
            take.sound = Arc::default();
        }
        layer
    });
    let less = tempfile::tempdir().unwrap();
    let sound = |it| (it != gone).then(|| old.sound(it).unwrap());
    let page = write_new(less.path(), &file(name), "", &song, sound).unwrap();
    assert_eq!(page.missing.len(), 1);
    less
}

#[test]
fn a_song_file_alone_on_another_computer_plays_the_same_and_says_when_a_sound_was_cut_out() {
    let first = tempfile::tempdir().unwrap();
    let app = full(first.path());
    let song = song_of(&app);
    let before = heard(&song);
    let saved = told(&app, "save", &json!({}));
    assert_eq!(saved["missing"], Value::Null);
    let name = saved["name"].as_str().unwrap();
    let page = SongFile::open(first.path(), &file(name))
        .unwrap()
        .front_page()
        .unwrap();
    assert_eq!((page.sounds.len(), page.missing.len()), (9, 0));

    let (there, later) = elsewhere(first.path(), name);
    let hidden = tempfile::tempdir().unwrap();
    let away = hidden.path().join("away");
    std::fs::rename(first.path(), &away).unwrap();
    assert_eq!(opened(&later, name), Value::Null);
    assert_eq!(song_of(&later), song);
    assert!(sounds_as(&later, &before));
    assert_eq!(told(&later, "save", &json!({})), saved);
    assert_eq!(samples::list(there.path().into()), []);

    for listed in page.sounds {
        let less = without(&away, name, listed.sound);
        let (_there, later) = elsewhere(less.path(), name);
        let trouble = opened(&later, name);
        let wanted = listed.name.as_deref().map_or_else(
            || "A recording in this song is silent".to_owned(),
            |name| format!("{name} is missing. Its notes stay, without sound"),
        );
        let trouble = trouble.as_str().unwrap();
        assert!(trouble.starts_with(&wanted), "{trouble}");
        assert!(!sounds_as(&later, &before), "{wanted}");
        let missing = told(&later, "save", &json!({}))["missing"].clone();
        let name = listed.name.as_deref().unwrap_or("A recording");
        let wanted = format!("{name} is still missing in this file");
        assert_eq!(missing, json!(wanted));
    }
}

#[test]
fn other_samples_with_the_same_names_are_never_played_instead() {
    let first = tempfile::tempdir().unwrap();
    let app = full(first.path());
    let before = heard(&song_of(&app));
    let (name, _) = app.save_in(first.path()).unwrap();
    let (there, later) = elsewhere(first.path(), &name);
    for (more, name) in (0..).zip(["Kick", "Snare", "Loud", "Off", "Recording 1"]) {
        let sound = tone(2_000 + more, 0.2);
        samples::keep(there.path().into(), name, &sound).unwrap();
    }
    assert_eq!(opened(&later, &name), Value::Null);
    assert!(sounds_as(&later, &before));
    assert_eq!(samples::list(there.path().into()).len(), 5);
}

/// The sounds of the pads go along into it, and nobody has them but the song from before.
#[test]
fn a_new_song_after_one_of_somebody_else_still_has_its_sounds_after_a_restart() {
    let first = tempfile::tempdir().unwrap();
    let app = full(first.path());
    let (name, _) = app.save_in(first.path()).unwrap();
    let (there, later) = elsewhere(first.path(), &name);
    opened(&later, &name);
    told(&later, "begin", &json!({}));
    later.keep_in(there.path());
    let before = heard(&song_of(&later));
    let last = App::quiet_in(there.path());
    last.bring_back(there.path());
    assert_eq!(last.trouble(), None);
    assert!(sounds_as(&last, &before));
    assert!(before[1].iter().any(|x| *x != 0.0));
}

fn tempos(folder: &Path) -> BTreeSet<u32> {
    let names = names(folder, Saved::Song).into_iter();
    names
        .map(|name| open(folder, &name).unwrap().tempo as u32)
        .collect()
}

fn older(tempo: f32) -> Song {
    Song {
        layers: vec![sung(5, 0.2)],
        tempo,
        ..Song::default()
    }
}

#[test]
fn songs_of_an_older_version_come_over_at_the_start_and_everybody_hears_of_it() {
    let folder = tempfile::tempdir().unwrap();
    let place = folder.path();
    save_as_before(place, "song-1", &older(101.0)).unwrap();
    save_as_before(place, "song-2", &older(102.0)).unwrap();
    std::fs::write(place.join("song-3.json"), "{ half").unwrap();
    save_as_before(place, "current", &older(103.0)).unwrap();
    let app = App::quiet_in(place);
    app.remember();
    let began = Instant::now();
    let is_done = || place.join("Older songs").join("song-1.json").exists();
    while !is_done() || app.trouble().is_none_or(|text| text.contains("become one")) {
        assert!(began.elapsed() < Duration::from_secs(20));
        sleep(Duration::from_millis(5));
    }
    let text = app.trouble().unwrap();
    assert!(text.starts_with("song-3.json stays as it is: "), "{text}");
    let done = "Your 2 songs are one file each now. The old ones are in the folder Older songs";
    assert!(text.ends_with(done), "{text}");
    assert_eq!(song_of(&app), older(103.0));
    assert_eq!(names(place, Saved::Song), ["song-3", "song-2", "song-1"]);
    let mut away = Place::from(place).names_in("Older songs");
    away.sort();
    assert_eq!(away, ["current.json", "song-1.json", "song-2.json"]);
    assert!(place.join("microphone-5.wav").exists());
    std::fs::remove_file(place.join("song-3.json")).unwrap();
    assert_eq!(tempos(place), [101, 102].into());
}

#[test]
fn somebody_reads_how_many_songs_come_over() {
    assert_eq!(
        coming_over(1),
        "Your song becomes one file. The old one goes in the folder Older songs"
    );
    assert_eq!(
        coming_over(12),
        "Your 12 songs become one file each. The old ones go in the folder Older songs"
    );
}

#[test]
fn somebody_reads_what_became_of_them_and_what_is_wrong_comes_first() {
    let one = |name: &str, what: &str| vec![(name.to_owned(), what.to_owned())];
    assert_eq!(came_over(&CameOver::default()), None);
    let all = CameOver {
        count: 1,
        missing: one("song-1", "Kick is still missing in this file"),
        stays: one("song-2", "it is damaged"),
        without_room: 3,
    };
    let room = "3 songs stay as they are, because the disk is nearly full. \
        It needs 200 MB more than the songs";
    let text = format!(
        "song-2.json stays as it is: it is damaged. {room}. \
        song-1: Kick is still missing in this file. \
        Your song is one file now. The old one is in the folder Older songs"
    );
    assert_eq!(came_over(&all), Some(text));
}

#[test]
fn a_song_that_can_not_be_read_is_named_also_when_no_other_one_comes_over() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(folder.path().join("song-3.json"), "{ half").unwrap();
    let app = App::quiet_in(folder.path());
    app.bring_over(folder.path());
    let text = app.trouble().unwrap();
    assert!(text.starts_with("song-3.json stays as it is: "), "{text}");
}

/// Saving, opening, closing and playing live need the same lock, and there can be hundreds of songs.
#[test]
fn nobody_waits_while_older_songs_come_over() {
    let disk = Pretend::empty();
    let songs = Path::new("songs");
    for at in 1..=3 {
        save_as_before(
            Place::on(&disk, songs),
            &format!("song-{at}"),
            &older(100.0),
        )
        .unwrap();
    }
    let app = App::quiet();
    let is_free = Mutex::new(Vec::new());
    let watched = Watched {
        disk: &disk,
        before: |file: &Path| {
            if file.to_string_lossy().contains(".coming") {
                locked(&is_free).push(app.kept.try_lock().is_ok());
            }
        },
    };
    app.bring_over(Place::on(&watched, songs));
    let is_free = locked(&is_free);
    assert!(is_free.len() >= 3 && is_free.iter().all(|it| *it));
}

#[test]
fn a_song_whose_file_was_damaged_never_stands_in_the_way() {
    let does: [fn(&App, &Path); 4] = [
        |app, place| drop(app.save_in(place).unwrap()),
        |app, place| drop(app.export_in(place).unwrap()),
        |app, place| drop(app.begin_in(place).unwrap()),
        |app, place| app.open_in(place, "song-2").unwrap(),
    ];
    for (at, act) in does.into_iter().enumerate() {
        for is_restarted in [false, true] {
            let folder = tempfile::tempdir().unwrap();
            let place = folder.path();
            deck_files::save(place, "song-1", &older(101.0)).unwrap();
            deck_files::save(place, "song-2", &older(102.0)).unwrap();
            let app = App::quiet_in(place);
            app.open_in(place, "song-1").unwrap();
            app.go_on_with(older(103.0));
            app.keep_in(place);
            std::fs::write(place.join(file("song-1")), "rubbish").unwrap();
            let app = if is_restarted {
                let later = App::quiet_in(place);
                later.bring_back(place);
                later.catch_up(place);
                later
            } else {
                app
            };
            let text = app.trouble();
            act(&app, place);
            let text = if is_restarted { text } else { app.trouble() };
            let text = text.unwrap();
            let wanted = format!("{} stays as it is: it is damaged", file("song-1"));
            assert!(text.starts_with(&wanted), "{at}: {text}");
            let bytes = std::fs::read(place.join(file("song-1"))).unwrap();
            assert_eq!(bytes, b"rubbish");
            std::fs::remove_file(place.join(file("song-1"))).unwrap();
            assert_eq!(tempos(place), [102, 103].into(), "{at}");
        }
    }
}

/// Without room for the new files the old ones are used as before.
#[test]
fn older_songs_that_can_not_come_over_still_open_and_say_why() {
    let folder = tempfile::tempdir().unwrap();
    let place = folder.path();
    save_as_before(place, "song-1", &older(101.0)).unwrap();
    std::fs::create_dir(place.join("song-1.coming")).unwrap();
    std::fs::write(place.join("song-1.coming").join("x"), "").unwrap();
    let app = App::quiet_in(place);
    app.bring_over(place);
    let text = app.trouble().unwrap();
    assert!(text.starts_with("song-1.json stays as it is: "), "{text}");
    app.open_in(place, "song-1").unwrap();
    assert_eq!(song_of(&app), older(101.0));
}

/// Such a version does not know the file that this one writes every two seconds, and has its own.
#[test]
fn an_older_version_on_the_same_folder_never_takes_the_newest_work_away() {
    let folder = tempfile::tempdir().unwrap();
    let place = folder.path();
    let app = App::quiet_in(place);
    app.go_on_with(older(110.0));
    let (name, _) = app.save_in(place).unwrap();
    app.go_on_with(older(120.0));
    app.keep_in(place);
    // The older one is started now, and closed again.
    save_as_before(place, "current", &older(130.0)).unwrap();
    save_as_before(place, &name, &older(130.0)).unwrap();

    let later = App::quiet_in(place);
    later.bring_back(place);
    assert_eq!(song_of(&later), older(120.0));
    later.catch_up(place);
    later.bring_over(place);
    assert_eq!(tempos(place), [120, 130].into());
    let text = later.trouble().unwrap();
    assert!(
        text.starts_with("Your 2 songs are one file each now"),
        "{text}"
    );
}
