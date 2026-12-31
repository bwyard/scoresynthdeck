//! The notes of the beat, on its 16 steps and between them.

use crate::sections::{Round, STEP_LENGTH, STEP_VELOCITY};
use crate::song::{Change, Note, Song};
use deck_song::{BAR, Hit, STEP, Special, is_in_beat};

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
            extra: Special::at(&self.special, part, at),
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
        self.between = Hit::in_time(self.between);
        self
    }
}
