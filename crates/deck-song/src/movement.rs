//! How a sound wobbles or drifts by itself: what somebody can set of it.

use serde::{Deserialize, Serialize};

/// How many speeds there are to pick from.
pub const SPEEDS: usize = 11;

/// How a part moves by itself. Every value goes from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(default)]
pub struct Movement {
    /// Goes through the pitch, the filter, the loudness and the knobs of the sound that are not a list.
    pub what: f32,
    /// At 0 nothing moves.
    pub amount: f32,
    /// Goes through five free speeds, and then six that keep time with the song.
    pub speed: f32,
    /// Goes through smooth, zigzag, jump and drift.
    pub kind: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum MovementDial {
    What,
    Amount,
    Speed,
    Kind,
}

impl Default for Movement {
    /// Moves nothing. The rest is a wobble of the pitch, for when the amount is turned up.
    fn default() -> Self {
        Self {
            what: 0.1,
            amount: 0.0,
            speed: 3.5 / SPEEDS as f32,
            kind: 0.125,
        }
    }
}

impl Movement {
    #[must_use]
    pub fn with(mut self, dial: MovementDial, value: f32) -> Self {
        if value.is_finite() {
            let place = match dial {
                MovementDial::What => &mut self.what,
                MovementDial::Amount => &mut self.amount,
                MovementDial::Speed => &mut self.speed,
                MovementDial::Kind => &mut self.kind,
            };
            *place = value.clamp(0.0, 1.0);
        }
        self
    }

    pub fn values(&self) -> [f32; 4] {
        [self.what, self.amount, self.speed, self.kind]
    }

    pub fn is_on(self) -> bool {
        self.amount > 0.0
    }
}
