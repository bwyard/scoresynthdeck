//! Which samples a song needs. It takes them along, and lets go of those that nothing plays any more.

use crate::sample::{Cut, SAMPLE, Sample};
use crate::song::{Layer, Song};
use crate::span::Clip;
use crate::synth::Part;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// The sample that this part plays, if its sound is one.
pub fn sample_of(part: &Part) -> Option<u64> {
    let is_sample = part.sound == SAMPLE;
    is_sample.then(|| part.sample.map(|cut| cut.id)).flatten()
}

impl Clip {
    fn sample_ids(&self) -> impl Iterator<Item = u64> {
        self.notes().filter_map(|note| sample_of(&note.voice))
    }
}

impl Song {
    /// Of everything that is played, also in parts that are not open and layers that are off.
    pub fn sample_ids(&self) -> BTreeSet<u64> {
        let voices = self.all_layers().flat_map(Layer::voices);
        voices.chain(&self.parts).filter_map(sample_of).collect()
    }

    /// The samples that this clip needs. Another song can get it, which does not have them yet.
    pub fn samples_for(&self, clip: &Clip) -> Vec<Sample> {
        let needed: BTreeSet<u64> = clip.sample_ids().collect();
        let samples = self.samples.iter();
        samples
            .filter(|sample| needed.contains(&sample.id))
            .cloned()
            .collect()
    }

    /// Takes these along. One that was missing has its sound again.
    #[must_use]
    pub fn with_samples(mut self, more: &[Sample]) -> Self {
        for sample in more {
            match self.samples.iter_mut().find(|known| known.id == sample.id) {
                Some(known) => {
                    if known.is_missing() || (known.is_changed && !sample.is_changed) {
                        known.wave = Arc::clone(&sample.wave);
                        known.is_changed = sample.is_changed;
                    }
                }
                None => self.samples.push(sample.clone()),
            }
        }
        self
    }

    /// Lets go of the samples that nothing plays.
    #[must_use]
    pub fn with_needed_samples(self) -> Self {
        let needed = self.sample_ids();
        let samples = self.samples.into_iter();
        Self {
            samples: samples
                .filter(|sample| needed.contains(&sample.id))
                .collect(),
            ..self
        }
    }

    /// Gives samples another number, wherever they are played.
    #[must_use]
    pub fn with_sample_numbers(self, new: &BTreeMap<u64, u64>) -> Self {
        let of = |id: u64| new.get(&id).copied().unwrap_or(id);
        let numbered = |part: Part| Part {
            sample: part.sample.map(|cut| Cut {
                id: of(cut.id),
                ..cut
            }),
            ..part
        };
        let mut song = self.with_all_layers(|mut layer| {
            for note in &mut layer.notes {
                note.voice = numbered(note.voice);
            }
            layer.sound = layer.sound.map(numbered);
            layer
        });
        song.parts = song.parts.into_iter().map(numbered).collect();
        let samples = std::mem::take(&mut song.samples);
        let samples: Vec<_> = samples
            .into_iter()
            .map(|sample| Sample {
                id: of(sample.id),
                ..sample
            })
            .collect();
        song.with_samples(&samples)
    }

    /// Whether a version from before the sampler can open it.
    pub fn has_no_samples(&self) -> bool {
        let voices = self.all_layers().flat_map(Layer::voices);
        voices
            .chain(&self.parts)
            .all(|part| part.sample.is_none() && part.stops == 0)
    }
}
