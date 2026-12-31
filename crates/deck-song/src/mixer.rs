//! What the mixer does to the whole song: which pads are off, the room that everything makes for the kick, and the
//! effects that the groups go through.

use crate::mix::{Route, SoundGroup, is_first};
use crate::parts::{KEYS, PARTS};
use crate::strip::Through;
use serde::{Deserialize, Serialize};

/// How far everything steps back when nobody turned that yet.
const FIRST_ROOM: f32 = 0.5;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(default, rename_all = "camelCase")]
pub struct Mixer {
    /// What is off when it is played by hand or in the beat. The lowest bit is the keys, the next one the first pad.
    pub off: u32,
    pub is_making_room: bool,
    /// How far everything else steps back when the kick is hit.
    pub room: f32,
    /// The pad that is the kick. Nothing until somebody turned that on.
    pub kick: Option<u8>,
    /// The effect for the sounds of each group that have none of their own, and the one for everything.
    #[serde(default, skip_serializing_if = "is_first")]
    pub groups: [Through; 2],
    #[serde(default, skip_serializing_if = "is_first")]
    pub through: Through,
    /// Pads that are quiet in the beat because only one sound is to be heard. A song never keeps that.
    #[serde(skip)]
    #[cfg_attr(feature = "types", ts(skip))]
    pub quiet: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum MixerDial {
    Room,
}

/// The only sound of a song that somebody wants to hear. It is never a part of the song.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Solo {
    /// The keys or a pad.
    Part { part: u8 },
    /// A layer of the open part, and the same one in the others.
    Layer { layer: usize },
}

impl Default for Mixer {
    /// Changes nothing.
    fn default() -> Self {
        Self {
            off: 0,
            is_making_room: false,
            room: FIRST_ROOM,
            kick: None,
            groups: [Through::default(); 2],
            through: Through::default(),
            quiet: 0,
        }
    }
}

/// Whether a part is in a list that has a bit for each.
fn has(list: u32, part: u8) -> bool {
    list.checked_shr(part.into()).unwrap_or(0) & 1 == 1
}

impl Mixer {
    #[must_use]
    pub fn with(mut self, dial: MixerDial, value: f32) -> Self {
        if value.is_finite() {
            match dial {
                MixerDial::Room => self.room = value.clamp(0.0, 1.0),
            }
        }
        self
    }

    #[must_use]
    pub fn with_off(self, part: u8, off: bool) -> Self {
        if usize::from(part) >= PARTS {
            return self;
        }
        let bit = 1 << part;
        let off = if off { self.off | bit } else { self.off & !bit };
        Self { off, ..self }
    }

    /// Whether a pad or the keys are silent by hand and in the beat.
    pub fn is_off(self, part: u8) -> bool {
        has(self.off, part)
    }

    /// Whether a pad is silent in the beat because only one sound is to be heard.
    pub fn is_quiet(self, part: u8) -> bool {
        has(self.quiet, part)
    }

    /// This one, with the same pads off as in another, and its ways through the effects.
    #[must_use]
    pub fn off_as(self, other: Self) -> Self {
        Self {
            off: other.off,
            groups: other.groups,
            through: other.through,
            ..self
        }
    }

    #[must_use]
    pub fn with_group_through(mut self, group: SoundGroup, to: Through) -> Self {
        let [one, two] = &mut self.groups;
        *match group {
            SoundGroup::One => one,
            SoundGroup::Two => two,
        } = to;
        self
    }

    /// The effect that a sound goes through, its own or the one of its group.
    pub fn way_of(self, route: Route) -> Through {
        route
            .strip
            .through
            .or(self.way_of_group(route.output.group))
    }

    pub fn way_of_group(self, group: SoundGroup) -> Through {
        let [one, two] = self.groups;
        match group {
            SoundGroup::One => one,
            SoundGroup::Two => two,
        }
    }

    /// The pad that everything makes room for now.
    pub fn kick_now(self) -> Option<u8> {
        self.kick.filter(|_| self.is_making_room && self.room > 0.0)
    }

    pub fn is_sound(&self) -> bool {
        (0.0..=1.0).contains(&self.room)
            && self.off < 1 << PARTS
            && self.kick.is_none_or(is_pad)
            && self.groups.into_iter().all(Through::is_sound)
            && self.through.is_sound()
    }
}

pub fn is_pad(part: u8) -> bool {
    part != KEYS && usize::from(part) < PARTS
}
