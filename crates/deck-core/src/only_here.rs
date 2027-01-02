//! A part that is different in one place of the song only. It is a part of its own that follows the usual one
//! in everything that was not changed in it.

use crate::extra::{Special, in_order};
use crate::hits::{Hit, in_time};
use crate::mix::Level;
use crate::section_name::SectionName;
use crate::sections::{Place, Section};
use crate::song::{Layer, STEPS, Song};
use crate::strip::{Strip, Through};

/// What it is after a change of the usual one, unless it was changed here before.
fn followed<T: PartialEq>(before: &T, now: T, here: T) -> T {
    if here == *before { now } else { here }
}

fn level_followed(before: Level, now: Level, here: Level) -> Level {
    Level {
        muted: followed(&before.muted, now.muted, here.muted),
        volume: followed(&before.volume, now.volume, here.volume),
        when: followed(&before.when, now.when, here.when),
    }
}

/// The effect follows by itself, because it goes along with the notes.
fn strip_followed(before: Strip, now: Strip, here: Strip) -> Strip {
    let through = followed(&before.through, now.through, here.through);
    let plain = |strip| Strip {
        through: Through::default(),
        ..strip
    };
    Strip {
        through,
        ..followed(&plain(before), plain(now), plain(here))
    }
}

/// Everything in a layer but its level and where it goes.
fn has_music_of(layer: &Layer, other: &Layer) -> bool {
    (&layer.notes, &layer.sound) == (&other.notes, &other.sound)
        && (&layer.take, &layer.lines, &layer.sweep) == (&other.take, &other.lines, &other.sweep)
}

fn layer_followed(before: &Layer, now: &Layer, here: Layer) -> Layer {
    let level = level_followed(before.level(), now.level(), here.level());
    let mut layer = Layer {
        id: here.id,
        notes: followed(&before.notes, now.notes.clone(), here.notes),
        sound: followed(&before.sound, now.sound, here.sound),
        together: here.together,
        take: followed(&before.take, now.take.clone(), here.take),
        lines: followed(&before.lines, now.lines.clone(), here.lines),
        output: followed(&before.output, now.output, here.output),
        bars: followed(&before.bars, now.bars, here.bars),
        sweep: followed(&before.sweep, now.sweep.clone(), here.sweep),
        strip: strip_followed(before.strip, now.strip, here.strip),
        ..Layer::default()
    };
    layer.set_level(level);
    layer.sound = layer.sound.filter(|_| layer.is_empty());
    layer
}

/// The layer with this number. A layer without one belongs to no other.
fn numbered(layers: &[Layer], id: u32) -> Option<&Layer> {
    layers.iter().find(|layer| layer.id == id && id != 0)
}

/// The numbers of the layers that are in both, as they are in the first.
fn shared(layers: &[Layer], others: &[Layer]) -> Vec<u32> {
    let ids = layers.iter().map(|layer| layer.id);
    ids.filter(|id| numbered(others, *id).is_some()).collect()
}

fn layers_followed(before: &[Layer], now: &[Layer], here: Vec<Layer>) -> Vec<Layer> {
    let is_in_order = shared(&here, before) == shared(before, &here);
    let follow = |layer: Layer| match (numbered(before, layer.id), numbered(now, layer.id)) {
        (Some(before), Some(now)) => Some(layer_followed(before, now, layer)),
        // It was taken out everywhere. What was played only here stays.
        (Some(before), None) => (!has_music_of(&layer, before)).then_some(layer),
        _ => Some(layer),
    };
    let mut left: Vec<Layer> = here.into_iter().filter_map(follow).collect();
    let new = |layer: &&Layer| numbered(before, layer.id).is_none();
    if !is_in_order {
        left.extend(now.iter().filter(new).cloned());
        return left;
    }
    let mut layers = Vec::new();
    for usual in now {
        let at = left.iter().position(|layer| layer.id == usual.id);
        match at {
            Some(at) => layers.push(left.remove(at)),
            None if new(&usual) => layers.push(usual.clone()),
            None => {}
        }
    }
    layers.append(&mut left);
    layers
}

/// All that a part plays in the beat: on the 16 steps, and between them, and what is special about it.
type Steps = [Option<u8>; STEPS];
type Row<'a> = (Option<&'a Steps>, (Vec<Hit>, Vec<Special>));

fn row(section: &Section, part: usize) -> Row<'_> {
    let hits = section.between.iter().copied();
    let special = section.special.iter().copied();
    (
        section.steps.get(part),
        (
            hits.filter(|hit| usize::from(hit.part) == part).collect(),
            special.filter(|it| usize::from(it.part) == part).collect(),
        ),
    )
}

type Beat = (Vec<Steps>, Vec<Hit>, Vec<Special>);

/// The beat of every part goes along, unless it was changed here.
fn beat_followed(before: &Section, now: &Section, here: &Section) -> Beat {
    let rows = (0..here.steps.len()).map(|part| {
        let mine = row(here, part);
        if mine == row(before, part) {
            row(now, part)
        } else {
            mine
        }
    });
    let (steps, rest): (Vec<_>, Vec<_>) = rows.unzip();
    let (between, special): (Vec<_>, Vec<_>) = rest.into_iter().unzip();
    let steps = steps.into_iter().flatten().copied().collect();
    (steps, in_time(between.concat()), in_order(special.concat()))
}

fn section_followed(before: &Section, now: &Section, here: Section) -> Section {
    let (steps, between, special) = beat_followed(before, now, &here);
    Section {
        name: now.name,
        of: here.of,
        bars: followed(&before.bars, now.bars, here.bars),
        steps,
        between,
        special,
        layers: layers_followed(&before.layers, &now.layers, here.layers),
        beat: level_followed(before.beat, now.beat, here.beat),
    }
}

/// The highest number of any layer.
pub(crate) fn newest_number(sections: &[Section]) -> u32 {
    let layers = sections.iter().flat_map(|section| &section.layers);
    layers.map(|layer| layer.id).max().unwrap_or_default()
}

/// Gives every layer of these parts that has no number a new one.
pub(crate) fn with_numbers(sections: &mut [Section], usual: usize) {
    let mut family: Vec<&mut Layer> = (0..)
        .zip(sections)
        .filter(|(at, section)| *at == usual || section.of == Some(usual))
        .flat_map(|(_, section)| &mut section.layers)
        .collect();
    let mut last = family
        .iter()
        .map(|layer| layer.id)
        .max()
        .unwrap_or_default();
    for layer in family.iter_mut().filter(|layer| layer.id == 0) {
        last = last.saturating_add(1);
        layer.id = last;
    }
}

/// Without the numbers that nothing needs any more.
fn without_numbers(sections: &mut [Section]) {
    let usual: Vec<usize> = sections.iter().filter_map(|section| section.of).collect();
    let alone = (0..)
        .zip(sections)
        .filter(|(at, section)| section.of.is_none() && !usual.contains(at));
    for layer in alone.flat_map(|(_, section)| &mut section.layers) {
        layer.id = 0;
    }
}

/// The parts without this one. The first that was different in one place takes its place, if there is any.
fn without(mut sections: Vec<Section>, gone: usize) -> (Vec<Section>, Option<usize>) {
    let next = sections.iter().position(|section| section.of == Some(gone));
    if gone < sections.len() {
        sections.remove(gone);
    }
    let now = |at: usize| at - usize::from(at > gone);
    for (at, section) in sections.iter_mut().enumerate() {
        let of = section
            .of
            .and_then(|of| if of == gone { next } else { Some(of) });
        section.of = of.map(now).filter(|of| *of != at);
    }
    (sections, next.map(now))
}

/// Whether something would sound different.
fn is_as(section: &Section, usual: &Section) -> bool {
    section.bars == usual.bars
        && section.steps == usual.steps
        && section.between == usual.between
        && section.special == usual.special
        && section.beat == usual.beat
        && section.layers == usual.layers
}

impl Section {
    /// As a part that has nothing to do with another one.
    pub(crate) fn without_numbers(self) -> Self {
        let layers = self.layers.into_iter();
        Self {
            layers: layers.map(|layer| Layer { id: 0, ..layer }).collect(),
            ..self
        }
    }
}

impl Song {
    /// The part that this one follows, or itself.
    fn usual(&self, section: usize) -> usize {
        self.of(section).unwrap_or(section)
    }

    /// Whether any part is different in one place only.
    pub fn has_only_here(&self) -> bool {
        (0..self.sections().count()).any(|section| self.of(section).is_some())
    }

    /// The song after a change of the open part. The same part in other places goes with it, except for what
    /// is different there. A change of a part that is different here stays here.
    #[must_use]
    pub fn followed_from(self, before: &Self) -> Self {
        if !self.has_only_here() || !self.has_parts_of(before) {
            return self;
        }
        let open = self.open();
        let usual = self.usual(open);
        let was = before.open_section();
        let (rest, mut sections) = self.taken_apart();
        with_numbers(&mut sections, usual);
        let now = sections.get(open).cloned();
        if let Some(now) = now.filter(|_| usual == open) {
            sections = sections
                .into_iter()
                .map(|section| {
                    if section.of == Some(open) {
                        section_followed(&was, &now, section)
                    } else {
                        section
                    }
                })
                .collect();
        }
        rest.put_together(sections, open)
    }

    /// Names the open part, and with it the same part in other places.
    pub(crate) fn named(self, name: Option<SectionName>) -> Self {
        let open = self.open();
        let usual = self.usual(open);
        let (rest, mut sections) = self.taken_apart();
        for (at, section) in sections.iter_mut().enumerate() {
            if at == usual || section.of == Some(usual) {
                section.name = name;
            }
        }
        rest.put_together(sections, open)
    }

    /// Whether this place can be different: the usual part has to be left in another one.
    pub(crate) fn can_differ(&self, order: &[Place], place: usize) -> bool {
        order.get(place).is_some_and(|here| {
            let same = order.iter().filter(|other| other.section == here.section);
            self.of(here.section).is_none() && same.count() > 1
        })
    }

    /// With a part of its own at this place, which is open then and is as the usual one until it is changed.
    pub(crate) fn different_at(self, mut order: Vec<Place>, place: usize) -> Self {
        let Some(here) = order.get_mut(place) else {
            return self;
        };
        let usual = here.section;
        let (rest, mut sections) = self.taken_apart();
        with_numbers(&mut sections, usual);
        let new = sections.len();
        here.section = new;
        let copy = sections.get(usual).cloned().map(|section| Section {
            of: Some(usual),
            ..section
        });
        sections.extend(copy);
        rest.put_together(sections, new).in_order(order)
    }

    /// Plays this part once more, last. One that is only different in one place is the same in the new place,
    /// and each of the two can be changed by itself.
    pub(crate) fn again(self, mut order: Vec<Place>, section: usize) -> Self {
        if self.of(section).is_none() {
            return self.in_order(order);
        }
        let open = self.open();
        let (rest, mut sections) = self.taken_apart();
        let new = sections.len();
        sections.extend(sections.get(section).cloned());
        if let Some(last) = order.last_mut() {
            last.section = new;
        }
        rest.put_together(sections, open).in_order(order)
    }

    /// Plays the usual part again where the open one was different, and opens it.
    pub(crate) fn like_elsewhere(self, order: Vec<Place>) -> Self {
        let Some(usual) = self.of else {
            return self;
        };
        let open = self.open();
        let order = order
            .into_iter()
            .map(|place| Place {
                section: if place.section == open {
                    usual
                } else {
                    place.section
                },
                ..place
            })
            .collect();
        self.without_section(order, open, usual)
    }

    /// Opens the usual part. A part that is different nowhere yet goes away.
    pub(crate) fn everywhere(self, order: Vec<Place>) -> Self {
        let Some(usual) = self.of else {
            return self;
        };
        let (_, sections) = self.clone().taken_apart();
        let is_same = sections
            .get(usual)
            .is_some_and(|usual| is_as(&self.open_section(), usual));
        if is_same {
            self.like_elsewhere(order)
        } else {
            self.opened_at(usual)
        }
    }

    /// Without this part, which is played nowhere. `open` is what goes on.
    pub(crate) fn without_section(self, order: Vec<Place>, gone: usize, open: usize) -> Self {
        let (rest, sections) = self.taken_apart();
        let (mut sections, next) = without(sections, gone);
        without_numbers(&mut sections);
        let open = next
            .filter(|_| open == gone)
            .unwrap_or(open - usize::from(open > gone));
        let order = order
            .into_iter()
            .map(|place| Place {
                section: place.section - usize::from(place.section > gone),
                ..place
            })
            .collect();
        rest.put_together(sections, open).in_order(order)
    }

    /// Whether this layer of the open part is different from the usual one. Without a layer it is for the beats.
    pub fn is_different(&self, layer: Option<usize>) -> bool {
        let Some(usual) = self.of.and_then(|of| self.section(of)) else {
            return false;
        };
        let Some(at) = layer else {
            return (&usual.steps, &usual.between, &usual.special, usual.beat)
                != (&self.steps, &self.between, &self.special, self.beat);
        };
        let here = self.layers.get(at);
        here.is_some_and(|here| numbered(&usual.layers, here.id) != Some(here))
    }

    /// Whether every part that follows another one follows a part that is there and follows none.
    pub(crate) fn has_sound_family(&self) -> bool {
        let sections = self.sections().count();
        (0..sections)
            .filter_map(|section| self.of(section))
            .all(|usual| usual < sections && self.of(usual).is_none())
    }
}
