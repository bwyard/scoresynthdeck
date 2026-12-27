//! Measures how loud the sounds of `BeepBox` are on six keys, and prints the list that makes them even. It goes in
//! `src/beepbox/levels.rs`. Again after every change to how they sound, until nothing in it changes any more.

#![allow(
    clippy::disallowed_macros,
    reason = "it tells on the screen what it found"
)]

#[path = "../tests/ear/mod.rs"]
mod ear;

use deck_synths::{Kind, beepbox::LEVELS};
use ear::{RATE, hz_of, loudest_part, pick, played};

/// Where the ready-made sounds that were there before are in the middle.
const WANTED: f64 = -14.2;
const SECONDS: f32 = 1.0;

fn main() {
    for (at, levels) in (0_u8..).zip(LEVELS) {
        let knobs = [pick(at, 91), 0.5, 0.5, 0.5];
        let keys = (36_u8..).step_by(12).zip(levels);
        let row: Vec<_> = keys
            .map(|(key, level)| {
                let sound = played(Kind::BeepBoxFm, hz_of(key), knobs, RATE, SECONDS);
                let level = f64::from(level) + WANTED - loudest_part(&sound, RATE);
                format!("{level:.1}")
            })
            .collect();
        println!("    [{}],", row.join(", "));
    }
}
