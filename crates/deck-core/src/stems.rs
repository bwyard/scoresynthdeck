//! A song taken apart into one song for each layer, to make a sound file of each. All of them are equally
//! long, and together they have every note of the whole one.

use crate::alike::{Kind, kinds};
use crate::mix::Level;
use crate::sample::Sample;
use crate::sections::Section;
use crate::song::{Layer, Song};
use std::collections::BTreeSet;

const BEAT: &str = "Beat";
const RISE: &str = "Rise";
/// More names of sounds than this would make the name of a file too long.
const MOST_SOUNDS: usize = 3;

/// One layer by itself, in all parts that have it.
#[derive(Clone, Debug, PartialEq)]
pub struct Stem {
    pub name: String,
    /// Whether it is heard nowhere in the song.
    pub is_off: bool,
    /// The song with nothing else in it.
    pub song: Song,
}

fn is_heard(Level { muted, volume, .. }: Level) -> bool {
    !muted && volume > 0.0
}

/// The names of its sounds. The second layer with the same ones says so.
fn named((sounds, before): &Kind) -> String {
    let names: Vec<_> = sounds
        .iter()
        .take(MOST_SOUNDS)
        .map(String::as_str)
        .collect();
    let more = if sounds.len() > MOST_SOUNDS {
        " and more"
    } else {
        ""
    };
    let number = if *before > 0 {
        format!(" {}", before + 1)
    } else {
        String::new()
    };
    format!("{}{more}{number}", names.join(", "))
}

fn has_steps(section: &Section) -> bool {
    section.steps.iter().flatten().any(Option::is_some)
}

/// Moves turn the knobs of every layer, so each of these songs has all of them.
fn only_sweeps(layers: Vec<Layer>) -> Vec<Layer> {
    let layers = layers.into_iter();
    layers.filter(|layer| layer.sweep.is_some()).collect()
}

/// Lines of the theremin are never heard together, so what covers a line here stays there, without sound.
fn covering(layer: Layer) -> Option<Layer> {
    if layer.sweep.is_some() {
        return Some(layer);
    }
    (!layer.lines.is_empty()).then(|| Layer {
        volume: 0.0,
        notes: Vec::new(),
        take: None,
        ..layer
    })
}

fn only_layer(section: Section, wanted: &Kind, samples: &[Sample]) -> Section {
    let known = kinds(&section.layers, samples);
    let layers = section.layers.into_iter().zip(known);
    Section {
        beat: Level {
            muted: true,
            ..section.beat
        },
        layers: layers
            .filter_map(|(layer, kind)| {
                if kind.as_ref() == Some(wanted) {
                    Some(layer)
                } else {
                    covering(layer)
                }
            })
            .collect(),
        ..section
    }
}

fn without_sound(section: Section) -> Section {
    Section {
        layers: only_sweeps(section.layers),
        beat: Level {
            muted: true,
            ..section.beat
        },
        ..section
    }
}

impl Song {
    /// Only the part that is open, as one loop.
    #[must_use]
    pub fn only_open(&self) -> Self {
        Self {
            name: None,
            of: None,
            before: Vec::new(),
            after: Vec::new(),
            order: Vec::new(),
            ..self.clone()
        }
    }

    /// Every layer by itself, in the order they are first heard, and then the beat. What is empty has none.
    pub fn stems(&self) -> Vec<Stem> {
        let sections = self.sections_as_played();
        let samples = &self.samples;
        // The noise before a part is in no layer, so it has a file of its own.
        let bare = self.clone().without_rises();
        let mut seen = BTreeSet::new();
        let layers = sections
            .iter()
            .flat_map(|section| kinds(&section.layers, samples))
            .flatten();
        let wanted: Vec<Kind> = layers.filter(|kind| seen.insert(kind.clone())).collect();
        let level_of = |section: &Section, wanted: &Kind| {
            let at = kinds(&section.layers, samples)
                .iter()
                .position(|kind| kind.as_ref() == Some(wanted))?;
            section.layers.get(at).map(Layer::level)
        };
        let of_layers = (1..).zip(&wanted).map(|(number, wanted)| {
            let mut levels = sections
                .iter()
                .filter_map(|section| level_of(section, wanted));
            Stem {
                name: format!("{number} {}", named(wanted)),
                is_off: !levels.any(is_heard),
                song: bare
                    .clone()
                    .with_all_sections(|section| only_layer(section, wanted, samples)),
            }
        });
        let with_beat: Vec<_> = sections
            .iter()
            .filter(|section| has_steps(section))
            .collect();
        let beat = (!with_beat.is_empty()).then(|| Stem {
            name: BEAT.into(),
            is_off: !with_beat.iter().any(|section| is_heard(section.beat)),
            song: bare.clone().with_all_sections(|section| Section {
                layers: only_sweeps(section.layers),
                ..section
            }),
        });
        let rise = self.has_rise().then(|| Stem {
            name: RISE.into(),
            is_off: false,
            song: self.clone().with_all_sections(without_sound),
        });
        of_layers.chain(beat).chain(rise).collect()
    }
}
