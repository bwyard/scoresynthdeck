//! Which layers of different parts belong together, such as the bass of the verse and the one of the chorus.

use crate::presets::name_of;
use crate::sample::Sample;
use crate::sections::Section;
use crate::song::{Layer, Song};
use crate::synth::Part;
use std::collections::BTreeSet;

const MICROPHONE: &str = "Microphone";
const THEREMIN: &str = "Theremin";

/// What tells a layer from the others of its part: its sounds, and how many before it have the same.
pub(crate) type Kind = (BTreeSet<String>, usize);

/// What the sound of a note is called. A sample has its own name, and a piece of it also its number.
pub fn named_in(samples: &[Sample], part: &Part) -> String {
    let Some(cut) = part.sample else {
        return name_of(part).to_owned();
    };
    let sample = samples.iter().find(|sample| sample.id == cut.id);
    let name = sample.map_or(name_of(part), |sample| &sample.name);
    if cut.piece == 0 {
        name.to_owned()
    } else {
        format!("{name} {}", cut.piece)
    }
}

impl Layer {
    /// The names of the sounds in it.
    pub fn sounds(&self, samples: &[Sample]) -> BTreeSet<String> {
        let notes = self.notes.iter().map(|note| named_in(samples, &note.voice));
        notes
            .chain(self.take.iter().map(|_| MICROPHONE.to_owned()))
            .chain(self.lines.first().map(|_| THEREMIN.to_owned()))
            .collect()
    }
}

/// The kind of every layer. One without anything in it has none.
pub(crate) fn kinds(layers: &[Layer], samples: &[Sample]) -> Vec<Option<Kind>> {
    let sounds: Vec<_> = layers.iter().map(|layer| layer.sounds(samples)).collect();
    let before = |at: usize| {
        let mine = sounds.get(at);
        let others = sounds.iter().take(at);
        others.filter(|other| Some(*other) == mine).count()
    };
    sounds
        .iter()
        .enumerate()
        .map(|(at, mine)| (!mine.is_empty()).then(|| (mine.clone(), before(at))))
        .collect()
}

impl Song {
    /// With the same layer of every part off or on, and as loud, as in the open one. Without a layer it is for
    /// the beats.
    #[must_use]
    pub(crate) fn with_level_everywhere(self, layer: Option<usize>) -> Self {
        let Some(level) = self.level(layer) else {
            return self;
        };
        let Some(layer) = layer else {
            return self.with_all_sections(|section| Section {
                beat: level,
                ..section
            });
        };
        self.with_same_layers(layer, |layer| layer.set_level(level))
    }

    /// The same, with the sliders of the mixer too, and on the same side. Its group stays its own.
    #[must_use]
    pub(crate) fn with_strip_everywhere(self, layer: usize) -> Self {
        let Some(open) = self.layers.get(layer) else {
            return self;
        };
        let (level, strip, speakers) = (open.level(), open.strip, open.output.speakers);
        self.with_same_layers(layer, |layer| {
            layer.set_level(level);
            layer.strip = strip;
            layer.output.speakers = speakers;
        })
    }

    /// With a change of this layer of the open part, and of the one like it in every other part.
    fn with_same_layers(self, layer: usize, change: impl Fn(&mut Layer)) -> Self {
        let samples = self.samples.clone();
        let mine = kinds(&self.layers, &samples)
            .into_iter()
            .nth(layer)
            .flatten();
        if mine.is_none() {
            return self;
        }
        self.with_all_sections(|mut section| {
            let same = kinds(&section.layers, &samples)
                .iter()
                .position(|kind| *kind == mine);
            if let Some(layer) = same.and_then(|at| section.layers.get_mut(at)) {
                change(layer);
            }
            section
        })
    }
}
