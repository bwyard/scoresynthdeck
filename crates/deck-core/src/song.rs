use crate::easy::{Easy, NOTES};
use crate::effects::{EffectDial, Effects};
use crate::line::{Line, Point};
use crate::synth::{PARTS, Part, first_parts};
use crate::take::Take;
use serde::{Deserialize, Serialize};
use std::ops::RangeInclusive;

/// Time in a song is counted in ticks, so that it follows the tempo.
pub const STEP: i64 = 240;
pub const STEPS: usize = 16;
pub const BEAT: i64 = STEP * 4;
pub const BAR: i64 = BEAT * 4;

pub(crate) const MAX_BARS: u8 = 8;
const STEP_VELOCITY: f32 = 0.8;
const STEP_LENGTH: i64 = STEP * 9 / 10;
const TEMPOS: (f32, f32) = (40.0, 240.0);

/// A note that was played into a layer. It keeps its sound, so later layers can use another one.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Note {
    pub at: i64,
    pub length: i64,
    pub part: u8,
    pub note: u8,
    pub velocity: f32,
    pub voice: Part,
}

impl Note {
    fn is_sound(&self) -> bool {
        self.length > 0
            && self.at >= 0
            && self.note < NOTES
            && usize::from(self.part) < PARTS
            && (0.0..=1.0).contains(&self.velocity)
            && self.voice.is_sound()
    }
}

/// A note of the song that begins now, from a step or a layer.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Due {
    pub part: u8,
    pub note: u8,
    pub velocity: f32,
    /// The sound it was recorded with.
    pub own: Option<Part>,
    /// Ticks.
    pub length: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Layer {
    pub muted: bool,
    pub notes: Vec<Note>,
    /// What the microphone heard.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub take: Option<Take>,
    /// What the theremin plays. No two of them at the same moment.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lines: Vec<Line>,
}

impl Layer {
    fn is_empty(&self) -> bool {
        self.notes.is_empty() && self.take.is_none() && self.lines.is_empty()
    }

    /// Whether it is only for the theremin, so that another line can go in it.
    fn is_drawing(&self) -> bool {
        !self.muted && !self.lines.is_empty() && self.notes.is_empty() && self.take.is_none()
    }

    fn without(self, part: &RangeInclusive<i64>) -> Self {
        Self {
            lines: self
                .lines
                .iter()
                .flat_map(|line| line.without(part))
                .collect(),
            ..self
        }
    }

    /// With another line, which takes the place of what was there at the same moments.
    #[must_use]
    pub fn with_line(self, line: Line) -> Self {
        let rest = self.without(&line.span());
        Self {
            lines: rest.lines.into_iter().chain([line]).collect(),
            ..rest
        }
    }
}

/// A loop: a pattern of steps for every part, with played layers on top.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Song {
    /// Beats per minute.
    pub tempo: f32,
    pub bars: u8,
    pub parts: Vec<Part>,
    /// The note of every step of every part. The pattern is one bar and repeats.
    pub steps: Vec<[Option<u8>; STEPS]>,
    pub layers: Vec<Layer>,
    /// Songs from before there were effects have none.
    #[serde(default)]
    pub effects: Effects,
    /// How the piano keys are played. Songs from before there was help with that have none.
    #[serde(default)]
    pub easy: Easy,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Change {
    Tempo {
        tempo: f32,
    },
    Bars {
        bars: u8,
    },
    Step {
        part: u8,
        step: u8,
        note: Option<u8>,
    },
    Mute {
        layer: usize,
        muted: bool,
    },
    Effect {
        dial: EffectDial,
        value: f32,
    },
    /// Takes away what the theremin plays in this part of the loop, in ticks.
    Erase {
        #[cfg_attr(feature = "types", ts(type = "number"))]
        from: i64,
        #[cfg_attr(feature = "types", ts(type = "number"))]
        to: i64,
    },
    /// Takes away everything the theremin plays.
    ClearLines,
    Easy {
        easy: Easy,
    },
    Clear,
}

impl Default for Song {
    fn default() -> Self {
        Self {
            tempo: 100.0,
            bars: 2,
            parts: first_parts().to_vec(),
            steps: vec![[None; STEPS]; PARTS],
            layers: Vec::new(),
            effects: Effects::default(),
            easy: Easy::default(),
        }
    }
}

impl Song {
    /// Ticks.
    pub fn length(&self) -> i64 {
        i64::from(self.bars.max(1)) * BAR
    }

    pub fn is_empty(&self) -> bool {
        self.layers.is_empty() && self.steps.iter().flatten().all(Option::is_none)
    }

    pub(crate) fn first(&self) -> [Part; PARTS] {
        self.parts
            .as_slice()
            .try_into()
            .unwrap_or_else(|_| first_parts())
    }

    #[must_use]
    pub fn changed(mut self, change: Change) -> Self {
        match change {
            Change::Tempo { tempo } if tempo.is_finite() => {
                self.tempo = tempo.clamp(TEMPOS.0, TEMPOS.1);
            }
            Change::Tempo { .. } => {}
            Change::Bars { bars } => self.bars = bars.clamp(1, MAX_BARS),
            Change::Step { part, step, note } => {
                if let Some(place) = self
                    .steps
                    .get_mut(usize::from(part))
                    .and_then(|steps| steps.get_mut(usize::from(step)))
                {
                    *place = note.filter(|note| *note < NOTES);
                }
            }
            Change::Mute { layer, muted } => {
                if let Some(layer) = self.layers.get_mut(layer) {
                    layer.muted = muted;
                }
            }
            Change::Effect { dial, value } => self.effects = self.effects.with(dial, value),
            Change::Erase { from, to } => {
                return self.with_lines(|layer| layer.without(&(from.min(to)..=from.max(to))));
            }
            Change::ClearLines => {
                return self.with_lines(|layer| Layer {
                    lines: Vec::new(),
                    ..layer
                });
            }
            Change::Easy { easy } => self.easy = easy.kept(),
            Change::Clear => {
                self.layers.clear();
                self.steps = vec![[None; STEPS]; PARTS];
            }
        }
        self
    }

    /// Changes the lines of every layer that can be heard. A layer that has nothing left goes away.
    fn with_lines(self, change: impl Fn(Layer) -> Layer) -> Self {
        let layers = self.layers.into_iter().filter_map(|layer| {
            if layer.muted || layer.lines.is_empty() {
                return Some(layer);
            }
            Some(change(layer)).filter(|layer| !layer.is_empty())
        });
        Self {
            layers: layers.collect(),
            ..self
        }
    }

    /// With a line that was drawn. All of them share a layer, unless that one is turned off.
    pub fn drawn(&self, stroke: &[Point]) -> Option<Self> {
        let line = Line::drawn(stroke, self.length())?;
        let mut layers = self.layers.clone();
        let layer = match layers.iter().rposition(Layer::is_drawing) {
            Some(at) => layers.remove(at),
            None => Layer::default(),
        };
        // The newest drawing is heard, so its layer goes on top.
        layers.push(layer.with_line(line));
        Some(Self {
            layers,
            ..self.clone()
        })
    }

    /// Where the hand is on the theremin. The last layer with a line at this moment counts.
    pub(crate) fn hand_at(&self, tick: f64) -> Option<Point> {
        let heard = self.layers.iter().rev().filter(|layer| !layer.muted);
        heard
            .flat_map(|layer| layer.lines.iter().rev())
            .find_map(|line| line.at(tick))
    }

    /// The notes that begin at this tick of the loop.
    pub(crate) fn due(&self, tick: i64) -> impl Iterator<Item = Due> {
        let step = (tick % STEP == 0).then_some((tick / STEP) as usize % STEPS);
        let steps = (0_u8..).zip(&self.steps).filter_map(move |(part, steps)| {
            Some(Due {
                part,
                note: (*steps.get(step?)?)?,
                velocity: STEP_VELOCITY,
                own: None,
                length: STEP_LENGTH,
            })
        });
        let played = self
            .layers
            .iter()
            .filter(|layer| !layer.muted)
            .flat_map(|layer| &layer.notes)
            .filter(move |note| note.at == tick)
            .map(|note| Due {
                part: note.part,
                note: note.note,
                velocity: note.velocity,
                own: Some(note.voice),
                length: note.length,
            });
        steps.chain(played)
    }

    /// Adds what the microphone recorded, from this moment on.
    pub(crate) fn add_takes(&self, now: f64, ticks_per_frame: f64, mix: &mut [f32]) {
        let length = self.length() as f64;
        let heard = self.layers.iter().filter(|layer| !layer.muted);
        for take in heard.filter_map(|layer| layer.take.as_ref()) {
            for (frame, x) in mix.iter_mut().enumerate() {
                let tick = now + frame as f64 * ticks_per_frame;
                if tick >= 0.0 {
                    *x += take.at(tick % length);
                }
            }
        }
    }

    /// Whether a song from a file can be played.
    pub fn is_sound(&self) -> bool {
        let mut steps = self.steps.iter().flatten().flatten();
        let mut notes = self.layers.iter().flat_map(|layer| &layer.notes);
        let mut takes = self.layers.iter().filter_map(|layer| layer.take.as_ref());
        let mut lines = self.layers.iter().flat_map(|layer| &layer.lines);
        (TEMPOS.0..=TEMPOS.1).contains(&self.tempo)
            && (1..=MAX_BARS).contains(&self.bars)
            && self.parts.len() == PARTS
            && self.steps.len() == PARTS
            && self.effects.is_sound()
            && self.parts.iter().all(Part::is_sound)
            && steps.all(|note| *note < NOTES)
            && notes.all(Note::is_sound)
            && takes.all(Take::is_sound)
            && lines.all(Line::is_sound)
            && self.easy.is_sound()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(at: i64, note: u8) -> Note {
        Note {
            at,
            length: 100,
            part: 3,
            note,
            velocity: 0.5,
            voice: first_parts()[3],
        }
    }

    fn due(song: &Song, tick: i64) -> Vec<(u8, u8, i64)> {
        song.due(tick)
            .map(|due| (due.part, due.note, due.length))
            .collect()
    }

    fn line(from: i64, to: i64, pitch: f32) -> Line {
        let point = |at| Point {
            at,
            pitch,
            volume: 0.5,
        };
        Line::drawn(&[point(from), point(to)], BAR).unwrap()
    }

    fn pitch_at(song: &Song, tick: i64) -> Option<f32> {
        song.hand_at(tick as f64).map(|hand| hand.pitch)
    }

    #[test]
    fn where_two_lines_meet_the_last_one_that_is_on_counts() {
        let layers = [line(0, 2 * BEAT, 60.0), line(BEAT, 3 * BEAT, 72.0)];
        let song = Song {
            layers: layers.map(|line| Layer::default().with_line(line)).to_vec(),
            ..Song::default()
        };
        let heard = |song: &Song| [0, 1, 2, 3].map(|beat| pitch_at(song, beat * BEAT + STEP));
        assert_eq!(heard(&song), [Some(60.0), Some(72.0), Some(72.0), None]);
        let muted = song.changed(Change::Mute {
            layer: 1,
            muted: true,
        });
        assert_eq!(heard(&muted), [Some(60.0), Some(60.0), None, None]);
    }

    #[test]
    fn erasing_and_clearing_lines_keep_the_notes_beside_them() {
        let song = Song {
            layers: vec![
                Layer {
                    notes: vec![note(0, 60)],
                    ..Layer::default().with_line(line(0, BEAT, 60.0))
                },
                Layer::default().with_line(line(0, BEAT, 72.0)),
            ],
            ..Song::default()
        };
        for change in [Change::Erase { from: 0, to: BAR }, Change::ClearLines] {
            let left = song.clone().changed(change);
            assert_eq!(left.layers.len(), 1);
            assert_eq!(left.layers[0].notes, [note(0, 60)]);
            assert_eq!(left.layers[0].lines, []);
        }
    }

    #[test]
    fn a_drawing_never_goes_into_a_layer_with_notes() {
        let song = Song {
            layers: vec![
                Layer::default().with_line(line(0, BEAT, 60.0)),
                Layer {
                    notes: vec![note(0, 60)],
                    ..Layer::default().with_line(line(0, BEAT, 72.0))
                },
            ],
            ..Song::default()
        };
        assert_eq!(pitch_at(&song, 0), Some(72.0));
        let song = song.drawn(line(0, STEP, 64.0).points()).unwrap();
        assert_eq!(song.layers.len(), 2);
        assert_eq!(song.layers[0].notes.len(), 1);
        assert_eq!(pitch_at(&song, 0), Some(64.0));
        assert_eq!(pitch_at(&song, 2 * STEP), Some(60.0));
        assert_eq!(song.drawn(&[]), None);
    }

    #[test]
    fn a_song_with_something_broken_is_refused() {
        let with = |layer| Song {
            layers: vec![Layer::default(), layer],
            ..Song::default()
        };
        let noted = |note| {
            with(Layer {
                notes: vec![note],
                ..Layer::default()
            })
        };
        let first = Song::default;
        let good = note(0, 60);
        assert!(first().is_sound() && noted(good).is_sound());
        let broken_line = Line::unchecked(line(0, BEAT, 60.0).points().iter().rev().copied());
        let mut steps = first().steps;
        steps[2][3] = Some(NOTES);
        let broken = [
            with(Layer {
                lines: vec![line(0, BEAT, 60.0), broken_line],
                ..Layer::default()
            }),
            noted(Note { at: -1, ..good }),
            noted(Note { length: 0, ..good }),
            noted(Note {
                note: NOTES,
                ..good
            }),
            noted(Note {
                part: PARTS as u8,
                ..good
            }),
            noted(Note {
                velocity: 1.1,
                ..good
            }),
            Song {
                tempo: f32::NAN,
                ..first()
            },
            Song {
                tempo: 39.0,
                ..first()
            },
            Song { bars: 0, ..first() },
            Song {
                bars: MAX_BARS + 1,
                ..first()
            },
            Song {
                parts: vec![],
                ..first()
            },
            Song {
                steps: vec![],
                ..first()
            },
            Song { steps, ..first() },
        ];
        for (at, song) in broken.iter().enumerate() {
            assert!(!song.is_sound(), "number {at}");
        }
    }

    #[test]
    fn steps_and_layers_begin_together_and_steps_repeat_every_bar() {
        let song = Song {
            layers: vec![
                Layer {
                    muted: false,
                    notes: vec![note(STEP, 70), note(STEP + 1, 71)],
                    ..Layer::default()
                },
                Layer {
                    muted: true,
                    notes: vec![note(STEP, 72)],
                    ..Layer::default()
                },
            ],
            ..Song::default().changed(Change::Step {
                part: 1,
                step: 1,
                note: Some(33),
            })
        };
        assert_eq!(due(&song, STEP), [(1, 33, STEP_LENGTH), (3, 70, 100)]);
        assert_eq!(due(&song, STEP + 1), [(3, 71, 100)]);
        assert_eq!(due(&song, BAR + STEP), [(1, 33, STEP_LENGTH)]);
        assert_eq!(due(&song, 0), []);
    }
}
