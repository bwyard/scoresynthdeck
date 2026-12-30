//! The names of what the engines of Plaits pick from.

use crate::fm::PRESETS;
use deck_sounds::Choice;

/// What the sounds of a bank of the FM are called here. A ready-made sound has the same name. The names inside the
/// banks are short for something, in capitals.
pub(crate) type Bank = [&'static str; PRESETS];

pub(crate) const FM_BASSES: Bank = [
    "Solid bass",
    "Low bass",
    "Tape lead",
    "Squelchy bass",
    "Deep bass",
    "Plain bass",
    "Finger bass",
    "Electric bass",
    "Short bass",
    "Ringing synth",
    "Synth bass",
    "Tapping synth",
    "Second old synth",
    "Old synth",
    "Third old synth",
    "Fourth old synth",
    "Fat synth",
    "Odd synth",
    "Spiral",
    "Trotting",
    "Humming",
    "Ring ding",
    "Parrot",
    "Wine glass",
    "Sleepy",
    "Old computer",
    "First wavy synth",
    "Second wavy synth",
    "Second old computer",
    "Talking synth",
    "Sequence",
    "Bounce",
];

pub(crate) const FM_KEYS: Bank = [
    "Electric piano",
    "Bright electric piano",
    "Glassy electric piano",
    "Stage electric piano",
    "Old electric piano",
    "Clavinet piano",
    "Synth clavinet",
    "Funky clavinet",
    "Soft piano",
    "Grand piano",
    "Concert piano",
    "Acoustic guitar",
    "Sitar",
    "Koto",
    "Harpsichord",
    "Soft clavinet",
    "Xylophone",
    "Marimba",
    "Vibraphone",
    "Glockenspiel",
    "Big bell",
    "Handbells",
    "Tubular bells",
    "Gong",
    "Kettle drum",
    "Tom",
    "Big drum",
    "Wood block",
    "Latin drum",
    "Cymbal",
    "Synth drum",
    "Bass and snare drum",
];

pub(crate) const FM_PADS: Bank = [
    "Click",
    "Jazz organ",
    "Electric organ",
    "Sixties organ",
    "Glimmer",
    "Church organ",
    "Small church organ",
    "Big church organ",
    "Old pad",
    "Soundtrack",
    "Ice",
    "Plain pad",
    "Second old pad",
    "Soft touch",
    "Planets",
    "Clouds",
    "Way in",
    "Many voices",
    "Texture",
    "Floating",
    "Airy",
    "Metal pad",
    "Old film",
    "Dark strings",
    "String section",
    "Soft strings",
    "Bright strings",
    "Big strings",
    "Orchestra",
    "Brass",
    "Bright brass",
    "Trumpet",
];

pub(crate) const CHORDS: [&str; 11] = [
    "Octaves", "Fifth", "Sus 4", "Minor", "Minor 7", "Minor 9", "Minor 11", "6/9", "Major 9",
    "Major 7", "Major",
];

/// Plaits blends three ways to sing in the first third, and picks the words from there on.
const fn speech(at: u8, name: &'static str, words: &'static [&'static str]) -> Choice {
    const PER_LIST: f32 = 0.275 * 6.0;
    let from = if at == 0 {
        0.0
    } else {
        (2.0 + at as f32 / PER_LIST) / 6.0
    };
    Choice { name, from, words }
}

/// The first is sung, the rest is spoken.
pub(crate) const SPEECH: &[Choice] = &[
    speech(0, "Vowels", &[]),
    speech(
        1,
        "Colors",
        &[
            "red", "orange", "yellow", "green", "blue", "indigo", "violet",
        ],
    ),
    speech(
        2,
        "Numbers",
        &[
            "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
        ],
    ),
    speech(
        3,
        "Letters",
        &[
            "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p", "q",
            "r", "s", "t", "u", "v", "w", "x", "y", "z",
        ],
    ),
    speech(
        4,
        "Radio code",
        &[
            "alpha", "bravo", "charlie", "delta", "echo", "foxtrot", "golf", "hotel", "india",
            "juliet", "kilo", "lima", "mike", "november", "oscar", "papa", "quebec", "romeo",
            "sierra", "tango", "uniform", "victor", "whiskey", "xray", "yankee", "zulu",
        ],
    ),
    speech(
        5,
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn the_sounds_of_a_bank_have_names_of_their_own() {
        for bank in [FM_BASSES, FM_KEYS, FM_PADS] {
            let different: BTreeSet<_> = bank.into_iter().filter(|name| !name.is_empty()).collect();
            assert_eq!(different.len(), PRESETS);
        }
    }

    #[test]
    fn what_the_robot_says_goes_up_from_the_start_and_stays_on_the_knob() {
        let begins = || SPEECH.iter().map(|one| one.from);
        assert_eq!(begins().next(), Some(0.0));
        assert!(begins().is_sorted_by(|one, next| one < next));
        assert!(begins().all(|from| from < 1.0));
    }
}
