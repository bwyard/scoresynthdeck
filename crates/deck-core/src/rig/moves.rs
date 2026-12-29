//! What moves in an effect, and what makes it move.

use super::boxes::dial;
use super::{end, start};
use score_cables::{Cause, Every, Id, Shape, Target};
use serde::{Deserialize, Serialize};

const MOST_SECONDS: f32 = 60.0;

/// What lets a setting move.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum RigCause {
    /// Up and down, smooth, in a zigzag or in jumps.
    Wave {
        shape: RigShape,
        #[serde(flatten)]
        every: RigEvery,
    },
    /// By chance, in jumps or not.
    Chance {
        jumps: bool,
        seed: u32,
        #[serde(flatten)]
        every: RigEvery,
    },
    /// Up, stays and down again after every hit, in seconds.
    Hit {
        from: RigFrom,
        up: f32,
        stay: f32,
        down: f32,
    },
    /// As loud as the sound that comes in.
    Loudness { up: f32, down: f32 },
}

/// Whose hits a setting follows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum RigFrom {
    /// Whatever goes through this effect.
    Own,
    /// The pad that is the kick, whichever it is.
    Kick,
    /// The keys or a pad, by hand and in the song.
    Part { part: u8 },
}

/// The numbers that they have for the boxes.
pub(crate) const OWN: u16 = 0;
pub(crate) const KICK: u16 = 1;

pub(crate) fn part_number(part: u8) -> u16 {
    KICK + 1 + u16::from(part)
}

impl RigFrom {
    fn number(self) -> u16 {
        match self {
            Self::Own => OWN,
            Self::Kick => KICK,
            Self::Part { part } => part_number(part),
        }
    }

    fn of(number: u16) -> Self {
        match number {
            OWN => Self::Own,
            KICK => Self::Kick,
            _ => Self::Part {
                part: u8::try_from(number - KICK - 1).unwrap_or(u8::MAX),
            },
        }
    }
}

/// What can move: a setting of a box, or how much goes through a cable.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum RigTarget {
    /// By its number in the list of what a box has.
    Dial {
        id: u8,
        dial: u8,
    },
    Cable {
        from: Option<u8>,
        to: Option<u8>,
    },
}

impl RigTarget {
    pub(super) fn target(self) -> Option<Target> {
        Some(match self {
            Self::Dial { id, dial: at } => Target::Dial(Id(id), dial(at)?),
            Self::Cable { from, to } => Target::Cable(start(from), end(to)),
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum RigShape {
    Smooth,
    Zigzag,
    Jump,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
pub struct RigEvery {
    /// How long one round takes.
    pub every: f32,
    /// Whether that is in beats and not in seconds.
    #[serde(rename = "inBeats")]
    pub in_beats: bool,
}

impl From<Every> for RigEvery {
    fn from(every: Every) -> Self {
        let (every, in_beats) = match every {
            Every::Seconds(seconds) => (seconds, false),
            Every::Beats(beats) => (beats, true),
        };
        Self {
            every: every as f32,
            in_beats,
        }
    }
}

impl From<RigEvery> for Every {
    fn from(RigEvery { every, in_beats }: RigEvery) -> Self {
        if in_beats {
            Self::Beats(every.into())
        } else {
            Self::Seconds(every.into())
        }
    }
}

impl From<Cause> for RigCause {
    fn from(cause: Cause) -> Self {
        match cause {
            Cause::Wave { shape, every } => Self::Wave {
                shape: match shape {
                    Shape::Smooth => RigShape::Smooth,
                    Shape::Zigzag => RigShape::Zigzag,
                    Shape::Jump => RigShape::Jump,
                },
                every: every.into(),
            },
            Cause::Chance {
                every,
                seed,
                is_jumping,
            } => Self::Chance {
                jumps: is_jumping,
                seed,
                every: every.into(),
            },
            Cause::Hit {
                from,
                up,
                stay,
                down,
            } => Self::Hit {
                from: RigFrom::of(from),
                up,
                stay,
                down,
            },
            Cause::Loudness { up, down } => Self::Loudness { up, down },
        }
    }
}

impl RigCause {
    /// Nothing when a number in it is none, or not one that a player could mean.
    pub(super) fn cause(self) -> Option<Cause> {
        let are_fine = |all: &[f32]| all.iter().all(|x| (0.0..=MOST_SECONDS).contains(x));
        let is_round = |every: RigEvery| (0.01..=MOST_SECONDS).contains(&every.every);
        Some(match self {
            Self::Wave { shape, every } if is_round(every) => Cause::Wave {
                shape: match shape {
                    RigShape::Smooth => Shape::Smooth,
                    RigShape::Zigzag => Shape::Zigzag,
                    RigShape::Jump => Shape::Jump,
                },
                every: every.into(),
            },
            Self::Chance { jumps, seed, every } if is_round(every) => Cause::Chance {
                every: every.into(),
                seed,
                is_jumping: jumps,
            },
            Self::Hit {
                from,
                up,
                stay,
                down,
            } if are_fine(&[up, stay, down]) => Cause::Hit {
                from: from.number(),
                up,
                stay,
                down,
            },
            Self::Loudness { up, down } if are_fine(&[up, down]) => Cause::Loudness { up, down },
            _ => return None,
        })
    }
}
