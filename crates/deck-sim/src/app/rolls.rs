//! Hold to repeat from a MIDI pad to the recording, the window and the saved song.

use super::faults::{Plugs, RATE, USUAL, told};
use super::*;
use crate::midi::Device;
use deck_core::{BEAT, Grid, NoteLength, SOUNDS, STEP, Shape};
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

#[test]
fn a_robot_that_says_the_next_word_is_recorded_word_by_word_and_says_the_same_again() {
    let plugs = Plugs::default();
    plugs.are(&[USUAL]);
    let app = plugs.app();
    app.first_sound();
    let robot = SOUNDS.iter().position(|sound| sound.name == "Robot voice");
    // "zero" of the numbers.
    app.wires.order(Order::Play(Event::Ready {
        part: 3,
        sound: robot.unwrap() as u8,
        knobs: [0.585, 0.5, 0.04, 0.4],
        shape: Shape::default(),
    }));
    app.wires.order(Order::NextWords(true));
    app.wires.order(Order::Run {
        count_in: false,
        whole: false,
    });
    app.step(Order::Song, Recorder::started);
    for velocity in [0.9, 0.0, 0.8, 0.0, 0.7, 0.0] {
        app.wires.order(Order::Hit { part: 3, velocity });
        wait(&plugs, &app, EIGHTH / 2);
    }
    let words = |app: &App| {
        app.look(|recorder| {
            let notes = recorder.song().layers.iter().flat_map(|it| &it.notes);
            let word = |knob: f32| (knob * 11.0) as u8;
            notes
                .map(|note| word(note.voice.knobs[2]))
                .collect::<Vec<_>>()
        })
    };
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
