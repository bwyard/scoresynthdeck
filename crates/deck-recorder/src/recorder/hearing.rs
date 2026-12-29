//! What is played while it records: notes, holds and a hand on the theremin.

use super::recording::Recording;
use super::turning::turn_in;
use super::{Key, Recorder};
use deck_core::{
    Ahead, Event, Extra, Layer, Line, Note, Point, STEP, SweepPoint, changed, chooses_word,
    with_once,
};

/// A first note is often a little early.
pub(super) const EARLY: i64 = STEP / 2;

/// After this long without news, in ticks, a hand on the theremin stood still and did not glide.
pub(super) const STILL: i64 = 48;

/// A note that is still played.
#[derive(Clone, Copy, Debug)]
pub(super) struct Held {
    pub(super) note: Note,
    /// Where it will be written, when it is pulled into time.
    pub(super) pulled: Option<i64>,
    /// Whether an equal note on the same step takes it in.
    pub(super) is_once: bool,
}

/// The hand at the next moment. Where it was not heard of for a while, it stayed where it was.
pub(super) fn followed(hand: Vec<Point>, next: Point) -> Vec<Point> {
    let Some(last) = hand.last().copied() else {
        return vec![next];
    };
    let stayed = Point {
        at: next.at - STILL,
        ..last
    };
    hand.into_iter()
        .filter(|point| point.at < next.at)
        .chain((stayed.at > last.at).then_some(stayed))
        .chain([next])
        .collect()
}

impl Recorder {
    /// Follows what is played by hand. A note is written where the swing brings it back to that moment. A hand
    /// on the theremin is no note, and stays where it was.
    /// `at` is where the song was, if it was playing.
    pub fn heard(self, at: Option<i64>, event: Event) -> Self {
        self.followed(at, event, false)
    }

    /// The same for what a key or pad plays by itself while it is held. All of it is one step for undo.
    pub fn heard_again(self, at: Option<i64>, event: Event) -> Self {
        self.followed(at, event, true)
    }

    pub(super) fn followed(mut self, at: Option<i64>, event: Event, is_again: bool) -> Self {
        let part = chooses_word(event).map(usize::from);
        if let Some(chosen) = part.and_then(|part| self.chosen.get_mut(part)) {
            *chosen = None;
        }
        let effects = self.recording.as_ref().map(|now| now.effects);
        let turn = effects.and_then(|effects| turn_in(event, &self.parts, effects));
        let next = Self {
            parts: changed(self.parts, event),
            ahead: Vec::new(),
            ..self.reaching(at)
        }
        .with_effect(event);
        if next.recording.as_ref().is_some_and(|now| now.is_paused) {
            return next;
        }
        match (at, event) {
            (
                Some(at),
                Event::NoteOn {
                    part,
                    note,
                    velocity,
                },
            ) if at >= -EARLY => {
                let (key, at) = ((part, note), at.max(0));
                let next = next.released(key, at);
                // Nobody heard it, so it is not in the song either.
                if next.song.mixer.is_off(part) {
                    return next;
                }
                let next = next.holding(key, is_again);
                next.pressed(key, (velocity, at), is_again)
            }
            (Some(at), Event::NoteOff { part, note }) => next.released((part, note), at),
            (Some(at), Event::Theremin { pitch, volume }) if at >= -EARLY && volume > 0.0 => next
                .moved(Point {
                    at: at.max(0),
                    pitch,
                    volume,
                }),
            (_, Event::Theremin { .. } | Event::AllOff) => next.taken_away(at),
            (Some(at), _) if at >= 0 => match turn {
                Some((whose, dial, from, value)) => {
                    next.turned_by((whose, dial, from), SweepPoint { at, value })
                }
                None => next,
            },
            _ => next,
        }
    }

    /// Says which hold this key or pad is in from now on.
    pub(super) fn holding(self, key: Key, is_again: bool) -> Self {
        let recording = self.recording.map(|recording| {
            let hold = recording.hold(key, is_again);
            Recording {
                holds: recording.holds.into_iter().chain([(key, hold)]).collect(),
                count: recording.count.max(hold),
                ..recording
            }
        });
        Self { recording, ..self }
    }

    pub(super) fn pressed(self, key: Key, (velocity, at): (f32, i64), is_again: bool) -> Self {
        let (part, note) = key;
        let Some(voice) = self.parts.get(usize::from(part)).copied() else {
            return self;
        };
        let begun = Note {
            at: self.song.swing.written_tick(at),
            length: 0,
            part,
            note,
            velocity: velocity.clamp(0.0, 1.0),
            voice,
            extra: Extra::default(),
        };
        // What plays by itself is in time already, maybe on finer steps than these.
        let pull = self.pull.filter(|_| !is_again);
        let held = Held {
            note: begun,
            pulled: pull.map(|pull| pull.moved(begun.at)),
            is_once: self.pull.is_some(),
        };
        Self {
            recording: self.recording.map(|recording| Recording {
                held: recording.held.into_iter().chain([(key, held)]).collect(),
                ..recording
            }),
            ..self
        }
    }

    /// Writes a held note into the song, now that its length is known.
    pub(super) fn released(mut self, key: Key, end: i64) -> Self {
        let Some(recording) = self.recording.as_mut() else {
            return self;
        };
        let by = recording.holds.get(&key).copied();
        let Some(held) = recording.held.remove(&key) else {
            return self;
        };
        let Held {
            note,
            pulled,
            is_once,
        } = held;
        let length = self.song.length();
        let end = self.song.swing.written_tick(end);
        let at = pulled.unwrap_or(note.at);
        let played = Note {
            at: at % length,
            length: (end - note.at).clamp(1, length),
            ..note
        };
        if at > end {
            let (part, note) = key;
            self.ahead.push(Ahead { part, note, at });
        }
        let output = self.song.mix.played(note.part);
        self.written(output, by, |layer| {
            let (layer, voice) = layer.placed_for(played.voice, output.speakers);
            let played = Note { voice, ..played };
            Layer {
                notes: if is_once {
                    with_once(layer.notes, played)
                } else {
                    layer.notes.into_iter().chain([played]).collect()
                },
                ..layer
            }
        })
    }

    /// Follows a hand on the theremin.
    pub(super) fn moved(self, to: Point) -> Self {
        let has_begun_again = self
            .recording
            .as_ref()
            .and_then(|recording| recording.hand.last())
            .is_some_and(|last| to.at < last.at);
        let next = if has_begun_again {
            self.taken_away(None)
        } else {
            self
        };
        Self {
            recording: next.recording.map(|recording| Recording {
                hand: followed(recording.hand, to),
                ..recording
            }),
            ..next
        }
    }

    /// Writes what a hand did on the theremin into the song, now that it is gone.
    pub(super) fn taken_away(mut self, at: Option<i64>) -> Self {
        let hand = self
            .recording
            .as_mut()
            .map_or_else(Vec::new, |recording| std::mem::take(&mut recording.hand));
        let Some(last) = hand.last().copied() else {
            return self;
        };
        let end = at.filter(|at| *at > last.at);
        let hand = match end {
            Some(at) => followed(hand, Point { at, ..last }),
            None => hand,
        };
        let lines = Line::played(&hand, self.song.length());
        if lines.is_empty() {
            return self;
        }
        let output = self.song.mix.theremin;
        self.written(output, None, |layer| {
            lines.iter().cloned().fold(layer, Layer::with_line)
        })
    }
}
