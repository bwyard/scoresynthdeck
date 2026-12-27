//! What a step can have beyond its note: how often it plays.
//!
//! Nothing here is really random. The same place of the same song always gives the same answer, so a song sounds
//! the same every time it begins, and in its sound file too.

use crate::hits::is_in_beat;
use crate::notes::NoteChange;
use crate::sections::Round;
use crate::song::{Note, Song};
use crate::synth::{PARTS, Part};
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
}

impl Default for Extra {
    fn default() -> Self {
        Self { chance: ALWAYS }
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
pub(crate) struct Moment {
    /// The number that a place keeps when the order changes. The open part by itself has none, which is 0.
    pub place: u32,
    /// Ticks since that place began, or since the open part first began to go round.
    pub passed: i64,
}

impl Extra {
    pub(crate) fn is_sound(self) -> bool {
        (1..=ALWAYS).contains(&self.chance)
    }

    /// Whether a note plays at this moment. Notes of one part and one sound that begin together are a chord, and
    /// with the same chance they all play or none does.
    pub(crate) fn plays(self, moment: Moment, part: u8, voice: Option<&Part>) -> bool {
        if self.chance == ALWAYS {
            return true;
        }
        let passed = moment.passed.to_le_bytes();
        let who = [part, voice.map_or(0, |voice| voice.sound)];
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

    fn is_sound(self) -> bool {
        self.extra.is_sound()
            && self.extra != Extra::default()
            && usize::from(self.part) < PARTS
            && is_in_beat(self.at)
    }
}

/// In the order that they are kept in.
pub(crate) fn in_order(mut special: Vec<Special>) -> Vec<Special> {
    special.sort_unstable_by_key(|it| it.place());
    special
}

/// Whether they can be played: in the order of time, and never two of a part at the same moment.
pub(crate) fn are_sound(special: &[Special]) -> bool {
    special.iter().all(|it| it.is_sound())
        && special.is_sorted_by(|one, next| one.place() < next.place())
}

/// What this step of the beat has beyond its note.
pub(crate) fn extra_of(special: &[Special], part: u8, at: i64) -> Extra {
    let found = special.iter().find(|it| (it.part, it.at) == (part, at));
    found.map_or_else(Extra::default, |it| it.extra)
}

impl Song {
    /// Whether any note does not always play.
    pub fn has_extras(&self) -> bool {
        let mut notes = self.all_layers().flat_map(|layer| &layer.notes);
        self.rounds().any(Round::has_special) || notes.any(|note| note.extra != Extra::default())
    }

    /// With this for a step of the beat that has a note. Without one there is nothing to keep.
    #[must_use]
    pub(crate) fn with_special(mut self, part: u8, at: i64, extra: Extra) -> Self {
        let is_there = self.beat_at(part, at).is_some();
        self.special.retain(|it| (it.part, it.at) != (part, at));
        let new = Special { part, at, extra };
        self.special
            .extend(Some(new).filter(|it| is_there && it.is_sound()));
        self.special = in_order(self.special);
        self
    }

    fn with_changed(mut self, layer: usize, index: usize, change: impl Fn(Note) -> Note) -> Self {
        let layer = self.layers.get_mut(layer);
        if let Some(note) = layer.and_then(|layer| layer.notes.get_mut(index)) {
            *note = change(*note);
        }
        self
    }

    /// The song after something beyond the note itself was changed.
    #[must_use]
    pub(crate) fn with_extra(self, change: NoteChange) -> Self {
        match change {
            NoteChange::Chance {
                layer,
                index,
                chance,
            } => self.with_changed(layer, index, |note| Note {
                extra: Extra {
                    chance: chance.clamp(1, ALWAYS),
                },
                ..note
            }),
            NoteChange::HitChance { part, at, chance } => self.with_special(
                part,
                at,
                Extra {
                    chance: chance.clamp(1, ALWAYS),
                },
            ),
            NoteChange::Sound { layer, index, part } => {
                match self.parts.get(usize::from(part)).copied() {
                    Some(voice) => self.with_changed(layer, index, |note| Note {
                        part,
                        voice,
                        ..note
                    }),
                    None => self,
                }
            }
            _ => self,
        }
    }
}
