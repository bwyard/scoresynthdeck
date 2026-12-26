use crate::KNOBS;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dial {
    pub name: &'static str,
    /// What the lowest and the highest place do.
    pub ends: [&'static str; 2],
}

pub(crate) const fn between(name: &'static str, low: &'static str, high: &'static str) -> Dial {
    Dial {
        name,
        ends: [low, high],
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Ring,
    Comb,
    BigAnalog,
    SyncLead,
    Toy,
}

pub const KINDS: [Kind; 5] = [
    Kind::Ring,
    Kind::Comb,
    Kind::BigAnalog,
    Kind::SyncLead,
    Kind::Toy,
];

/// What happens when the next note comes while the key is still down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Touch {
    /// With glide it slides on, without a new attack.
    Held,
    /// It is hit again, and slides from the pitch it had.
    Struck,
}

#[derive(Clone, Copy, Debug)]
pub struct Sound {
    pub name: &'static str,
    /// What it is, and what is good to know about it.
    pub about: &'static str,
    /// What the knobs do, from the first.
    pub dials: &'static [Dial],
    /// Where the knobs are at first.
    pub knobs: [f32; KNOBS],
    pub touch: Touch,
    /// Makes the sounds about as loud as each other.
    pub(crate) level: f32,
}

const BRIGHTNESS: Dial = between("Brightness", "Dark", "Bright");

const RING: Sound = Sound {
    name: "Ring",
    about: "Two waves multiplied. A low second wave growls like a robot, a high one rings like metal.",
    dials: &[
        between("Second wave", "Low", "High"),
        between("Metal", "Pure", "Clanging"),
        between("Grit", "Smooth", "Rough"),
        between("Length", "Short", "Endless"),
    ],
    knobs: [0.55, 0.7, 0.2, 0.6],
    touch: Touch::Struck,
    level: 0.5,
};

const COMB: Sound = Sound {
    name: "Comb",
    about: "Air in a tube. The tube is always as long as the note needs.",
    dials: &[
        between("Tube", "Open", "Hollow"),
        BRIGHTNESS,
        between("Breath", "Clear", "Breathy"),
    ],
    knobs: [0.7, 0.6, 0.3, 0.0],
    touch: Touch::Held,
    level: 0.6,
};

const BIG_ANALOG: Sound = Sound {
    name: "Big analog",
    about: "Three waves beside each other and one below, through a warm filter.",
    dials: &[
        between("Wave", "Round", "Buzzy"),
        between("Body", "Thin", "Thick"),
        BRIGHTNESS,
        between("Edge", "Smooth", "Whistling"),
    ],
    knobs: [0.6, 0.6, 0.5, 0.3],
    touch: Touch::Held,
    level: 0.6,
};

const SYNC_LEAD: Sound = Sound {
    name: "Sync lead",
    about: "A wave that is made to start again with every turn of the note, so that it bites.",
    dials: &[
        between("Bite", "Gentle", "Screaming"),
        between("Sweep", "Still", "Falling"),
        BRIGHTNESS,
    ],
    knobs: [0.4, 0.4, 0.7, 0.0],
    touch: Touch::Held,
    level: 0.5,
};

const TOY: Sound = Sound {
    name: "Toy",
    about: "A wave drawn in sixteen steps, like in an old game.",
    dials: &[
        between("Wave", "Round", "Buzzy"),
        between("Steps", "Fine", "Coarse"),
        between("Glitch", "Whole", "Broken"),
    ],
    knobs: [0.3, 0.4, 0.2, 0.0],
    touch: Touch::Held,
    level: 0.4,
};

impl Kind {
    pub fn sound(self) -> &'static Sound {
        match self {
            Self::Ring => &RING,
            Self::Comb => &COMB,
            Self::BigAnalog => &BIG_ANALOG,
            Self::SyncLead => &SYNC_LEAD,
            Self::Toy => &TOY,
        }
    }
}
