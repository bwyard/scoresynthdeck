use crate::dials::{Dial, List, between, picks};
use crate::synth::KNOBS;

/// A sound somebody can pick, made by one of the 24 Plaits engines.
#[derive(Clone, Copy, Debug)]
pub struct Sound {
    pub name: &'static str,
    /// What the first three knobs do.
    dials: [Dial; 3],
    pub knobs: [f32; KNOBS],
    pub(crate) engine: usize,
    /// These fade by themselves. The others last as long as the key is held.
    pub(crate) fades: bool,
}

/// The last knob. It does nothing for a sound that fades by itself, or for the game chip.
const FADE: Dial = between("Fades out", "Quickly", "Slowly");
pub(crate) const GAME_CHIP: usize = 7;

impl Sound {
    /// What every knob does, from the first. A sound can have fewer than there are knobs.
    pub fn dials(&self) -> impl Iterator<Item = Dial> {
        let fade = (!self.fades && self.engine != GAME_CHIP).then_some(FADE);
        self.dials.into_iter().chain(fade)
    }
}

const fn held(engine: usize, name: &'static str, dials: [Dial; 3], knobs: [f32; KNOBS]) -> Sound {
    Sound {
        name,
        dials,
        knobs,
        engine,
        fades: false,
    }
}

const fn fading(engine: usize, name: &'static str, dials: [Dial; 3], knobs: [f32; KNOBS]) -> Sound {
    Sound {
        fades: true,
        ..held(engine, name, dials, knobs)
    }
}

const BRIGHTNESS: Dial = between("Brightness", "Dark", "Bright");
const LENGTH: Dial = between("Length", "Short", "Long");
const CHORD: Dial = picks("Chord", List::Chords);
const WAVE: Dial = between("Wave", "A", "B");
const OVERTONES: Dial = between("Overtones", "Low", "High");
const LEAN: Dial = between("Lean", "Even", "Slanted");

const fn fm(bank: usize) -> [Dial; 3] {
    [picks("Sound", List::Presets(bank)), BRIGHTNESS, LENGTH]
}

pub const SOUNDS: [Sound; 24] = [
    fading(2, "FM basses", fm(0), [0.0, 0.5, 0.5, 0.5]),
    fading(3, "FM keys", fm(1), [0.0, 0.5, 0.5, 0.5]),
    fading(4, "FM pads", fm(2), [0.0, 0.5, 0.5, 0.5]),
    held(
        10,
        "Simple FM",
        [OVERTONES, BRIGHTNESS, between("Grit", "Wild", "Rough")],
        [0.5, 0.4, 0.5, 0.5],
    ),
    held(
        0,
        "Classic synth",
        [between("Filter", "Gentle", "Harsh"), BRIGHTNESS, WAVE],
        [0.3, 0.6, 0.3, 0.5],
    ),
    held(
        8,
        "Two waves",
        [
            between("Tuning", "Together", "Apart"),
            between("Buzz", "Soft", "Sharp"),
            WAVE,
        ],
        [0.3, 0.5, 0.7, 0.5],
    ),
    held(
        16,
        "Swarm",
        [
            between("Tuning", "Together", "Apart"),
            between("Voices", "Few", "Many"),
            between("Pieces", "Short", "Long"),
        ],
        [0.4, 0.5, 0.9, 0.6],
    ),
    held(
        6,
        "Strings",
        [CHORD, BRIGHTNESS, WAVE],
        [0.0, 0.6, 0.4, 0.7],
    ),
    held(
        14,
        "Chords",
        [CHORD, between("Height", "Low", "High"), WAVE],
        [0.4, 0.4, 0.4, 0.6],
    ),
    held(
        12,
        "Organ",
        [
            between("Peaks", "One", "Many"),
            BRIGHTNESS,
            between("Focus", "Wide", "Narrow"),
        ],
        [0.3, 0.3, 0.4, 0.4],
    ),
    held(
        13,
        "Wavetable",
        [between("Group", "A", "B"), BRIGHTNESS, WAVE],
        [0.2, 0.4, 0.4, 0.5],
    ),
    held(
        5,
        "Terrain",
        [
            between("Landscape", "A", "B"),
            between("Size", "Small", "Large"),
            between("Place", "A", "B"),
        ],
        [0.3, 0.4, 0.5, 0.5],
    ),
    held(
        1,
        "Phase",
        [OVERTONES, between("Amount", "Little", "Lots"), LEAN],
        [0.4, 0.4, 0.5, 0.5],
    ),
    held(
        9,
        "Folded wave",
        [WAVE, between("Folds", "Few", "Many"), LEAN],
        [0.4, 0.4, 0.5, 0.5],
    ),
    held(
        GAME_CHIP,
        "Game chip",
        [
            CHORD,
            between("Next note", "Upward", "Random"),
            between("Buzz", "Soft", "Sharp"),
        ],
        [0.3, 0.4, 0.5, 0.4],
    ),
    held(
        15,
        "Robot voice",
        [
            picks("Says", List::Speech),
            between("Voice", "Deep", "Squeaky"),
            between("Vowel", "First", "Last"),
        ],
        [0.2, 0.5, 0.3, 0.4],
    ),
    held(
        11,
        "Grains",
        [
            between("Second tone", "Low", "High"),
            between("Tone", "Low", "High"),
            WAVE,
        ],
        [0.4, 0.4, 0.5, 0.5],
    ),
    held(
        17,
        "Wind",
        [
            between("Kind", "Rumble", "Hiss"),
            between("Speed", "Slow", "Fast"),
            between("Whistle", "Little", "Lots"),
        ],
        [0.5, 0.8, 0.7, 0.5],
    ),
    held(
        18,
        "Rain",
        [
            between("Scatter", "Little", "Lots"),
            between("Drops", "Few", "Many"),
            between("Space", "Echoing", "Ringing"),
        ],
        [0.6, 0.6, 0.6, 0.6],
    ),
    fading(
        19,
        "Plucked string",
        [between("String", "Soft", "Stiff"), BRIGHTNESS, LENGTH],
        [0.3, 0.5, 0.6, 0.6],
    ),
    fading(
        20,
        "Bells",
        [between("Metal", "Pure", "Clanging"), BRIGHTNESS, LENGTH],
        [0.5, 0.5, 0.6, 0.6],
    ),
    fading(
        21,
        "Kick",
        [between("Punch", "Soft", "Hard"), BRIGHTNESS, LENGTH],
        [0.4, 0.5, 0.5, 0.5],
    ),
    fading(
        22,
        "Snare",
        [
            between("Rattle", "Little", "Lots"),
            between("Tone", "Low", "High"),
            LENGTH,
        ],
        [0.5, 0.5, 0.4, 0.5],
    ),
    fading(
        23,
        "Hi-hat",
        [between("Kind", "Metal", "Noise"), BRIGHTNESS, LENGTH],
        [0.4, 0.6, 0.3, 0.4],
    ),
];
