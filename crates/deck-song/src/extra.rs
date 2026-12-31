//! What a step can have beyond its note: how often it plays.
//!
//! Nothing here is really random. The same place of the same song always gives the same answer, so a song sounds
//! the same every time it begins, and in its sound file too.

use crate::hits::is_in_beat;
use crate::parts::PARTS;
use prime_random::prng_bool;
use serde::{Deserialize, Serialize};

/// Percent. A note with this chance always plays.
const ALWAYS: u8 = 100;

const fn always() -> u8 {
    ALWAYS
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
pub struct Extra {
    /// How often it plays, in percent, from 1 to 100.
    #[serde(default = "always")]
    pub chance: u8,
    /// How many half steps another sound moved it, as a pad plays its own note. The first sound takes it back.
    #[serde(default, skip_serializing_if = "is_nothing")]
    #[cfg_attr(feature = "types", ts(optional, as = "Option<i8>"))]
    pub moved: i8,
}

// Serde gives it by reference.
#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_nothing(moved: &i8) -> bool {
    *moved == 0
}

impl Default for Extra {
    fn default() -> Self {
        Self {
            chance: ALWAYS,
            moved: 0,
        }
    }
}

/// A step of the beat that has more than its note. Most have not, so they are kept apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
pub struct Special {
    pub part: u8,
    /// In ticks from the start of the bar.
    #[cfg_attr(feature = "types", ts(type = "number"))]
    pub at: i64,
    pub extra: Extra,
}

/// Where a song is when a note begins.
#[derive(Clone, Copy, Debug)]
pub struct Moment {
    /// The number that a place keeps when the order changes. The open part by itself has none, which is 0.
    pub place: u32,
    /// Ticks since that place began, or since the open part first began to go round.
    pub passed: i64,
}

impl Extra {
    /// That often, from 1 to 100 percent.
    #[must_use]
    pub fn with_chance(self, chance: u8) -> Self {
        Self {
            chance: chance.clamp(1, ALWAYS),
            ..self
        }
    }

    pub fn is_sound(self) -> bool {
        (1..=ALWAYS).contains(&self.chance)
    }

    /// Whether a note plays at this moment. Notes of one part and one sound that begin together are a chord, and
    /// with the same chance they all play or none does.
    pub fn plays(self, moment: Moment, part: u8, sound: Option<u8>) -> bool {
        if self.chance == ALWAYS {
            return true;
        }
        let passed = moment.passed.to_le_bytes();
        let who = [part, sound.unwrap_or(0)];
        let bytes = moment.place.to_le_bytes().into_iter().chain(passed);
        let seed = bytes.chain(who).fold(FIRST, |seed, byte| {
            (seed ^ u32::from(byte)).wrapping_mul(STIR)
        });
        prng_bool(seed, f32::from(self.chance) / f32::from(ALWAYS)).0
    }
}

/// The numbers of the FNV-1a hash, which makes one number out of many.
const FIRST: u32 = 0x811C_9DC5;
const STIR: u32 = 0x0100_0193;

impl Special {
    fn place(self) -> (i64, u8) {
        (self.at, self.part)
    }

    pub fn is_sound(self) -> bool {
        self.extra.is_sound()
            && self.extra != Extra::default()
            && self.extra.moved == 0
            && usize::from(self.part) < PARTS
            && is_in_beat(self.at)
    }

    /// In the order that they are kept in.
    pub fn in_order(mut special: Vec<Self>) -> Vec<Self> {
        special.sort_unstable_by_key(|it| it.place());
        special
    }

    /// Whether they can be played: in the order of time, and never two of a part at the same moment.
    pub fn are_sound(special: &[Self]) -> bool {
        special.iter().all(|it| it.is_sound())
            && special.is_sorted_by(|one, next| one.place() < next.place())
    }

    /// What this step of the beat has beyond its note.
    pub fn at(special: &[Self], part: u8, at: i64) -> Extra {
        let found = special.iter().find(|it| (it.part, it.at) == (part, at));
        found.map_or_else(Extra::default, |it| it.extra)
    }
}
