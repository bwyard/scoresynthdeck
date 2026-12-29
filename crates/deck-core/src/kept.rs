//! A loop that is kept apart from its song, to go on with it in another one.

use crate::mixer::has;
use crate::rig::Rig;
use crate::song::{BAR, Layer, Song};
use crate::strip::Through;
use crate::synth::PARTS;
use crate::when::When;
use std::mem::take;

const BEAT: &str = "Beat";

/// Sends a layer and each of its notes through other effects.
fn sent_on(layer: &mut Layer, mut to: impl FnMut(Through) -> Through) {
    let notes = layer.notes.iter_mut().map(|note| &mut note.voice.strip);
    for strip in std::iter::once(&mut layer.strip).chain(notes) {
        strip.through = to(strip.through);
    }
}

impl Song {
    /// A layer of the open part by itself, with its sounds, and what it is called. Without a layer it is the
    /// beat. What is empty can't be kept.
    pub fn kept(&self, layer: Option<usize>) -> Option<(String, Self)> {
        let (name, bars, mut layer) = match layer {
            Some(at) => {
                let layer = self.layers.get(at)?;
                let sounds: Vec<_> = layer.sounds(&self.samples).into_iter().collect();
                let bars = u8::try_from(self.round_of(at) / BAR).ok()?;
                (sounds.join(", "), bars, layer.clone())
            }
            None => (BEAT.into(), 1, self.beat_as_layer()),
        };
        // In the other song it is in another group.
        let group = self.mixer.way_of_group(layer.output.group);
        layer.strip.through = layer.strip.through.or(group);
        let mut rigs = Vec::new();
        sent_on(&mut layer, |through| self.kept_way(&mut rigs, through));
        let song = Self {
            tempo: self.tempo,
            bars,
            rigs,
            layers: vec![Layer {
                id: 0,
                muted: false,
                when: When::Always,
                bars: None,
                output: Self::default().mix.keys,
                together: None,
                ..layer
            }],
            samples: self.samples.clone(),
            ..Self::default()
        }
        .with_needed_samples();
        (!song.is_empty()).then_some((name, song))
    }

    /// The same way in a list of only the effects that are used.
    fn kept_way(&self, rigs: &mut Vec<Rig>, through: Through) -> Through {
        let at = usize::from(through.rig).checked_sub(1);
        let own = at.and_then(|at| self.rigs.get(at));
        let Some(own) = own.filter(|rig| !rig.is_empty()) else {
            return Through::default();
        };
        let at = rigs.iter().position(|rig| rig == own).unwrap_or(rigs.len());
        if at == rigs.len() {
            rigs.push(*own);
        }
        let rig = u8::try_from(at + 1).unwrap_or(0);
        Through { rig, ..through }
    }

    /// The beat as notes that have their sounds with them, because another song has other pads.
    fn beat_as_layer(&self) -> Layer {
        Layer {
            notes: (0..PARTS as u8)
                .filter(|part| !has(self.mixer.off, *part))
                .flat_map(|part| self.beat_of(part))
                .collect(),
            volume: self.beat.volume,
            output: self.mix.beat,
            ..Layer::default()
        }
    }

    /// With a kept loop as one more layer of the open part. It goes where the piano keys go, and round by
    /// itself when it is not as long as the part.
    pub fn with_kept(mut self, mut kept: Self) -> Option<Self> {
        let mut layer = take(&mut kept.layers).into_iter().next()?;
        sent_on(&mut layer, |through| self.with_rig_of(&kept.rigs, through));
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
