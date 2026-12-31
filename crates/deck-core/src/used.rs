//! Which synths somebody made something with.

use crate::sample::SAMPLE;
use crate::song::{Layer, Song};
use crate::synth::{Part, first_parts};
use std::collections::BTreeSet;

/// The pads that differ from those of a new song, and those that the beat plays.
fn is_chosen(song: &Song, number: usize, part: &Part) -> bool {
    first_parts().get(number) != Some(part)
        || song.rounds().any(|round| {
            let steps = round.steps.get(number);
            steps.is_some_and(|steps| steps.iter().any(Option::is_some))
                || (round.between.iter()).any(|hit| usize::from(hit.part) == number)
        })
}

impl Song {
    /// The numbers of the synths that its notes, its layers without notes, its beats and its changed pads have. What every new song begins with
    /// does not count, because nobody chose it.
    pub fn synths_used(&self) -> BTreeSet<u8> {
        let voices = self.all_layers().flat_map(Layer::voices);
        let parts = self.parts.iter().enumerate();
        let chosen = parts.filter(|(number, part)| is_chosen(self, *number, part));
        voices
            .map(|voice| voice.sound)
            .chain(chosen.map(|(_, part)| part.sound))
            .filter(|sound| *sound != SAMPLE)
            .collect()
    }
}
