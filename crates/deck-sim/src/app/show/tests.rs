//! A whole show in the app, with a pretend speaker.

use super::next_song::LAST;
use super::*;
use crate::app::faults::told;
use crate::app::pretend::speaker::{Plugs, RATE, USUAL};
use crate::app::stage::LOCKED;
use deck_core::{BAR, Change, Event, KEYS, Layer, Note, Part, SAMPLE, STEP, Sample, Take, Wave};
use deck_files::Saved;
use deck_recorder::Recorder;
use serde_json::{Value, json};
use std::sync::Arc;
use std::thread::sleep;
use std::time::{Duration, Instant};

/// At 240 beats in a minute.
const BAR_FRAMES: usize = RATE as usize;
const NOTES: [u8; 3] = [40, 50, 60];

type Told = Vec<(String, Value)>;

#[derive(Clone)]
struct Nobody;

impl Window for Nobody {
    fn tell(&self, _: &str, _: impl serde::Serialize + Clone) {}
}

struct Stage {
    folder: tempfile::TempDir,
    plugs: Plugs,
    app: App,
    names: Vec<String>,
}

fn song_of(app: &App) -> Song {
    app.look(Recorder::to_save)
}

fn note_of(song: &Song) -> u8 {
    song.layers[0].notes[0].note
}

fn sample(folder: &std::path::Path, height: f32) -> Sample {
    let mut file = std::io::Cursor::new(Vec::new());
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: 8_000,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };
    let mut wav = hound::WavWriter::new(&mut file, spec).unwrap();
    for _ in 0..4_000 {
        wav.write_sample(height).unwrap();
    }
    wav.finalize().unwrap();
    let kept = deck_files::samples::keep(folder.into(), "Hum", &file.into_inner()).unwrap();
    Sample {
        id: kept.id,
        wave: Arc::new(Wave::new(8_000, vec![height; 4_000])),
        ..Sample::default()
    }
}

/// Three saved songs of one bar, each with one note of its own at its beginning, all in the list of the show.
fn on_stage() -> Stage {
    let folder = tempfile::tempdir().unwrap();
    let plugs = Plugs::default();
    plugs.are(&[USUAL]);
    let app = App {
        folder: Some(folder.path().into()),
        ..plugs.app()
    };
    app.first_sound();
    let voice = song_of(&app).parts[0];
    let names = NOTES.map(|note| {
        let layer = Layer {
            notes: vec![Note {
                at: 0,
                length: STEP,
                part: KEYS,
                note,
                velocity: 0.8,
                voice,
                extra: deck_core::Extra::default(),
            }],
            ..Layer::default()
        };
        app.begin_in(folder.path()).unwrap();
        let sample = sample(folder.path(), f32::from(note) / 128.0);
        let mut parts = song_of(&app).parts;
        parts[1] = Part {
            sound: SAMPLE,
            sample: Some(serde_json::from_value(json!({ "id": sample.id, "root": 60 })).unwrap()),
            ..parts[1]
        };
        app.go_on_with(Song {
            tempo: 240.0,
            bars: 1,
            layers: vec![layer],
            samples: vec![sample],
            order: serde_json::from_value(json!([{ "id": 1, "section": 0, "times": 1 }])).unwrap(),
            parts,
            ..song_of(&app)
        });
        app.save_in(folder.path()).unwrap().0
    });
    let stage = Stage {
        folder,
        plugs,
        app,
        names: names.to_vec(),
    };
    stage.arrange(&[0, 1, 2], true);
    stage.hear(480);
    stage
}

impl Stage {
    fn arrange(&self, songs: &[usize], by_itself: bool) {
        let songs = songs.iter().map(|at| self.names[*at].clone()).collect();
        self.app.arrange_show(List { songs, by_itself }).unwrap();
    }

    fn hear(&self, frames: usize) -> Told {
        (0..frames.div_ceil(480))
            .flat_map(|_| {
                self.plugs.hear(&self.app, 480);
                told(&self.app)
            })
            .collect()
    }

    fn now(&self) -> Show {
        locked(&self.app.show).shown()
    }

    /// Until this is so. The songs are read on a thread of their own.
    fn until(&self, what: &str, is_so: impl Fn(&Self) -> bool) -> Told {
        let since = Instant::now();
        let mut all = Vec::new();
        while !is_so(self) {
            assert!(since.elapsed() < Duration::from_secs(20), "never {what}");
            sleep(Duration::from_millis(1));
            all.extend(self.hear(480));
        }
        all
    }

    fn until_ready(&self) -> Told {
        self.until("ready", |stage| {
            let now = stage.now();
            now.is_ready || now.next.is_none()
        })
    }

    fn begin(&self) {
        self.app.begin_show(0).unwrap();
        self.until_ready();
    }

    fn go(&self, whole: bool) {
        self.app.conduct(Order::Run {
            count_in: false,
            whole,
        });
    }

    /// From the beginning to the end.
    fn run(&self) {
        self.go(true);
    }

    fn files(&self) -> Vec<(String, Vec<u8>)> {
        let mut files: Vec<_> = std::fs::read_dir(self.folder.path())
            .unwrap()
            .map(|file| file.unwrap())
            .filter(|file| file.path().is_file())
            .map(|file| {
                let name = file.file_name().into_string().unwrap();
                (name, std::fs::read(file.path()).unwrap())
            })
            .collect();
        files.sort();
        files
    }

    fn saved(&self, at: usize) -> Song {
        deck_files::open(self.folder.path(), &self.names[at]).unwrap()
    }

    fn songs(&self) -> Vec<String> {
        deck_files::names(self.folder.path(), Saved::Song)
    }

    fn edit(&self, change: Change) {
        self.app.edit(change).unwrap();
    }
}

fn only(told: &Told, what: &str) -> Vec<Value> {
    let all = told.iter().filter(|(name, _)| name == what);
    all.map(|(_, how)| how.clone()).collect()
}

#[test]
fn one_song_after_the_other_comes_by_itself_and_no_file_changes() {
    let stage = on_stage();
    stage.begin();
    let mut news = Vec::new();
    let files = stage.files();
    assert_eq!(note_of(&song_of(&stage.app)), 40);
    stage.run();
    for at in 1..3 {
        stage.edit(Change::Bars { bars: 1 });
        let told = stage.until("the next song", |stage| stage.now().at == Some(at));
        news.extend(told);
        assert_eq!(song_of(&stage.app), stage.saved(at));
        stage.app.keep_in(stage.folder.path());
        assert!(stage.app.stage().is_live);
        news.extend(stage.until_ready());
    }
    let names = [1, 2].map(|at| json!(stage.names[at]));
    assert_eq!(only(&news, "changed"), names);
    assert_eq!(stage.files(), files);
    let now = stage.now();
    assert_eq!((now.at, now.next, now.is_ready), (Some(2), None, false));
    let told = stage.hear(BAR_FRAMES * 3);
    assert_eq!(only(&told, "changed"), [] as [Value; 0]);
    assert_eq!(only(&told, "end").len(), 1);
    assert_eq!(stage.app.wires.position(), None);
}

#[test]
fn a_song_that_goes_on_only_when_told_does_so_at_the_next_bar() {
    let stage = on_stage();
    stage.arrange(&[0, 1], false);
    stage.begin();
    stage.go(false);
    let told = stage.hear(BAR_FRAMES * 5 / 2);
    assert_eq!(only(&told, "changed"), [] as [Value; 0]);
    stage.app.next_song(true).unwrap();
    stage.hear(960);
    assert!(stage.now().is_waiting);
    stage.app.next_song(false).unwrap();
    let told = stage.hear(BAR_FRAMES);
    assert_eq!(only(&told, "changed"), [] as [Value; 0]);
    assert!(!stage.now().is_waiting);
    stage.app.next_song(true).unwrap();
    let told = stage.hear(BAR_FRAMES);
    assert_eq!(only(&told, "changed"), [json!(stage.names[1])]);
    assert!(stage.app.wires.position().unwrap() < BAR);
    assert_eq!(stage.app.next_song(true).unwrap_err(), LAST);
}

#[test]
fn a_song_that_can_not_be_opened_is_told_before_the_show_and_left_out_with_a_word() {
    let stage = on_stage();
    std::fs::write(
        stage
            .folder
            .path()
            .join(format!("{}.synthdeck", stage.names[1])),
        "{ half",
    )
    .unwrap();
    let before = stage.app.show().unwrap();
    let is_out: Vec<_> = before.songs.iter().map(|song| song.is_out).collect();
    assert_eq!(is_out, [false, true, false]);
    assert!(before.songs[1].wrong.is_some());
    stage.app.begin_show(0).unwrap();
    let told = stage.until_ready();
    assert_eq!(stage.now().next, Some(2));
    let skipped = only(&told, "skipped");
    assert_eq!(skipped.len(), 1, "{told:?}");
    assert_eq!(skipped[0][0], json!(stage.names[1]));
    stage.run();
    stage.until("the third song", |stage| stage.now().at == Some(2));
    assert_eq!(note_of(&song_of(&stage.app)), 60);
}

#[test]
fn nobody_waits_while_the_songs_of_the_list_are_looked_at() {
    let stage = on_stage();
    let wrong = |why: &str| Wrong {
        is_out: false,
        why: why.into(),
    };
    let looked = stage.app.show_with(|songs| {
        assert_eq!(songs, stage.names);
        assert!(stage.app.show.try_lock().is_ok());
        BTreeMap::from([(songs[0].clone(), wrong("a sample is gone"))])
    });
    let told = |show: &Show| show.songs[0].wrong.clone();
    assert_eq!(told(&looked.unwrap()), Some("a sample is gone".into()));
    // What was found in an older list says nothing about the new one.
    let late = stage.app.show_with(|songs| {
        stage.arrange(&[0], true);
        BTreeMap::from([(songs[0].clone(), wrong("late"))])
    });
    assert_eq!(told(&late.unwrap()), None);
}

#[test]
fn the_file_of_a_song_that_goes_away_in_the_show_does_not_stop_it() {
    let stage = on_stage();
    stage.begin();
    // The second one is in the memory already, and the third one is not.
    for at in 1..3 {
        let file = format!("{}.synthdeck", stage.names[at]);
        std::fs::remove_file(stage.folder.path().join(file)).unwrap();
    }
    stage.run();
    stage.until("the second song", |stage| stage.now().at == Some(1));
    let told = stage.until("the end of the list", |stage| stage.now().next.is_none());
    let told = [told, stage.hear(480)].concat();
    assert_eq!(only(&told, "skipped").len(), 1);
    stage.hear(BAR_FRAMES * 2);
    assert_eq!(note_of(&song_of(&stage.app)), 50);
}

#[test]
fn nothing_begins_without_a_song_that_can_be_opened() {
    let stage = on_stage();
    stage.arrange(&[], true);
    assert!(stage.app.begin_show(0).is_err());
    assert!(!stage.app.stage().is_live);
    assert_eq!(stage.app.next_song(true).unwrap_err(), NO_SHOW);
    assert_eq!(stage.app.show_next(0).unwrap_err(), NO_SHOW);
    let ended = stage.app.end_show(false, &Nobody);
    assert_eq!(ended.unwrap_err(), NO_SHOW);
}

#[test]
fn the_changes_of_every_song_are_offered_at_the_end() {
    for keeps in [true, false] {
        let stage = on_stage();
        let before = [0, 1, 2].map(|at| stage.saved(at));
        stage.begin();
        stage.edit(Change::Tempo { tempo: 200.0 });
        assert_eq!(stage.app.changed_in_show(), 1);
        stage.run();
        stage.until("the second song", |stage| stage.now().at == Some(1));
        stage.until("the third song", |stage| stage.now().at == Some(2));
        stage.edit(Change::Tempo { tempo: 90.0 });
        assert_eq!(stage.app.changed_in_show(), 2);
        assert_eq!(stage.songs().len(), 3);

        stage.app.end_show(keeps, &Nobody).unwrap();
        assert!(!stage.app.stage().is_live);
        assert_eq!(stage.now().at, None);
        assert_eq!([0, 1, 2].map(|at| stage.saved(at)), before);
        assert_eq!(song_of(&stage.app), before[2]);
        let songs = stage.songs().into_iter();
        let mut new: Vec<_> = songs
            .filter(|name| !stage.names.contains(name))
            .map(|name| deck_files::open(stage.folder.path(), &name).unwrap())
            .map(|song| (note_of(&song), song.samples.len(), song.tempo))
            .collect();
        new.sort_by_key(|(note, ..)| *note);
        if keeps {
            assert_eq!(new, [(40, 1, 200.0), (60, 1, 90.0)]);
        } else {
            assert_eq!(new, []);
        }
        // From now on it is a song as any other.
        stage.edit(Change::Bars { bars: 4 });
        stage.app.close_in(stage.folder.path()).unwrap();
        assert_eq!(stage.saved(2).bars, 4);
        assert_eq!(stage.saved(1), before[1]);
    }
}

#[test]
fn a_changed_song_does_not_hold_its_samples_in_the_memory_and_still_has_them_when_it_is_kept() {
    let stage = on_stage();
    stage.begin();
    let wave = Arc::downgrade(&song_of(&stage.app).samples[0].wave);
    assert!(wave.strong_count() > 0);
    stage.edit(Change::Tempo { tempo: 200.0 });
    stage.run();
    stage.until("the second song", |stage| stage.now().at == Some(1));
    stage.until("free memory", |_| wave.strong_count() == 0);
    stage.app.end_show(true, &Nobody).unwrap();
    let kept = stage.songs().into_iter();
    let kept: Vec<_> = kept.filter(|name| !stage.names.contains(name)).collect();
    let song = deck_files::open(stage.folder.path(), &kept[0]).unwrap();
    assert_eq!(song.samples, stage.saved(0).samples);
    assert_eq!(song.samples[0].wave.frames(), 4_000);
}

/// Its recording is only in its own file, because it came from another deck.
#[test]
fn a_changed_song_of_somebody_else_still_has_its_recording_when_it_is_kept() {
    let stage = on_stage();
    let sound = [0.25; 800];
    let take = Take {
        id: 5,
        ticks: 100,
        sample_rate: 8_000,
        sound: sound.into(),
    };
    let mut song = stage.saved(0);
    song.layers.push(Layer {
        take: Some(take),
        ..Layer::default()
    });
    deck_files::save(stage.folder.path(), &stage.names[0], &song).unwrap();
    stage.begin();
    stage.edit(Change::Tempo { tempo: 200.0 });
    stage.run();
    stage.until("the second song", |stage| stage.now().at == Some(1));
    std::fs::remove_file(stage.folder.path().join("microphone-5.wav")).ok();
    stage.app.end_show(true, &Nobody).unwrap();
    let mut kept = stage.songs();
    kept.retain(|name| !stage.names.contains(name));
    let song = deck_files::open(stage.folder.path(), &kept[0]).unwrap();
    assert_eq!(*song.takes().next().unwrap().sound, sound);
}

#[test]
fn what_a_song_that_is_kept_after_a_show_lacks_is_said() {
    let stage = on_stage();
    let take = Take {
        id: 5,
        ticks: 100,
        sample_rate: 8_000,
        sound: Arc::default(),
    };
    let mut song = stage.saved(0);
    song.layers.push(Layer {
        take: Some(take),
        ..Layer::default()
    });
    deck_files::save(stage.folder.path(), &stage.names[0], &song).unwrap();
    stage.begin();
    stage.edit(Change::Tempo { tempo: 200.0 });
    stage.app.end_show(true, &Nobody).unwrap();
    let text = stage.app.trouble().unwrap();
    let wanted = "A recording is still missing in this file";
    assert!(text.starts_with(wanted), "{text}");
}

/// Copying takes the disk and the processor away from the music.
#[test]
fn the_samples_of_a_song_are_only_copied_after_the_show() {
    use deck_files::{pretend::tone, samples};
    let stage = on_stage();
    let elsewhere = tempfile::tempdir().unwrap();
    let kept = samples::keep(elsewhere.path().into(), "Kick", &tone(300, 0.05)).unwrap();
    let sample = samples::open(elsewhere.path().into(), kept.id).unwrap().1;
    let mut song = stage.saved(1);
    let cut = serde_json::json!({ "id": kept.id, "root": 60 });
    song.parts[1].sound = deck_core::SAMPLE;
    song.parts[1].sample = serde_json::from_value(cut).unwrap();
    let song = song.with_samples(&[sample]);
    deck_files::save(elsewhere.path(), "song-1", &song).unwrap();
    let file = |name: &str| format!("{name}.{}", deck_files::song_file::ENDING);
    let from = elsewhere.path().join(file("song-1"));
    std::fs::copy(from, stage.folder.path().join(file(&stage.names[1]))).unwrap();
    let copied = || Place::from(stage.folder.path()).names_in("samples").len();
    let before = copied();
    stage.begin();
    stage.run();
    stage.until("the second song", |stage| stage.now().at == Some(1));
    assert!(!song_of(&stage.app).samples[0].is_missing());
    assert_eq!(copied(), before);
    stage.app.end_show(false, &Nobody).unwrap();
    assert_eq!(copied(), before + 1);
}

#[test]
fn a_show_finds_its_songs_after_they_became_one_file_each() {
    let stage = on_stage();
    let place = stage.folder.path();
    let songs = [0, 1, 2].map(|at| stage.saved(at));
    for (name, song) in stage.names.iter().zip(&songs) {
        std::fs::remove_file(place.join(format!("{name}.synthdeck"))).unwrap();
        deck_files::save_as_before(place, name, song).unwrap();
    }
    let wrong = || {
        let show = stage.app.show().unwrap();
        show.songs.into_iter().filter_map(|song| song.wrong).count()
    };
    assert_eq!(wrong(), 0);
    stage.app.bring_over(place);
    let text = stage.app.trouble().unwrap();
    assert!(
        text.starts_with("Your 3 songs are one file each now"),
        "{text}"
    );
    assert_eq!(wrong(), 0);
    assert_eq!([0, 1, 2].map(|at| stage.saved(at)), songs);
    assert_eq!(stage.songs().len(), 3);
    stage.begin();
    assert_eq!(note_of(&song_of(&stage.app)), 40);
}

#[test]
fn closing_the_app_in_a_show_keeps_the_changes_of_all_songs_beside_them() {
    let stage = on_stage();
    let before = [0, 1, 2].map(|at| stage.saved(at));
    stage.begin();
    stage.edit(Change::Tempo { tempo: 200.0 });
    stage.run();
    stage.until("the second song", |stage| stage.now().at == Some(1));
    stage.edit(Change::Tempo { tempo: 180.0 });
    stage.app.keep();
    assert_eq!([0, 1, 2].map(|at| stage.saved(at)), before);
    let songs = stage.songs().into_iter();
    let mut new: Vec<_> = songs
        .filter(|name| !stage.names.contains(name))
        .map(|name| deck_files::open(stage.folder.path(), &name).unwrap())
        .map(|song| (note_of(&song), song.tempo))
        .collect();
    new.sort_by_key(|(note, _)| *note);
    assert_eq!(new, [(40, 200.0), (50, 180.0)]);
}

/// The sound has changed to the next song, and the app has not heard of it yet.
#[test]
fn a_show_that_ends_in_the_moment_of_a_change_goes_on_with_the_song_on_the_screen() {
    let stage = on_stage();
    stage.begin();
    let before = song_of(&stage.app);
    stage.run();
    for _ in 0..BAR_FRAMES * 5 / 4 / 480 {
        stage.plugs.hear(&stage.app, 480);
    }
    stage.app.end_show(false, &Nobody).unwrap();
    let told = stage.hear(BAR_FRAMES * 2);
    assert_eq!(only(&told, "changed"), [] as [Value; 0]);
    assert_eq!(song_of(&stage.app), before);
    assert_eq!(only(&told, "loop").last(), Some(&json!([0, 40])));
}

#[test]
fn another_song_can_be_the_next_one_and_none_that_was_read_before_comes_instead() {
    let stage = on_stage();
    stage.begin();
    for at in [2, 1, 0, 2] {
        stage.app.show_next(at).unwrap();
    }
    stage.until_ready();
    assert_eq!(stage.now().next, Some(2));
    stage.run();
    let told = stage.until("a change", |stage| stage.now().at != Some(0));
    assert_eq!(only(&told, "changed"), [json!(stage.names[2])]);
    assert_eq!(note_of(&song_of(&stage.app)), 60);
    assert!(stage.app.show_next(3).is_err());
}

#[test]
fn a_new_speaker_knows_the_next_song_too() {
    let stage = on_stage();
    stage.begin();
    stage.run();
    stage.hear(4_800);
    stage.plugs.pull_out(&stage.app);
    stage.plugs.are(&[USUAL]);
    stage.app.look_for_sound();
    stage.hear(480);
    assert!(stage.now().is_ready);
    stage.run();
    let told = stage.until("the second song", |stage| stage.now().at == Some(1));
    assert_eq!(only(&told, "changed"), [json!(stage.names[1])]);
}

#[test]
fn no_song_goes_away_from_a_recording() {
    let stage = on_stage();
    stage.begin();
    stage.run();
    stage.hear(4_800);
    stage.app.next_song(true).unwrap();
    stage.app.stay_here().unwrap();
    stage.app.step(Order::Song, Recorder::started);
    assert!(stage.app.next_song(true).is_err());
    let told = stage.hear(BAR_FRAMES * 3);
    assert_eq!(only(&told, "changed"), [] as [Value; 0]);
    assert!(stage.app.end_show(false, &Nobody).is_err());
    stage
        .app
        .step(Order::Song, |recorder| recorder.finished(None));
    // The song was over in the recording, so the next one begins at once.
    assert_eq!(stage.app.wires.position(), None);
    stage.app.next_song(true).unwrap();
    stage.until("the second song", |stage| stage.now().at == Some(1));
}

#[test]
fn a_show_takes_no_other_song_and_waits_for_the_lock() {
    let stage = on_stage();
    stage.app.lock(true);
    assert_eq!(stage.app.begin_show(0).unwrap_err(), LOCKED);
    stage.app.lock(false);
    stage.begin();
    let place = stage.folder.path();
    assert_eq!(stage.app.begin_in(place).unwrap_err(), SHOW);
    assert_eq!(stage.app.open_in(place, &stage.names[2]).unwrap_err(), SHOW);
    assert_eq!(
        stage.app.end_live_in(place, false, &Nobody).unwrap_err(),
        SHOW
    );
    assert_eq!(stage.app.begin_show(1).unwrap_err(), SHOW);
    let other = List {
        songs: Vec::new(),
        by_itself: true,
    };
    assert_eq!(stage.app.arrange_show(other).unwrap_err(), SHOW);
    // Whether the songs go on by themselves can change at any time.
    stage.arrange(&[0, 1, 2], false);
    stage.app.lock(true);
    assert_eq!(stage.app.end_show(false, &Nobody).unwrap_err(), LOCKED);
    // Going on takes nothing away.
    stage.app.next_song(true).unwrap();
    stage.until("the second song", |stage| stage.now().at == Some(1));
}

#[test]
fn the_lock_is_still_on_after_a_restart_and_playing_live_is_not() {
    let stage = on_stage();
    stage.begin();
    stage.app.lock(true);
    stage.app.keep_gear_in(stage.folder.path());
    let found = crate::gear::read(stage.folder.path());
    assert!(found.is_locked);
}

#[test]
fn what_was_tapped_while_somebody_plays_live_is_never_saved() {
    let stage = on_stage();
    stage.begin();
    for beat in 0..6 {
        stage.app.tap(f64::from(beat) * 0.5);
    }
    stage.app.pass_on(&Nobody);
    assert!((song_of(&stage.app).tempo - 120.0).abs() < 0.1);
    stage.app.keep_in(stage.folder.path());
    assert_eq!(stage.saved(0).tempo, 240.0);
    stage.app.end_show(false, &Nobody).unwrap();
    assert_eq!(song_of(&stage.app).tempo, 240.0);
}

fn ticks_in(stage: &Stage, frames: usize) -> i64 {
    let before = stage.app.wires.position().unwrap();
    stage.hear(frames);
    stage.app.wires.position().unwrap() - before
}

#[test]
fn a_push_is_never_part_of_the_song_and_ends_when_nobody_holds_it_any_more() {
    let stage = on_stage();
    stage.edit(Change::Bars { bars: 8 });
    let song = song_of(&stage.app);
    stage.run();
    stage.hear(4_800);
    let usual = ticks_in(&stage, 48_000);
    stage.app.push(1.0);
    stage.hear(480);
    let pushed = ticks_in(&stage, 48_000);
    assert!(pushed > usual + usual / 50, "{pushed} {usual}");
    assert_eq!(song_of(&stage.app), song);
    // The window hangs from now on, and says nothing any more.
    stage
        .app
        .let_go_of_push(Instant::now() + Duration::from_secs(3));
    stage.hear(480);
    assert!((ticks_in(&stage, 48_000) - usual).abs() < 9);
}

#[test]
fn a_button_that_is_pulled_out_while_it_pushes_lets_go() {
    let stage = on_stage();
    stage.edit(Change::Bars { bars: 8 });
    let box_of_buttons = crate::midi::Device::new("Box".into(), false);
    let press = |value| box_of_buttons.hear(&stage.app.reach(), &[0xB0, 20, value]);
    stage.app.learn(Some("push"));
    press(127);
    press(0);
    stage.run();
    stage.hear(4_800);
    let usual = ticks_in(&stage, 48_000);
    press(127);
    stage.hear(480);
    assert!(ticks_in(&stage, 48_000) > usual + usual / 50);
    press(0);
    stage.hear(480);
    assert!((ticks_in(&stage, 48_000) - usual).abs() < 9);
    press(127);
    stage.app.forget(None);
    stage.hear(480);
    assert!((ticks_in(&stage, 48_000) - usual).abs() < 9);
}

/// A key that is held when the song changes is let go, and the next one sounds as usual.
#[test]
fn a_key_that_is_down_at_the_change_does_not_hang() {
    let stage = on_stage();
    stage.begin();
    stage.run();
    let part = KEYS;
    stage.app.wires.order(Order::Play(Event::NoteOn {
        part,
        note: 72,
        velocity: 0.9,
    }));
    stage.until("the last song", |stage| stage.now().at == Some(2));
    stage.app.wires.order(Order::Stop);
    // The old song rings out for twenty seconds at most.
    for _ in 0..21 * RATE as usize / 4_800 {
        stage.plugs.hear(&stage.app, 4_800);
    }
    let rest = stage.plugs.hear(&stage.app, 4_800);
    assert!(rest.iter().all(|x| x.abs() < 1e-5));
}
