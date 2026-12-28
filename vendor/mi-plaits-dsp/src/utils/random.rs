//! Fast 16-bit pseudo random number generator.

// Based on MIT-licensed code (c) 2012 by Olivier Gillet (ol.gillet@gmail.com)

// Changed for Synth Deck: every thread has a state of its own. It was one for the whole program.
extern crate std;

use core::cell::Cell;

std::thread_local! {
    static RNG_STATE: Cell<u32> = const { Cell::new(0x21) };
}

#[inline]
fn state() -> u32 {
    RNG_STATE.get()
}

#[inline]
pub fn seed(seed: u32) {
    RNG_STATE.set(seed);
}

#[inline]
pub fn get_word() -> u32 {
    RNG_STATE.set(state().wrapping_mul(1664525).wrapping_add(1013904223));
    state()
}

#[inline]
pub fn get_sample() -> i16 {
    (get_word() >> 16) as i16
}

#[inline]
pub fn get_float() -> f32 {
    get_word() as f32 / 4294967296.0
}
