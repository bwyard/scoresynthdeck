//! Which samples a song needs. It takes them along, and lets go of those that nothing plays any more.

use crate::sample::{SAMPLE, Sample};
use crate::song::Song;
use crate::span::Clip;
use crate::synth::Part;
use std::collections::BTreeSet;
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
        let notes = self.all_layers().flat_map(|layer| &layer.notes);
        let voices = notes.map(|note| &note.voice).chain(&self.parts);
        voices.filter_map(sample_of).collect()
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

    /// Whether a version from before the sampler can open it.
    pub fn has_no_samples(&self) -> bool {
        let notes = self.all_layers().flat_map(|layer| &layer.notes);
        let mut voices = notes.map(|note| &note.voice).chain(&self.parts);
        voices.all(|part| part.sample.is_none() && part.stops == 0)
    }
}
