//! Pull into time from a MIDI pad to the recording and back to the ear.

use super::faults::{Plugs, RATE, USUAL};
use super::rolls::{notes, wait};
use super::*;
use crate::midi::Device;
use deck_core::{Grid, HowFar, Pull, STEP};

/// An eighth of a second at 120 beats per minute.
const SIXTEENTH: usize = RATE as usize / 8;
const PAD: [u8; 3] = [0x99, 38, 127];

/// Hits a pad 20 ms before its step for 10 ms, and gives how often the song plays it in the rest of the round and in
/// the next one.
fn early_hit(pull: Option<Pull>) -> (App, [usize; 2]) {
    let plugs = Plugs::default();
    plugs.are(&[USUAL]);
    let app = plugs.app();
    app.first_sound();
    app.edit(Change::Tempo { tempo: 120.0 }).unwrap();
    app.edit(Change::Bars { bars: 1 }).unwrap();
    let device = Device::new("Pads".into(), false);
    let hear = |message: &[u8]| device.hear(&app.reach(), message);
    app.step(Order::Song, |recorder| recorder.pulling(pull));
    app.wires.order(Order::Run {
        count_in: false,
        whole: false,
    });
    app.step(Order::Song, Recorder::started);
    let early = RATE as usize / 50;
    wait(&plugs, &app, SIXTEENTH - early);
    hear(&PAD);
    let before = wait(&plugs, &app, early / 2);
    hear(&[0x89, 38, 0]);
    let round = wait(&plugs, &app, 14 * SIXTEENTH);
    let next = wait(&plugs, &app, 4 * SIXTEENTH);
    let count = |told: &[(String, serde_json::Value)]| {
        told.iter().filter(|(what, _)| what == "loop").count()
    };
    assert_eq!(count(&before), 0);
    (app, [count(&round), count(&next)])
}

#[test]
fn an_early_hit_is_written_on_its_step_and_heard_again_only_in_the_next_round() {
    let (app, heard) = early_hit(Some(Pull {
        grid: Grid::default(),
        how_far: HowFar::Fully,
    }));
    let [(at, length, _)] = notes(&app)[..] else {
        panic!("not one note")
    };
    assert_eq!(at, STEP);
    // 10 ms are 19 ticks, give or take a piece of sound.
    assert!((10..=30).contains(&length), "{length}");
    assert_eq!(heard, [0, 1]);
}

#[test]
fn it_is_off_at_first_and_then_a_hit_stays_where_it_was() {
    let (app, heard) = early_hit(None);
    let at = notes(&app)[0].0;
    assert!((STEP - 45..STEP - 30).contains(&at), "{at}");
    assert_eq!(heard, [0, 1]);
}
