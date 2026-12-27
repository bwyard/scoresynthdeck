//! Which layers of different parts belong together, such as the bass of the verse and the one of the chorus.

use crate::presets::name_of;
use crate::sections::Section;
use crate::song::{Layer, Song};
use std::collections::BTreeSet;

const MICROPHONE: &str = "Microphone";
const THEREMIN: &str = "Theremin";

/// What tells a layer from the others of its part: its sounds, and how many before it have the same.
pub(crate) type Kind = (BTreeSet<&'static str>, usize);

impl Layer {
    /// The names of the sounds in it.
    pub fn sounds(&self) -> BTreeSet<&'static str> {
        let notes = self.notes.iter().map(|note| name_of(&note.voice));
        notes
            .chain(self.take.iter().map(|_| MICROPHONE))
            .chain(self.lines.first().map(|_| THEREMIN))
            .collect()
    }
}

/// The kind of every layer. One without anything in it has none.
pub(crate) fn kinds(layers: &[Layer]) -> Vec<Option<Kind>> {
    let sounds: Vec<_> = layers.iter().map(Layer::sounds).collect();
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
        let mine = kinds(&self.layers).into_iter().nth(layer).flatten();
        if mine.is_none() {
            return self;
        }
        self.with_all_sections(|mut section| {
            let same = kinds(&section.layers).iter().position(|kind| *kind == mine);
            if let Some(layer) = same.and_then(|at| section.layers.get_mut(at)) {
                layer.set_level(level);
            }
            section
        })
    }
}
