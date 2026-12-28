//! The sounds that Score makes: what they are called, what their knobs do, and which instrument plays them.

use crate::dials::{Dial, List, between, picks};
use crate::family::Engine;
use crate::score::{Knob, Live, PLACES, Recipe, Turns};
use crate::sounds::{BRIGHTNESS, LENGTH, Sound};
use crate::synth::KNOBS;
use score_voices::Setting;

pub(crate) const fn live(dial: Dial, what: Live, low: f32, high: f32) -> Knob {
    Knob {
        dial,
        turns: Turns::Live(what, low, high),
        places: PLACES,
    }
}

pub(crate) const fn sets(dial: Dial, setting: &'static str, low: f32, high: f32) -> Knob {
    Knob {
        dial,
        turns: Turns::Setting(setting, low, high),
        places: PLACES,
    }
}

/// `words` are what the screen says for each of the `choices` of Score.
const fn one_of(
    name: &'static str,
    words: &'static [&'static str],
    choices: &'static [&'static str],
) -> Knob {
    Knob {
        dial: picks(name, List::Words(words)),
        turns: Turns::Pick("sound", choices),
        places: PLACES,
    }
}

pub(crate) const fn length(setting: &'static str, short: f32, long: f32) -> Knob {
    sets(LENGTH, setting, short, long)
}

pub(crate) const fn held(
    name: &'static str,
    about: &'static str,
    recipe: &'static Recipe,
    knobs: [f32; KNOBS],
) -> Sound {
    Sound {
        name,
        about,
        knobs,
        engine: Engine::Score(recipe),
        fades: false,
    }
}

pub(crate) const fn drum(
    name: &'static str,
    about: &'static str,
    recipe: &'static Recipe,
    knobs: [f32; KNOBS],
) -> Sound {
    Sound {
        fades: true,
        ..held(name, about, recipe, knobs)
    }
}

pub(crate) const SPREAD: Knob = live(
    between("Spread", "Together", "Apart"),
    Live::Detune,
    0.0,
    2.5,
);
pub(crate) const GRIT: Dial = between("Grit", "Clean", "Rough");
/// How much brighter a hard key is than a soft one.
pub(crate) const TOUCH: Dial = between("Touch", "Even", "Lively");
pub(crate) const DROP: Dial = between("Drop", "None", "Deep");

pub(crate) const BY_SCORE: [Sound; 25] = [
    held(
        "Supersaw",
        "Seven buzzing waves next to each other, wide and bright, for big melodies and chords.",
        &Recipe {
            instrument: "supersaw",
            settings: &[("filter.Q", Setting::Number(5.0))],
            knobs: &[
                SPREAD,
                live(BRIGHTNESS, Live::Filter, -7.0, 0.4),
                live(between("Edge", "Round", "Sharp"), Live::Resonance, 0.0, 3.0),
            ],
            level: 2.3,
        },
        [0.4, 0.85, 0.2, 0.4],
    ),
    held(
        "Growling bass",
        "Two waves that slowly rub against each other. Play it low.",
        &Recipe {
            instrument: "reese",
            settings: &[],
            knobs: &[
                SPREAD,
                live(BRIGHTNESS, Live::Filter, -3.5, 3.0),
                sets(between("Low end", "Thin", "Heavy"), "sub", 0.0, 1.0),
            ],
            level: 1.7,
        },
        [0.4, 0.54, 0.4, 0.3],
    ),
    held(
        "Booming bass",
        "A kick drum that rings on as a long, deep bass note.",
        &Recipe {
            instrument: "bass808",
            settings: &[],
            knobs: &[
                live(GRIT, Live::Drive, 0.0, 4.0),
                length("envelope.decay", 0.4, 10.0),
                sets(DROP, "pitchFrom", 0.0, 48.0),
            ],
            level: 1.2,
        },
        [0.25, 0.78, 0.5, 0.3],
    ),
    held(
        "Donk",
        "A hollow knock with a note, like hitting a pipe. Good for bouncing basses.",
        &Recipe {
            instrument: "donk",
            settings: &[],
            knobs: &[
                live(BRIGHTNESS, Live::Bending, 0.0, 2.0),
                length("envelope.decay", 0.15, 2.0),
                sets(DROP, "pitchFrom", 0.0, 24.0),
            ],
            level: 3.2,
        },
        [0.5, 0.5, 0.5, 0.2],
    ),
    held(
        "Hoover",
        "A thick, buzzing sound that swoops down to its note, like a vacuum cleaner at a party.",
        &Recipe {
            instrument: "hoover",
            settings: &[],
            knobs: &[
                SPREAD,
                live(BRIGHTNESS, Live::Filter, -6.0, 1.3),
                sets(between("Swoop", "None", "Wide"), "pitchFrom", 0.0, 24.0),
            ],
            level: 2.0,
        },
        [0.4, 0.82, 0.3, 0.4],
    ),
    held(
        "Screaming lead",
        "A sharp, tearing lead that howls at the start of every note.",
        &Recipe {
            instrument: "synclead",
            settings: &[],
            knobs: &[
                sets(between("Scream", "Little", "Lots"), "sync", 1.0, 16.0),
                live(BRIGHTNESS, Live::Filter, -6.0, 1.1),
                SPREAD,
            ],
            level: 2.3,
        },
        [0.65, 0.85, 0.4, 0.4],
    ),
    held(
        "House piano",
        "A bright piano for dance chords. With Touch on Lively, a hard key is much brighter than a soft one.",
        &Recipe {
            instrument: "piano",
            settings: &[],
            knobs: &[
                Knob {
                    dial: BRIGHTNESS,
                    // More than this is mostly the knock of the hammer.
                    turns: Turns::Hardness(0.2, 1.6),
                    places: PLACES,
                },
                length("envelope.decay", 0.3, 12.0),
                sets(TOUCH, "touch", 0.15, 1.0),
            ],
            level: 3.2,
        },
        [0.75, 0.62, 0.63, 0.3],
    ),
    held(
        "Six waves",
        "Six pure waves that bend each other. Pick a kind, and make it duller or brighter.",
        &Recipe {
            instrument: "fm6",
            settings: &[],
            knobs: &[
                one_of(
                    "Kind",
                    &["Electric piano", "Bell", "Bass", "Brass", "Pluck"],
                    // Its organ has nothing that bends, so Brightness would do nothing.
                    &["epiano", "bell", "bass", "brass", "pluck"],
                ),
                live(BRIGHTNESS, Live::Bending, 0.0, 3.0),
                sets(TOUCH, "touch", 0.0, 1.0),
            ],
            level: 2.8,
        },
        [0.294, 0.33, 0.5, 0.4],
    ),
    held(
        "Bowed string",
        "One string and a bow. Near the bridge the bow makes it thin and sharp.",
        &Recipe {
            instrument: "bowed",
            settings: &[],
            knobs: &[
                one_of(
                    "Size",
                    &["Violin", "Viola", "Cello", "Double bass"],
                    &["violin", "viola", "cello", "bass"],
                ),
                live(
                    between("Bow", "Near the bridge", "Far from it"),
                    Live::Position,
                    -0.4,
                    0.6,
                ),
                live(BRIGHTNESS, Live::Filter, -4.0, 2.0),
            ],
            level: 2.5,
        },
        [0.123, 0.4, 0.67, 0.35],
    ),
    held(
        "Blown pipe",
        "A flute or a clarinet, with the breath that you can hear in it.",
        &Recipe {
            instrument: "blown",
            settings: &[],
            knobs: &[
                one_of("Kind", &["Flute", "Clarinet"], &["flute", "clarinet"]),
                live(BRIGHTNESS, Live::Filter, -4.0, 2.0),
                live(between("Air", "None", "Some"), Live::Air, 0.0, 3.3),
            ],
            level: 2.5,
        },
        [0.245, 0.67, 0.3, 0.3],
    ),
    drum(
        "Machine kick",
        "The round kick with a click in front that most dance music has. Lower keys make it lower.",
        &Recipe {
            instrument: "kick909",
            settings: &[],
            knobs: &[
                sets(between("Click", "None", "Loud"), "clickLevel", 0.0, 1.5),
                length("decay", 0.2, 1.6),
            ],
            level: 1.0,
        },
        [0.17, 0.57, 0.5, 0.5],
    ),
    drum(
        "Booming kick",
        "A deep kick that hums on for a long time. Lower keys make it lower.",
        &Recipe {
            instrument: "kick808",
            settings: &[("drive", Setting::Number(2.0))],
            knobs: &[live(GRIT, Live::Drive, 0.0, 4.0), length("decay", 0.3, 5.0)],
            level: 1.0,
        },
        [0.0, 0.55, 0.5, 0.5],
    ),
    drum(
        "Distorted kick",
        "A kick that is far too loud for its speaker, so that it barks. Lower keys make it lower.",
        &Recipe {
            instrument: "kickHardstyle",
            settings: &[],
            knobs: &[
                live(GRIT, Live::Drive, 0.2, 4.0),
                length("decay", 0.15, 1.5),
            ],
            level: 0.85,
        },
        [0.2, 0.45, 0.5, 0.5],
    ),
    drum(
        "Machine snare",
        "A snappy snare from a drum machine: a short drum and a hiss.",
        &Recipe {
            instrument: "snare909",
            settings: &[],
            knobs: &[
                sets(between("Body", "Hiss", "Drum"), "toneNoiseRatio", 0.0, 1.0),
                length("decay", 0.08, 1.2),
            ],
            level: 1.2,
        },
        [0.5, 0.46, 0.5, 0.5],
    ),
    drum(
        "Clap",
        "A few hands that clap almost together, with a small room behind them.",
        &Recipe {
            instrument: "clap909",
            settings: &[],
            knobs: &[
                sets(BRIGHTNESS, "tone", 500.0, 3_000.0),
                length("decay", 0.1, 3.0),
            ],
            level: 2.0,
        },
        [0.47, 0.53, 0.5, 0.5],
    ),
    drum(
        "Cowbell",
        "The hollow cowbell of an old drum machine, made of two buzzing tones.",
        &Recipe {
            instrument: "cowbell808",
            settings: &[],
            knobs: &[
                sets(BRIGHTNESS, "tone", 400.0, 3_000.0),
                length("decay", 0.1, 3.0),
            ],
            level: 1.6,
        },
        [0.37, 0.5, 0.5, 0.5],
    ),
    drum(
        "Machine hat",
        "Two small cymbals that are pressed together, crisp and short.",
        &Recipe {
            instrument: "hihat909",
            settings: &[],
            knobs: &[length("decay", 0.03, 0.5)],
            level: 2.2,
        },
        [0.5; KNOBS],
    ),
    drum(
        "Open machine hat",
        "Two small cymbals that ring freely, for between the beats.",
        &Recipe {
            instrument: "hihatopen909",
            settings: &[],
            knobs: &[length("decay", 0.15, 2.4)],
            level: 1.6,
        },
        [0.5; KNOBS],
    ),
    drum(
        "Crash cymbal",
        "A big cymbal for the start of something new.",
        &Recipe {
            instrument: "crash",
            settings: &[],
            knobs: &[length("decay", 0.3, 5.0)],
            level: 1.6,
        },
        [0.5; KNOBS],
    ),
    drum(
        "Ride cymbal",
        "A cymbal that keeps the beat, with a ring and a hiss to mix.",
        &Recipe {
            instrument: "ride",
            settings: &[],
            knobs: &[
                sets(between("Bell", "Hiss", "Ring"), "bell", 0.0, 1.0),
                length("decay", 0.3, 5.0),
            ],
            level: 1.9,
        },
        [0.5; KNOBS],
    ),
    drum(
        "Round tom",
        "A drum that sinks to its note. Play a few keys for a drum roll from high to low.",
        &Recipe {
            instrument: "tom",
            settings: &[],
            knobs: &[
                sets(DROP, "pitchFrom", 0.0, 24.0),
                length("decay", 0.15, 2.0),
            ],
            level: 1.0,
        },
        [0.21, 0.46, 0.5, 0.5],
    ),
    drum(
        "Conga",
        "A tall drum that is played with the hands.",
        &Recipe {
            instrument: "conga",
            settings: &[],
            knobs: &[
                sets(DROP, "pitchFrom", 0.0, 24.0),
                length("decay", 0.07, 0.8),
            ],
            level: 1.5,
        },
        [0.17, 0.45, 0.5, 0.5],
    ),
    drum(
        "Rim shot",
        "A stick on the edge of a snare drum: a short, dry crack.",
        &Recipe {
            instrument: "rimshot",
            settings: &[],
            knobs: &[length("decay", 0.04, 0.4)],
            level: 1.3,
        },
        [0.4; KNOBS],
    ),
    drum(
        "Shaker",
        "Small beads in a box, shaken once.",
        &Recipe {
            instrument: "shaker",
            settings: &[],
            knobs: &[length("decay", 0.04, 0.4)],
            level: 2.2,
        },
        [0.4; KNOBS],
    ),
    drum(
        "Tambourine",
        "A ring of small jingling plates, shaken once.",
        &Recipe {
            instrument: "tambourine",
            settings: &[],
            knobs: &[length("decay", 0.06, 0.6)],
            level: 2.1,
        },
        [0.45; KNOBS],
    ),
];
