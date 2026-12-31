//! Changes of what a step or a note has beyond its note: how often it plays, and with whose sound.

use crate::notes::NoteChange;
use crate::sections::Round;
use crate::song::{Note, Song};
use crate::synth::Part;
use deck_song::{Extra, KEYS, NOTES, Special};

impl Note {
    /// As if this part had played it. A pad plays its own note, and what was a tune on a pad stays one.
    fn with_sound_of(self, part: u8, voice: Part) -> Self {
        let [now, pad] = [self.note, voice.note].map(i16::from);
        let first = now - i16::from(self.extra.moved);
        let is_tune = self.part != KEYS && self.extra.moved == 0 && self.note != self.voice.note;
        let to = match part {
            _ if part == self.part => now,
            KEYS => first,
            _ if is_tune => now,
            _ => pad,
        };
        let to = to.clamp(0, i16::from(NOTES) - 1);
        let moved = if part == KEYS { 0 } else { to - first };
        Self {
            part,
            voice,
            note: u8::try_from(to).unwrap_or(self.note),
            extra: Extra {
                moved: i8::try_from(moved).unwrap_or_default(),
                ..self.extra
            },
            ..self
        }
    }
}

impl Song {
    /// Whether any note does not always play.
    pub fn has_extras(&self) -> bool {
        let mut notes = self.all_layers().flat_map(|layer| &layer.notes);
        self.rounds().any(Round::has_special) || notes.any(|note| note.extra != Extra::default())
    }

    /// With this for a step of the beat that has a note. Without one there is nothing to keep.
    #[must_use]
    pub(crate) fn with_special(mut self, part: u8, at: i64, extra: Extra) -> Self {
        let is_there = self.beat_at(part, at).is_some();
        self.special.retain(|it| (it.part, it.at) != (part, at));
        // A step has the sound of its pad, so nothing moved it.
        let extra = Extra { moved: 0, ..extra };
        let new = Special { part, at, extra };
        self.special
            .extend(Some(new).filter(|it| is_there && it.is_sound()));
        self.special = Special::in_order(self.special);
        self
    }

    fn with_changed(mut self, layer: usize, index: usize, change: impl Fn(Note) -> Note) -> Self {
        let layer = self.layers.get_mut(layer);
        if let Some(note) = layer.and_then(|layer| layer.notes.get_mut(index)) {
            *note = change(*note);
        }
        self
    }

    /// With the sound of this part for a note, which is heard from where that part plays.
    fn with_sound(mut self, layer: usize, index: usize, part: u8) -> Self {
        let voice = self.parts.get(usize::from(part)).copied();
        let speakers = self.mix.played(part).speakers;
        let place = self.layers.get_mut(layer);
        let place = place.filter(|layer| layer.notes.get(index).is_some());
        if let Some((place, voice)) = place.zip(voice) {
            let (mut placed, voice) = std::mem::take(place).placed_for(voice, speakers);
            if let Some(note) = placed.notes.get_mut(index) {
                *note = note.with_sound_of(part, voice);
            }
            *place = placed;
        }
        self
    }

    /// The song after something beyond the note itself was changed.
    #[must_use]
    pub(crate) fn with_extra(self, change: NoteChange) -> Self {
        match change {
            NoteChange::Chance {
                layer,
                index,
                chance,
            } => self.with_changed(layer, index, |note| Note {
                extra: note.extra.with_chance(chance),
                ..note
            }),
            NoteChange::HitChance { part, at, chance } => {
                self.with_special(part, at, Extra::default().with_chance(chance))
            }
            NoteChange::Sound { layer, index, part } => self.with_sound(layer, index, part),
            _ => self,
        }
    }
}
