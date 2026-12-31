//! Pull into time: a note that was played a little early or late goes to the nearest step.
//!
//! Only the start of a note moves. How long it lasts belongs to how it was played, so that stays. The steps are the
//! straight ones, and with swing they are heard as late as everything else on them.

use crate::grid::Grid;
use serde::{Deserialize, Serialize};

/// How much of the way to the step a note goes, in percent. More than all of it is all of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
pub struct HowFar(pub u8);

impl HowFar {
    /// Half of the way, so that it still sounds as if somebody played it.
    pub const LITTLE: Self = Self(50);
    pub const FULLY: Self = Self(100);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Pull {
    pub grid: Grid,
    pub how_far: HowFar,
}

impl Pull {
    /// Where a note begins that was played here. What was right in the middle was late, or it would be a step.
    pub fn moved(self, at: i64) -> i64 {
        let step = self.grid.ticks();
        let nearest = (at + step / 2).div_euclid(step) * step;
        let percent = i64::from(self.how_far.0.min(HowFar::FULLY.0));
        at + (nearest - at) * percent / 100
    }
}
