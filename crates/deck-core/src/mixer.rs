//! What the mixer does to the whole song: which pads are off, and the room that everything makes
//! for the kick.

use crate::alike::{kinds, named_in};
use crate::mix::{Route, SoundGroup, Source, Speakers, is_first};
use crate::presets::name_of;
use crate::sample::Sample;
use crate::sections::Section;
use crate::song::{Change, Layer, Song};
use crate::strip::{Strip, StripDial, Through};
use crate::synth::{Event, Part};
use deck_song::{KEYS, PARTS};
use serde::{Deserialize, Serialize};

/// How far everything steps back when nobody turned that yet.
const FIRST_ROOM: f32 = 0.5;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(default, rename_all = "camelCase")]
pub struct Mixer {
    /// What is off when it is played by hand or in the beat. The lowest bit is the keys, the next one the first pad.
    pub off: u32,
    pub is_making_room: bool,
    /// How far everything else steps back when the kick is hit.
    pub room: f32,
    /// The pad that is the kick. Nothing until somebody turned that on.
    pub kick: Option<u8>,
    /// The effect for the sounds of each group that have none of their own, and the one for everything.
    #[serde(default, skip_serializing_if = "is_first")]
    pub groups: [Through; 2],
    #[serde(default, skip_serializing_if = "is_first")]
    pub through: Through,
    /// Pads that are quiet in the beat because only one sound is to be heard. A song never keeps that.
    #[serde(skip)]
    #[cfg_attr(feature = "types", ts(skip))]
    pub(crate) quiet: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum MixerDial {
    Room,
}

/// The only sound of a song that somebody wants to hear. It is never a part of the song.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Solo {
    /// The keys or a pad.
    Part { part: u8 },
    /// A layer of the open part, and the same one in the others.
    Layer { layer: usize },
}

impl Default for Mixer {
    /// Changes nothing.
    fn default() -> Self {
        Self {
            off: 0,
            is_making_room: false,
            room: FIRST_ROOM,
            kick: None,
            groups: [Through::default(); 2],
            through: Through::default(),
            quiet: 0,
        }
    }
}

/// Whether a part is in a list that has a bit for each.
pub(crate) fn has(list: u32, part: u8) -> bool {
    list.checked_shr(part.into()).unwrap_or(0) & 1 == 1
}

impl Mixer {
    #[must_use]
    pub(crate) fn with(mut self, dial: MixerDial, value: f32) -> Self {
        if value.is_finite() {
            match dial {
                MixerDial::Room => self.room = value.clamp(0.0, 1.0),
            }
        }
        self
    }

    #[must_use]
    pub(crate) fn with_off(self, part: u8, off: bool) -> Self {
        if usize::from(part) >= PARTS {
            return self;
        }
        let bit = 1 << part;
        let off = if off { self.off | bit } else { self.off & !bit };
        Self { off, ..self }
    }

    /// Whether a pad or the keys are silent by hand and in the beat.
    pub fn is_off(self, part: u8) -> bool {
        has(self.off, part)
    }

    /// This one, with the same pads off as in another, and its ways through the effects.
    #[must_use]
    pub fn off_as(self, other: Self) -> Self {
        Self {
            off: other.off,
            groups: other.groups,
            through: other.through,
            ..self
        }
    }

    #[must_use]
    pub(crate) fn with_group_through(mut self, group: SoundGroup, to: Through) -> Self {
        let [one, two] = &mut self.groups;
        *match group {
            SoundGroup::One => one,
            SoundGroup::Two => two,
        } = to;
        self
    }

    /// The effect that a sound goes through, its own or the one of its group.
    pub(crate) fn way_of(self, route: Route) -> Through {
        route
            .strip
            .through
            .or(self.way_of_group(route.output.group))
    }

    pub(crate) fn way_of_group(self, group: SoundGroup) -> Through {
        let [one, two] = self.groups;
        match group {
            SoundGroup::One => one,
            SoundGroup::Two => two,
        }
    }

    /// The pad that everything makes room for now.
    pub(crate) fn kick_now(self) -> Option<u8> {
        self.kick.filter(|_| self.is_making_room && self.room > 0.0)
    }

    pub(crate) fn is_sound(&self) -> bool {
        (0.0..=1.0).contains(&self.room)
            && self.off < 1 << PARTS
            && self.kick.is_none_or(is_pad)
            && self.groups.into_iter().all(Through::is_sound)
            && self.through.is_sound()
    }
}

pub(crate) fn is_pad(part: u8) -> bool {
    part != KEYS && usize::from(part) < PARTS
}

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
