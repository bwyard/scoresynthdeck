//! For a test that plays a note with noise more than once and takes the average. Every note has its own noise, and in a
//! new synth the first note always has the same.

use deck_core::{Event, ShapeDial};

const PAD: u8 = 1;

/// As if this many notes were played before. Nobody hears them, and they are over at once.
pub fn after_notes(count: usize) -> impl Iterator<Item = Event> {
    let silent = [
        Event::Volume {
            part: PAD,
            value: 0.0,
        },
        Event::Shape {
            part: PAD,
            dial: ShapeDial::Release,
            value: 0.0,
        },
    ];
    let hit = Event::NoteOn {
        part: PAD,
        note: 60,
        velocity: 0.8,
    };
    silent
        .into_iter()
        .chain(std::iter::repeat_n(hit, count))
        .chain([Event::AllOff])
}
