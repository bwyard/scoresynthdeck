//! The way of one sound to the table: straight there, or through an effect of the song.

use crate::mix::{Frame, SILENCE};
use crate::strip::Through;
use crate::synth::BLOCK;
use crate::table::{Lane, Lanes};
use prime_signal::low_pass;

/// How long a sound takes to come in on another way.
const COME_SECONDS: f32 = 0.01;
/// How long its share takes to get there when somebody turns it.
const SHARE_SECONDS: f32 = 0.02;
/// How much is left after every sample of where it was on the old way.
const TAIL_LEFT: f32 = 0.99;
const NOTHING: f32 = 1e-6;
/// Nobody hears a share that is this near.
const NEAR: f32 = 1e-4;

/// One of the two places that a sound can go to at once.
#[derive(Clone, Copy, Debug)]
struct Leg {
    /// Where it was at the end of the last block.
    last: Frame,
    /// What still ends in the place before.
    tail: Frame,
    tail_at: Lane,
}

impl Default for Leg {
    fn default() -> Self {
        Self {
            last: SILENCE,
            tail: SILENCE,
            tail_at: Lane::Main,
        }
    }
}

impl Leg {
    fn leave(&mut self, lane: Lane) {
        if self.last != SILENCE {
            self.tail = self.last;
            self.tail_at = lane;
            self.last = SILENCE;
        }
    }

    /// A block of what is left in the old place.
    fn end(&mut self, lanes: &mut Lanes) {
        if self.tail == SILENCE {
            return;
        }
        let mut block = [SILENCE; BLOCK];
        for frame in &mut block {
            self.tail = self.tail.map(|x| {
                let left = x * TAIL_LEFT;
                if left.abs() < NOTHING { 0.0 } else { left }
            });
            *frame = self.tail;
        }
        lanes.add_frames(&block, self.tail_at);
    }
}

/// Changes from one way to another without a step on either of them.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Way {
    /// The effect it goes through, from 1. At 0 there is none.
    now: u8,
    /// How much of it goes through that.
    share: f32,
    /// How much of all of it is heard since the last change.
    open: f32,
    through: Leg,
    straight: Leg,
}

impl Default for Way {
    fn default() -> Self {
        Self {
            now: 0,
            share: 1.0,
            open: 1.0,
            through: Leg::default(),
            straight: Leg::default(),
        }
    }
}

fn lane(rig: u8, straight: Lane) -> Lane {
    rig.checked_sub(1).map_or(straight, Lane::Rig)
}

/// From one value to another in the course of a block.
fn glide(from: f32, to: f32) -> impl Iterator<Item = f32> + Clone {
    let step = (to - from) / BLOCK as f32;
    (1_u8..).map(move |n| from + step * f32::from(n))
}

impl Way {
    /// The sound begins from nothing, on any way.
    pub fn restart(&mut self) {
        *self = Self {
            now: u8::MAX,
            ..Self::default()
        };
    }

    /// Adds a block. `straight` is its lane when it goes through no effect.
    pub fn add(
        &mut self,
        sound: [f32; BLOCK],
        gains: impl Iterator<Item = Frame>,
        sends: Option<impl Iterator<Item = Frame>>,
        (Through { rig, share }, straight): (Through, Lane),
        block_seconds: f32,
        lanes: &mut Lanes,
    ) {
        let share = if rig == 0 { 1.0 } else { share };
        if rig != self.now {
            self.through.leave(lane(self.now, straight));
            self.straight.leave(straight);
            let is_new = self.through.tail == SILENCE && self.straight.tail == SILENCE;
            self.open = if is_new { 1.0 } else { 0.0 };
            self.share = share;
            self.now = rig;
        }
        self.through.end(lanes);
        self.straight.end(lanes);
        let to = lane(rig, straight);
        let (open, before) = (self.open, self.share);
        self.open = (open + block_seconds / COME_SECONDS).min(1.0);
        self.share = low_pass(before, share, SHARE_SECONDS, block_seconds);
        if (self.share - share).abs() < NEAR {
            self.share = share;
        }
        let at = end(lanes, to);
        if open >= 1.0 && before >= 1.0 && self.share >= 1.0 {
            lanes.add(sound, gains, sends, to);
            self.straight.last = SILENCE;
        } else {
            let opening = glide(open, self.open);
            let shares = glide(before, self.share);
            let mut wanted = [[SILENCE; BLOCK]; 2];
            let [own, rest] = &mut wanted;
            let scales = gains.zip(opening).zip(shares);
            for ((own, rest), ((gain, open), share)) in own.iter_mut().zip(rest).zip(scales) {
                *own = gain.map(|x| x * open * share);
                *rest = gain.map(|x| x * open * (1.0 - share));
            }
            let [own, rest] = wanted.map(IntoIterator::into_iter);
            lanes.add(sound, own, sends, to);
            let from = end(lanes, straight);
            lanes.add(sound, rest, None::<std::iter::Empty<Frame>>, straight);
            let now = end(lanes, straight);
            self.straight.last = [now[0] - from[0], now[1] - from[1]];
        }
        if to == straight {
            // The rest is none of it then, and both are in the same place.
            self.straight.last = SILENCE;
        }
        let now = end(lanes, to);
        self.through.last = [now[0] - at[0], now[1] - at[1]];
    }
}

fn end(lanes: &Lanes, lane: Lane) -> Frame {
    lanes.lane(lane).last().copied().unwrap_or(SILENCE)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn played(ways: impl Iterator<Item = Through>) -> [Vec<f32>; 2] {
        let mut way = Way::default();
        let seconds = BLOCK as f32 / 48_000.0;
        let [mut main, mut rig] = [Vec::new(), Vec::new()];
        for to in ways {
            let mut lanes = Lanes::default();
            let none = None::<std::iter::Empty<Frame>>;
            let gains = std::iter::repeat([1.0; 2]);
            way.add(
                [0.5; BLOCK],
                gains,
                none,
                (to, Lane::Main),
                seconds,
                &mut lanes,
            );
            main.extend(lanes.main.map(|[x, _]| x));
            rig.extend(lanes.lane(Lane::Rig(0)).map(|[x, _]| x));
        }
        [main, rig]
    }

    fn steepest(sound: &[f32]) -> f32 {
        let step = sound.windows(2).map(|x| (x[1] - x[0]).abs());
        step.fold(0.0, f32::max)
    }

    #[test]
    fn a_sound_that_changes_its_way_has_no_step_on_either() {
        let ways = (0..400).map(|at| Through {
            rig: u8::from((100..250).contains(&at)),
            share: 1.0,
        });
        let [main, rig] = played(ways);
        assert!(steepest(&main).max(steepest(&rig)) < 0.006);
        let at = |sound: &[f32]| [1_100, 2_900, 4_700].map(|at| sound[at]);
        assert_eq!(at(&main), [0.5, 0.0, 0.5]);
        assert_eq!(at(&rig), [0.0, 0.5, 0.0]);
    }

    #[test]
    fn what_does_not_go_through_goes_straight() {
        let share = |at| if at < 200 { 0.5 } else { 0.2 };
        let ways = (0..600).map(|at| Through {
            rig: u8::from(at < 400),
            share: share(at),
        });
        let [main, rig] = played(ways);
        assert!(steepest(&main).max(steepest(&rig)) < 0.006);
        assert_eq!([main[2_000], rig[2_000]], [0.25, 0.25]);
        assert!((main[4_700] - 0.4).abs() < 1e-3 && (rig[4_700] - 0.1).abs() < 1e-3);
        assert_eq!([main[7_000], rig[7_000]], [0.5, 0.0]);
    }
}
