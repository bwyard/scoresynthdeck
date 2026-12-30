use crate::family::{Engine, LIFTED};
use crate::lists::{Bank, CHORDS, FM_BASSES, FM_KEYS, FM_PADS, SPEECH};
use crate::model::BY_MODELS;
use crate::own::BY_US;
use crate::plaits::{GAME_CHIP, Plaits};
use crate::sample::SAMPLE;
use crate::sampler::SAMPLER;
use crate::score::fade_seconds;
use crate::score_more::MORE_BY_SCORE;
use crate::score_sounds::BY_SCORE;
use deck_sounds::{Dial, KNOBS, between, picks, picks_unevenly};

/// A sound somebody can pick.
#[derive(Clone, Copy, Debug)]
pub struct Sound {
    pub name: &'static str,
    /// What it is, and what is good to know about it.
    pub about: &'static str,
    pub knobs: [f32; KNOBS],
    pub(crate) engine: Engine,
    /// These fade by themselves. The others last as long as the key is held.
    pub(crate) fades: bool,
}

/// The last knob. It does nothing for a sound that fades by itself.
const FADE: Dial = between("Fades out", "Quickly", "Slowly");

/// The last knob is for how a note goes on or ends, and does not move by itself.
const MOVING_DIALS: usize = 3;

impl Sound {
    /// One that a crate below makes, as it describes it there.
    pub(crate) const fn made(sound: &deck_sounds::Sound, engine: Engine) -> Self {
        Self {
            name: sound.name,
            about: sound.about,
            knobs: sound.knobs,
            engine,
            fades: sound.fades,
        }
    }

    /// How loud a key is. Some engines get far quieter or louder in the highest octaves, and this takes most of that away.
    pub(crate) fn level_at(&self, knobs: [f32; KNOBS], note: u8) -> f32 {
        let place = f32::from(note);
        let points = || LIFTED.into_iter().zip(self.engine.lift(knobs));
        let below = points().take_while(|(key, _)| *key <= place).last();
        let above = points().find(|(key, _)| *key > place);
        let lifted = match (below, above) {
            (Some((low, from)), Some((high, to))) => {
                from + (to - from) * (place - low) / (high - low)
            }
            (Some((_, most)), None) => most,
            (None, _) => 0.0,
        };
        self.engine.level() * 10_f32.powf(lifted / 20.0)
    }

    /// What the knobs do, without the one that fades it.
    fn own_dials(&self) -> impl Iterator<Item = Dial> + Clone {
        let engine = self.engine;
        (0..KNOBS).map_while(move |knob| engine.dial(knob))
    }

    /// How long a sound of Score is heard after its key. A drum never ends by its key.
    pub(crate) fn fade_seconds(&self, knobs: [f32; KNOBS]) -> f32 {
        if self.fades {
            f32::INFINITY
        } else {
            fade_seconds(knobs)
        }
    }

    /// What every knob does, from the first. A sound can have fewer than there are knobs.
    pub fn dials(&self) -> impl Iterator<Item = Dial> {
        let own = self.own_dials();
        let has_room = own.clone().count() < KNOBS;
        own.chain((!self.fades && has_room).then_some(FADE))
    }

    /// The knobs that can move by themselves. A list would jump from one sound to another.
    pub(crate) fn moving_knobs(&self) -> impl Iterator<Item = usize> + Clone {
        let dials = self.own_dials().take(MOVING_DIALS).enumerate();
        dials
            .filter(|(_, dial)| !dial.is_list())
            .map(|(knob, _)| knob)
    }

    /// The knob that makes it brighter, if it has one.
    pub(crate) fn brightness(&self) -> Option<usize> {
        self.own_dials()
            .position(|dial| dial.name == BRIGHTNESS.name)
    }

    /// How far a knob that is at `value` can move by itself.
    pub(crate) fn moving_range(&self, knob: usize, value: f32) -> (f32, f32) {
        self.engine.moving_range(knob, value)
    }
}

const fn held(
    engine: usize,
    name: &'static str,
    about: &'static str,
    dials: &'static [Dial; 3],
    knobs: [f32; KNOBS],
) -> Sound {
    Sound {
        name,
        about,
        knobs,
        engine: Engine::Plaits(Plaits {
            number: engine,
            dials,
        }),
        fades: false,
    }
}

const fn fading(
    engine: usize,
    name: &'static str,
    about: &'static str,
    dials: &'static [Dial; 3],
    knobs: [f32; KNOBS],
) -> Sound {
    Sound {
        fades: true,
        ..held(engine, name, about, dials, knobs)
    }
}

pub(crate) const BRIGHTNESS: Dial = between("Brightness", "Dark", "Bright");
pub(crate) const LENGTH: Dial = between("Length", "Short", "Long");
const CHORD: Dial = picks("Chord", &CHORDS);
const WAVE: Dial = between("Wave", "A", "B");
const OVERTONES: Dial = between("Overtones", "Low", "High");
const LEAN: Dial = between("Lean", "Even", "Slanted");

const fn fm(names: &'static Bank) -> [Dial; 3] {
    [picks("Sound", names), BRIGHTNESS, LENGTH]
}

/// Whether a sound was there before the synths of our own. A song without them opens in older versions.
pub(crate) fn is_from_before(sound: u8) -> bool {
    usize::from(sound) < BY_PLAITS.len() + BY_SCORE.len()
}

/// Whether a sound came after our first synths, with the second lot of Score or the models.
pub(crate) fn is_of_the_second_lot(sound: u8) -> bool {
    let before = BY_PLAITS.len() + BY_SCORE.len() + BY_US.len();
    (before..SOUNDS.len()).contains(&usize::from(sound))
}

const COUNT: usize =
    BY_PLAITS.len() + BY_SCORE.len() + BY_US.len() + MORE_BY_SCORE.len() + BY_MODELS.len();

/// A song knows a sound by its place here, so a new one goes at the end and none ever moves.
pub const SOUNDS: [Sound; COUNT] = {
    let [first, ..] = BY_PLAITS;
    let mut all = [first; COUNT];
    let (plaits, others) = all.split_at_mut(BY_PLAITS.len());
    let (score, others) = others.split_at_mut(BY_SCORE.len());
    let (us, others) = others.split_at_mut(BY_US.len());
    let (more, models) = others.split_at_mut(MORE_BY_SCORE.len());
    plaits.copy_from_slice(&BY_PLAITS);
    score.copy_from_slice(&BY_SCORE);
    us.copy_from_slice(&BY_US);
    more.copy_from_slice(&MORE_BY_SCORE);
    models.copy_from_slice(&BY_MODELS);
    all
};

/// The sound with this number, also when it plays samples.
pub fn sound_at(number: u8) -> Option<&'static Sound> {
    if number == SAMPLE {
        return Some(&SAMPLER);
    }
    SOUNDS.get(usize::from(number))
}

const BY_PLAITS: [Sound; 24] = [
    fading(
        2,
        "FM basses",
        "32 bass and synth sounds. Many of them play an octave below the key.",
        &fm(&FM_BASSES),
        [0.0, 0.5, 0.5, 0.5],
    ),
    fading(
        3,
        "FM keys",
        "32 pianos, bells and plucked strings, with a few drums at the end of the list.",
        &fm(&FM_KEYS),
        [0.291, 0.5, 0.5, 0.5],
    ),
    fading(
        4,
        "FM pads",
        "32 organs, strings, brass and slow, soft sounds. A few organs have no brightness to change.",
        &fm(&FM_PADS),
        [0.75, 0.5, 0.5, 0.5],
    ),
    held(
        10,
        "Simple FM",
        "Two waves that bend each other. It is cleanest with Grit in the middle.",
        &[OVERTONES, BRIGHTNESS, between("Grit", "Wild", "Rough")],
        [0.5, 0.4, 0.5, 0.5],
    ),
    held(
        0,
        "Classic synth",
        "The sound of an old synth. All the way to Dark it is almost silent.",
        &[between("Filter", "Gentle", "Harsh"), BRIGHTNESS, WAVE],
        [0.3, 0.6, 0.3, 0.5],
    ),
    held(
        8,
        "Two waves",
        "Two waves at once. With Tuning in the middle they play the same note.",
        &[
            between("Tuning", "Below", "Above"),
            between("Buzz", "Soft", "Sharp"),
            WAVE,
        ],
        [0.3, 0.5, 0.7, 0.5],
    ),
    held(
        16,
        "Swarm",
        "Eight small buzzing waves together, for thick and restless sounds.",
        &[
            between("Tuning", "Together", "Apart"),
            between("Pieces", "Few", "Many"),
            between("Each piece", "Short", "Long"),
        ],
        [0.4, 0.5, 0.9, 0.6],
    ),
    held(
        6,
        "Strings",
        "An old string machine. One key plays the whole chord.",
        &[CHORD, BRIGHTNESS, WAVE],
        [0.0, 0.6, 0.4, 0.7],
    ),
    held(
        14,
        "Chords",
        "One key plays the whole chord.",
        &[CHORD, between("Height", "Low", "High"), WAVE],
        [0.4, 0.4, 0.4, 0.6],
    ),
    held(
        12,
        "Organ",
        "Many pure tones added together, like an organ.",
        &[
            between("Peaks", "One", "Many"),
            BRIGHTNESS,
            between("Focus", "Wide", "Narrow"),
        ],
        [0.3, 0.3, 0.4, 0.4],
    ),
    held(
        13,
        "Wavetable",
        "A collection of different waves to slide through.",
        &[between("Group", "A", "B"), BRIGHTNESS, WAVE],
        [0.2, 0.4, 0.4, 0.5],
    ),
    held(
        5,
        "Terrain",
        "A wave made by going round over hills and valleys.",
        &[
            between("Landscape", "A", "B"),
            between("Size", "Small", "Large"),
            between("Place", "A", "B"),
        ],
        [0.3, 0.4, 0.5, 0.5],
    ),
    held(
        1,
        "Phase",
        "A pure wave that is pulled out of shape.",
        &[OVERTONES, between("Amount", "Little", "Lots"), LEAN],
        [0.4, 0.4, 0.5, 0.5],
    ),
    held(
        9,
        "Folded wave",
        "A wave that is folded over itself, like paper.",
        &[WAVE, between("Folds", "Few", "Many"), LEAN],
        [0.4, 0.4, 0.5, 0.5],
    ),
    held(
        GAME_CHIP,
        "Game chip",
        "The beeps of old games. With the chord on Octaves it plays a single note.",
        &[
            CHORD,
            between("Height", "Low", "High"),
            between("Buzz", "Soft", "Sharp"),
        ],
        [0.0, 0.4, 0.5, 0.4],
    ),
    held(
        15,
        "Robot voice",
        "Sings vowels, or says words. Pick a list with Says, then a word.",
        &[
            picks_unevenly("Says", SPEECH),
            between("Voice", "Deep", "Squeaky"),
            between("Vowel", "First", "Last"),
        ],
        [0.2, 0.5, 0.3, 0.4],
    ),
    held(
        11,
        "Grains",
        "A buzzing sound, a little like a voice.",
        &[
            between("Second tone", "Low", "High"),
            between("Tone", "Low", "High"),
            WAVE,
        ],
        [0.4, 0.4, 0.5, 0.5],
    ),
    held(
        17,
        "Wind",
        "Noise that follows the keys. It hisses with Kind in the middle, and Whistle gives it a clear note.",
        &[
            between("Kind", "Rumble", "Whoosh"),
            between("Speed", "Slow", "Fast"),
            between("Whistle", "Little", "Lots"),
        ],
        [0.5, 0.8, 0.3, 0.5],
    ),
    held(
        18,
        "Rain",
        "Drops of noise. It is different every time.",
        &[
            between("Scatter", "Little", "Lots"),
            between("Drops", "Few", "Many"),
            between("Space", "Echoing", "Ringing"),
        ],
        [0.6, 0.6, 0.6, 0.6],
    ),
    fading(
        19,
        "Plucked string",
        "A string that is plucked and dies away by itself.",
        &[between("String", "Soft", "Stiff"), BRIGHTNESS, LENGTH],
        [0.3, 0.5, 0.6, 0.6],
    ),
    fading(
        20,
        "Bells",
        "Something hard that is hit: a bell, a bar or a tube.",
        &[between("Metal", "Pure", "Clanging"), BRIGHTNESS, LENGTH],
        [0.5, 0.5, 0.6, 0.6],
    ),
    fading(
        21,
        "Kick",
        "The big drum at the bottom of a beat. Lower keys make it lower.",
        &[between("Punch", "Soft", "Hard"), BRIGHTNESS, LENGTH],
        [0.4, 0.5, 0.5, 0.5],
    ),
    fading(
        22,
        "Snare",
        "The sharp drum that answers the kick.",
        &[
            between("Rattle", "Little", "Lots"),
            between("Tone", "Low", "High"),
            LENGTH,
        ],
        [0.5, 0.5, 0.4, 0.5],
    ),
    fading(
        23,
        "Hi-hat",
        "Two small cymbals. Short is closed, long is open.",
        &[between("Kind", "Metal", "Noise"), BRIGHTNESS, LENGTH],
        [0.4, 0.6, 0.3, 0.4],
    ),
];
