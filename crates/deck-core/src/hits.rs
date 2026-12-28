//! Notes of the beat that begin between its 16 steps, such as triplets and 32nds.
//!
//! The 16 steps stay as they always were, so an old beat is still written in the same way.

use crate::easy::NOTES;
use crate::extra::extra_of;
use crate::sections::{Round, STEP_LENGTH, STEP_VELOCITY};
use crate::song::{BAR, Change, Note, STEP, Song};
use crate::synth::PARTS;
use serde::{Deserialize, Serialize};

/// A 64th, and the triplet of a 32nd. Every longer step ends on one of them too.
const FINEST: [i64; 2] = [STEP / 4, STEP / 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
pub struct Hit {
    pub part: u8,
    /// In ticks from the start of the bar.
    #[cfg_attr(feature = "types", ts(type = "number"))]
    pub at: i64,
    pub note: u8,
}

/// Whether a step of the beat can be here.
pub(crate) fn is_in_beat(at: i64) -> bool {
    (0..BAR).contains(&at) && at % STEP == 0 || is_between(at)
}

fn is_between(at: i64) -> bool {
    (0..BAR).contains(&at) && at % STEP != 0 && FINEST.iter().any(|finest| at % finest == 0)
}

impl Hit {
    /// In ticks. It is over just before the next step of its own kind, as on the 16 steps.
    pub(crate) fn length(self) -> i64 {
        let kinds = [STEP * 2 / 3, STEP / 2, STEP / 3];
        let kind = kinds.into_iter().find(|kind| self.at % kind == 0);
        kind.unwrap_or(STEP / 4) * 9 / 10
    }

    fn is_sound(self) -> bool {
        is_between(self.at) && usize::from(self.part) < PARTS && self.note < NOTES
    }

    fn place(self) -> (i64, u8) {
        (self.at, self.part)
    }
}

/// In the order that they are kept in.
pub(crate) fn in_time(mut hits: Vec<Hit>) -> Vec<Hit> {
    hits.sort_unstable_by_key(|hit| hit.place());
    hits
}

/// Whether they can be played: in the order of time, and never two of a part at the same moment.
pub(crate) fn are_sound(hits: &[Hit]) -> bool {
    hits.iter().all(|hit| hit.is_sound())
        && hits.is_sorted_by(|one, next| one.place() < next.place())
}

impl Song {
    /// Whether any beat has a note between the 16 steps.
    pub fn has_hits_between(&self) -> bool {
        self.rounds().any(Round::has_hits_between)
    }

    /// What the beat of a part plays at this moment of its bar.
    pub(crate) fn beat_at(&self, part: u8, at: i64) -> Option<Note> {
        let voice = *self.parts.get(usize::from(part))?;
        let (note, length) = if at % STEP == 0 {
            let step = usize::try_from(at / STEP).ok()?;
            let row = self.steps.get(usize::from(part))?;
            ((*row.get(step)?)?, STEP_LENGTH)
        } else {
            let mut hits = self.between.iter();
            let hit = hits.find(|hit| (hit.part, hit.at) == (part, at))?;
            (hit.note, hit.length())
        };
        Some(Note {
            at,
            length,
            part,
            note,
            velocity: STEP_VELOCITY,
            voice,
            extra: extra_of(&self.special, part, at),
        })
    }

    /// All that the beat of a part plays, in the order of time.
    pub(crate) fn beat_of(&self, part: u8) -> Vec<Note> {
        let steps = (0..BAR / STEP).map(|step| step * STEP);
        let mine = self.between.iter().filter(|hit| hit.part == part);
        let mut all: Vec<Note> = steps
            .chain(mine.map(|hit| hit.at))
            .filter_map(|at| self.beat_at(part, at))
            .collect();
        all.sort_by_key(|note| note.at);
        all
    }

    /// Whether the beat can have a note at this moment and has none.
    pub(crate) fn is_free_at(&self, part: u8, at: i64) -> bool {
        is_in_beat(at) && self.beat_at(part, at).is_none()
    }

    /// With this note in the beat, or with none at that moment. Where no step can be, nothing changes.
    #[must_use]
    pub(crate) fn with_hit(mut self, part: u8, at: i64, note: Option<u8>) -> Self {
        if at % STEP == 0 {
            return match u8::try_from(at / STEP) {
                Ok(step) => self.changed(Change::Step { part, step, note }),
                Err(_) => self,
            };
        }
        if note.is_none() {
            self.special.retain(|it| (it.part, it.at) != (part, at));
        }
        self.between.retain(|hit| (hit.part, hit.at) != (part, at));
        let new = note.map(|note| Hit { part, at, note });
        self.between.extend(new.filter(|hit| hit.is_sound()));
        self.between = in_time(self.between);
        self
    }
}
