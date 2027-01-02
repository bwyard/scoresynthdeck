//! Changing all notes between two moments at once: copy, take away, higher, louder and fill.

use crate::easy::NOTES;
use crate::extra::Extra;
use crate::rig::{Rig, sent};
use crate::sections::STEP_VELOCITY;
use crate::song::{Note, STEP, Song};
use crate::strip::Through;
use crate::synth::Part;
use serde::{Deserialize, Serialize};

/// The shortest time between two notes of a fill, which is a quarter of a step.
const CLOSEST: i64 = STEP / 4;
/// A softer note would not be heard any more.
const SOFTEST: f32 = 0.05;

/// One layer of the open part, or the beat of one pad or the piano.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Track {
    Layer { layer: usize },
    Beat { part: u8 },
}

/// Everything that begins in a layer or a beat from one moment on, and before another one. In ticks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
pub struct Span {
    pub track: Track,
    #[cfg_attr(feature = "types", ts(type = "number"))]
    pub from: i64,
    #[cfg_attr(feature = "types", ts(type = "number"))]
    pub to: i64,
}

/// Changes every note of a span.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SpanChange {
    TakeAway {
        span: Span,
    },
    /// Moves all of them by as many keys, and no further than the first one can go.
    Higher {
        span: Span,
        by: i8,
    },
    /// Changes how loud all of them are, and no further than the first one can go.
    Louder {
        span: Span,
        by: f32,
    },
    /// Adds the same note again and again, but never twice at the same moment.
    Fill {
        span: Span,
        #[cfg_attr(feature = "types", ts(type = "number"))]
        every: i64,
        #[cfg_attr(feature = "types", ts(type = "number"))]
        length: i64,
        part: u8,
        note: u8,
    },
}

/// Notes that were copied, counted from the moment the copy began. They keep their sound.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Clip {
    notes: Vec<Note>,
}

impl Clip {
    pub fn count(&self) -> usize {
        self.notes.len()
    }

    pub(crate) fn notes(&self) -> impl Iterator<Item = &Note> {
        self.notes.iter()
    }

    /// Brings the effects that it was copied with into a song, and says what goes through them there. In a layer with
    /// an effect of its own they all go through that one.
    #[must_use]
    pub fn with_effects_in(&self, song: Song, track: Track, rigs: &[Rig]) -> (Song, Self) {
        if song.has_way_for(track) {
            let notes = self.notes.iter().map(|note| Note {
                voice: sent(note.voice, Through::default()),
                ..*note
            });
            let notes = notes.collect();
            return (song, Self { notes });
        }
        let parts = song.parts.clone();
        let ways = self.notes.iter().map(|note| note.voice.strip.through);
        let song = song.with_room_for(&parts, rigs, ways);
        let first = (song, Vec::with_capacity(self.notes.len()));
        let (song, notes) = self.notes.iter().fold(first, |(song, mut notes), note| {
            let (song, through) = song.with_rig_of(rigs, note.voice.strip.through);
            let mut note = *note;
            note.voice.strip.through = through;
            notes.push(note);
            (song, notes)
        });
        (song, Self { notes })
    }
}

impl Span {
    fn has(&self, at: i64) -> bool {
        (self.from..self.to).contains(&at)
    }
}

impl SpanChange {
    /// Whether both turn the same thing of the same notes further.
    pub(crate) fn goes_on_from(self, last: Self) -> bool {
        match (self, last) {
            (Self::Higher { span, .. }, Self::Higher { span: before, .. })
            | (Self::Louder { span, .. }, Self::Louder { span: before, .. }) => span == before,
            _ => false,
        }
    }
}

impl Song {
    /// The notes of a layer or of a beat, in the order they are kept.
    fn notes_of(&self, track: Track) -> Vec<Note> {
        match track {
            Track::Layer { layer } => self
                .layers
                .get(layer)
                .map_or_default(|layer| layer.notes.clone()),
            Track::Beat { part } => self.beat_of(part),
        }
    }

    /// How long a layer is before it begins again. In a beat only the first bar has steps.
    fn round_of_track(&self, track: Track) -> i64 {
        match track {
            Track::Layer { layer } => self.round_of(layer),
            Track::Beat { .. } => self.length(),
        }
    }

    /// Whether a layer sends all its notes through one effect.
    fn has_way_for(&self, track: Track) -> bool {
        self.way_for(track).rig != 0
    }

    fn way_for(&self, track: Track) -> Through {
        let Track::Layer { layer } = track else {
            return Through::default();
        };
        let layer = self.layers.get(layer);
        layer.map_or_default(|layer| layer.strip.through)
    }

    /// Notes of this span, with the effect that they are heard through.
    pub fn copied(&self, span: Span) -> Clip {
        let notes = self.notes_of(span.track).into_iter();
        let way = self.way_for(span.track);
        Clip {
            notes: notes
                .filter(|note| span.has(note.at))
                .map(|note| Note {
                    at: note.at.saturating_sub(span.from),
                    voice: sent(note.voice, way.or(note.voice.strip.through)),
                    ..note
                })
                .collect(),
        }
    }

    /// With the notes that were copied, from this moment on. What is there already stays. A note that does
    /// not fit is left out: after the end of the loop, or in a beat where it has no free step.
    #[must_use]
    pub fn pasted(self, clip: &Clip, track: Track, at: i64) -> Self {
        clip.notes.iter().fold(self, |song, note| {
            song.with_one(
                track,
                Note {
                    at: at.saturating_add(note.at),
                    ..*note
                },
            )
        })
    }

    fn with_one(mut self, track: Track, note: Note) -> Self {
        let has_place = (0..self.round_of_track(track)).contains(&note.at);
        let way = self.way_for(track);
        match track {
            Track::Layer { layer } => {
                let heard = |voice: Part| sent(voice, way.or(voice.strip.through));
                let is_same = |other: &Note| {
                    (other.at, other.note, other.part) == (note.at, note.note, note.part)
                        && heard(other.voice) == heard(note.voice)
                };
                if let Some(layer) = self.layers.get_mut(layer)
                    && has_place
                    && !layer.notes.iter().any(is_same)
                {
                    layer.with_notes(|notes| notes.push(note));
                }
                self
            }
            Track::Beat { part } => {
                if has_place && self.is_free_at(part, note.at) {
                    self.with_hit(part, note.at, Some(note.note))
                        .with_special(part, note.at, note.extra)
                } else {
                    self
                }
            }
        }
    }

    /// The song with every note of a span changed. Nothing in the place of one takes it away.
    fn with_each(mut self, span: Span, change: impl Fn(Note) -> Option<Note>) -> Self {
        match span.track {
            Track::Layer { layer } => {
                if let Some(layer) = self.layers.get_mut(layer) {
                    layer.with_notes(|notes| {
                        let old = std::mem::take(notes).into_iter();
                        *notes = old
                            .filter_map(|note| {
                                if span.has(note.at) {
                                    change(note)
                                } else {
                                    Some(note)
                                }
                            })
                            .collect();
                    });
                }
                self
            }
            Track::Beat { part } => {
                let notes = self.notes_of(span.track).into_iter();
                notes
                    .filter(|note| span.has(note.at))
                    .fold(self, |song, note| {
                        song.with_hit(part, note.at, change(note).map(|note| note.note))
                    })
            }
        }
    }

    fn higher(self, span: Span, by: i8) -> Self {
        let notes = self.copied(span).notes;
        let all = || notes.iter().map(|note| i16::from(note.note));
        let (Some(lowest), Some(highest)) = (all().min(), all().max()) else {
            return self;
        };
        let by = i16::from(by).clamp(-lowest, i16::from(NOTES) - 1 - highest);
        self.with_each(span, |note| {
            let moved = u8::try_from(i16::from(note.note) + by);
            Some(Note {
                note: moved.unwrap_or(note.note),
                ..note
            })
        })
    }

    fn louder(self, span: Span, by: f32) -> Self {
        let notes = self.copied(span).notes;
        let all = || notes.iter().map(|note| note.velocity);
        let least = (SOFTEST - all().fold(1.0, f32::min)).min(0.0);
        let most = (1.0 - all().fold(0.0, f32::max)).max(0.0);
        if !by.is_finite() {
            return self;
        }
        let by = by.clamp(least, most);
        self.with_each(span, |note| {
            Some(Note {
                velocity: (note.velocity + by).clamp(0.0, 1.0),
                ..note
            })
        })
    }

    /// The song after all notes of a span were changed. What can't be done changes nothing.
    #[must_use]
    pub(crate) fn with_span(self, change: SpanChange) -> Self {
        match change {
            SpanChange::TakeAway { span } => self.with_each(span, |_| None),
            SpanChange::Higher { span, by } => self.higher(span, by),
            SpanChange::Louder { span, by } => self.louder(span, by),
            SpanChange::Fill {
                span,
                every,
                length,
                part,
                note,
            } => {
                let voice = match span.track {
                    Track::Layer { layer } => self.voice_for(layer, part),
                    Track::Beat { .. } => self.parts.get(usize::from(part)).copied(),
                };
                let Some(voice) = voice.filter(|_| note < NOTES && every >= CLOSEST) else {
                    return self;
                };
                let round = self.round_of_track(span.track);
                let end = span.to.min(round);
                let length = length.clamp(1, round);
                let moments =
                    std::iter::successors(Some(span.from.max(0)), |at| at.checked_add(every));
                moments.take_while(|at| *at < end).fold(self, |song, at| {
                    song.with_one(
                        span.track,
                        Note {
                            at,
                            length,
                            part,
                            note,
                            velocity: STEP_VELOCITY,
                            voice,
                            extra: Extra::default(),
                        },
                    )
                })
            }
        }
    }
}
