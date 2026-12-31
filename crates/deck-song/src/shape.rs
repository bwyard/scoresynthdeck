//! How a sound starts, how it fades after the key is let go, and how its filter is set.

use serde::{Deserialize, Serialize};

const LONGEST_ATTACK: f32 = 2.0;
const LONGEST_RELEASE: f32 = 4.0;
/// Shorter than these is a click.
const SHORTEST_ATTACK: f32 = 0.002;
const SHORTEST_RELEASE: f32 = 0.03;
/// Here a sound fades as it does by itself.
const OWN_RELEASE: f32 = 0.5;

/// What is done to the sound of a part. Every value goes from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(default)]
pub struct Shape {
    /// From at once, at 0, to two seconds.
    pub attack: f32,
    /// In the middle a sound fades as it does by itself. Below that it is shorter, above it longer.
    pub release: f32,
    /// From 60 Hz to open.
    pub cutoff: f32,
    /// How much the filter lifts what is at its cutoff.
    pub resonance: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum ShapeDial {
    Attack,
    Release,
    Cutoff,
    Resonance,
}

impl Default for Shape {
    fn default() -> Self {
        Self::PLAIN
    }
}

impl Shape {
    /// Changes nothing.
    pub const PLAIN: Self = Self {
        attack: 0.0,
        release: OWN_RELEASE,
        cutoff: 1.0,
        resonance: 0.0,
    };

    /// Every value in its range, or nothing when one of them is no number.
    pub fn in_range(self) -> Option<Self> {
        let is_whole = self.values().iter().all(|x| x.is_finite());
        is_whole.then(|| Self {
            attack: self.attack.clamp(0.0, 1.0),
            release: self.release.clamp(0.0, 1.0),
            cutoff: self.cutoff.clamp(0.0, 1.0),
            resonance: self.resonance.clamp(0.0, 1.0),
        })
    }

    pub fn of(self, dial: ShapeDial) -> f32 {
        match dial {
            ShapeDial::Attack => self.attack,
            ShapeDial::Release => self.release,
            ShapeDial::Cutoff => self.cutoff,
            ShapeDial::Resonance => self.resonance,
        }
    }

    #[must_use]
    pub fn with(self, dial: ShapeDial, value: f32) -> Self {
        if !value.is_finite() {
            return self;
        }
        let value = value.clamp(0.0, 1.0);
        match dial {
            ShapeDial::Attack => Self {
                attack: value,
                ..self
            },
            ShapeDial::Release => Self {
                release: value,
                ..self
            },
            ShapeDial::Cutoff => Self {
                cutoff: value,
                ..self
            },
            ShapeDial::Resonance => Self {
                resonance: value,
                ..self
            },
        }
    }

    pub fn values(&self) -> [f32; 4] {
        [self.attack, self.release, self.cutoff, self.resonance]
    }

    /// Whether it fades sooner than by itself.
    pub fn is_cut_short(self) -> bool {
        self.release < OWN_RELEASE
    }

    pub fn lasts_longer(self) -> bool {
        self.release > OWN_RELEASE
    }

    /// Whether its filter takes anything away.
    pub fn filters(self) -> bool {
        self.cutoff < 1.0 || self.resonance > 0.0
    }

    pub fn attack_seconds(self) -> f32 {
        (LONGEST_ATTACK * self.attack * self.attack).max(SHORTEST_ATTACK)
    }

    /// How long the key seems to be held on after it is let go.
    pub fn longer_seconds(self) -> f32 {
        let above = ((self.release - OWN_RELEASE) / (1.0 - OWN_RELEASE)).max(0.0);
        LONGEST_RELEASE * above * above
    }

    /// How soon the sound is cut off. Never, from the middle on.
    pub fn shorter_seconds(self) -> f32 {
        let below = (self.release / OWN_RELEASE).min(1.0);
        SHORTEST_RELEASE + LONGEST_RELEASE * below.powi(3) / (1.0 - below)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_go_up_with_their_dials() {
        let at = |dial, value| Shape::default().with(dial, value);
        let steps = || (0_u8..=20).map(|at| f32::from(at) / 20.0);
        let goes_up = |times: Vec<f32>| times.is_sorted();
        assert!(goes_up(
            steps()
                .map(|x| at(ShapeDial::Attack, x).attack_seconds())
                .collect()
        ));
        assert!(goes_up(
            steps()
                .map(|x| at(ShapeDial::Release, x).longer_seconds())
                .collect()
        ));
        assert!(goes_up(
            steps()
                .map(|x| at(ShapeDial::Release, x).shorter_seconds())
                .collect()
        ));
        assert_eq!(at(ShapeDial::Attack, 1.0).attack_seconds(), 2.0);
        assert_eq!(at(ShapeDial::Release, 1.0).longer_seconds(), 4.0);
        assert_eq!(
            at(ShapeDial::Release, 0.0).shorter_seconds(),
            SHORTEST_RELEASE
        );
    }
}
