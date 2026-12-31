//! What happens when something breaks: the disk, the speaker, the helper of the sound thread or the window.
//! It has to show, the last good song has to stay, and nothing may stop or wait for ever.

use super::news::Window;
use super::speaker::{LOST, keep_sound};
use super::{App, locked};
use crate::audio::{self, Wires};
use crate::gear::{self, Chosen};
use crate::second_core::SecondCore;
use deck_core::{Alone, Change, Event, Heard, KEYS, Layer, Order, Song, Take, loudest};
use deck_files::disk::Place;
use deck_files::pretend::{Goes, Pretend};
use deck_recorder::Recorder;
use serde::Serialize;
use serde_json::{Value, json};
use std::io::ErrorKind;
use std::path::Path;
use std::sync::atomic::Ordering;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::thread::{sleep, spawn};
use std::time::{Duration, Instant};

const NAME: &str = "song-1";
/// What a disk can say: it is full, not allowed, held by another program, only for reading, or broken.
const PROBLEMS: [ErrorKind; 5] = [
    ErrorKind::StorageFull,
    ErrorKind::PermissionDenied,
    ErrorKind::ResourceBusy,
    ErrorKind::ReadOnlyFilesystem,
    ErrorKind::Other,
];

fn songs(disk: &Pretend) -> Place<'_> {
    Place::on(disk, Path::new("songs"))
}

/// A song with a recording of its own, which is a file of its own.
fn sung(id: u64, bars: u8) -> Song {
    let take = Take {
        id,
        ticks: 100,
        sample_rate: 8_000,
        sound: vec![0.25; id as usize * 500].into(),
    };
    Song {
        bars,
        layers: vec![Layer {
            take: Some(take),
            ..Layer::default()
        }],
        ..Song::default()
    }
}

fn before() -> Song {
    sung(1, 2)
}

fn after() -> Song {
    sung(2, 4)
}

/// Everything in it, with every recording. Two songs are also the same when only their recordings differ.
fn whole(song: &Song) -> (Song, Vec<f32>) {
    let sound = song.takes().flat_map(|take| take.sound.to_vec()).collect();
    (song.clone(), sound)
}

fn kept(disk: &Pretend) -> Song {
    deck_files::kept(songs(disk)).unwrap().opened.song
}

fn saved(disk: &Pretend) -> Song {
    deck_files::open(songs(disk), NAME).unwrap()
}

/// A disk on which the first song is kept and saved, and is safe from a power cut.
fn with_a_song() -> Pretend {
    let disk = Pretend::empty();
    deck_files::save(songs(&disk), NAME, &before()).unwrap();
    deck_files::keep(songs(&disk), &before(), Some(NAME), true).unwrap();
    disk
}

/// How many steps it takes to do this well.
fn steps_of(disk: &Pretend, does: impl Fn(&Pretend)) -> usize {
    let disk = disk.copy();
    disk.goes(Goes::Well);
    does(&disk);
    disk.steps()
}

#[derive(Clone, Default)]
struct Notebook(Arc<Mutex<Vec<(String, Value)>>>);

impl Window for Notebook {
    fn tell(&self, what: &str, details: impl Serialize + Clone) {
        let details = serde_json::to_value(details).unwrap();
        locked(&self.0).push((what.to_owned(), details));
    }
}

pub fn told(app: &App) -> Vec<(String, Value)> {
    let window = Notebook::default();
    app.pass_on(&window);
    locked(&window.0).clone()
}

/// What the window is told of a trouble that began or is over.
fn told_of_trouble(app: &App) -> Vec<Value> {
    let all = told(app).into_iter();
    all.filter(|(what, _)| what == "trouble")
        .map(|(_, how)| how)
        .collect()
}

fn begins_with(told: &[Value], words: &str) -> bool {
    matches!(told, [Value::String(text)] if text.starts_with(words))
}

#[test]
fn after_a_power_cut_at_any_step_of_saving_the_old_song_or_the_new_one_opens() {
    let disk = with_a_song();
    let keep = |disk: &Pretend| {
        let app = App::quiet();
        locked(&app.kept).name = Some(NAME.into());
        app.go_on_with(after());
        app.save_in(songs(disk)).map(drop)
    };
    let steps = steps_of(&disk, |disk| keep(disk).unwrap());
    assert!(steps > 10, "{steps}");
    let either = [before(), after()].map(|song| whole(&song));
    for cut in 0..=steps {
        let disk = disk.copy();
        disk.goes(Goes::WrongFrom(cut, ErrorKind::Other));
        assert_eq!(keep(&disk).is_ok(), cut == steps, "step {cut}");
        for later in disk.after_a_power_cut() {
            let found = [kept(&later), saved(&later)].map(|song| whole(&song));
            assert!(
                found.iter().all(|song| either.contains(song)),
                "step {cut}: {found:?}"
            );
            if cut == steps {
                assert!(found.iter().all(|song| *song == whole(&after())));
            }
            // What was left half done is not in the way.
            keep(&later).unwrap();
            assert_eq!(whole(&saved(&later)), whole(&after()));
        }
    }
}

#[test]
fn after_a_power_cut_at_any_step_the_settings_are_the_old_or_the_new_ones() {
    let old = Chosen {
        volume: 0.2,
        ..Chosen::default()
    };
    let new = Chosen {
        volume: 0.1,
        speaker: Some("headphones".into()),
        ..Chosen::default()
    };
    let disk = Pretend::empty();
    gear::write(songs(&disk), &old).unwrap();
    let steps = steps_of(&disk, |disk| gear::write(songs(disk), &new).unwrap());
    for cut in 0..=steps {
        let disk = disk.copy();
        disk.goes(Goes::WrongFrom(cut, ErrorKind::Other));
        assert_eq!(gear::write(songs(&disk), &new).is_ok(), cut == steps);
        for later in disk.after_a_power_cut() {
            let found = gear::read(songs(&later));
            let is_right = found == new || (cut < steps && found == old);
            assert!(is_right, "step {cut}: {found:?}");
        }
    }
}

/// Every way a disk can fail while something is done: once, or from some moment on.
fn every_fault(steps: usize) -> impl Iterator<Item = Goes> {
    PROBLEMS.into_iter().flat_map(move |kind| {
        (0..steps).flat_map(move |step| [Goes::WrongFrom(step, kind), Goes::WrongAt(step, kind)])
    })
}

/// The app goes on with the first song, which somebody then changed into the second.
fn changed(disk: &Pretend) -> App {
    let app = App::quiet();
    app.bring_back(songs(disk));
    assert_eq!(whole(&app.look(Recorder::to_save)), whole(&before()));
    app.keep_in(songs(disk));
    app.go_on_with(after());
    assert_eq!(told_of_trouble(&app), [] as [Value; 0]);
    app
}

#[test]
fn a_song_that_can_not_be_kept_is_told_and_tried_again_and_the_last_good_one_stays() {
    let disk = with_a_song();
    let app = changed(&disk);
    let steps = steps_of(&disk, |disk| app.keep_in(songs(disk)));
    let either = [before(), after()].map(|song| whole(&song));
    for goes in every_fault(steps) {
        let disk = disk.copy();
        let app = changed(&disk);
        disk.goes(goes);
        app.keep_in(songs(&disk));
        let told = told_of_trouble(&app);
        assert!(begins_with(&told, "Not saved: "), "{goes:?}: {told:?}");
        assert_eq!(told_of_trouble(&app), [] as [Value; 0]);
        assert!(app.trouble().is_some());

        disk.goes(Goes::Well);
        for song in [kept(&disk), saved(&disk)] {
            assert!(either.contains(&whole(&song)), "{goes:?}");
        }
        app.keep_in(songs(&disk));
        assert_eq!(told_of_trouble(&app), [json!(null)]);
        assert_eq!(whole(&kept(&disk)), whole(&after()), "{goes:?}");
        assert_eq!(whole(&saved(&disk)), whole(&before()), "{goes:?}");
    }
}

/// The app closes, or another song is opened.
#[test]
fn a_song_that_can_not_be_put_in_its_file_stays_in_the_old_one_and_goes_in_the_next_time() {
    let disk = with_a_song();
    let app = changed(&disk);
    let steps = steps_of(&disk, |disk| app.close_in(songs(disk)).unwrap());
    let either = [before(), after()].map(|song| whole(&song));
    let mut failed = 0;
    for goes in every_fault(steps) {
        let disk = disk.copy();
        let app = changed(&disk);
        disk.goes(goes);
        let closed = app.close_in(songs(&disk));
        failed += usize::from(closed.is_err());
        disk.goes(Goes::Well);
        for later in disk.after_a_power_cut().into_iter().chain([disk]) {
            for song in [kept(&later), saved(&later)] {
                assert!(either.contains(&whole(&song)), "{goes:?}");
            }
            if closed.is_ok() {
                assert_eq!(whole(&saved(&later)), whole(&after()), "{goes:?}");
            }
            let next = App::quiet();
            next.bring_back(songs(&later));
            let song = next.look(Recorder::to_save);
            next.catch_up(songs(&later));
            assert_eq!(whole(&saved(&later)), whole(&song), "{goes:?}");
        }
    }
    assert!(failed > steps, "{failed}");
}

/// Save, Export and closing the app at the same moment, while the disk is slow.
#[test]
fn whoever_saves_while_a_song_is_written_waits_for_it() {
    let disk = with_a_song();
    let app = changed(&disk);
    let waiting = disk.keep_waiting();
    std::thread::scope(|threads| {
        let save = || app.save_in(songs(&disk)).map(|(name, _)| name);
        let saving: Vec<_> = (0..3).map(|_| threads.spawn(save)).collect();
        let closing = threads.spawn(|| app.close_in(songs(&disk)));
        sleep(Duration::from_millis(50));
        assert!(saving.iter().all(|one| !one.is_finished()) && !closing.is_finished());
        drop(waiting);
        for one in saving {
            assert_eq!(one.join().unwrap().as_deref(), Ok(NAME));
        }
        assert_eq!(closing.join().unwrap(), Ok(()));
    });
    assert_eq!(whole(&saved(&disk)), whole(&after()));
    assert_eq!(whole(&kept(&disk)), whole(&after()));
    let left = songs(&disk).names();
    assert!(left.iter().all(|name| !name.contains(".new")), "{left:?}");
}

#[test]
fn only_a_changed_song_is_written_again() {
    let disk = with_a_song();
    let app = App::quiet();
    app.bring_back(songs(&disk));
    app.keep_in(songs(&disk));
    disk.goes(Goes::WrongFrom(0, ErrorKind::Other));
    app.save_in(songs(&disk)).unwrap();
    app.keep_in(songs(&disk));
    app.close_in(songs(&disk)).unwrap();
    assert_eq!(disk.steps(), 0);
}

#[test]
fn the_trouble_is_over_when_the_song_is_again_as_it_was_kept() {
    let disk = with_a_song();
    let app = changed(&disk);
    disk.goes(Goes::WrongFrom(0, ErrorKind::StorageFull));
    app.keep_in(songs(&disk));
    assert!(begins_with(&told_of_trouble(&app), "Not saved: "));
    app.go_on_with(before());
    app.keep_in(songs(&disk));
    assert_eq!(told_of_trouble(&app), [json!(null)]);
}

#[test]
fn settings_that_can_not_be_kept_are_told_and_tried_again() {
    let disk = Pretend::empty();
    let quieter = |disk: &Pretend, volume| {
        let app = App::quiet();
        app.set_volume(volume);
        app.keep_gear_in(songs(disk));
        app
    };
    quieter(&disk, 0.2);
    let steps = steps_of(&disk, |disk| drop(quieter(disk, 0.1)));
    for goes in every_fault(steps) {
        let disk = disk.copy();
        disk.goes(goes);
        let app = quieter(&disk, 0.1);
        let told = told_of_trouble(&app);
        assert!(
            begins_with(&told, "Settings not kept: "),
            "{goes:?}: {told:?}"
        );
        disk.goes(Goes::Well);
        assert!([0.2, 0.1].contains(&gear::read(songs(&disk)).volume));
        app.keep_gear_in(songs(&disk));
        assert_eq!(told_of_trouble(&app), [json!(null)]);
        assert_eq!(gear::read(songs(&disk)).volume, 0.1);
    }
}

#[test]
fn whoever_plays_does_not_wait_until_the_settings_are_written() {
    let disk = Pretend::empty();
    let app = App::quiet();
    app.set_volume(0.2);
    let waiting = disk.keep_waiting();
    let is_free = std::thread::scope(|threads| {
        threads.spawn(|| app.keep_gear_in(songs(&disk)));
        while app.gear_changed.load(Ordering::Relaxed) {
            sleep(Duration::from_millis(1));
        }
        // It waits for the disk by now.
        sleep(Duration::from_millis(100));
        let is_free = app.chosen.try_lock().is_ok();
        drop(waiting);
        is_free
    });
    assert!(is_free);
    assert_eq!(gear::read(songs(&disk)).volume, 0.2);
}

fn read(disk: &Pretend, name: &str) -> Vec<u8> {
    songs(disk).read(name).unwrap()
}

/// The names of what was put aside.
fn aside(disk: &Pretend) -> Vec<String> {
    let names = songs(disk).names().into_iter();
    names.filter(|name| name.contains("damaged")).collect()
}

/// It may be good, and only held by another program for a moment.
#[test]
fn a_last_song_that_can_not_be_read_or_moved_is_never_written_over() {
    for kind in PROBLEMS {
        let disk = with_a_song();
        let text = read(&disk, "working.json");
        let app = App::quiet();
        disk.goes(Goes::WrongFrom(0, kind));
        app.bring_back(songs(&disk));
        let told = told_of_trouble(&app);
        assert!(begins_with(&told, "The last song could not be opened: "));

        app.go_on_with(after());
        // The disk writes again, but the old song still can't be moved.
        for step in 0..20 {
            disk.goes(Goes::WrongAt(step, kind));
            app.keep_in(songs(&disk));
            disk.goes(Goes::Well);
            let is_there = aside(&disk).iter().any(|name| read(&disk, name) == text);
            assert!(is_there || read(&disk, "working.json") == text, "{step}");
        }
        app.keep_in(songs(&disk));
        assert_eq!(aside(&disk).len(), 1);
        assert_eq!(whole(&kept(&disk)), whole(&after()));
        assert_eq!(app.trouble(), None);
    }
}

#[test]
fn somebody_hears_where_a_damaged_song_went() {
    let disk = Pretend::empty();
    let place = songs(&disk);
    let damage = |file: &mut dyn deck_files::disk::NewFile| file.write_all(b"{ half");
    place.write("working.json", "new", damage).unwrap();
    let app = App::quiet();
    app.bring_back(place);
    let names = aside(&disk);
    assert_eq!(names.len(), 1);
    assert!(app.trouble().is_some_and(|text| text.ends_with(&names[0])));
    // It stays on the screen until something new is kept.
    app.keep_in(place);
    assert!(app.trouble().is_some());
    app.go_on_with(after());
    app.keep_in(place);
    assert_eq!(app.trouble(), None);
}

#[test]
fn a_silent_recording_is_told_until_the_song_is_changed_or_another_one_is_open() {
    const SILENT: &str = "A recording in this song is silent: ";
    let disk = Pretend::empty();
    deck_files::save_as_before(songs(&disk), NAME, &before()).unwrap();
    deck_files::keep(songs(&disk), &before(), None, false).unwrap();
    let damage = |file: &mut dyn deck_files::disk::NewFile| file.write_all(b"no sound");
    let place = songs(&disk);
    place.write("microphone-1.wav", "new", damage).unwrap();
    let is_told = |app: &App| app.trouble().is_some_and(|text| text.starts_with(SILENT));

    let app = App::quiet();
    app.bring_back(place);
    assert!(is_told(&app));
    // It is only written again as it is.
    app.keep_in(place);
    app.keep_in(place);
    assert!(is_told(&app));
    app.edit(Change::Bars { bars: 4 }).unwrap();
    app.keep_in(place);
    assert_eq!(app.trouble(), None);

    app.open_in(place, NAME).unwrap();
    assert!(is_told(&app));
    app.keep_in(place);
    assert!(is_told(&app));
    app.begin_in(place).unwrap();
    assert_eq!(app.trouble(), None);
    // The damaged file is never written over, because somebody may still repair it.
    assert_eq!(read(&disk, "microphone-1.wav"), b"no sound");
}

#[test]
fn an_empty_disk_is_no_trouble() {
    let app = App::quiet();
    app.bring_back(songs(&Pretend::empty()));
    assert_eq!(app.trouble(), None);
}

/// A real full disk, which every Linux has.
#[cfg(target_os = "linux")]
#[test]
fn a_real_full_disk_is_told_and_the_last_good_song_stays() {
    let place = tempfile::tempdir().unwrap();
    let app = App::quiet();
    app.go_on_with(before());
    app.keep_in(place.path());
    let new = place.path().join("working.new");
    std::os::unix::fs::symlink("/dev/full", &new).unwrap();
    app.go_on_with(after());
    app.keep_in(place.path());
    assert!(begins_with(&told_of_trouble(&app), "Not saved: "));
    let kept = || whole(&deck_files::kept(place.path()).unwrap().opened.song);
    assert_eq!(kept(), whole(&before()));
    std::fs::remove_file(&new).unwrap();
    app.keep_in(place.path());
    assert_eq!(kept(), whole(&after()));
}

pub const RATE: u32 = 48_000;
const LATE: Duration = Duration::from_millis(20);

fn on(note: u8) -> Order {
    Order::Play(Event::NoteOn {
        part: KEYS,
        note,
        velocity: 1.0,
    })
}

fn filled<H: deck_core::Helper>(
    speakers: &mut audio::Speakers<H>,
    wires: &Wires,
    frames: usize,
) -> Vec<f32> {
    let mut output = vec![9.0; frames * 2];
    speakers.fill(&mut output, wires, (Instant::now(), LATE));
    output
}

#[test]
fn a_speaker_that_is_pulled_out_is_told_once_and_nothing_plays_any_more() {
    for (kind, is_lost) in [
        (cpal::ErrorKind::DeviceNotAvailable, true),
        (cpal::ErrorKind::StreamInvalidated, true),
        (cpal::ErrorKind::Xrun, false),
        (cpal::ErrorKind::DeviceChanged, false),
        (cpal::ErrorKind::BackendError, false),
    ] {
        let app = App::quiet();
        app.wires.order(Order::Run {
            count_in: false,
            whole: false,
        });
        let mut speakers = app.speakers((RATE, 2), Alone::default());
        filled(&mut speakers, &app.wires, 480);
        assert!(app.wires.position().is_some());
        while app.wires.heard.pop().is_some() {}
        app.wires.pulse.complain(cpal::Error::new(kind));
        let wanted = is_lost.then(|| ("lost".to_owned(), json!(LOST)));
        assert_eq!(told(&app), Vec::from_iter(wanted), "{kind:?}");
        assert_eq!(told(&app), []);
        assert_eq!(app.wires.position().is_none(), is_lost);
        assert_eq!(app.problem().is_some(), is_lost);
    }
}

const RUN: Order = Order::Run {
    count_in: true,
    whole: false,
};

/// How many steps of the song the window hears of, and nothing about a sound that is gone.
fn steps(app: &App) -> usize {
    let told = told(app);
    let is_calm = |what: &str| what != "lost" && what != "stopped";
    assert!(told.iter().all(|(what, _)| is_calm(what)), "{told:?}");
    told.iter().filter(|(what, _)| what == "step").count()
}

/// On Linux this came about once in ten times when the app began. The song stopped, and the window said that it
/// was still counting in.
#[test]
fn a_song_goes_on_after_a_complaint_when_the_sound_does() {
    let plugs = Plugs::default();
    plugs.are(&[USUAL]);
    let app = plugs.app();
    app.first_sound();
    app.wires.order(RUN);
    let complain = || {
        let unclear = cpal::ErrorKind::BackendError;
        app.wires.pulse.complain(cpal::Error::new(unclear));
    };
    let mut heard = 0;
    for _ in 0..80 {
        plugs.hear(&app, 4_800);
        complain();
        heard += steps(&app);
        sleep(Duration::from_millis(10));
        app.look_for_sound();
    }
    assert!(heard > 30, "only {heard} steps");

    let looks = (0..200).find_map(|look| {
        sleep(Duration::from_millis(10));
        let told = told(&app);
        (!told.is_empty()).then_some((look, told))
    });
    let (look, told) = looks.unwrap();
    assert!(look >= 25, "{look}");
    assert_eq!(told, [("lost".to_owned(), json!(LOST))]);
}

#[test]
fn what_is_begun_without_a_speaker_is_said_not_to_play() {
    let plugs = Plugs::default();
    plugs.are(&[USUAL]);
    let app = plugs.app();
    app.first_sound();
    plugs.pull_out(&app);
    app.conduct(RUN);
    assert_eq!(told(&app), [("stopped".to_owned(), json!(LOST))]);
    assert_eq!(told(&app), []);
}

/// Another speaker begins without the song, whoever asked for it.
#[test]
fn a_song_that_the_deck_does_not_play_any_more_is_told_once() {
    let plugs = Plugs::default();
    plugs.are(&[USUAL, "headphones"]);
    let app = plugs.app();
    app.first_sound();
    let look = |app: &App| {
        plugs.hear(app, 480);
        steps(app)
    };
    app.conduct(RUN);
    assert!((0..100).map(|_| look(&app)).sum::<usize>() > 0);
    app.use_speaker(Some("headphones".into())).unwrap();
    let all: Vec<_> = (0..10)
        .flat_map(|_| {
            plugs.hear(&app, 480);
            told(&app)
        })
        .collect();
    assert_eq!(all, [("stopped".to_owned(), json!(null))]);
}

#[test]
fn a_song_that_is_begun_and_ended_by_somebody_is_never_said_to_have_stopped() {
    let plugs = Plugs::default();
    plugs.are(&[USUAL]);
    let app = plugs.app();
    app.first_sound();
    let whole = Order::Run {
        count_in: false,
        whole: true,
    };
    let from = Order::RunFrom {
        from: 0,
        place: None,
    };
    for order in [RUN, Order::Stop, from, RUN, whole, Order::Stop, Order::Stop] {
        app.conduct(order);
        // Also while the deck did not hear of it yet.
        (0..5).for_each(|_| assert_eq!(steps(&app), 0));
        for _ in 0..30 {
            plugs.hear(&app, 480);
            steps(&app);
        }
    }
}

/// The deck takes an order while it makes a piece of sound, and says where the song is after that.
#[test]
fn the_deck_gets_the_time_to_begin_and_a_song_that_is_over_has_not_stopped() {
    let app = App::quiet();
    app.wires.order(RUN);
    app.wires.orders.pop();
    for _ in 0..2 {
        assert_eq!(told(&app), []);
        app.wires.pulse.beat();
    }
    assert_eq!(told(&app), [("stopped".to_owned(), json!(null))]);

    app.wires.order(RUN);
    app.wires.orders.pop();
    app.wires.heard.force_push(Heard::End);
    assert_eq!(told(&app), [("end".to_owned(), json!(null))]);
    (0..5).for_each(|_| app.wires.pulse.beat());
    assert_eq!(told(&app), []);
}

#[test]
fn a_new_speaker_does_not_play_what_was_asked_while_there_was_none() {
    let app = App::quiet();
    (40..90).for_each(|note| app.wires.order(on(note)));
    // There is no sound card in this test, so it can't begin.
    assert!(app.sound_from(None).is_err());
    let mut speakers = app.speakers((RATE, 2), Alone::default());
    let sound = filled(&mut speakers, &app.wires, 4_800);
    assert!(sound.iter().all(|x| x.to_bits() == 0));
}

/// The name of a speaker, and what plays on it.
type Playing = Option<(String, audio::Speakers<Alone>)>;

/// Speakers that can be plugged in and pulled out.
#[derive(Clone, Default)]
pub struct Plugs {
    there: Arc<Mutex<Vec<&'static str>>>,
    playing: Arc<Mutex<Playing>>,
}

pub const USUAL: &str = "the usual one";

impl Plugs {
    pub fn app(&self) -> App {
        let (sound, wanted) = channel();
        let app = App {
            sound,
            ..App::quiet()
        };
        let Self { there, playing } = self.clone();
        keep_sound(Arc::clone(&app.wires), wanted, move |_, begin| {
            let name = begin.speaker.unwrap_or_else(|| USUAL.into());
            if !locked(&there).contains(&name.as_str()) {
                return Err("it is not plugged in".into());
            }
            let deck = deck_core::Deck::new(RATE, begin.song, Alone::default());
            let speakers = audio::Speakers::new(deck.at_volume(begin.volume), RATE, 2);
            *locked(&playing) = Some((name, speakers));
            Ok(())
        });
        app
    }

    pub fn are(&self, there: &[&'static str]) {
        *locked(&self.there) = there.to_vec();
    }

    /// Pulls out the one that plays.
    pub fn pull_out(&self, app: &App) {
        self.are(&[]);
        *locked(&self.playing) = None;
        let gone = cpal::ErrorKind::DeviceNotAvailable;
        app.wires.pulse.complain(cpal::Error::new(gone));
        assert_eq!(told(app), [("lost".to_owned(), json!(LOST))]);
    }

    fn name(&self) -> Option<String> {
        locked(&self.playing).as_ref().map(|(name, _)| name.clone())
    }

    pub fn hear(&self, app: &App, frames: usize) -> Vec<f32> {
        let mut playing = locked(&self.playing);
        let (_, speakers) = playing.as_mut().expect("there is no speaker");
        filled(speakers, &app.wires, frames)
    }

    /// What a key sounds like from now on, with the sounds and the volume of now.
    fn key(&self, app: &App) -> Vec<f32> {
        app.wires.order(on(60));
        self.hear(app, 4_800)
    }
}

fn back() -> (String, Value) {
    ("lost".to_owned(), json!(null))
}

#[test]
fn the_sound_comes_back_with_the_speaker_as_it_was_and_without_old_keys() {
    let plugs = Plugs::default();
    plugs.are(&[USUAL]);
    let app = plugs.app();
    app.first_sound();
    app.set_volume(0.3);
    let organ = Event::Sound {
        part: KEYS,
        sound: 9,
    };
    app.wires.order(Order::Play(organ));
    plugs.hear(&app, 4_800);
    told(&app);
    let before = plugs.key(&app);
    told(&app);

    plugs.pull_out(&app);
    (40..90).for_each(|note| app.wires.order(on(note)));
    app.look_for_sound();
    assert_eq!((plugs.name(), told(&app)), (None, vec![]));
    assert!(app.problem().is_some());

    plugs.are(&[USUAL]);
    app.look_for_sound();
    assert_eq!((app.problem(), told(&app)), (None, vec![back()]));
    let silence = plugs.hear(&app, 4_800);
    assert!(silence.iter().all(|x| x.to_bits() == 0), "old keys sound");
    let [before, now] = [before, plugs.key(&app)].map(|sound| loudest(&sound));
    assert!(
        before > 0.01 && (now / before - 1.0).abs() < 0.05,
        "{before} {now}"
    );

    // Nothing is begun again while it works.
    told(&app);
    app.look_for_sound();
    assert_eq!(told(&app), []);
}

#[test]
fn a_speaker_that_was_missing_at_the_start_is_used_when_it_comes() {
    let plugs = Plugs::default();
    let app = plugs.app();
    app.first_sound();
    assert!(app.problem().is_some());
    app.look_for_sound();
    assert_eq!(told(&app), []);
    plugs.are(&[USUAL]);
    app.look_for_sound();
    assert_eq!((app.problem(), told(&app)), (None, vec![back()]));
    assert_eq!(plugs.name().as_deref(), Some(USUAL));
}

/// Somebody who pulls out headphones does not want everybody to hear it.
#[test]
fn the_sound_does_not_jump_from_headphones_to_the_loudspeakers() {
    let plugs = Plugs::default();
    plugs.are(&[USUAL, "headphones"]);
    let app = plugs.app();
    app.first_sound();
    app.use_speaker(Some("headphones".into())).unwrap();
    plugs.pull_out(&app);
    plugs.are(&[USUAL]);
    app.look_for_sound();
    assert_eq!(plugs.name(), None);
    plugs.are(&[USUAL, "headphones"]);
    app.look_for_sound();
    assert_eq!(plugs.name().as_deref(), Some("headphones"));
}

#[test]
fn a_helper_that_breaks_gives_silence_and_a_word_and_no_endless_wait() {
    let app = App::quiet();
    app.wires.order(on(60));
    let mut speakers = app.speakers((RATE, 2), SecondCore::after(|| panic!("on purpose")));
    let (tell, told_sound) = channel();
    let wires = Arc::clone(&app.wires);
    spawn(move || {
        let sound = [480, 4_800].map(|frames| filled(&mut speakers, &wires, frames));
        tell.send(sound.concat())
    });
    let sound = told_sound.recv_timeout(Duration::from_secs(20));
    let sound = sound.expect("the sound thread waits for a helper that is gone");
    assert!(sound.iter().all(|x| x.to_bits() == 0));
    assert_eq!(told(&app)[0], ("lost".to_owned(), json!(LOST)));
}

/// A window that takes for ever to hear something.
struct Stuck(Arc<Mutex<()>>);

impl Window for Stuck {
    fn tell(&self, _: &str, _: impl Serialize + Clone) {
        drop(locked(&self.0));
    }
}

#[test]
fn a_window_that_is_stuck_does_not_change_the_sound() {
    fn play(window: Option<Stuck>) -> Vec<f32> {
        let app = App::quiet();
        app.step(Order::Open, |it| it.opened(after()));
        app.wires.order(Order::Run {
            count_in: false,
            whole: false,
        });
        let mut speakers = app.speakers((RATE, 2), Alone::default());
        if let Some(window) = window {
            app.clone().follow(window);
        }
        (0..500)
            .flat_map(|turn: u32| {
                let note = 40 + (turn % 50) as u8;
                app.wires.order(on(note));
                let let_go = Event::NoteOff { part: KEYS, note };
                app.wires.order(Order::Play(let_go));
                filled(&mut speakers, &app.wires, 480)
            })
            .collect()
    }
    let wait = Arc::new(Mutex::new(()));
    let held = locked(&wait);
    let (tell, told) = channel();
    let window = Stuck(Arc::clone(&wait));
    spawn(move || tell.send(play(Some(window))));
    let stuck = told.recv_timeout(Duration::from_secs(20));
    let stuck = stuck.expect("the sound waits for the window");
    drop(held);
    assert!(stuck.iter().any(|x| x.abs() > 0.1));
    assert!(stuck == play(None), "the window changed the sound");
}
