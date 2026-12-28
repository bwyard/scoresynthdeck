//! What every dial of a sound does, in plain words.

use crate::fm::{PRESETS, STRETCH};
use mi_plaits_dsp::resources::sysex::{SYX_BANK_0, SYX_BANK_1, SYX_BANK_2};

/// One thing a dial can pick.
#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    pub name: String,
    /// Where on the dial it begins.
    pub from: f32,
    /// What the third dial picks from while this is chosen, if that is a list.
    pub words: &'static [&'static str],
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum List {
    Chords,
    /// The 32 sounds of one bank of the six-operator FM.
    Presets(usize),
    Speech,
    Words(&'static [&'static str]),
}

#[derive(Clone, Copy, Debug)]
pub struct Dial {
    pub name: &'static str,
    /// What the lowest and the highest place do.
    pub ends: [&'static str; 2],
    list: Option<List>,
}

const PRESET_BYTES: usize = 128;
const PRESET_NAME: usize = 118;
const CHORDS: [&str; 11] = [
    "Octaves", "Fifth", "Sus 4", "Minor", "Minor 7", "Minor 9", "Minor 11", "6/9", "Major 9",
    "Major 7", "Major",
];
/// The first is sung, the rest is spoken.
const SPEECH: [(&str, &[&str]); 6] = [
    ("Vowels", &[]),
    (
        "Colors",
        &[
            "red", "orange", "yellow", "green", "blue", "indigo", "violet",
        ],
    ),
    (
        "Numbers",
        &[
            "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
        ],
    ),
    (
        "Letters",
        &[
            "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p", "q",
            "r", "s", "t", "u", "v", "w", "x", "y", "z",
        ],
    ),
    (
        "Radio code",
        &[
            "alpha", "bravo", "charlie", "delta", "echo", "foxtrot", "golf", "hotel", "india",
            "juliet", "kilo", "lima", "mike", "november", "oscar", "papa", "quebec", "romeo",
            "sierra", "tango", "uniform", "victor", "whiskey", "xray", "yankee", "zulu",
        ],
    ),
    (
        "Synth words",
        &[
            "analog",
            "circuit",
            "clock",
            "control",
            "digital",
            "electronic",
            "filter",
            "frequency",
            "generator",
            "instrument",
            "knob",
            "machine",
            "modular",
            "modulator",
            "operator",
            "oscillator",
            "patch",
            "sequencer",
            "synthesizer",
            "vca",
            "voltage",
            "waveform",
        ],
    ),
];

pub(crate) const fn between(name: &'static str, low: &'static str, high: &'static str) -> Dial {
    Dial {
        name,
        ends: [low, high],
        list: None,
    }
}

pub(crate) const fn picks(name: &'static str, list: List) -> Dial {
    Dial {
        name,
        ends: ["", ""],
        list: Some(list),
    }
}

fn even(names: impl ExactSizeIterator<Item = String>) -> Vec<Choice> {
    let count = names.len() as f32 * STRETCH;
    names
        .enumerate()
        .map(|(at, name)| Choice {
            name,
            from: at as f32 / count,
            words: &[],
        })
        .collect()
}

fn preset_name(bank: &[u8], preset: usize) -> String {
    let bytes = bank
        .chunks(PRESET_BYTES)
        .nth(preset)
        .and_then(|preset| preset.get(PRESET_NAME..))
        .unwrap_or_default();
    String::from_utf8_lossy(bytes)
        .replace(['*', '\''], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn presets(bank: usize) -> Vec<Choice> {
    let banks = [&SYX_BANK_0, &SYX_BANK_1, &SYX_BANK_2];
    banks.get(bank).map_or_else(Vec::new, |bank| {
        even((0..PRESETS).map(|preset| preset_name(bank.as_slice(), preset)))
    })
}

/// Plaits blends three ways to sing in the first third, and picks the words from there on.
fn speech_from(list: u8) -> f32 {
    const PER_LIST: f32 = 0.275 * 6.0;
    if list == 0 {
        0.0
    } else {
        (2.0 + f32::from(list) / PER_LIST) / 6.0
    }
}

fn speech() -> Vec<Choice> {
    (0_u8..)
        .zip(SPEECH)
        .map(|(at, (name, words))| Choice {
            name: name.to_owned(),
            from: speech_from(at),
            words,
        })
        .collect()
}

impl Dial {
    pub(crate) fn is_list(&self) -> bool {
        self.list.is_some()
    }

    /// The words of the list that it picks here, if that has any.
    pub(crate) fn words(&self, value: f32) -> &'static [&'static str] {
        if !matches!(self.list, Some(List::Speech)) {
            return &[];
        }
        let lists = (0_u8..).zip(SPEECH);
        let begun = lists.take_while(|(at, _)| speech_from(*at) <= value);
        begun.last().map_or(&[], |(_, (_, words))| words)
    }

    /// What it picks from. Empty when it turns smoothly between its ends.
    pub fn choices(&self) -> Vec<Choice> {
        match self.list {
            None => Vec::new(),
            Some(List::Chords) => even(CHORDS.iter().map(|name| (*name).to_owned())),
            Some(List::Presets(bank)) => presets(bank),
            Some(List::Speech) => speech(),
            Some(List::Words(words)) => even(words.iter().map(|word| (*word).to_owned())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choices_go_up_from_the_start_and_stay_on_the_dial() {
        for list in [
            List::Chords,
            List::Presets(0),
            List::Presets(2),
            List::Speech,
        ] {
            let choices = picks("", list).choices();
            assert_eq!(choices[0].from, 0.0);
            assert!(choices.windows(2).all(|two| two[0].from < two[1].from));
            assert!(
                choices
                    .iter()
                    .all(|one| one.from < 1.0 && !one.name.is_empty())
            );
        }
        assert_eq!(between("", "low", "high").choices(), []);
    }

    #[test]
    fn presets_have_the_names_from_their_bank() {
        let names = |bank| {
            picks("", List::Presets(bank))
                .choices()
                .into_iter()
                .map(|one| one.name)
        };
        assert_eq!(names(0).next().as_deref(), Some("SOLID BASS"));
        assert_eq!(names(1).nth(9).as_deref(), Some("GRD PIANO1"));
        assert_eq!(names(2).nth(1).as_deref(), Some("Hammond 1"));
        assert_eq!(names(3).count(), 0);
    }
}
