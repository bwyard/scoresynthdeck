//! Changing one note at a time, of a layer or of the beat.

use crate::easy::NOTES;
use crate::extra::Extra;
use crate::mix::Route;
use crate::sections::STEP_VELOCITY;
use crate::song::{Change, Layer, Note, STEP, Song};
use crate::synth::{Event, KEYS, Part};
use serde::{Deserialize, Serialize};

/// Changes one note of the open part. A note of a layer is counted from the first one in it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum NoteChange {
    /// Adds a note, with the sound that its part has now.
    Add {
        layer: usize,
        /// In ticks, like the length.
        #[cfg_attr(feature = "types", ts(type = "number"))]
        at: i64,
        #[cfg_attr(feature = "types", ts(type = "number"))]
        length: i64,
        part: u8,
        note: u8,
    },
    /// The same for a note that somebody just played by hand, so it was heard already.
    Write {
        layer: usize,
        #[cfg_attr(feature = "types", ts(type = "number"))]
        at: i64,
        #[cfg_attr(feature = "types", ts(type = "number"))]
        length: i64,
        part: u8,
        note: u8,
        loudness: f32,
    },
    Like {
        layer: usize,
        index: usize,
        #[cfg_attr(feature = "types", ts(type = "number"))]
        at: i64,
        #[cfg_attr(feature = "types", ts(type = "number"))]
        length: i64,
        note: u8,
    },
    Remove {
        layer: usize,
        index: usize,
    },
    Pitch {
        layer: usize,
        index: usize,
        note: u8,
    },
    Loudness {
        layer: usize,
        index: usize,
        loudness: f32,
    },
    Length {
        layer: usize,
        index: usize,
        /// In ticks.
        #[cfg_attr(feature = "types", ts(type = "number"))]
        length: i64,
    },
    /// Lets a note begin at another moment.
    Move {
        layer: usize,
        index: usize,
        /// In ticks.
        #[cfg_attr(feature = "types", ts(type = "number"))]
        at: i64,
    },
    /// Moves a note of the beat to a step that has none.
    MoveStep {
        part: u8,
        from: u8,
        to: u8,
    },
    /// Puts a note in the beat at a moment of the bar, which can be between two of its steps.
    Hit {
        part: u8,
        /// In ticks.
        #[cfg_attr(feature = "types", ts(type = "number"))]
        at: i64,
        note: u8,
    },
    /// Moves a note of the beat to a moment that has none.
    MoveHit {
        part: u8,
        /// In ticks.
        #[cfg_attr(feature = "types", ts(type = "number"))]
        from: i64,
        #[cfg_attr(feature = "types", ts(type = "number"))]
        to: i64,
    },
    /// How often a note plays, in percent.
    Chance {
        layer: usize,
        index: usize,
        chance: u8,
    },
    /// The same for a note of the beat.
    HitChance {
        part: u8,
        /// In ticks.
        #[cfg_attr(feature = "types", ts(type = "number"))]
        at: i64,
        chance: u8,
    },
    /// Plays a note with the sound that a pad or the piano has now.
    Sound {
        layer: usize,
        index: usize,
        part: u8,
    },
    /// Puts a note on a step of the beat, also when there is one already.
    Step {
        part: u8,
        step: u8,
        note: u8,
    },
}

impl NoteChange {
    /// Whether it changes a note that is in the song already.
    pub fn is_turn(self, song: &Song) -> bool {
        match self {
            Self::Add { .. }
            | Self::Write { .. }
            | Self::Like { .. }
            | Self::Remove { .. }
            | Self::Move { .. }
            | Self::MoveStep { .. }
            | Self::MoveHit { .. } => false,
            Self::Pitch { .. }
            | Self::Loudness { .. }
            | Self::Length { .. }
            | Self::Chance { .. }
            | Self::HitChance { .. }
            | Self::Sound { .. } => true,
            Self::Step { part, step, .. } => song.step(part, step).is_some(),
            Self::Hit { part, at, .. } => song.beat_at(part, at).is_some(),
        }
    }

    /// Whether both change the same thing of the same note, as when a knob is turned further.
    pub fn goes_on_from(self, last: Self) -> bool {
        match (self, last) {
            (
                Self::Pitch { layer, index, .. },
                Self::Pitch {
                    layer: in_layer,
                    index: at,
                    ..
                },
            )
            | (
                Self::Loudness { layer, index, .. },
                Self::Loudness {
                    layer: in_layer,
                    index: at,
                    ..
                },
            )
            | (
                Self::Length { layer, index, .. },
                Self::Length {
                    layer: in_layer,
                    index: at,
                    ..
                },
            )
            | (
                Self::Chance { layer, index, .. },
                Self::Chance {
                    layer: in_layer,
                    index: at,
                    ..
                },
            )
            | (
                Self::Sound { layer, index, .. },
                Self::Sound {
                    layer: in_layer,
                    index: at,
                    ..
                },
            ) => (layer, index) == (in_layer, at),
            (
                Self::Step { part, step, .. },
                Self::Step {
                    part: of, step: at, ..
                },
            ) => (part, step) == (of, at),
            (
                Self::Hit { part, at, .. },
                Self::Hit {
                    part: of,
                    at: before,
                    ..
                },
            )
            | (
                Self::HitChance { part, at, .. },
                Self::HitChance {
                    part: of,
                    at: before,
                    ..
                },
            ) => (part, at) == (of, before),
            _ => false,
        }
    }
}

impl Song {
    pub(crate) fn step(&self, part: u8, step: u8) -> Option<u8> {
        *self.steps.get(usize::from(part))?.get(usize::from(step))?
    }

    fn note_mut(&mut self, layer: usize, index: usize) -> Option<&mut Note> {
        self.layers.get_mut(layer)?.notes.get_mut(index)
    }

    fn with_added(mut self, layer: usize, note: Note) -> Self {
        let loop_length = self.round_of(layer);
        let can_be =
            note.note < NOTES && (0..loop_length).contains(&note.at) && note.velocity.is_finite();
        if let Some(layer) = self.layers.get_mut(layer).filter(|_| can_be) {
            layer.with_notes(|notes| {
                notes.push(Note {
                    length: note.length.clamp(1, loop_length),
                    velocity: note.velocity.clamp(0.0, 1.0),
                    ..note
                });
            });
        }
        self
    }

    /// How a new note of this part sounds in a layer. One that waits with a sound gives it to the piano's notes.
    pub(crate) fn voice_for(&self, layer: usize, part: u8) -> Option<Part> {
        let waiting = self.layers.get(layer).and_then(|layer| layer.sound);
        let own = waiting.filter(|_| part == KEYS);
        own.or_else(|| self.parts.get(usize::from(part)).copied())
    }

    fn with_new(self, layer: usize, (at, length): (i64, i64), played: Event) -> Self {
        let Event::NoteOn {
            part,
            note,
            velocity,
        } = played
        else {
            return self;
        };
        let Some(voice) = self.voice_for(layer, part) else {
            return self;
        };
        let added = Note {
            at,
            length,
            part,
            note,
            velocity,
            voice,
            extra: Extra::default(),
        };
        self.with_added(layer, added)
    }

    pub(crate) fn with_like(
        self,
        (layer, index): (usize, usize),
        (at, length): (i64, i64),
        note: u8,
    ) -> Self {
        let other = self.layers.get(layer).and_then(|it| it.notes.get(index));
        let Some(other) = other.copied() else {
            return self;
        };
        let added = Note {
            at,
            length,
            note,
            extra: Extra::default(),
            ..other
        };
        self.with_added(layer, added)
    }

    /// The song after one note was changed. What can't be done changes nothing.
    #[must_use]
    pub(crate) fn with_note(mut self, change: NoteChange) -> Self {
        match change {
            NoteChange::Add {
                layer,
                at,
                length,
                part,
                note,
            } => {
                let velocity = STEP_VELOCITY;
                let played = Event::NoteOn {
                    part,
                    note,
                    velocity,
                };
                return self.with_new(layer, (at, length), played);
            }
            NoteChange::Write {
                layer,
                at,
                length,
                part,
                note,
                loudness: velocity,
            } => {
                let played = Event::NoteOn {
                    part,
                    note,
                    velocity,
                };
                return self.with_new(layer, (at, length), played);
            }
            NoteChange::Remove { layer, index } => {
                if let Some(layer) = self.layers.get_mut(layer)
                    && index < layer.notes.len()
                {
                    layer.with_notes(|notes| {
                        notes.remove(index);
                    });
                }
            }
            NoteChange::Pitch { layer, index, note } if note < NOTES => {
                if let Some(played) = self.note_mut(layer, index) {
                    played.note = note;
                }
            }
            NoteChange::Loudness {
                layer,
                index,
                loudness,
            } if loudness.is_finite() => {
                if let Some(played) = self.note_mut(layer, index) {
                    played.velocity = loudness.clamp(0.0, 1.0);
                }
            }
            NoteChange::Length {
                layer,
                index,
                length: wanted,
            } => {
                let longest = self.round_of(layer);
                if let Some(played) = self.note_mut(layer, index) {
                    played.length = wanted.clamp(1, longest);
                }
            }
            NoteChange::Move { layer, index, at } if (0..self.round_of(layer)).contains(&at) => {
                if let Some(played) = self.note_mut(layer, index) {
                    played.at = at;
                }
            }
            NoteChange::MoveStep { part, from, to } => {
                let [from, to] = [from, to].map(|step| i64::from(step) * STEP);
                return self.with_note(NoteChange::MoveHit { part, from, to });
            }
            NoteChange::MoveHit { part, from, to } if self.is_free_at(part, to) => {
                if let Some(Note { note, extra, .. }) = self.beat_at(part, from) {
                    return self
                        .with_hit(part, from, None)
                        .with_hit(part, to, Some(note))
                        .with_special(part, to, extra);
                }
            }
            NoteChange::Hit { part, at, note } if note < NOTES => {
                return self.with_hit(part, at, Some(note));
            }
            NoteChange::Step { part, step, note } if note < NOTES => {
                let note = Some(note);
                return self.changed(Change::Step { part, step, note });
            }
            _ => return self.with_extra(change),
        }
        self
    }

    /// The note that was just added or changed, to let it be heard.
    pub fn changed_note(&self, change: NoteChange) -> Option<Note> {
        match change {
            NoteChange::Remove { .. }
            | NoteChange::Write { .. }
            | NoteChange::Chance { .. }
            | NoteChange::HitChance { .. } => None,
            NoteChange::Add { layer, .. } | NoteChange::Like { layer, .. } => {
                self.layers.get(layer)?.notes.last().copied()
            }
            NoteChange::Pitch { layer, index, .. }
            | NoteChange::Loudness { layer, index, .. }
            | NoteChange::Length { layer, index, .. }
            | NoteChange::Sound { layer, index, .. }
            | NoteChange::Move { layer, index, .. } => {
                self.layers.get(layer)?.notes.get(index).copied()
            }
            NoteChange::Step { part, step, .. } | NoteChange::MoveStep { part, to: step, .. } => {
                self.beat_at(part, i64::from(step) * STEP)
            }
            NoteChange::Hit { part, at, .. } | NoteChange::MoveHit { part, to: at, .. } => {
                self.beat_at(part, at)
            }
        }
    }

    /// Where the note goes that this change is about, and how loud it is there.
    pub fn route_of_note(&self, change: NoteChange) -> Route {
        match change {
            NoteChange::Step { .. }
            | NoteChange::MoveStep { .. }
            | NoteChange::Hit { .. }
            | NoteChange::HitChance { .. }
            | NoteChange::MoveHit { .. } => self.open_round().beat_route(self.mix.beat),
            NoteChange::Add { layer, .. }
            | NoteChange::Write { layer, .. }
            | NoteChange::Like { layer, .. }
            | NoteChange::Remove { layer, .. }
            | NoteChange::Pitch { layer, .. }
            | NoteChange::Loudness { layer, .. }
            | NoteChange::Length { layer, .. }
            | NoteChange::Chance { layer, .. }
            | NoteChange::Sound { layer, .. }
            | NoteChange::Move { layer, .. } => self
                .layers
                .get(layer)
                .map_or_else(Route::default, Layer::route),
        }
    }
}
