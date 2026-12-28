//! Swing: every second step comes a little late.
//!
//! A song has two clocks. Notes are written on the straight one, and nothing here ever changes that. They are
//! heard on the other one, where time goes slower in the first step of every two, and faster in the second to
//! make up for it. At full swing the second step is where the last of three equal notes would be.
//!
//! What is between the steps moves along: finer steps stay in the middle of theirs, and nothing ever changes
//! places. Triplets move too. Every two steps both clocks are the same again, and so they are on every beat.

use crate::song::STEP;
use serde::{Deserialize, Serialize};

const TWO: f64 = (2 * STEP) as f64;
const ONE: f64 = STEP as f64;
/// How late the second step is at most: from a half to two thirds of both.
const LATEST: f64 = TWO / 6.0;

/// From 0, which is straight, to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Swing(f32);

/// Where it is in the second half of two, or the first, when both change their length.
fn bent(at: f64, half: f64, new: f64) -> f64 {
    let within = at.rem_euclid(TWO);
    let passed = if within < half {
        within * new / half
    } else {
        new + (within - half) * (TWO - new) / (TWO - half)
    };
    at - within + passed
}

impl Swing {
    /// Nothing when it is no number.
    pub fn new(amount: f32) -> Option<Self> {
        amount.is_finite().then(|| Self(amount.clamp(0.0, 1.0)))
    }

    pub fn amount(self) -> f32 {
        self.0
    }

    pub(crate) fn is_sound(self) -> bool {
        (0.0..=1.0).contains(&self.0)
    }

    fn is_straight(self) -> bool {
        self.0 <= 0.0
    }

    /// When the second step is heard.
    fn second(self) -> f64 {
        ONE + f64::from(self.0) * LATEST
    }

    /// When something is heard that is written here. Both in ticks.
    pub fn heard(self, written: f64) -> f64 {
        if self.is_straight() {
            return written;
        }
        bent(written, ONE, self.second())
    }

    /// Where something is written that is heard now.
    pub fn written(self, heard: f64) -> f64 {
        if self.is_straight() {
            return heard;
        }
        bent(heard, self.second(), ONE)
    }

    /// The nearest tick to that.
    pub fn written_tick(self, heard: i64) -> i64 {
        self.written(heard as f64).round() as i64
    }

    /// How long a note is heard. It ends where something would begin that is written at its end.
    pub(crate) fn heard_length(self, at: i64, length: i64) -> f64 {
        self.heard((at + length) as f64) - self.heard(at as f64)
    }

    /// Where the straight clock is now, and how much of it goes by in these ticks.
    pub(crate) fn passing(self, now: Option<f64>, ticks: f64) -> (Option<f64>, f64) {
        let Some(at) = now.filter(|_| !self.is_straight()) else {
            return (now, ticks);
        };
        let begin = self.written(at);
        (Some(begin), self.written(at + ticks) - begin)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::song::{BAR, BEAT};
    use proptest::prelude::*;

    fn swing(amount: f32) -> Swing {
        Swing::new(amount).unwrap()
    }

    fn heard(amount: f32, at: i64) -> f64 {
        swing(amount).heard(at as f64)
    }

    #[test]
    fn the_second_of_two_steps_is_late_and_at_most_two_thirds() {
        let steps = |amount| [0, 1, 2, 3, 4].map(|step| heard(amount, step * STEP));
        assert_eq!(steps(0.0), [0.0, 240.0, 480.0, 720.0, 960.0]);
        assert_eq!(steps(0.5), [0.0, 280.0, 480.0, 760.0, 960.0]);
        assert_eq!(steps(1.0), [0.0, 320.0, 480.0, 800.0, 960.0]);
    }

    #[test]
    fn finer_steps_stay_in_the_middle_of_theirs_and_triplets_move_along() {
        assert_eq!([120, 360].map(|at| heard(1.0, at)), [160.0, 400.0]);
        let three = [0, 320, 640].map(|at| heard(1.0, at).round());
        assert_eq!(three, [0.0, 373.0, 693.0]);
    }

    #[test]
    fn a_note_ends_where_the_next_one_begins() {
        let length = |at, length| swing(1.0).heard_length(at, length);
        assert_eq!([length(0, STEP), length(STEP, STEP)], [320.0, 160.0]);
        assert_eq!(length(STEP, BAR), BAR as f64);
        assert_eq!(swing(0.0).heard_length(7, 100), 100.0);
    }

    #[test]
    fn it_has_limits() {
        assert_eq!(Swing::new(f32::NAN), None);
        assert_eq!([-1.0, 7.0].map(|it| swing(it).amount()), [0.0, 1.0]);
        assert!(!Swing(1.1).is_sound() && !Swing(f32::NAN).is_sound());
    }

    proptest! {
        #[test]
        fn nothing_changes_places_and_there_is_a_way_back(
            amount in 0.0_f32..=1.0,
            (a, b) in (-BAR..8 * BAR, -BAR..8 * BAR),
        ) {
            let swing = swing(amount);
            prop_assert_eq!(a.cmp(&b), swing.heard(a as f64).total_cmp(&swing.heard(b as f64)));
            prop_assert!((swing.written(swing.heard(a as f64)) - a as f64).abs() < 1e-6);
            prop_assert!(swing.heard_length(a, 1) > 0.0);
            let late = swing.heard(a as f64) - a as f64;
            prop_assert!((-1e-9..=LATEST + 1e-9).contains(&late));
        }

        #[test]
        fn every_beat_stays_where_it_is(amount in 0.0_f32..=1.0, beat in -4_i64..128) {
            let at = (beat * BEAT) as f64;
            let swing = swing(amount);
            let both = [swing.heard(at), swing.written(at)];
            prop_assert_eq!(both.map(f64::to_bits), [at.to_bits(); 2]);
        }

        #[test]
        fn without_it_both_clocks_are_exactly_the_same(at in -1e7_f64..1e7, ticks in 0.0_f64..9.0) {
            let none = Swing::default();
            prop_assert_eq!(none.heard(at).to_bits(), at.to_bits());
            prop_assert_eq!(none.written(at).to_bits(), at.to_bits());
            prop_assert_eq!(none.passing(Some(at), ticks), (Some(at), ticks));
        }
    }
}
