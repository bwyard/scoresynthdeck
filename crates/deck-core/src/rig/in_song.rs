//! The effects of a song: how many fit, what goes through each, and how one comes along from another song.

use super::boxes::BoxKind;
use super::change::RigChange;
use super::{RIGS, Rig};
use crate::mix::SoundGroup;
use crate::mixer::Mixer;
use crate::row::follow;
use crate::song::{Change, Layer, Note, Song};
use crate::strip::{Strip, Through};
use crate::synth::Part;
use serde::{Deserialize, Serialize};

/// What all of them together may take. One is a thousandth of a core of a PC, as it was measured.
pub const MOST_POINTS: u16 = 100;
/// What an effect takes before there is a box in it.
const EMPTY_POINTS: u16 = 5;

/// What can go through an effect of the song.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Sent {
    /// The keys or a pad.
    Part { part: u8 },
    /// A layer of the open part, whatever is in it.
    Layer { layer: usize },
    /// Every sound of a group that has no effect of its own.
    Group { group: SoundGroup },
    /// Everything that is heard.
    Song,
}

/// What all effects of a song take.
#[must_use]
pub fn points(rigs: &[Rig]) -> u16 {
    let used = rigs.iter().filter(|rig| !rig.is_empty());
    used.map(|rig| {
        let boxes = rig.patch.boxes();
        let boxes = boxes.map(|(_, module)| BoxKind::of(&module).points());
        boxes.fold(EMPTY_POINTS, u16::saturating_add)
    })
    .fold(0, u16::saturating_add)
}

/// Whether they can all play at once.
pub(crate) fn fits(rigs: &[Rig]) -> bool {
    let count = |kind: BoxKind| {
        let boxes = rigs.iter().flat_map(|rig| rig.patch.boxes());
        boxes
            .filter(|(_, module)| BoxKind::of(module) == kind)
            .count()
    };
    rigs.len() <= RIGS
        && points(rigs) <= MOST_POINTS
        && BoxKind::ALL
            .iter()
            .all(|kind| count(*kind) <= kind.most().into())
}

/// The effect with this number, from 1.
fn numbered(rigs: &[Rig], rig: u8) -> Option<&Rig> {
    rigs.get(usize::from(rig.checked_sub(1)?))
}

/// Another list with an effect of this one, and with all that it goes on into. Says where it is there.
pub(crate) fn taken(from: &[Rig], to: Vec<Rig>, through: Through) -> (Vec<Rig>, Through) {
    let next = |rig: u8| numbered(from, rig).map_or(0, |own| own.next.rig);
    let row: Vec<_> = follow(through.rig, next).collect();
    let (to, first) = row.into_iter().rev().fold((to, 0), |(to, after), rig| {
        let Some(own) = numbered(from, rig).filter(|own| !own.is_empty()) else {
            return (to, 0);
        };
        let next = going_on(own.next, after);
        placed(to, &Rig { next, ..*own }, rig)
    });
    (to, going_on(through, first))
}

/// The same way into another effect. At 0 it goes nowhere.
fn going_on(through: Through, rig: u8) -> Through {
    if rig == 0 {
        return Through::default();
    }
    Through { rig, ..through }
}

/// The list with this effect in it, and its number there. One that is the same already does for both, and best the
/// one that has the number it had.
fn placed(rigs: Vec<Rig>, rig: &Rig, had: u8) -> (Vec<Rig>, u8) {
    if numbered(&rigs, had) == Some(rig) {
        return (rigs, had);
    }
    let same = rigs.iter().position(|own| own == rig);
    let free = || rigs.iter().position(Rig::is_empty);
    let at = same.or_else(free).unwrap_or(rigs.len());
    let number = u8::try_from(at + 1).unwrap_or(0);
    (with_rig(rigs, at, rig), number)
}

/// The list with another effect at this place, and empty ones up to there.
fn with_rig(rigs: Vec<Rig>, at: usize, rig: &Rig) -> Vec<Rig> {
    let count = rigs.len().max(at + 1);
    let all = rigs.into_iter().chain(std::iter::repeat(Rig::default()));
    let with = all
        .take(count)
        .enumerate()
        .map(|(place, own)| if place == at { *rig } else { own });
    with.collect()
}

/// Another effect that comes to this place later has nothing to do with what went on into it.
fn without_ways_to(rigs: Vec<Rig>, rig: u8) -> Vec<Rig> {
    let cut = |own: Rig| Rig {
        next: Some(own.next)
            .filter(|next| next.rig != rig)
            .unwrap_or_default(),
        ..own
    };
    rigs.into_iter().map(cut).collect()
}

fn without_empty_ends(rigs: &[Rig]) -> Vec<Rig> {
    let used = rigs.iter().rposition(|rig| !rig.is_empty());
    let count = used.map_or(0, |last| last + 1);
    rigs.iter().take(count).copied().collect()
}

/// A sound that goes another way.
pub(crate) fn sent(voice: Part, through: Through) -> Part {
    let strip = Strip {
        through,
        ..voice.strip
    };
    Part { strip, ..voice }
}

/// Why a change of the effects comes to nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Nothing {
    IsTheSame,
    HasNoRoom,
}

impl Layer {
    /// The one effect that all its notes were recorded with. Nothing when they have different ones.
    fn way_of_notes(&self) -> Option<Through> {
        let mut ways = self.voices().map(|voice| voice.strip.through);
        let first = ways.next().unwrap_or_default();
        ways.all(|way| way == first).then_some(first)
    }

    /// The effect that it goes through, its own or the one that all its notes were recorded with.
    #[must_use]
    pub fn way(&self) -> Through {
        let of_notes = self.way_of_notes().unwrap_or_default();
        self.strip.through.or(of_notes)
    }

    /// Whether its notes go through different effects, and it has none for all of them.
    #[must_use]
    pub fn has_different_effects(&self) -> bool {
        self.strip.through.rig == 0 && self.way_of_notes().is_none()
    }

    /// The same, with that effect on the layer, and none on its notes that would come up when it is taken out.
    fn with_way(&self) -> Self {
        let through = self.way();
        let without = |voice| sent(voice, Through::default());
        let notes = self.notes.iter().map(|note| Note {
            voice: without(note.voice),
            ..*note
        });
        Self {
            notes: notes.collect(),
            sound: self.sound.map(without),
            strip: Strip {
                through,
                ..self.strip
            },
            ..self.clone()
        }
    }
}

impl Song {
    /// Where an effect goes on, from 1.
    pub(crate) fn goes_on(&self, rig: u8) -> Through {
        let own = numbered(&self.rigs, rig).filter(|own| !own.is_empty());
        own.map_or(Through::default(), |own| own.next)
    }

    /// With these effects. It keeps the pad that is the kick when one of them needs it, because to guess it takes too
    /// long while it plays.
    fn with_rigs(self, rigs: Vec<Rig>) -> Self {
        let song = Self { rigs, ..self };
        if !song.rigs.iter().any(Rig::follows_the_kick) {
            return song;
        }
        let kick = Some(song.kick());
        let mixer = Mixer { kick, ..song.mixer };
        Self { mixer, ..song }
    }

    /// Takes an effect of another song along, and says where it is now. Without a free place there is none.
    #[must_use]
    pub fn with_rig_of(self, rigs: &[Rig], through: Through) -> (Self, Through) {
        let (own, through) = taken(rigs, self.rigs.clone(), through);
        if through.rig == 0 || !fits(&own) {
            return (self, Through::default());
        }
        (self.with_rigs(own), through)
    }

    /// Gives up effects that nothing goes through, if what comes from another song has no room beside them. The
    /// pads are asked as they are in `parts`.
    #[must_use]
    pub fn with_room_for(
        self,
        parts: &[Part],
        rigs: &[Rig],
        ways: impl Iterator<Item = Through>,
    ) -> Self {
        let all = ways.fold(self.rigs.clone(), |own, way| taken(rigs, own, way).0);
        if fits(&all) {
            return self;
        }
        let asked = Self {
            parts: parts.to_vec(),
            ..self.clone()
        };
        Self {
            rigs: asked.without_unused_rigs().rigs,
            ..self
        }
    }

    /// What a change of its effects makes of it. The same when it doesn't fit.
    pub(crate) fn rigged(self, change: Change) -> Self {
        match change {
            Change::Rig { rig, how } => self.with_rig_changed(rig, how),
            Change::Effects { what, how } => self.with_effects_of(what, how),
            Change::Through { what, to } if to.is_sound() => self.sent_through(what, to),
            _ => self,
        }
    }

    fn with_rig_changed(self, rig: u8, how: RigChange) -> Self {
        let at = usize::from(rig);
        if at >= RIGS || self.would_go_in_a_circle(rig, how) {
            return self;
        }
        let own = self.rigs.get(at).copied().unwrap_or_default().changed(how);
        let all = with_rig(self.rigs.clone(), at, &own);
        let all = if own.is_empty() {
            without_ways_to(all, rig + 1)
        } else {
            all
        };
        let rigs = without_empty_ends(&all);
        // What was too full in a file can still be made smaller.
        if fits(&rigs) || points(&rigs) < points(&self.rigs) {
            self.with_rigs(rigs)
        } else {
            self
        }
    }

    /// Changes the effect of one sound, and of nothing else. If others go through the same one, it gets one of its own
    /// first. It is the same song when all effects are taken.
    fn with_effects_of(self, what: Sent, how: RigChange) -> Self {
        let next = self.with_effects_there(what, how);
        next.unwrap_or(self)
    }

    /// Whether this is refused because the effects of the song take too much already.
    #[must_use]
    pub fn has_no_room_for(&self, change: Change) -> bool {
        let Change::Effects { what, how } = change else {
            return false;
        };
        self.with_effects_there(what, how) == Err(Nothing::HasNoRoom)
    }

    /// With the effect of a layer where it can be changed.
    fn ready_for(&self, what: Sent) -> Self {
        let layers = (0..).zip(&self.layers).map(|(at, layer)| {
            if what == (Sent::Layer { layer: at }) {
                layer.with_way()
            } else {
                layer.clone()
            }
        });
        Self {
            layers: layers.collect(),
            ..self.clone()
        }
    }

    /// How many of the ways into an effect come from the same layer in parts that go along with the open one.
    fn ways_going_along(&self, what: Sent, rig: u8) -> usize {
        let open = self.open();
        let Sent::Layer { layer } = what else {
            return 0;
        };
        let usual = self.layers.get(layer).filter(|layer| layer.id != 0);
        let Some(usual) = usual.filter(|_| self.of(open).is_none()) else {
            return 0;
        };
        let sections = self.before.iter().chain(&self.after);
        let layers = sections
            .filter(|section| section.of == Some(open))
            .flat_map(|section| &section.layers)
            .filter(|layer| layer.id == usual.id);
        let ways = layers.flat_map(|layer| {
            let has_notes = (&layer.notes, &layer.sound) == (&usual.notes, &usual.sound);
            let voices = layer.voices().filter(move |_| has_notes);
            let strip = Some(layer.strip).filter(|strip| strip.through == usual.strip.through);
            voices.map(|voice| voice.strip).chain(strip)
        });
        ways.filter(|strip| strip.through.rig == rig).count()
    }

    fn with_effects_there(&self, what: Sent, how: RigChange) -> Result<Self, Nothing> {
        let ready = self.ready_for(what);
        let way = ready.way_of(what).ok_or(Nothing::IsTheSame)?;
        let others = ready.ways_to(way.rig) - self.ways_going_along(what, way.rig);
        ready.with_effects_on(what, way, how, others == 1)
    }

    fn with_effects_on(
        &self,
        what: Sent,
        way: Through,
        how: RigChange,
        is_alone: bool,
    ) -> Result<Self, Nothing> {
        let used = numbered(&self.rigs, way.rig).filter(|rig| !rig.is_empty());
        let own = used.filter(|_| is_alone);
        let start = used.copied().unwrap_or_default();
        let wanted = start.changed(how);
        if wanted == start {
            // A new box that is not there found no number in the effect.
            let is_new = matches!(how, RigChange::Put { .. });
            return Err(if is_new {
                Nothing::HasNoRoom
            } else {
                Nothing::IsTheSame
            });
        }
        if wanted.is_empty() && own.is_none() {
            return Ok(self.clone().sent_through(what, Through::default()));
        }
        let song = self.without_unused_rigs();
        let free = || (1..=RIGS as u8).find(|rig| song.is_free(*rig, way.rig));
        let number = own.map(|_| way.rig).or_else(free);
        let number = number.ok_or(Nothing::HasNoRoom)?;
        let at = number - 1;
        let place = usize::from(at);
        let placed = Self {
            rigs: with_rig(song.rigs.clone(), place, &start),
            ..song.clone()
        };
        let next = placed.with_rig_changed(at, how);
        let new = next.rigs.get(place).copied().unwrap_or_default();
        let is_too_full = !fits(&next.rigs) && points(&next.rigs) >= points(&song.rigs);
        if new == start || is_too_full {
            return Err(Nothing::HasNoRoom);
        }
        let to = if new.is_empty() {
            Through::default()
        } else {
            Through { rig: number, ..way }
        };
        Ok(next.sent_through(what, to))
    }

    /// An effect that nothing goes through any more gives its place back. What is left keeps its number.
    #[must_use]
    pub fn without_unused_rigs(&self) -> Self {
        let next = |rig: u8| numbered(&self.rigs, rig).map_or(0, |own| own.next.rig);
        let used = self.ways().fold([false; RIGS + 1], |used, way| {
            follow(way.rig, next).fold(used, |mut used, rig| {
                if let Some(place) = used.get_mut(usize::from(rig)) {
                    *place = true;
                }
                used
            })
        });
        let kept = self.rigs.iter().zip(used.into_iter().skip(1));
        let rigs: Vec<_> = kept
            .map(|(rig, is_used)| if is_used { *rig } else { Rig::default() })
            .collect();
        Self {
            rigs: without_empty_ends(&rigs),
            ..self.clone()
        }
    }

    /// What the effects take that something goes through.
    #[must_use]
    pub fn points(&self) -> u16 {
        points(&self.without_unused_rigs().rigs)
    }

    /// Whether there is no effect here, and nothing waits for one. The sound that looks for a place can.
    fn is_free(&self, rig: u8, own: u8) -> bool {
        let is_empty = numbered(&self.rigs, rig).is_none_or(Rig::is_empty);
        is_empty && self.ways_to(rig) == usize::from(rig == own)
    }

    fn way_of(&self, what: Sent) -> Option<Through> {
        match what {
            Sent::Part { part } => Some(self.parts.get(usize::from(part))?.strip.through),
            Sent::Layer { layer } => Some(self.layers.get(layer)?.strip.through),
            Sent::Group { group } => Some(self.mixer.way_of_group(group)),
            Sent::Song => Some(self.mixer.through),
        }
    }

    /// Where every sound, note, layer and group goes, and the whole song.
    pub(crate) fn ways(&self) -> impl Iterator<Item = Through> {
        let strips = self.all_layers().flat_map(|layer| {
            let voices = layer.voices().map(|voice| voice.strip);
            voices.chain([layer.strip])
        });
        let strips = strips.chain(self.parts.iter().map(|part| part.strip));
        let ways = strips.map(|strip| strip.through);
        ways.chain(self.mixer.groups).chain([self.mixer.through])
    }

    /// How many sounds, notes and effects go into this one.
    fn ways_to(&self, rig: u8) -> usize {
        self.ways()
            .chain(self.rigs.iter().map(Rig::next))
            .filter(|way| way.rig == rig)
            .count()
    }

    fn would_go_in_a_circle(&self, rig: u8, how: RigChange) -> bool {
        let RigChange::GoOn { to } = how else {
            return false;
        };
        follow(to.rig, |rig| self.goes_on(rig).rig).any(|after| after - 1 == rig)
    }

    fn sent_through(mut self, what: Sent, to: Through) -> Self {
        match what {
            Sent::Part { part } => {
                if let Some(part) = self.parts.get_mut(usize::from(part)) {
                    part.strip.through = to;
                }
            }
            Sent::Layer { layer } => {
                if let Some(layer) = self.layers.get_mut(layer) {
                    layer.strip.through = to;
                }
            }
            Sent::Group { group } => self.mixer = self.mixer.with_group_through(group, to),
            Sent::Song => self.mixer.through = to,
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extra::Extra;
    use crate::ready::READY;
    use crate::sections::Arrange;

    #[test]
    fn more_than_fits_is_refused_and_less_is_not() {
        let mut song = Song::default();
        for rig in 0..RIGS as u8 {
            for _ in 0..12 {
                let how = RigChange::Add {
                    kind_of_box: BoxKind::Reverb,
                    after: None,
                };
                song = song.changed(Change::Rig { rig, how });
            }
        }
        assert!(fits(&song.rigs));
        let most = usize::from(BoxKind::Reverb.most());
        let boxes = song.rigs.iter().map(|rig| rig.patch.boxes().count());
        assert_eq!(boxes.sum::<usize>(), most);
        let none = song.changed(Change::Rig {
            rig: 0,
            how: RigChange::Ready { ready: None },
        });
        assert_eq!(none.rigs, []);
    }

    #[test]
    fn an_effect_that_follows_the_kick_keeps_which_pad_that_is() {
        let ready = |name| {
            let at = READY.iter().position(|ready| ready.name == name);
            let how = RigChange::Ready {
                ready: at.map(|at| at as u8),
            };
            Song::default().changed(Change::Rig { rig: 0, how })
        };
        assert_eq!(ready("Big hall").mixer.kick, None);
        let song = ready("Pumping room");
        assert_eq!(song.mixer.kick, Some(Song::default().kick()));
    }

    const PAD: Sent = Sent::Part { part: 1 };
    const KEYS: Sent = Sent::Part { part: 0 };

    fn put(song: Song, what: Sent, kind_of_box: BoxKind) -> Song {
        let how = RigChange::Put { kind_of_box };
        song.changed(Change::Effects { what, how })
    }

    fn effect_of(song: &Song, what: Sent) -> Option<Rig> {
        numbered(&song.rigs, song.way_of(what)?.rig).copied()
    }

    #[test]
    fn a_sound_gets_an_effect_of_its_own_and_loses_it_again() {
        let sounds = [
            PAD,
            KEYS,
            Sent::Song,
            Sent::Group {
                group: SoundGroup::Two,
            },
        ];
        let kinds = [
            BoxKind::Filter,
            BoxKind::Echo,
            BoxKind::Phaser,
            BoxKind::Level,
        ];
        let all = sounds.into_iter().zip(kinds);
        let song = all.fold(Song::default(), |song, (what, kind)| put(song, what, kind));
        assert_eq!(song.rigs.len(), 4);
        for (what, kind) in sounds.into_iter().zip(kinds) {
            let own = effect_of(&song, what).unwrap();
            let boxes: Vec<_> = own
                .patch
                .boxes()
                .map(|(_, own)| BoxKind::of(&own))
                .collect();
            assert_eq!(boxes, [kind]);
        }
        let none = sounds.into_iter().fold(song, |song, what| {
            let how = RigChange::TakeOut { id: Some(0) };
            song.changed(Change::Effects { what, how })
        });
        assert_eq!(none, Song::default());
    }

    #[test]
    fn a_change_for_one_sound_leaves_the_others_as_they_are() {
        let to = Through { rig: 1, share: 0.3 };
        let song = put(Song::default(), PAD, BoxKind::Filter);
        let song = song.changed(Change::Through { what: KEYS, to });
        let next = put(song.clone(), KEYS, BoxKind::Echo);
        assert_eq!(effect_of(&next, PAD), effect_of(&song, PAD));
        assert_eq!(effect_of(&next, KEYS).unwrap().patch.boxes().count(), 2);
        assert_eq!(next.way_of(KEYS), Some(Through { rig: 2, share: 0.3 }));
        // Now both have their own.
        assert_eq!(put(next, KEYS, BoxKind::Level).rigs.len(), 2);
    }

    #[test]
    fn a_layer_keeps_the_effect_its_notes_were_recorded_with_until_it_is_changed() {
        let song = put(Song::default(), PAD, BoxKind::Filter);
        let voice = song.parts[1];
        let note = |at| Note {
            at,
            length: 100,
            part: 1,
            note: 33,
            velocity: 0.8,
            voice,
            extra: Extra::default(),
        };
        let layer = Layer {
            notes: vec![note(0), note(480)],
            ..Layer::default()
        };
        let layers = vec![layer];
        let song = Song { layers, ..song };
        assert_eq!(song.layers[0].way().rig, 1);
        let what = Sent::Layer { layer: 0 };
        let id = Some(0);
        let how = RigChange::TakeOut { id };
        let without = song.clone().changed(Change::Effects { what, how });
        assert_eq!(without.layers[0].way(), Through::default());
        // The pad has it as before.
        assert_eq!(effect_of(&without, PAD), effect_of(&song, PAD));
        let how = RigChange::TakeOut { id: Some(7) };
        assert_eq!(song.clone().changed(Change::Effects { what, how }), song);
    }

    #[test]
    fn without_a_free_place_nothing_changes() {
        let sounds = (0..=RIGS as u8).map(|part| Sent::Part { part });
        let full = sounds.fold(Song::default(), |song, what| {
            put(song, what, BoxKind::Level)
        });
        assert_eq!(full.rigs.len(), RIGS);
        assert_eq!(full.parts[RIGS].strip.through, Through::default());
        let what = Sent::Layer { layer: 9 };
        assert_eq!(put(full.clone(), what, BoxKind::Level), full);
        let wanted = |part, how| Change::Effects {
            what: Sent::Part { part },
            how,
        };
        let more = RigChange::Put {
            kind_of_box: BoxKind::Level,
        };
        assert!(full.has_no_room_for(wanted(RIGS as u8, more)));
        assert!(!full.has_no_room_for(wanted(0, more)));
        // Nothing to take out is no want of room.
        let out = RigChange::TakeOut { id: Some(0) };
        assert!(!full.has_no_room_for(wanted(RIGS as u8, out)));
    }

    #[test]
    fn an_effect_that_nothing_goes_through_any_more_gives_its_place_back() {
        let what = Sent::Layer { layer: 0 };
        let song = (0..3 * RIGS).fold(put(Song::default(), PAD, BoxKind::Filter), |song, _| {
            let song = put(song.changed(Change::NewLayer), what, BoxKind::Reverb);
            assert_eq!(effect_of(&song, what).unwrap().patch.boxes().count(), 1);
            song.changed(Change::RemoveLayer { layer: 0 })
        });
        assert_eq!(
            song.points(),
            points(&put(Song::default(), PAD, BoxKind::Filter).rigs)
        );
        let song = put(song, KEYS, BoxKind::Echo);
        assert_eq!(song.rigs.iter().filter(|rig| !rig.is_empty()).count(), 2);
    }

    #[test]
    fn what_an_effect_goes_on_into_is_used_too() {
        let song = put(
            put(Song::default(), PAD, BoxKind::Filter),
            KEYS,
            BoxKind::Echo,
        );
        let to = Through { rig: 2, share: 1.0 };
        let how = RigChange::GoOn { to };
        let song = song
            .changed(Change::Rig { rig: 0, how })
            .changed(Change::Through {
                what: KEYS,
                to: Through::default(),
            });
        let next = put(song.clone(), Sent::Song, BoxKind::Level);
        assert_eq!(next.rigs[..2], song.rigs[..2]);
    }

    #[test]
    fn what_comes_up_after_an_effect_of_a_layer_is_taken_out_is_nothing() {
        let what = Sent::Layer { layer: 0 };
        let song = put(Song::default(), KEYS, BoxKind::Filter);
        let note = Note {
            at: 0,
            length: 96,
            part: 0,
            note: 60,
            velocity: 1.0,
            voice: song.parts[0],
            extra: Extra::default(),
        };
        let mut song = put(song.changed(Change::NewLayer), what, BoxKind::Echo);
        song.layers[0].notes.push(note);
        let how = RigChange::TakeOut { id: Some(0) };
        let song = song.changed(Change::Effects { what, how });
        assert_eq!(song.layers[0].way(), Through::default());
        assert!(!song.layers[0].has_different_effects());
    }

    #[test]
    fn a_layer_shares_no_effect_with_itself_in_a_part_that_goes_along() {
        let what = Sent::Layer { layer: 0 };
        let changed = |song: Song, change| song.clone().changed(change).followed_from(&song);
        let arranged = |song, how| changed(song, Change::Arrange { how });
        let song = Song::default().changed(Change::NewLayer);
        let song = arranged(song, Arrange::Again { section: 0 });
        let song = arranged(song, Arrange::Here { place: 1 });
        let song = arranged(song, Arrange::Open { section: 0 });
        assert!(song.has_only_here());
        let put = |kind_of_box| Change::Effects {
            what,
            how: RigChange::Put { kind_of_box },
        };
        let song = changed(song, put(BoxKind::Filter));
        let song = changed(song, put(BoxKind::Echo));
        assert_eq!(song.rigs.len(), 1);
        let ways: Vec<_> = song.all_layers().map(|layer| layer.way().rig).collect();
        assert_eq!(ways, [1, 1]);
        // Another place there is no reason to lose the effect.
        let mut moved = song.clone();
        moved.after[0].layers[0].strip.place = 0.1;
        let moved = changed(moved, put(BoxKind::Level));
        let ways: Vec<_> = moved.all_layers().map(|layer| layer.way().rig).collect();
        assert_eq!((ways, moved.rigs.len()), (vec![1, 1], 1));
        // Changed there only, it is another layer's effect, and the usual one gets its own.
        let here = arranged(song, Arrange::Open { section: 1 });
        let here = changed(here, put(BoxKind::Level));
        let ways: Vec<_> = here.all_layers().map(|layer| layer.way().rig).collect();
        assert_eq!(ways, [1, 2]);
        let count = |rig: usize| here.rigs[rig].patch.boxes().count();
        assert_eq!([0, 1].map(count), [2, 3]);
    }

    #[test]
    fn a_shared_effect_can_be_taken_out_when_no_place_is_free() {
        let to = Through { rig: 1, share: 1.0 };
        let sounds = (0..RIGS as u8).map(|part| Sent::Part { part });
        let full = sounds.fold(Song::default(), |song, what| {
            put(song, what, BoxKind::Level)
        });
        let what = Sent::Song;
        let song = full.changed(Change::Through { what, to });
        let how = RigChange::TakeOut { id: Some(0) };
        let next = song.clone().changed(Change::Effects { what, how });
        assert_eq!(next.way_of(what), Some(Through::default()));
        assert_eq!(next.rigs, song.rigs);
    }

    #[test]
    fn a_layer_that_waits_for_its_first_note_has_the_effect_of_its_sound() {
        let what = Sent::Layer { layer: 0 };
        let song = put(Song::default(), KEYS, BoxKind::Filter);
        let voice = song.parts[0];
        let song = song.changed(Change::NewSound { voice });
        assert_eq!(song.layers[0].way().rig, 1);
        assert!(!song.has_no_rigs());
        // The keys get one of their own, and the layer stays as it is.
        let other = put(song.clone(), KEYS, BoxKind::Echo);
        let of_layer = other.layers[0].way();
        assert_eq!(numbered(&other.rigs, of_layer.rig), song.rigs.first());
        let how = RigChange::TakeOut { id: Some(0) };
        let without = song.clone().changed(Change::Effects { what, how });
        assert_eq!(without.layers[0].way(), Through::default());
        assert_eq!(effect_of(&without, KEYS), effect_of(&song, KEYS));
    }
}
