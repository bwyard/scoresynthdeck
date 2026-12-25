use crate::synth::KNOBS;

/// A sound somebody can pick, made by one of the 24 Plaits engines.
#[derive(Clone, Copy, Debug)]
pub struct Sound {
    pub name: &'static str,
    /// What each knob does. The last one is always how long the sound rings.
    pub labels: [&'static str; KNOBS],
    pub knobs: [f32; KNOBS],
    pub(crate) engine: usize,
    /// These fade by themselves. The others last as long as the key is held.
    pub(crate) fades: bool,
}

const fn held(
    engine: usize,
    name: &'static str,
    [a, b, c]: [&'static str; 3],
    knobs: [f32; KNOBS],
) -> Sound {
    Sound {
        name,
        labels: [a, b, c, "Ring"],
        knobs,
        engine,
        fades: false,
    }
}

const fn fading(
    engine: usize,
    name: &'static str,
    labels: [&'static str; 3],
    knobs: [f32; KNOBS],
) -> Sound {
    Sound {
        fades: true,
        ..held(engine, name, labels, knobs)
    }
}

const FM: [&str; 3] = ["Preset", "Bright", "Length"];

pub const SOUNDS: [Sound; 24] = [
    fading(2, "FM one", FM, [0.0, 0.5, 0.5, 0.5]),
    fading(3, "FM two", FM, [0.0, 0.5, 0.5, 0.5]),
    fading(4, "FM three", FM, [0.0, 0.5, 0.5, 0.5]),
    held(
        10,
        "Simple FM",
        ["Ratio", "Bright", "Feedback"],
        [0.5, 0.4, 0.5, 0.5],
    ),
    held(
        0,
        "Classic synth",
        ["Resonance", "Filter", "Wave"],
        [0.3, 0.6, 0.3, 0.5],
    ),
    held(
        8,
        "Two waves",
        ["Detune", "Shape", "Saw"],
        [0.3, 0.5, 0.7, 0.5],
    ),
    held(
        16,
        "Swarm",
        ["Spread", "Density", "Length"],
        [0.4, 0.5, 0.9, 0.6],
    ),
    held(
        6,
        "Strings",
        ["Chord", "Filter", "Wave"],
        [0.0, 0.6, 0.4, 0.7],
    ),
    held(
        14,
        "Chords",
        ["Chord", "Inversion", "Wave"],
        [0.4, 0.4, 0.4, 0.6],
    ),
    held(
        12,
        "Organ",
        ["Bumps", "Peak", "Width"],
        [0.3, 0.3, 0.4, 0.4],
    ),
    held(
        13,
        "Wavetable",
        ["Bank", "Row", "Column"],
        [0.2, 0.4, 0.4, 0.5],
    ),
    held(
        5,
        "Terrain",
        ["Land", "Radius", "Offset"],
        [0.3, 0.4, 0.5, 0.5],
    ),
    held(1, "Phase", ["Bend", "Depth", "Shape"], [0.4, 0.4, 0.5, 0.5]),
    held(
        9,
        "Folded wave",
        ["Shape", "Fold", "Lean"],
        [0.4, 0.4, 0.5, 0.5],
    ),
    held(
        7,
        "Game chip",
        ["Chord", "Arpeggio", "Wave"],
        [0.3, 0.4, 0.5, 0.4],
    ),
    held(
        15,
        "Robot voice",
        ["Kind", "Species", "Vowel"],
        [0.2, 0.5, 0.3, 0.4],
    ),
    held(11, "Grains", ["Gap", "Tone", "Shape"], [0.4, 0.4, 0.5, 0.5]),
    held(
        17,
        "Wind",
        ["Filter", "Speed", "Sharp"],
        [0.5, 0.8, 0.7, 0.5],
    ),
    held(
        18,
        "Rain",
        ["Random", "Density", "Ring"],
        [0.6, 0.6, 0.6, 0.6],
    ),
    fading(
        19,
        "Plucked string",
        ["Stiff", "Bright", "Sustain"],
        [0.3, 0.5, 0.6, 0.6],
    ),
    fading(
        20,
        "Bells",
        ["Material", "Bright", "Sustain"],
        [0.5, 0.5, 0.6, 0.6],
    ),
    fading(
        21,
        "Kick",
        ["Punch", "Bright", "Length"],
        [0.4, 0.5, 0.5, 0.5],
    ),
    fading(
        22,
        "Snare",
        ["Rattle", "Tone", "Length"],
        [0.5, 0.5, 0.4, 0.5],
    ),
    fading(
        23,
        "Hi-hat",
        ["Metal", "Bright", "Length"],
        [0.4, 0.6, 0.3, 0.4],
    ),
];
