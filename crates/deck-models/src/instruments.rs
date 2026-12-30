//! Everything that can be played, with what its knobs do in plain words.

use crate::hands::{KNOBS, Knobs};
use crate::shakers::{
    ANGKLUNG, BAMBOO, CABASA, CAN, COIN, GRAVEL, Kind, MARACA, SANDPAPER, SHEKERE, SLEIGH_BELLS,
    SNOW, STICKS, TAMBOURINE,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dial {
    pub name: &'static str,
    /// What the lowest and the highest place do.
    pub ends: [&'static str; 2],
}

/// Which model plays it.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Make {
    Sitar,
    Mandolin,
    Whistle,
    Bottle,
    Saxophone,
    Shaker(&'static Kind),
}

#[derive(Clone, Copy, Debug)]
pub struct Instrument {
    pub name: &'static str,
    pub about: &'static str,
    /// What the knobs do, from the first. There can be fewer than there are knobs.
    pub dials: &'static [Dial],
    /// Where the knobs are at first.
    pub knobs: Knobs,
    /// It fades by itself. The others last as long as the key is held.
    pub fades: bool,
    /// Whether the keys play notes. If not, they only make it higher or lower.
    pub in_tune: bool,
    /// How many times higher than its key it sounds.
    pub transposes: f32,
    /// The lowest and highest Hz it can sound. A note outside moves by octaves until it is inside.
    pub(crate) range: (f32, f32),
    pub(crate) make: Make,
}

impl Instrument {
    pub(crate) fn sounding(&self, hz: f32) -> f32 {
        hz * self.transposes
    }

    /// The lowest and highest keys that sound as themselves, in Hz. The others move by octaves.
    pub fn keys(&self) -> (f32, f32) {
        let (lowest, highest) = self.range;
        (lowest / self.transposes, highest / self.transposes)
    }
}

const fn between(name: &'static str, low: &'static str, high: &'static str) -> Dial {
    Dial {
        name,
        ends: [low, high],
    }
}

/// Just below the lowest C of a piano, and just above its highest.
const LOWEST: f32 = 32.0;
const HIGHEST: f32 = 4_200.0;

const BREATH: Dial = between("Breath", "Soft", "Hard");
const AIR: Dial = between("Air", "Clear", "Breathy");
const WAVER: Dial = between("Waver", "Still", "Trembling");
const LENGTH: Dial = between("Length", "Short", "Long");
const SHAKEN: &[Dial] = &[
    between("Pieces", "Few", "Many"),
    between("Size", "Small", "Large"),
    LENGTH,
];

const fn shaken(name: &'static str, about: &'static str, kind: &'static Kind) -> Instrument {
    Instrument {
        name,
        about,
        dials: SHAKEN,
        knobs: [0.5; KNOBS],
        fades: true,
        in_tune: false,
        transposes: 1.0,
        range: (65.0, 1_050.0),
        make: Make::Shaker(kind),
    }
}

pub const INSTRUMENTS: [Instrument; 18] = [
    Instrument {
        name: "Sitar",
        about: "A long Indian lute. Every note slides into place, a little differently each time.",
        dials: &[
            between("Buzz", "Clean", "Rattling"),
            between("Slide", "Straight", "Bent"),
            LENGTH,
        ],
        knobs: [0.5, 0.5, 0.6, 0.5],
        fades: true,
        in_tune: true,
        transposes: 1.0,
        range: (LOWEST, HIGHEST),
        make: Make::Sitar,
    },
    Instrument {
        name: "Mandolin",
        about: "Every note is two strings at once, on a small wooden body.",
        dials: &[
            between("Pluck", "At the end", "In the middle"),
            between("Strings", "Together", "Apart"),
            between("Body", "Small", "Large"),
            LENGTH,
        ],
        knobs: [0.35, 0.3, 0.5, 0.5],
        fades: true,
        in_tune: true,
        transposes: 1.0,
        range: (LOWEST, HIGHEST),
        make: Make::Mandolin,
    },
    Instrument {
        name: "Whistle",
        about: "A referee's whistle with a pea in it. It sounds two octaves above the key.",
        dials: &[
            BREATH,
            AIR,
            between("Pea", "None", "Rattling"),
            between("Roll", "Slow", "Fast"),
        ],
        knobs: [0.7, 0.3, 0.5, 0.4],
        fades: false,
        in_tune: true,
        transposes: 4.0,
        range: (500.0, 4_300.0),
        make: Make::Whistle,
    },
    Instrument {
        name: "Blown bottle",
        about: "Somebody blows across the top of an empty bottle.",
        dials: &[BREATH, AIR, WAVER],
        knobs: [0.4, 0.4, 0.2, 0.5],
        fades: false,
        in_tune: true,
        transposes: 1.0,
        // Below it the breath pulls the note out of tune.
        range: (55.0, HIGHEST),
        make: Make::Bottle,
    },
    Instrument {
        name: "Saxophone",
        about: "A reed on a tube. With Tone on Hollow it is closer to a clarinet.",
        dials: &[BREATH, AIR, between("Tone", "Nasal", "Hollow"), WAVER],
        knobs: [0.5, 0.3, 0.3, 0.2],
        fades: false,
        in_tune: true,
        transposes: 1.0,
        range: (LOWEST, HIGHEST),
        make: Make::Saxophone,
    },
    shaken("Maraca", "A gourd with beans in it.", &MARACA),
    shaken("Cabasa", "Rows of steel beads on a wheel.", &CABASA),
    shaken("Shekere", "A large gourd in a net of beads.", &SHEKERE),
    shaken("Tambourine", "Small cymbals in a ring.", &TAMBOURINE),
    shaken("Sleigh bells", "A row of small round bells.", &SLEIGH_BELLS),
    shaken(
        "Bamboo chimes",
        "Bamboo tubes that hang in the wind.",
        &BAMBOO,
    ),
    shaken(
        "Angklung",
        "Seven bamboo tubes, each with its own note.",
        &ANGKLUNG,
    ),
    shaken(
        "Sandpaper",
        "Two blocks that rub over each other.",
        &SANDPAPER,
    ),
    shaken(
        "Drinks can",
        "An empty can with something small in it.",
        &CAN,
    ),
    shaken("Sticks", "Dry twigs that break.", &STICKS),
    shaken("Snow", "One step in crunchy snow.", &SNOW),
    shaken("Gravel", "One step on small stones.", &GRAVEL),
    shaken("Coin in a mug", "A coin that rattles in a mug.", &COIN),
];
