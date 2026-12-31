//! A robot voice that says the next word of the chosen list every time, and not the same one again.
//!
//! It turns the knob for the word, as a hand would, right before the note. So a recording has the word of every
//! note, and the screen shows it.

use crate::sounds::sound_at;
use crate::synth::{Event, Part};
use deck_song::PARTS;

const LIST_KNOB: u8 = 0;
const WORD_KNOB: u8 = 2;

fn word_of(part: &Part) -> Option<f32> {
    part.knobs.get(usize::from(WORD_KNOB)).copied()
}

/// Where the knob for the word is for the one after this.
fn after(part: &Part) -> Option<f32> {
    let words = sound_at(part.sound)?.dials().next()?.words(part.knobs[0]);
    let count = words.len();
    let now = word_of(part)? * count as f32;
    let next = (now as usize).min(count.checked_sub(1)?) + 1;
    // The middle of the word, so that it is far from its neighbours.
    Some(((next % count) as f32 + 0.5) / count as f32)
}

fn turned(part: usize, value: f32) -> Event {
    Event::Knob {
        part: part as u8,
        knob: WORD_KNOB,
        value,
    }
}

/// The part for which a hand chose another sound, list or word.
pub fn chooses_word(event: Event) -> Option<u8> {
    match event {
        Event::Sound { part, .. }
        | Event::Ready { part, .. }
        | Event::Part { part, .. }
        | Event::Knob {
            part,
            knob: LIST_KNOB | WORD_KNOB,
            ..
        } => Some(part),
        _ => None,
    }
}

/// A knob that is turned to the next word, and the same knob where a hand left it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Turn {
    pub event: Event,
    pub chosen: Event,
}

#[derive(Debug, Default)]
pub(crate) struct Words {
    is_on: bool,
    /// The part that is only tried now. It says the word that is chosen.
    tried: Option<u8>,
    /// Where the knob was that a hand chose, for every part that said this word already.
    chosen: [Option<f32>; PARTS],
}

impl Words {
    pub fn turn(&mut self, on: bool) {
        self.is_on = on;
    }

    pub fn ignore(&mut self, tried: Option<u8>) {
        self.tried = tried;
    }

    /// What has to be turned before this part is played. The first time it says the word that is chosen.
    pub fn before(&mut self, part: u8, played: Option<&Part>) -> Option<Turn> {
        let played = played.filter(|_| self.is_on && self.tried != Some(part))?;
        let next = after(played)?;
        let chosen = self.chosen.get_mut(usize::from(part))?;
        if let Some(chosen) = *chosen {
            let turned = |value| turned(usize::from(part), value);
            return Some(Turn {
                event: turned(next),
                chosen: turned(chosen),
            });
        }
        *chosen = word_of(played);
        None
    }

    /// A hand chose another sound, list or word.
    pub fn follow(&mut self, event: Event) {
        let part = chooses_word(event).map(usize::from);
        if let Some(chosen) = part.and_then(|part| self.chosen.get_mut(part)) {
            *chosen = None;
        }
    }

    pub fn forget(&mut self) {
        self.chosen = [None; PARTS];
    }

    /// Goes back to the words that were chosen.
    pub fn back(&mut self, tell: impl FnMut(Event)) {
        let chosen = std::mem::take(&mut self.chosen);
        let moved = (0..).zip(chosen);
        moved
            .filter_map(|(part, value)| value.map(|value| turned(part, value)))
            .for_each(tell);
    }
}
