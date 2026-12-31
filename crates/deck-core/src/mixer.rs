//! What a change of the mixer makes of a song, which pad is its kick, and one sound of it alone.

use crate::alike::{kinds, named_in};
use crate::presets::name_of;
use crate::sample::Sample;
use crate::sections::Section;
use crate::song::{Change, Layer, Song};
use crate::synth::{Event, Part};
use deck_song::{KEYS, Mixer, PARTS, Solo, Source, Speakers, Strip, StripDial, is_first, is_pad};

fn is_kick(part: &Part, samples: &[Sample]) -> bool {
    let is_named = |name: &str| name.to_lowercase().contains("kick");
    is_named(name_of(part)) || is_named(&named_in(samples, part))
}

fn silent(section: Section) -> Section {
    Section {
        layers: section
            .layers
            .into_iter()
            .map(|layer| Layer {
                volume: 0.0,
                ..layer
            })
            .collect(),
        ..section
    }
}

impl Song {
    /// What a change of the mixer makes of it.
    pub(crate) fn mixed(mut self, change: Change) -> Self {
        match change {
            Change::Strip { layer, dial, value } => {
                if let Some(layer) = self.layers.get_mut(layer) {
                    layer.strip = layer.strip.with(dial, value);
                    // One of the two says where it is.
                    if dial == StripDial::Place {
                        layer.output.speakers = Speakers::Both;
                    }
                }
            }
            Change::StripEverywhere { layer } => return self.with_strip_everywhere(layer),
            Change::Off { part, off } => self.mixer = self.mixer.with_off(part, off),
            Change::Mixer { dial, value } => self.mixer = self.mixer.with(dial, value),
            Change::MakeRoom { on } => {
                self.mixer.kick = Some(self.kick());
                self.mixer.is_making_room = on;
            }
            Change::Kick { part } if is_pad(part) => self.mixer.kick = Some(part),
            _ => {}
        }
        self
    }

    /// What puts pads or keys back in the middle, when this change gives all of them another side in Groups. Whichever
    /// was changed last says where they are.
    pub fn placed_anew(&self, parts: &[Part], change: Change) -> Vec<Event> {
        let Change::Output { source, output } = change else {
            return Vec::new();
        };
        let is_theirs = |part: u8| match source {
            Source::Beat => part != KEYS,
            Source::Keys => part == KEYS,
            Source::Theremin | Source::Layer { .. } => false,
        };
        let moves = |part: u8| self.mix.played(part).speakers != output.speakers;
        let middle = Strip::default().place;
        let placed = (0..)
            .zip(parts)
            .filter(|(part, sound)| is_theirs(*part) && moves(*part) && sound.strip.is_placed());
        let back = placed.map(|(part, _)| Event::Strip {
            part,
            dial: StripDial::Place,
            value: middle,
        });
        back.collect()
    }

    /// The pad that is the kick: the one somebody chose, or the first that is called so. One that plays in the
    /// beat goes before one that does not.
    pub fn kick(&self) -> u8 {
        self.kick_among(&self.parts)
    }

    /// The same when the pads have other sounds by now.
    pub fn kick_among(&self, parts: &[Part]) -> u8 {
        let pads = || (1_u8..).zip(parts.iter().zip(&self.steps).skip(1));
        let kicks = || pads().filter(|(_, (part, _))| is_kick(part, &self.samples));
        let is_between = |pad| self.between.iter().any(|hit| hit.part == pad);
        let played =
            kicks().find(|(pad, (_, steps))| steps.iter().any(Option::is_some) || is_between(*pad));
        let guess = || played.or_else(|| kicks().next()).map_or(1, |(pad, _)| pad);
        self.mixer.kick.unwrap_or_else(guess)
    }

    /// Whether nothing in this song needs an effect made of boxes.
    pub fn has_no_rigs(&self) -> bool {
        let notes = self.all_layers().flat_map(|layer| &layer.notes);
        let strips = self.parts.iter().chain(notes.map(|note| &note.voice));
        self.rigs.is_empty()
            && is_first(&self.mixer.groups)
            && is_first(&self.mixer.through)
            && strips
                .map(|part| part.strip)
                .all(|strip| is_first(&strip.through))
            && self
                .all_layers()
                .all(|layer| is_first(&layer.strip.through))
    }

    /// Whether the mixer does nothing in this song.
    pub fn has_first_mixer(&self) -> bool {
        let notes = self.all_layers().flat_map(|layer| &layer.notes);
        let strips = self.parts.iter().chain(notes.map(|note| &note.voice));
        is_first(&self.mixer)
            && strips.map(|part| part.strip).all(|strip| is_first(&strip))
            && self.all_layers().all(|layer| is_first(&layer.strip))
    }

    /// Whether anything in its sound file gets an echo or a reverb of its own.
    pub(crate) fn has_sends(&self) -> bool {
        let sends = |strip: Strip| strip.sends().iter().any(|x| *x > 0.0);
        let layers = || self.all_layers();
        self.parts.iter().any(|part| sends(part.strip))
            || layers().any(|layer| {
                sends(layer.strip) || layer.notes.iter().any(|note| sends(note.voice.strip))
            })
    }

    /// The song with only this one heard, for as long as somebody listens to it. Everything still begins where it
    /// would, so that the rest comes back in the middle of its notes.
    #[must_use]
    pub fn soloed(self, solo: Solo) -> Self {
        let mine = match solo {
            Solo::Part { part } if is_pad(part) => 1 << part,
            _ => 0,
        };
        let samples = self.samples.clone();
        let wanted = match solo {
            Solo::Layer { layer } => kinds(&self.layers, &samples).into_iter().nth(layer),
            Solo::Part { .. } => None,
        }
        .flatten();
        let mixer = Mixer {
            quiet: ((1 << PARTS) - 1) & !mine,
            off: self.mixer.off & !mine,
            ..self.mixer
        };
        let only = |section: Section| {
            let same = kinds(&section.layers, &samples)
                .iter()
                .position(|kind| kind.is_some() && *kind == wanted);
            let volume = same.and_then(|at| section.layers.get(at).map(|layer| layer.volume));
            let mut section = silent(section);
            if let Some((layer, volume)) =
                same.and_then(|at| section.layers.get_mut(at)).zip(volume)
            {
                layer.volume = volume;
                layer.muted = false;
            }
            section
        };
        Self { mixer, ..self }
            .with_all_sections(only)
            .without_rises()
    }
}
