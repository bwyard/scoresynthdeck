//! Two copies of a sound that come a little later, one of them ever later while the other catches up. Both are a
//! little out of tune then, one above and one below, and it sounds as if there are more of it.
//!
//! How fast and how far they move are the measured values of a synth from 1982, collected by Andy Harman
//! (`Juno60/Chorus/README.md`, MIT). How much is taken off the top, and how loud the copies are next to the
//! sound itself, are our own choice: neither was found.

use std::f32::consts::TAU;

/// Seconds that a copy comes later.
const SOONEST: f32 = 0.00166;
const LATEST: f32 = 0.00535;
/// Turns in a second, of the slow and of the quick setting.
const SLOW: f32 = 0.513;
const QUICK: f32 = 0.863;
/// The delay of that time only knew sounds up to here.
const TOP: f32 = 9_000.0;
/// How loud a copy can be, when the sound itself is 1.
const MOST_WET: f32 = 0.9;
/// From here on it is all there, and only gets quicker.
const ALL_THERE: f32 = 0.5;

#[derive(Clone, Copy, Debug)]
pub(crate) struct ChorusState {
    /// From 0 to 1.
    turn: f32,
    /// Two filters before the delay, and one after it for each side.
    before: [f32; 2],
    after: [f32; 2],
}

impl ChorusState {
    pub const START: Self = Self {
        turn: 0.0,
        before: [0.0; 2],
        after: [0.0; 2],
    };
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct ChorusOutput {
    /// What has to go into the delay after this step.
    pub kept: f32,
    /// One for the left side and one for the right, to add to the sound.
    pub copies: [f32; 2],
}

/// The settings of [`chorus_step`] for a knob from 0 to 1: how loud the copies are, how far it turns in a sample,
/// the soonest and the latest they come, in samples, and how much of the top they lose.
pub(crate) fn chorus_tuning(knob: f32, rate: f32) -> [f32; 5] {
    let hz = SLOW * (QUICK / SLOW).powf((knob / ALL_THERE - 1.0).max(0.0));
    [
        MOST_WET * (knob / ALL_THERE).min(1.0),
        hz / rate,
        SOONEST * rate,
        LATEST * rate,
        1.0 - (-TAU * TOP / rate).exp(),
    ]
}

/// `delayed` gives what was kept this many samples ago, also between two samples. The delay is not in the state,
/// because it is too big to copy.
pub(crate) fn chorus_step(
    ChorusState {
        turn,
        before: [first, second],
        after: [left, right],
    }: ChorusState,
    input: f32,
    [wet, onward, soonest, latest, share]: [f32; 5],
    delayed: impl Fn(f32) -> f32,
) -> (ChorusOutput, ChorusState) {
    let first = first + share * (input - first);
    let second = second + share * (first - second);
    // Up in the first half of a turn, and down in the second.
    let far = 1.0 - (2.0 * turn - 1.0).abs();
    let copy = |far: f32, before: f32| {
        let copy = delayed(soonest + (latest - soonest) * far);
        before + share * (copy - before)
    };
    let (left, right) = (copy(far, left), copy(1.0 - far, right));
    let turn = turn + onward;
    let output = ChorusOutput {
        kept: second,
        copies: [left * wet, right * wet],
    };
    let after = ChorusState {
        turn: if turn < 1.0 { turn } else { turn - 1.0 },
        before: [first, second],
        after: [left, right],
    };
    (output, after)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::past::Past;

    const RATE: f32 = 48_000.0;

    fn played(knob: f32, input: impl Fn(u32) -> f32, samples: u32) -> Vec<[f32; 2]> {
        let mut past = Past::new(RATE);
        let mut state = ChorusState::START;
        (0..samples)
            .map(|at| {
                let tuning = chorus_tuning(knob, RATE);
                let (output, after) = chorus_step(state, input(at), tuning, |far| past.read(far));
                past.push(output.kept);
                state = after;
                output.copies.map(|copy| input(at) + copy)
            })
            .collect()
    }

    /// When a click comes back on each side, in milliseconds, if it was made at this moment.
    fn later(knob: f32, at: u32) -> [f32; 2] {
        let sound = played(knob, |now| if now == at { 1.0 } else { 0.0 }, at + 400);
        [0, 1].map(|side| {
            // The middle of what comes back.
            let copy = sound.iter().skip(at as usize + 1).map(|sides| sides[side]);
            let (sum, all) = (1_u16..)
                .zip(copy)
                .fold((0.0, 0.0), |(sum, all), (far, x)| {
                    (sum + f32::from(far) * x, all + x)
                });
            1000.0 * sum / all / RATE
        })
    }

    /// The filters make it a little later still.
    #[test]
    fn the_copies_go_between_the_measured_times_and_against_each_other() {
        let half = |hz: f32| (RATE / hz / 2.0) as u32;
        for (knob, hz) in [(0.5, SLOW), (1.0, QUICK)] {
            let [left, right] = later(knob, half(hz) * 2);
            assert!((left - 1.66).abs() < 0.1, "{left}");
            assert!((right - 5.35).abs() < 0.1, "{right}");
            let [left, right] = later(knob, half(hz) * 3);
            assert!((left - 5.35).abs() < 0.1, "{left}");
            assert!((right - 1.66).abs() < 0.1, "{right}");
        }
    }

    #[test]
    fn when_it_is_off_nothing_changes_and_otherwise_the_sides_differ() {
        let wave = |at: u32| (TAU * (at as f32 * 440.0 / RATE).fract()).sin();
        let dry = played(0.0, wave, 5_000);
        let changes = (0..)
            .zip(&dry)
            .map(|(at, [left, right])| (left - wave(at)).abs() + (right - wave(at)).abs());
        assert!(changes.fold(0.0, f32::max) < f32::EPSILON);
        let wet = played(0.5, wave, 48_000);
        let apart = wet.iter().map(|[left, right]| (left - right).abs());
        assert!(apart.fold(0.0, f32::max) > 0.3);
    }
}
