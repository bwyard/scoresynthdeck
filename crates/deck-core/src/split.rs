//! Splits a layer by sound, so that each sound can be changed by itself. Until somebody does, all of it is heard
//! as before, to the last bit.

use crate::only_here::{newest_number, with_numbers};
use crate::presets::ready_made;
use crate::sections::Section;
use crate::song::{BAR, Layer, Note, Song};
use crate::sounds::sound_at;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Layers that were one before. A synth that plays one note at a time still does in all of them, and notes that
/// begin at the same moment still do so in the order of that one, because that changes a little how they sound.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Together {
    id: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    turns: Vec<Turn>,
}

/// When a note comes among those of the other layers at the same moment. Without one it is 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Turn {
    at: i64,
    /// Which of the notes of its layer at this moment it is.
    nth: u8,
    rank: u8,
}

impl Together {
    fn turn_of(&self, at: i64, nth: usize) -> u8 {
        let mut turns = self.turns.iter();
        let is_it = |turn: &&Turn| (turn.at, usize::from(turn.nth)) == (at, nth);
        turns.find(is_it).map_or(0, |turn| turn.rank)
    }
}

/// What plays a note: the keys or a pad, the synth, and the sample with its piece.
type Player = (u8, u8, Option<(u64, u8)>);

/// The name is there when the sound is ready-made.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Sound {
    player: Player,
    name: Option<&'static str>,
}

impl Sound {
    /// Whether they take each other's place, as notes of a synth that plays one at a time.
    fn shares_a_voice_with(self, other: Self) -> bool {
        let is_alone = sound_at(self.player.1).is_some_and(|sound| sound.engine.is_alone());
        is_alone && self != other && self.player == other.player
    }
}

/// The sound of every note. Turning a knob makes no new one: it is still the ready-made sound from before that.
fn sounds_of(notes: &[Note]) -> Vec<Sound> {
    let mut last: BTreeMap<Player, Option<&'static str>> = BTreeMap::new();
    let sound = |note: &Note| {
        let voice = &note.voice;
        let sample = voice.sample.map(|cut| (cut.id, cut.piece));
        let player = (note.part, voice.sound, sample);
        let name = ready_made(voice).or_else(|| last.get(&player).copied().flatten());
        last.insert(player, name);
        Sound { player, name }
    };
    notes.iter().map(sound).collect()
}

/// Which of the notes at its moment it is.
fn nth_of(notes: &[Note], place: usize) -> usize {
    let at = notes.get(place).map(|note| note.at);
    let before = notes.iter().take(place);
    before.filter(|note| Some(note.at) == at).count()
}

impl Layer {
    pub(crate) fn is_together_with(&self, other: &Self) -> bool {
        let id = |layer: &Self| layer.together.as_ref().map(|together| together.id);
        id(self).is_some() && id(self) == id(other)
    }

    fn turn_of(&self, at: i64, nth: usize) -> u8 {
        let together = self.together.as_ref();
        together.map_or(0, |together| together.turn_of(at, nth))
    }

    /// The last turn that a note of it has at this moment.
    pub(crate) fn last_turn(&self, at: i64) -> u8 {
        let turns = self.together.iter().flat_map(|together| &together.turns);
        let now = turns.filter(|turn| turn.at == at).map(|turn| turn.rank);
        now.max().unwrap_or(0)
    }

    /// The notes that begin at this moment, and whose turn it is.
    pub(crate) fn notes_at(&self, at: i64, turn: u8) -> impl Iterator<Item = &Note> {
        let now = self.notes.iter().filter(move |note| note.at == at);
        let next = now
            .enumerate()
            .filter(move |(nth, _)| self.turn_of(at, *nth) == turn);
        next.map(|(_, note)| note)
    }

    /// Whether more than one sound is in it, so that each can have a layer of its own.
    pub fn can_split(&self) -> bool {
        let sounds: BTreeSet<_> = sounds_of(&self.notes).into_iter().collect();
        let has_more = self.take.is_some() || !self.lines.is_empty();
        sounds.len() + usize::from(has_more) > 1
    }
}

/// One of the new layers, and which notes of the old one it has.
struct Piece {
    /// What the microphone and the theremin have in a layer stays together, and has none.
    sound: Option<Sound>,
    places: Vec<usize>,
    layer: Layer,
}

/// Every sound once, in the order they are first heard.
fn first_heard(layer: &Layer, sounds: &[Sound]) -> Vec<Sound> {
    let mut all: Vec<_> = layer.notes.iter().zip(sounds).collect();
    all.sort_by_key(|(note, _)| note.at);
    let mut seen = BTreeSet::new();
    let sounds = all.into_iter().map(|(_, sound)| *sound);
    sounds.filter(|sound| seen.insert(*sound)).collect()
}

/// The layer apart: first these sounds, in this order, and then the others that it has.
fn pieces_of(layer: &Layer, first: &[Sound]) -> Vec<Piece> {
    let sounds = sounds_of(&layer.notes);
    let heard = first_heard(layer, &sounds);
    let known = first.iter().filter(|sound| heard.contains(sound));
    let others = heard.iter().filter(|sound| !first.contains(sound));
    let with_sound = |wanted: &Sound| {
        let mine = (0..).zip(layer.notes.iter().zip(&sounds));
        let mine = mine.filter(|(_, (_, sound))| *sound == wanted);
        let (places, notes) = mine.map(|(place, (note, _))| (place, *note)).unzip();
        Piece {
            sound: Some(*wanted),
            places,
            layer: Layer {
                notes,
                take: None,
                lines: Vec::new(),
                together: None,
                ..layer.clone()
            },
        }
    };
    let rest = Piece {
        sound: None,
        places: Vec::new(),
        layer: Layer {
            notes: Vec::new(),
            together: None,
            ..layer.clone()
        },
    };
    let rest = Some(rest).filter(|rest| !rest.layer.is_empty());
    known.chain(others).map(with_sound).chain(rest).collect()
}

/// A note of the layers that belong together.
struct Member {
    /// Two notes can only begin together when this is the same.
    moment: i64,
    /// Its turn, its layer and its place there, before and now.
    before: (u8, usize, usize),
    now: (usize, usize),
}

/// The turns that let these notes come in the order they had. Without any their layers come one after the other.
fn turns_of(mut members: Vec<Member>) -> BTreeMap<(usize, usize), u8> {
    members.sort_by_key(|note| (note.moment, note.before));
    let mut last = None;
    let turn = |Member { moment, now, .. }| {
        let turn = match last {
            Some((before, place, turn)) if before == moment => {
                u8::saturating_add(turn, u8::from(now < place))
            }
            _ => 0,
        };
        last = Some((moment, now, turn));
        (now, turn)
    };
    members.into_iter().map(turn).collect()
}

/// The layers that belong together once these are in the place of one, and where their notes were.
fn members(layers: &[Layer], at: usize, pieces: &[Piece]) -> Vec<Member> {
    let Some(split) = layers.get(at) else {
        return Vec::new();
    };
    let more = pieces.len().saturating_sub(1);
    let others = (0..)
        .zip(layers)
        .filter(|(old, layer)| *old != at && layer.is_together_with(split));
    // Rounds that are not equally long meet in more than one bar.
    let is_even = others.clone().all(|(_, layer)| layer.bars == split.bars);
    let member = |layer: &Layer, (old, of): (usize, usize), now: (usize, usize)| {
        let at = layer.notes.get(of)?.at;
        Some(Member {
            moment: if is_even { at } else { at % BAR },
            before: (layer.turn_of(at, nth_of(&layer.notes, of)), old, of),
            now,
        })
    };
    let of_pieces = (at..).zip(pieces).flat_map(|(now, piece)| {
        let places = (0..).zip(&piece.places);
        places.filter_map(move |(place, of)| member(split, (at, *of), (now, place)))
    });
    let of_others = others.flat_map(|(old, layer)| {
        let now = if old > at { old + more } else { old };
        let places = 0..layer.notes.len();
        places.filter_map(move |of| member(layer, (old, of), (now, of)))
    });
    of_pieces.chain(of_others).collect()
}

/// The layers with these in the place of one, and what they need to play as before.
fn put_in(mut layers: Vec<Layer>, at: usize, pieces: Vec<Piece>) -> Vec<Layer> {
    let turns = turns_of(members(&layers, at, &pieces));
    let sounds: Vec<_> = pieces.iter().filter_map(|piece| piece.sound).collect();
    let shares = |one: &Sound| sounds.iter().any(|other| one.shares_a_voice_with(*other));
    let was = layers.get(at).and_then(|layer| layer.together.as_ref());
    let was = was.map(|together| together.id);
    let is_needed =
        was.is_some() || turns.values().any(|turn| *turn > 0) || sounds.iter().any(shares);
    let ids = layers.iter().filter_map(|layer| layer.together.as_ref());
    let id = was.unwrap_or(
        ids.map(|it| it.id)
            .max()
            .map_or(1, |id| id.saturating_add(1)),
    );
    let new: Vec<_> = (at..).take(pieces.len()).collect();
    drop(layers.splice(at..=at, pieces.into_iter().map(|piece| piece.layer)));
    if !is_needed {
        return layers;
    }
    let turn_of = |now: usize, notes: &[Note], place: usize| {
        let rank = *turns.get(&(now, place)).filter(|turn| **turn > 0)?;
        let nth = u8::try_from(nth_of(notes, place)).ok()?;
        let at = notes.get(place)?.at;
        Some(Turn { at, nth, rank })
    };
    for (now, layer) in layers.iter_mut().enumerate() {
        let is_old = layer.together.as_ref().is_some_and(|it| it.id == id);
        if is_old || (new.contains(&now) && !layer.notes.is_empty()) {
            let places = 0..layer.notes.len();
            let turns = places.filter_map(|place| turn_of(now, &layer.notes, place));
            let turns = turns.collect();
            layer.together = Some(Together { id, turns });
        }
    }
    layers
}

/// The number that each sound of the layer has in all places of its part.
type Numbers = Vec<(Option<Sound>, u32)>;

/// Splits the layer of a part. What is new in it gets the numbers from `next` on.
fn split_in(section: &mut Section, at: usize, known: Numbers, next: u32) -> Numbers {
    let Some(layer) = section.layers.get(at) else {
        return known;
    };
    let first: Vec<_> = known.iter().filter_map(|(sound, _)| *sound).collect();
    let mut pieces = pieces_of(layer, &first);
    if pieces.is_empty() {
        return known;
    }
    let is_followed = layer.id != 0;
    // The first one goes on as the layer that was split.
    let first = known.is_empty().then_some(layer.id);
    let mut new = first.into_iter().chain(next..);
    let mut numbers = known;
    for piece in pieces.iter_mut().filter(|_| is_followed) {
        let known = numbers.iter().find(|(sound, _)| *sound == piece.sound);
        let known = known.map(|(_, id)| *id);
        let id = known.or_else(|| new.next()).unwrap_or(0);
        piece.layer.id = id;
        if known.is_none() {
            numbers.push((piece.sound, id));
        }
    }
    section.layers = put_in(std::mem::take(&mut section.layers), at, pieces);
    numbers
}

impl Song {
    /// Whether it has layers that need each other to be heard as before they were split.
    pub fn has_layers_together(&self) -> bool {
        self.all_layers().any(|layer| layer.together.is_some())
    }

    /// With a layer of its own for each sound in this one, in the open part and in the places where that is
    /// different. There it is split in the same way, so that nothing is heard twice and what was changed stays.
    #[must_use]
    pub(crate) fn split(self, at: usize) -> Self {
        if !self.layers.get(at).is_some_and(Layer::can_split) {
            return self;
        }
        let open = self.open();
        let usual = self.of(open).unwrap_or(open);
        let is_followed = self.has_only_here();
        let (rest, mut sections) = self.taken_apart();
        if is_followed {
            with_numbers(&mut sections, usual);
        }
        let id = sections
            .get(open)
            .and_then(|section| section.layers.get(at));
        let id = id.map_or(0, |layer| layer.id);
        let mut numbers = Vec::new();
        let is_here = |at: usize, section: &Section| at != open && section.of == Some(open);
        let places = (0..sections.len()).filter(|it| {
            let section = sections.get(*it);
            *it == open || section.is_some_and(|section| is_here(*it, section))
        });
        // The usual part says what the numbers are.
        let mut places: Vec<_> = places.collect();
        places.sort_by_key(|it| *it != open);
        for place in places {
            let next = newest_number(&sections).saturating_add(1);
            let Some(section) = sections.get_mut(place) else {
                continue;
            };
            let same = section.layers.iter().position(|it| it.id == id && id != 0);
            let at = if place == open { Some(at) } else { same };
            if let Some(at) = at {
                numbers = split_in(section, at, numbers, next);
            }
        }
        rest.put_together(sections, open)
    }
}
