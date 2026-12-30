use crate::slide::{GLIDE, glide_seconds};
use crate::voice::fade_seconds;
use crate::{beepbox, big, little, pocket, royal, warm};
use deck_sounds::{Dial, Knobs, Sound, between, picks};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Ring,
    Comb,
    BigMono,
    SyncLead,
    Toy,
    WarmPoly,
    PocketChip,
    LittleMono,
    RoyalPoly,
    BeepBoxFm,
}

pub const KINDS: [Kind; 10] = [
    Kind::Ring,
    Kind::Comb,
    Kind::BigMono,
    Kind::SyncLead,
    Kind::Toy,
    Kind::WarmPoly,
    Kind::PocketChip,
    Kind::LittleMono,
    Kind::RoyalPoly,
    Kind::BeepBoxFm,
];

/// What happens when the next note comes while the key is still down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Touch {
    /// With glide it slides on, without a new attack.
    Held,
    /// It is hit again, and slides from the pitch it had.
    Struck,
}

/// One of our synths: what it says about itself, and how it is played.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Synth {
    sound: Sound,
    touch: Touch,
    /// Makes the sounds about as loud as each other.
    pub level: f32,
}

const BRIGHTNESS: Dial = between("Brightness", "Dark", "Bright");

const RING: Synth = Synth {
    sound: Sound {
        name: "Ring",
        about: "Two waves multiplied. A low second wave growls like a robot, a high one rings like metal.",
        dials: &[
            between("Second wave", "Low", "High"),
            between("Metal", "Pure", "Clanging"),
            between("Grit", "Smooth", "Rough"),
            between("Length", "Short", "Endless"),
        ],
        knobs: [0.55, 0.7, 0.2, 0.6],
        fades: false,
    },
    touch: Touch::Struck,
    level: 0.5,
};

const COMB: Synth = Synth {
    sound: Sound {
        name: "Comb",
        about: "Air in a tube. The tube is always as long as the note needs.",
        dials: &[
            between("Tube", "Open", "Hollow"),
            BRIGHTNESS,
            between("Breath", "Clear", "Breathy"),
        ],
        knobs: [0.7, 0.6, 0.3, 0.0],
        fades: false,
    },
    touch: Touch::Held,
    level: 0.6,
};

const BIG_MONO: Synth = Synth {
    sound: Sound {
        name: "Big mono",
        about: "A big, warm synth for basses and solos. It plays one note at a time, and with Glide each note slides to the next.",
        dials: &[
            picks("Waves", &big::NAMES),
            BRIGHTNESS,
            between("Punch", "Soft", "Hard"),
            GLIDE,
        ],
        knobs: [0.08, 0.45, 0.4, 0.0],
        fades: false,
    },
    touch: Touch::Held,
    level: 0.4,
};

const SYNC_LEAD: Synth = Synth {
    sound: Sound {
        name: "Sync lead",
        about: "A wave that is made to start again with every turn of the note, so that it bites.",
        dials: &[
            between("Bite", "Gentle", "Screaming"),
            between("Sweep", "Still", "Falling"),
            BRIGHTNESS,
        ],
        knobs: [0.4, 0.4, 0.7, 0.0],
        fades: false,
    },
    touch: Touch::Held,
    level: 0.5,
};

const TOY: Synth = Synth {
    sound: Sound {
        name: "Toy",
        about: "A wave drawn in sixteen steps, like in an old game.",
        dials: &[
            between("Wave", "Round", "Buzzy"),
            between("Steps", "Fine", "Coarse"),
            between("Glitch", "Whole", "Broken"),
        ],
        knobs: [0.3, 0.4, 0.2, 0.0],
        fades: false,
    },
    touch: Touch::Held,
    level: 0.4,
};

const WARM_POLY: Synth = Synth {
    sound: Sound {
        name: "Warm poly",
        about: "A soft, wide synth for chords. Swirl makes one sound like many.",
        dials: &[
            picks("Wave", &warm::NAMES),
            BRIGHTNESS,
            between("Swirl", "Off", "Wide"),
            between("Fades out", "Quickly", "Slowly"),
        ],
        knobs: [0.09, 0.45, 0.5, 0.55],
        fades: false,
    },
    touch: Touch::Struck,
    level: 0.27,
};

const POCKET_CHIP: Synth = Synth {
    sound: Sound {
        name: "Pocket chip",
        about: "The rough little sounds of a game from a pocket. Sweep makes a note fall or rise, for jumps, lasers and drums.",
        dials: &[
            picks("Wave", &pocket::NAMES),
            between("Thick", "Alone", "Apart"),
            between("Sweep", "Falls", "Rises"),
            between("Length", "Short", "Endless"),
        ],
        knobs: [0.27, 0.0, 0.5, 1.0],
        fades: false,
    },
    touch: Touch::Struck,
    level: 0.25,
};

const LITTLE_MONO: Synth = Synth {
    sound: Sound {
        name: "Little mono",
        about: "A small, quick synth for bouncy basses and cheeky tunes. It plays one note at a time. Squelch makes every note open and close like a mouth.",
        dials: &[
            picks("Waves", &little::NAMES),
            BRIGHTNESS,
            between("Squelch", "Little", "Lots"),
            GLIDE,
        ],
        knobs: [0.5, 0.35, 0.5, 0.0],
        fades: false,
    },
    touch: Touch::Held,
    level: 0.75,
};

const ROYAL_POLY: Synth = Synth {
    sound: Sound {
        name: "Royal poly",
        about: "A big, shining synth for chords. Every note has two waves, and Apart takes them away from each other.",
        dials: &[
            picks("Waves", &royal::NAMES),
            BRIGHTNESS,
            between("Apart", "Together", "Wide"),
            between("Punch", "Soft", "Hard"),
        ],
        knobs: [0.07, 0.5, 0.5, 0.4],
        fades: false,
    },
    touch: Touch::Struck,
    level: 0.15,
};

const BEEPBOX_FM: Synth = Synth {
    sound: Sound {
        name: "BeepBox FM",
        about: "91 sounds from BeepBox, a program to make songs with in a browser. Four waves bend each other. With the other three knobs in the middle a sound is as it is there.",
        dials: &[
            picks("Sound", &beepbox::NAMES),
            BRIGHTNESS,
            between("Settles", "Quickly", "Slowly"),
            between("Fades out", "Quickly", "Slowly"),
        ],
        // The electric piano.
        knobs: [0.0485, 0.5, 0.5, 0.5],
        fades: false,
    },
    touch: Touch::Struck,
    level: 0.485,
};

impl Kind {
    pub const fn sound(self) -> &'static Sound {
        &self.synth().sound
    }

    pub const fn touch(self) -> Touch {
        self.synth().touch
    }

    pub(crate) const fn synth(self) -> &'static Synth {
        match self {
            Self::Ring => &RING,
            Self::Comb => &COMB,
            Self::BigMono => &BIG_MONO,
            Self::SyncLead => &SYNC_LEAD,
            Self::Toy => &TOY,
            Self::WarmPoly => &WARM_POLY,
            Self::PocketChip => &POCKET_CHIP,
            Self::LittleMono => &LITTLE_MONO,
            Self::RoyalPoly => &ROYAL_POLY,
            Self::BeepBoxFm => &BEEPBOX_FM,
        }
    }

    /// Whether a new key takes the place of the one before, instead of sounding along with it.
    pub fn is_alone(self) -> bool {
        matches!(self, Self::BigMono | Self::LittleMono)
    }

    /// Seconds until a note is gone after its key is let go.
    pub fn fade_seconds(self, knobs: Knobs) -> f32 {
        fade_seconds(self, knobs)
    }

    /// Seconds that a note takes to slide there from the one before.
    pub fn glide_seconds(self, knobs: Knobs) -> f32 {
        let glide = self
            .sound()
            .dials
            .iter()
            .zip(knobs)
            .find(|(dial, _)| **dial == GLIDE);
        glide.map_or(0.0, |(_, knob)| glide_seconds(knob))
    }
}
