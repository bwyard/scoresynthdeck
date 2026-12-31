//! Hold to repeat from a MIDI pad to the recording, the window and the saved song.

use super::faults::told;
use super::news::Window;
use super::pretend::speaker::{Plugs, RATE, USUAL};
use super::{App, locked};
use crate::midi::Device;
use deck_core::{BEAT, Change, Event, Grid, NoteLength, Order, SOUNDS, STEP, Shape};
use deck_recorder::Recorder;
use serde_json::Value;

/// A quarter of a second at 120 beats per minute.
const EIGHTH: usize = RATE as usize / 4;

/// Plays for this long, and tells everything that the window hears.
pub fn wait(plugs: &Plugs, app: &App, frames: usize) -> Vec<(String, Value)> {
    let tenths = 10;
    (0..tenths)
        .flat_map(|_| {
            plugs.hear(app, frames / tenths);
            told(app)
        })
        .collect()
}

pub fn notes(app: &App) -> Vec<(i64, i64, f32)> {
    app.look(|recorder| {
        let layers = recorder.song().layers.iter();
        let notes = layers.flat_map(|layer| &layer.notes);
        notes
            .map(|note| (note.at, note.length, note.velocity))
            .collect()
    })
}

#[test]
fn a_pad_that_is_held_on_a_midi_device_is_recorded_hit_by_hit() {
    let plugs = Plugs::default();
    plugs.are(&[USUAL]);
    let app = plugs.app();
    app.first_sound();
    app.edit(Change::Tempo { tempo: 120.0 }).unwrap();
    app.edit(Change::Swing { amount: 1.0 }).unwrap();
    let device = Device::new("Pads".into(), false);
    let hear = |message: &[u8]| device.hear(&app.reach(), message);
    app.wires.order(Order::Repeat(Some(Grid::default())));
    app.wires.order(Order::Run {
        count_in: false,
        whole: false,
    });
    app.step(Order::Song, Recorder::started);
    hear(&[0x99, 38, 127]);
    let heard = wait(&plugs, &app, 2 * EIGHTH - 480);
    // From here on in 32nds, and let go in the middle of one.
    app.wires.order(Order::Repeat(Some(Grid {
        length: NoteLength::ThirtySecond,
        triplet: false,
    })));
    wait(&plugs, &app, EIGHTH + EIGHTH / 8 + 480);
    hear(&[0x89, 38, 0]);
    let after = wait(&plugs, &app, EIGHTH);

    let count = |told: &[(String, Value)], name: &str| {
        let is_it = |(what, _): &&(String, Value)| what == name;
        told.iter().filter(is_it).count()
    };
    // The pad is lit all the time, and the hits of its own only blink.
    assert_eq!([count(&heard, "live"), count(&heard, "loop")], [1, 3]);
    assert_eq!(count(&after, "live"), 1);
    assert!(
        count(&heard, "song") >= 3,
        "the notes are not shown at once"
    );

    let now = notes(&app);
    let begins: Vec<_> = now.iter().map(|(at, ..)| *at).collect();
    let sixteenths = (0..4).map(|at| at * STEP);
    let faster = (0..5).map(|at| BEAT + at * STEP / 2);
    let wanted: Vec<_> = sixteenths.chain(faster).collect();
    assert_eq!(begins, wanted);
    assert!(
        now.iter()
            .all(|(_, length, force)| *length > 0 && force.to_bits() == 1.0_f32.to_bits())
    );
    assert!(
        now[..3]
            .iter()
            .all(|(_, length, _)| *length == STEP * 4 / 5)
    );

    // One hold is one undo, also while it still records.
    app.step(Order::Song, Recorder::undone);
    assert_eq!(notes(&app), []);
}

struct Nobody;

impl Window for Nobody {
    fn tell(&self, _: &str, _: impl serde::Serialize + Clone) {}
}

/// "zero" of the numbers.
const ZERO: f32 = 0.04;

fn says_the_next_word(app: &App) {
    let robot = SOUNDS.iter().position(|sound| sound.name == "Robot voice");
    app.wires.order(Order::Play(Event::Ready {
        part: 3,
        sound: robot.unwrap() as u8,
        knobs: [0.585, 0.5, ZERO, 0.4],
        shape: Shape::default(),
    }));
    app.wires.order(Order::NextWords(true));
}

fn three_hits(plugs: &Plugs, app: &App) {
    for velocity in [0.9, 0.0, 0.8, 0.0, 0.7, 0.0] {
        app.wires.order(Order::Hit { part: 3, velocity });
        wait(plugs, app, EIGHTH / 2);
    }
}

fn word(knob: f32) -> u8 {
    (knob * 11.0) as u8
}

fn words(app: &App) -> Vec<u8> {
    app.look(|recorder| {
        let notes = recorder.song().layers.iter().flat_map(|it| &it.notes);
        notes.map(|note| word(note.voice.knobs[2])).collect()
    })
}

/// The word that is on the screen, and the one that is saved.
fn shown_and_saved(app: &App) -> (u8, u8) {
    app.look(|recorder| {
        let saved = recorder.to_save().parts[3].knobs[2];
        (word(recorder.parts()[3].knobs[2]), word(saved))
    })
}

#[test]
fn a_robot_that_says_the_next_word_is_recorded_word_by_word_and_says_the_same_again() {
    let plugs = Plugs::default();
    plugs.are(&[USUAL]);
    let app = plugs.app();
    app.first_sound();
    says_the_next_word(&app);
    app.wires.order(Order::Run {
        count_in: false,
        whole: false,
    });
    app.step(Order::Song, Recorder::started);
    three_hits(&plugs, &app);
    assert_eq!(words(&app), [0, 1, 2]);
    // Whatever is said now changes nothing that was said then.
    app.step(Order::Song, |recorder| recorder.finished(Some(4 * STEP)));
    app.wires.order(Order::Hit {
        part: 3,
        velocity: 0.9,
    });
    wait(&plugs, &app, EIGHTH);
    app.wires.order(Order::NextWords(false));
    wait(&plugs, &app, EIGHTH);
    assert_eq!(words(&app), [0, 1, 2]);
    let knob = app.look(|recorder| recorder.parts()[3].knobs[2]);
    assert_eq!(knob.to_bits(), 0.04_f32.to_bits());
    app.step(Order::Song, Recorder::undone);
    assert_eq!(notes(&app), []);
}

#[test]
fn a_song_is_saved_with_the_chosen_word_while_the_robot_goes_on() {
    let place = tempfile::tempdir().unwrap();
    let plugs = Plugs::default();
    plugs.are(&[USUAL]);
    let app = plugs.app();
    app.first_sound();
    says_the_next_word(&app);
    wait(&plugs, &app, EIGHTH);
    // A beat plays its pad as it is, so its sound file is made of this too.
    app.edit(Change::Step {
        part: 3,
        step: 0,
        note: Some(38),
    })
    .unwrap();
    let before = app.look(Recorder::to_save);
    three_hits(&plugs, &app);
    assert_eq!(shown_and_saved(&app), (2, 0));
    assert_eq!(app.look(Recorder::to_save), before);
    let kept = app.keep_sound_in(place.path().into(), 3, "Zero").unwrap();
    // A sound for another pad changes nothing here, and undo does not either.
    let drum = app.look(|recorder| recorder.parts()[1]);
    let drum = deck_core::Part {
        volume: 0.2,
        ..drum
    };
    app.dress_with(&[(1, drum)], &[], None, &Nobody).unwrap();
    assert_eq!(shown_and_saved(&app), (2, 0));
    app.step(Order::Song, Recorder::undone);
    assert_eq!(shown_and_saved(&app).1, 0);
    app.use_sound_in(place.path().into(), kept.id, 3, &Nobody)
        .unwrap();
    assert_eq!(shown_and_saved(&app), (0, 0));
}

#[test]
fn a_new_song_and_a_new_speaker_begin_with_the_chosen_word() {
    let place = tempfile::tempdir().unwrap();
    let plugs = Plugs::default();
    plugs.are(&[USUAL]);
    let app = plugs.app();
    app.first_sound();
    says_the_next_word(&app);
    three_hits(&plugs, &app);
    assert_eq!(shown_and_saved(&app), (2, 0));
    let lent = locked(&app.keeper).lend_as_now();
    assert_eq!(word(lent.parts[3].knobs[2]), 0);
    app.begin_in(place.path()).unwrap();
    wait(&plugs, &app, EIGHTH);
    assert_eq!(shown_and_saved(&app), (0, 0));
    three_hits(&plugs, &app);
    assert_eq!(shown_and_saved(&app), (2, 0));
}

#[test]
fn a_word_that_a_hand_picks_is_the_one_that_is_saved() {
    let plugs = Plugs::default();
    plugs.are(&[USUAL]);
    let app = plugs.app();
    app.first_sound();
    says_the_next_word(&app);
    three_hits(&plugs, &app);
    app.wires.order(Order::Play(Event::Knob {
        part: 3,
        knob: 2,
        value: 5.5 / 11.0,
    }));
    wait(&plugs, &app, EIGHTH);
    assert_eq!(shown_and_saved(&app), (5, 5));
    three_hits(&plugs, &app);
    assert_eq!(shown_and_saved(&app), (7, 5));
}

#[test]
fn a_kept_sound_that_is_just_what_is_said_is_the_one_that_is_saved() {
    let plugs = Plugs::default();
    plugs.are(&[USUAL]);
    let app = plugs.app();
    app.first_sound();
    says_the_next_word(&app);
    three_hits(&plugs, &app);
    assert_eq!(shown_and_saved(&app), (2, 0));
    let said = app.look(|recorder| recorder.parts()[3]);
    app.dress(&[(3, said)], &Nobody).unwrap();
    assert_eq!(shown_and_saved(&app), (2, 2));
    app.undo(&Nobody);
    assert_eq!(shown_and_saved(&app).1, 0);
}

#[test]
fn a_recording_begins_with_the_chosen_word_also_while_the_loop_plays() {
    let plugs = Plugs::default();
    plugs.are(&[USUAL]);
    let app = plugs.app();
    app.first_sound();
    says_the_next_word(&app);
    app.wires.order(Order::Run {
        count_in: false,
        whole: false,
    });
    three_hits(&plugs, &app);
    app.begin_recording();
    three_hits(&plugs, &app);
    assert_eq!(words(&app), [0, 1, 2]);
}
