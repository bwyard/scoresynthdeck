//! How long the loop is, from a MIDI pad or the window to the ear.

use super::App;
use super::news::Window;
use super::pretend::speaker::{Plugs, RATE, USUAL};
use super::rolls::{notes, wait};
use super::stage::LOCKED;
use crate::midi::Device;
use deck_core::{Arrange, BAR, Change, Order};
use deck_recorder::Recorder;

/// Two seconds at 120 beats per minute.
const BAR_FRAMES: usize = RATE as usize * 2;
const DOWN: [u8; 3] = [0x99, 38, 127];
const UP: [u8; 3] = [0x89, 38, 0];

struct Nobody;

impl Window for Nobody {
    fn tell(&self, _: &str, _: impl serde::Serialize + Clone) {}
}

fn bars(app: &App) -> u8 {
    app.look(|recorder| recorder.song().bars)
}

fn picked(bars: u8) -> Change {
    Change::Bars { bars }
}

/// An empty song at a speed at which a bar is easy to count.
fn deck() -> (Plugs, App, Device) {
    let plugs = Plugs::default();
    plugs.are(&[USUAL]);
    let app = plugs.app();
    app.first_sound();
    app.edit(Change::Tempo { tempo: 120.0 }).unwrap();
    (plugs, app, Device::new("Pads".into(), false))
}

fn begin(app: &App) {
    app.step(Order::Song, Recorder::started);
    app.wires.order(Order::Run {
        count_in: false,
        whole: false,
    });
}

/// Hits the pad and plays on for this many bars. Gives how often the song played it meanwhile.
fn hit((plugs, app, device): &(Plugs, App, Device), after: f32) -> usize {
    let hear = |message: &[u8]| device.hear(&app.reach(), message);
    hear(&DOWN);
    let short = RATE as usize / 20;
    let first = wait(plugs, app, short);
    hear(&UP);
    let rest = (after * BAR_FRAMES as f32) as usize - short;
    let rest = wait(plugs, app, rest);
    let told = first.iter().chain(&rest);
    told.filter(|(what, _)| what == "loop").count()
}

#[test]
fn a_first_recording_goes_round_as_soon_as_it_ends_and_is_as_long_as_it_was() {
    let deck = deck();
    let (plugs, app, _) = &deck;
    begin(app);
    assert!(app.shown_song().is_first_loop());
    for _ in 0..3 {
        assert_eq!(hit(&deck, 1.0), 0);
    }
    let shown = app.finish();
    assert!(!shown.is_first_loop());
    assert_eq!(bars(app), 3);
    let begins: Vec<_> = notes(app).iter().map(|(at, ..)| (at + 100) / BAR).collect();
    assert_eq!(begins, [0, 1, 2]);
    let told = wait(plugs, app, 6 * BAR_FRAMES);
    let heard = told.iter().filter(|(what, _)| what == "loop").count();
    assert!((5..=7).contains(&heard), "{heard}");
}

#[test]
fn what_is_held_when_the_length_changes_is_not_lost() {
    let deck = deck();
    let (plugs, app, device) = &deck;
    app.edit(picked(4)).unwrap();
    begin(app);
    wait(plugs, app, 3 * BAR_FRAMES + BAR_FRAMES / 4);
    device.hear(&app.reach(), &DOWN);
    wait(plugs, app, BAR_FRAMES / 4);
    app.edit(picked(2)).unwrap();
    wait(plugs, app, BAR_FRAMES / 4);
    device.hear(&app.reach(), &UP);
    wait(plugs, app, BAR_FRAMES / 4);
    app.finish();
    let [(at, length, _)] = notes(app)[..] else {
        panic!("{:?}", notes(app))
    };
    assert!((at - 13 * BAR / 4).abs() < 100, "{at}");
    assert!((length - BAR / 4).abs() < 100, "{length}");
}

#[test]
fn what_is_held_when_undo_changes_the_length_is_not_written_with_a_wrong_one() {
    let deck = deck();
    let (plugs, app, device) = &deck;
    app.edit(picked(4)).unwrap();
    begin(app);
    wait(plugs, app, BAR_FRAMES / 4);
    app.edit(picked(1)).unwrap();
    wait(plugs, app, 2 * BAR_FRAMES + BAR_FRAMES / 4);
    device.hear(&app.reach(), &DOWN);
    wait(plugs, app, BAR_FRAMES / 4);
    // What was played last is the held note, and then the length.
    app.undo(&Nobody);
    assert_eq!((bars(app), notes(app).len()), (1, 0));
    app.undo(&Nobody);
    assert_eq!(bars(app), 4);
    wait(plugs, app, BAR_FRAMES / 4);
    device.hear(&app.reach(), &UP);
    wait(plugs, app, BAR_FRAMES / 4);
    app.finish();
    assert!(notes(app).is_empty(), "{:?}", notes(app));
}

#[test]
fn a_lock_only_keeps_what_would_not_be_heard_any_more() {
    let deck = deck();
    let (_, app, _) = &deck;
    app.edit(picked(4)).unwrap();
    begin(app);
    hit(&deck, 2.25);
    hit(&deck, 0.5);
    app.finish();
    app.lock(true);
    assert_eq!(app.edit(picked(2)).unwrap_err(), LOCKED);
    assert_eq!(bars(app), 4);
    for allowed in [3, 8, 4] {
        app.edit(picked(allowed)).unwrap();
        assert_eq!(bars(app), allowed);
    }
    app.lock(false);
    app.edit(picked(1)).unwrap();
    assert_eq!(notes(app).len(), 2, "they stay in the song");
    app.step(Order::Song, Recorder::undone);
    assert_eq!(bars(app), 4);
}

#[test]
fn a_first_recording_that_is_cut_short_comes_back_as_long_as_it_was() {
    let folder = tempfile::tempdir().unwrap();
    let deck = deck();
    let (_, app, _) = &deck;
    begin(app);
    for _ in 0..3 {
        hit(&deck, 1.0);
    }
    app.keep_in(folder.path());
    let kept = deck_files::kept(folder.path()).unwrap().opened.song;
    assert_eq!((kept.bars, kept.layers[0].notes.len()), (3, 3));
    // The sound file is made of this one.
    let (_, saved) = app.save_in(folder.path()).unwrap();
    assert_eq!(saved.bars, 3);
    assert!(app.shown_song().is_first_loop(), "the recording goes on");
    hit(&deck, 1.0);
    app.finish();
    assert_eq!(bars(app), 4);
}

#[test]
fn the_next_new_song_has_the_first_length_again_unless_somebody_picked_one() {
    let folder = tempfile::tempdir().unwrap();
    let deck = deck();
    let (_, app, _) = &deck;
    begin(app);
    hit(&deck, 5.0);
    app.finish();
    assert_eq!(bars(app), 5);
    app.begin_in(folder.path()).unwrap();
    assert_eq!(bars(app), 2);
    app.edit(picked(3)).unwrap();
    let how = Arrange::Copy;
    app.edit(Change::Arrange { how }).unwrap();
    app.begin_in(folder.path()).unwrap();
    assert_eq!(bars(app), 3);
}

#[test]
fn after_a_restart_or_another_song_a_first_recording_says_the_length_again() {
    let folder = tempfile::tempdir().unwrap();
    let place = folder.path();
    let first = deck();
    let (_, app, _) = &first;
    begin(app);
    hit(&first, 3.0);
    app.finish();
    app.keep_in(place);
    let (name, _) = app.save_in(place).unwrap();

    let again = deck();
    let (_, app, _) = &again;
    let records_first_loop = || {
        app.begin_in(place).unwrap();
        assert_eq!(bars(app), 2);
        begin(app);
        assert!(app.shown_song().is_first_loop());
        hit(&again, 5.0);
        app.finish();
        assert_eq!(bars(app), 5);
    };
    app.bring_back(place);
    assert_eq!(bars(app), 3);
    records_first_loop();
    app.open_in(place, &name).unwrap();
    assert_eq!(bars(app), 3);
    records_first_loop();
}
