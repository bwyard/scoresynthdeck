use crate::sounds::SOUNDS;
use crate::synth::{PARTS, Part, first_parts};
use serde::{Deserialize, Serialize};

/// Time in a song is counted in ticks, so that it follows the tempo.
pub const STEP: i64 = 240;
pub const STEPS: usize = 16;
pub const BEAT: i64 = STEP * 4;
pub const BAR: i64 = BEAT * 4;

const MAX_BARS: u8 = 8;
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

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Layer {
    pub muted: bool,
    pub notes: Vec<Note>,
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
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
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
                    *place = note.filter(|note| *note < 128);
                }
            }
            Change::Mute { layer, muted } => {
                if let Some(layer) = self.layers.get_mut(layer) {
                    layer.muted = muted;
                }
            }
            Change::Clear => {
                self.layers.clear();
                self.steps = vec![[None; STEPS]; PARTS];
            }
        }
        self
    }

    /// Whether a song from a file can be played.
    pub fn is_sound(&self) -> bool {
        let good = |part: &Part| {
            usize::from(part.sound) < SOUNDS.len()
                && part
                    .knobs
                    .iter()
                    .chain([&part.volume])
                    .all(|x| (0.0..=1.0).contains(x))
        };
        (TEMPOS.0..=TEMPOS.1).contains(&self.tempo)
            && (1..=MAX_BARS).contains(&self.bars)
            && self.parts.len() == PARTS
            && self.steps.len() == PARTS
            && self.parts.iter().all(good)
            && self
                .steps
                .iter()
                .flatten()
                .flatten()
                .all(|note| *note < 128)
            && self
                .layers
                .iter()
                .flat_map(|layer| &layer.notes)
                .all(|note| {
                    note.length > 0
                        && note.at >= 0
                        && note.note < 128
                        && usize::from(note.part) < PARTS
                        && (0.0..=1.0).contains(&note.velocity)
                        && good(&note.voice)
                })
    }
}
