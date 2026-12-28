//! From one sound of a list to another in the middle of a note, without a tick: the first one fades out, the other
//! one begins where nothing is heard, and fades in.

use crate::KNOBS;
use crate::sounds::Kind;
use crate::source::place_in;

/// How long each of the two fades takes.
const SECONDS: f32 = 0.005;
/// And how long nothing is heard. The copies of a chorus come from a moment ago, and where the one sound ends in them
/// and the other begins is a click. By then that is over.
const WAITS: f32 = 0.006;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Between {
    /// From 0 to 1. Below 0 it waits, and nothing is heard.
    open: f32,
    closes: bool,
}

/// Every sound of this list is made in its own way. In the other lists the waves are alike and in step.
fn is_far_apart(kind: Kind, before: [f32; KNOBS], wanted: [f32; KNOBS]) -> bool {
    let ([before, ..], [wanted, ..]) = (before, wanted);
    let place = |knob| place_in(crate::beepbox::NAMES.len(), knob);
    kind == Kind::BeepBoxFm && place(before) != place(wanted)
}

impl Between {
    pub const OPEN: Self = Self {
        open: 1.0,
        closes: false,
    };

    /// After the next block, and whether the voice may take another sound in it. Once it opens it opens all the way,
    /// so that a knob that never rests does not keep the note silent.
    pub fn after(self, seconds: f32, is_far: bool) -> (Self, bool) {
        let step = seconds / SECONDS;
        let Self { open, closes } = self;
        if closes && open <= 0.0 {
            let opens = Self {
                closes: false,
                open: -WAITS / SECONDS,
            };
            (opens, true)
        } else if closes || (open >= 1.0 && is_far) {
            let closing = Self {
                open: (open - step).max(0.0),
                closes: true,
            };
            (closing, false)
        } else {
            let opening = Self {
                open: (open + step).min(1.0),
                closes,
            };
            (opening, !is_far)
        }
    }

    /// The knobs for the next block: a sound that is far away has to wait.
    pub fn followed(
        self,
        kind: Kind,
        (before, wanted): ([f32; KNOBS], [f32; KNOBS]),
        seconds: f32,
    ) -> (Self, [f32; KNOBS]) {
        let (after, may_change) = self.after(seconds, is_far_apart(kind, before, wanted));
        let ([sound, ..], [_, rest @ ..]) = (before, wanted);
        let [second, third, fourth] = rest;
        let knobs = if may_change {
            wanted
        } else {
            [sound, second, third, fourth]
        };
        (after, knobs)
    }

    /// Without corners at both ends.
    pub fn gain(self) -> f32 {
        let open = self.open.max(0.0);
        open * open * (3.0 - 2.0 * open)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEP: f32 = 0.000_25;

    fn goes_on(between: Between, is_far: impl Fn(u16) -> bool) -> Vec<(f32, bool)> {
        let mut now = between;
        (0..200)
            .map(|block| {
                let may_change;
                (now, may_change) = now.after(STEP, is_far(block));
                (now.gain(), may_change)
            })
            .collect()
    }

    #[test]
    fn it_changes_only_where_nothing_is_heard() {
        // It is no longer far once it has changed.
        let steps = goes_on(Between::OPEN, |block| block < 22);
        let change = steps.iter().position(|(_, may_change)| *may_change);
        let change = change.unwrap_or(0);
        assert!((18..=22).contains(&change), "{change}");
        assert!(steps[change - 1].0.abs() < 1e-6 && steps[change].0.abs() < 1e-6);
        assert!(steps[change + 50..].iter().all(|(gain, _)| *gain >= 1.0));
    }

    #[test]
    fn a_knob_that_never_rests_lets_every_sound_open_all_the_way() {
        let steps = goes_on(Between::OPEN, |_| true);
        let opened = steps
            .windows(2)
            .filter(|two| two[0].0 < 1.0 && two[1].0 >= 1.0);
        assert!(opened.count() >= 3);
    }

    #[test]
    fn without_a_far_sound_nothing_is_touched() {
        let steps = goes_on(Between::OPEN, |_| false);
        assert!(steps.iter().all(|step| *step == (1.0, true)));
    }
}
