//! For a file that measures sounds with noise. Plaits keeps its random numbers in one place for the whole program, so
//! two tests at the same moment would change each other's noise.

#![allow(
    clippy::disallowed_types,
    reason = "tests may wait for each other. Only the sound thread may not"
)]

use std::sync::{Mutex, MutexGuard, PoisonError};

static TURN: Mutex<()> = Mutex::new(());

/// Waits until no other test of this file plays. Every test in such a file begins with it.
pub fn my_turn() -> MutexGuard<'static, ()> {
    // A test that failed has nothing half done here.
    TURN.lock().unwrap_or_else(PoisonError::into_inner)
}
