//! What the mixer does to one sound: where it is, and how much of it goes to echo and reverb.

use crate::mix::{Speakers, is_first};
use crate::rig::RIGS;
use serde::{Deserialize, Serialize};

/// Where a slider begins that goes to both sides.
const MIDDLE: f32 = 0.5;

/// The effect of the song that something goes through: a sound, a layer, a group or all of it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(default)]
pub struct Through {
    /// Its number, from 1 to 8. At 0 there is none.
    pub rig: u8,
    /// How much goes through it. The rest stays as it is.
    pub share: f32,
}

impl Default for Through {
    /// Through none.
    fn default() -> Self {
        Self { rig: 0, share: 1.0 }
    }
}

impl Through {
    pub(crate) fn is_sound(self) -> bool {
        usize::from(self.rig) <= RIGS && (0.0..=1.0).contains(&self.share)
    }

    /// This one, or the other if it is none.
    #[must_use]
    pub(crate) fn or(self, other: Self) -> Self {
        if self.rig == 0 { other } else { self }
    }
}

/// Every value goes from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(default)]
pub struct Strip {
    /// From left to right.
    pub place: f32,
    /// How much of it gets an echo. The echo of the whole song comes on top.
    pub echo: f32,
    pub reverb: f32,
    #[serde(default, skip_serializing_if = "is_first")]
    pub through: Through,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum StripDial {
    Place,
    Echo,
    Reverb,
}

impl Default for Strip {
    /// Changes nothing.
    fn default() -> Self {
        Self {
            place: MIDDLE,
            echo: 0.0,
            reverb: 0.0,
            through: Through::default(),
        }
    }
}

impl Strip {
    #[must_use]
    pub(crate) fn with(mut self, dial: StripDial, value: f32) -> Self {
        if value.is_finite() {
            let place = match dial {
                StripDial::Place => &mut self.place,
                StripDial::Echo => &mut self.echo,
                StripDial::Reverb => &mut self.reverb,
            };
            *place = value.clamp(0.0, 1.0);
        }
        self
    }

    pub(crate) fn is_sound(&self) -> bool {
        [self.place, self.echo, self.reverb]
            .iter()
            .all(|x| (0.0..=1.0).contains(x))
            && self.through.is_sound()
    }

    /// What a sound gets that has a strip of its own and is in a layer that has one too.
    #[must_use]
    pub(crate) fn and(self, other: Self) -> Self {
        Self {
            place: self.place + other.place - MIDDLE,
            echo: (self.echo + other.echo).min(1.0),
            reverb: (self.reverb + other.reverb).min(1.0),
            through: self.through.or(other.through),
        }
    }

    /// From -1 for left to 1 for right.
    pub(crate) fn side(self) -> f32 {
        (self.place - MIDDLE) * 2.0
    }

    /// Whether somebody put it anywhere but in the middle.
    pub(crate) fn is_placed(self) -> bool {
        self.side().abs() > 0.0
    }

    /// As it is heard from these speakers, but without them.
    #[must_use]
    pub(crate) fn heard_from(self, speakers: Speakers) -> Self {
        self.with(StripDial::Place, self.place + speakers.side() / 2.0)
    }

    pub(crate) fn sends(self) -> [f32; 2] {
        [self.echo, self.reverb]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_strips_that_change_nothing_change_nothing_together() {
        let first = Strip::default();
        assert_eq!(first.and(first), first);
        assert_eq!(first.side().to_bits(), 0.0_f32.to_bits());
        assert_eq!(first.sends(), [0.0; 2]);
    }

    #[test]
    fn a_strip_is_added_to_the_one_of_the_layer() {
        let one = Strip {
            place: 0.75,
            echo: 0.7,
            ..Strip::default()
        };
        let both = one.and(one);
        assert_eq!(both.side(), 1.0);
        assert_eq!(both.sends(), [1.0, 0.0]);
    }

    #[test]
    fn a_slider_stays_between_its_ends_and_nonsense_changes_nothing() {
        let dials = [StripDial::Place, StripDial::Echo, StripDial::Reverb];
        for dial in dials {
            for value in [-3.0, 0.2, 9.0] {
                let strip = Strip::default().with(dial, value);
                assert!(strip.is_sound(), "{dial:?}");
            }
            assert_ne!(Strip::default().with(dial, 0.9), Strip::default());
            assert_eq!(Strip::default().with(dial, f32::NAN), Strip::default());
        }
        let broken = Strip {
            reverb: 1.1,
            ..Strip::default()
        };
        assert!(!broken.is_sound());
    }
}
