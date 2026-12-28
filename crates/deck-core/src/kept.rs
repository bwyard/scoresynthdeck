//! A loop that is kept apart from its song, to go on with it in another one.

use crate::mixer::has;
use crate::sections::{STEP_LENGTH, STEP_VELOCITY};
use crate::song::{BAR, Layer, Note, STEP, Song};
use crate::when::When;
use std::mem::take;

const BEAT: &str = "Beat";

impl Song {
    /// A layer of the open part by itself, with its sounds, and what it is called. Without a layer it is the
    /// beat. What is empty can't be kept.
    pub fn kept(&self, layer: Option<usize>) -> Option<(String, Self)> {
        let (name, bars, layer) = match layer {
            Some(at) => {
                let layer = self.layers.get(at)?;
                let sounds: Vec<_> = layer.sounds(&self.samples).into_iter().collect();
                let bars = u8::try_from(self.round_of(at) / BAR).ok()?;
                (sounds.join(", "), bars, layer.clone())
            }
            None => (BEAT.into(), 1, self.beat_as_layer()),
        };
        let song = Self {
            tempo: self.tempo,
            bars,
            layers: vec![Layer {
                id: 0,
                muted: false,
                when: When::Always,
                bars: None,
                output: Self::default().mix.keys,
                ..layer
            }],
            samples: self.samples.clone(),
            ..Self::default()
        }
        .with_needed_samples();
        (!song.is_empty()).then_some((name, song))
    }

    /// The beat as notes that have their sounds with them, because another song has other pads.
    fn beat_as_layer(&self) -> Layer {
        let rows = (0_u8..).zip(self.parts.iter().zip(&self.steps));
        let heard = rows.filter(|(part, _)| !has(self.mixer.off, *part));
        let notes = heard.flat_map(|(part, (voice, steps))| {
            (0..).zip(steps).filter_map(move |(step, note)| {
                Some(Note {
                    at: step * STEP,
                    length: STEP_LENGTH,
                    part,
                    note: (*note)?,
                    velocity: STEP_VELOCITY,
                    voice: *voice,
                })
            })
        });
        Layer {
            notes: notes.collect(),
            volume: self.beat.volume,
            ..Layer::default()
        }
    }

    /// With a kept loop as one more layer of the open part. It goes where the piano keys go, and round by
    /// itself when it is not as long as the part.
    pub fn with_kept(mut self, mut kept: Self) -> Option<Self> {
        let mut layer = take(&mut kept.layers).into_iter().next()?;
        layer.strip.through = self.with_rig_of(&kept.rigs, layer.strip.through);
        self.layers.push(Layer {
            output: self.mix.keys,
            bars: (kept.bars != self.bars).then_some(kept.bars),
            ..layer
        });
        Some(self.with_samples(&kept.samples))
    }

    /// Only a kept loop, as it would sound in this song: with its speed, its swing and its effects, and round by
    /// itself.
    pub fn only_kept(&self, kept: Self) -> Option<Self> {
        let empty = Self {
            tempo: self.tempo,
            swing: self.swing,
            bars: kept.bars,
            parts: self.parts.clone(),
            effects: self.effects,
            easy: self.easy,
            mix: self.mix,
            mixer: self.mixer,
            rigs: self.rigs.clone(),
            ..Self::default()
        };
        empty.with_kept(kept)
    }
}
