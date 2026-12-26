use crate::dials::{Dial, List, between, picks};
use crate::score::{Knob, Recipe, fade_seconds};
use crate::score_sounds::BY_SCORE;
use crate::synth::KNOBS;

/// What makes a sound, and what its first knobs do.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Engine {
    /// One of the 24 engines of Plaits, by its number.
    Plaits(usize, &'static [Dial; 3]),
    Score(&'static Recipe),
}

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
/// Falls in drops, so it is quiet between them.
pub(crate) const RAIN: usize = 18;
/// The six-operator FM.
pub(crate) const FM_ENGINES: std::ops::RangeInclusive<usize> = 2..=4;
const STRING_MACHINE: usize = 6;
const ROBOT: usize = 15;
const STRING: usize = 19;
pub(crate) const GAME_CHIP: usize = 7;
pub(crate) const ORGAN: usize = 12;
const WAVETABLE: usize = 13;
const CHORDS: usize = 14;
const NOISE: usize = 17;
const BELLS: usize = 20;
/// Up to here the first knob of the robot lets it sing. After it, it says words.
const ROBOT_SINGS: f32 = 1.0 / 3.0;
/// The keys between which `lift` goes up, half an octave apart.
const LIFTED: [f32; 6] = [78.0, 84.0, 90.0, 96.0, 102.0, 108.0];
/// The last dial of the chords goes from one kind of tone to another here, with a thump.
const CHORDS_CHANGE: (usize, f32, f32) = (2, 0.46, 0.58);

impl Sound {
    /// Some engines are far quieter or louder than the others.
    pub(crate) fn level(&self) -> f32 {
        match self.engine {
            Engine::Plaits(ROBOT, _) => 2.0,
            Engine::Plaits(STRING, _) => 1.8,
            Engine::Plaits(STRING_MACHINE, _) => 1.5,
            Engine::Plaits(RAIN, _) => 0.7,
            Engine::Plaits(..) => 1.0,
            Engine::Score(recipe) => recipe.level,
        }
    }

    /// How loud a key is. Some engines get far quieter in the highest octaves, and this brings most of that back.
    pub(crate) fn level_at(&self, knobs: [f32; KNOBS], note: u8) -> f32 {
        let place = f32::from(note);
        let points = || LIFTED.into_iter().zip(lift(self.engine, knobs));
        let below = points().take_while(|(key, _)| *key <= place).last();
        let above = points().find(|(key, _)| *key > place);
        let lifted = match (below, above) {
            (Some((low, from)), Some((high, to))) => {
                from + (to - from) * (place - low) / (high - low)
            }
            (Some((_, most)), None) => most,
            (None, _) => 0.0,
        };
        self.level() * 10_f32.powf(lifted / 20.0)
    }

    /// Whether this engine of Plaits makes it.
    pub(crate) fn is_plaits(&self, engine: usize) -> bool {
        matches!(self.engine, Engine::Plaits(own, _) if own == engine)
    }

    /// What the knobs do, without the one that fades it.
    fn own_dials(&self) -> impl Iterator<Item = Dial> + Clone {
        let (plaits, score): (&[Dial], &[Knob]) = match &self.engine {
            Engine::Plaits(_, dials) => (*dials, &[]),
            Engine::Score(recipe) => (&[], recipe.knobs),
        };
        let score = score.iter().map(|knob| knob.dial);
        plaits.iter().copied().chain(score)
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
        let fade = (!self.fades).then_some(FADE);
        self.own_dials().chain(fade)
    }

    /// The knobs that can move by themselves. A list would jump from one sound to another.
    pub(crate) fn moving_knobs(&self) -> impl Iterator<Item = usize> + Clone {
        let dials = self.own_dials().enumerate();
        dials
            .filter(|(_, dial)| !dial.is_list())
            .map(|(knob, _)| knob)
    }

    /// How far a knob that is at `value` can move by itself.
    pub(crate) fn moving_range(&self, knob: usize, value: f32) -> (f32, f32) {
        let (changing, below, above) = CHORDS_CHANGE;
        if !self.is_plaits(CHORDS) || knob != changing {
            return (0.0, 1.0);
        }
        if value < f32::midpoint(below, above) {
            (0.0, below)
        } else {
            (above, 1.0)
        }
    }
}

/// The brightness of the organ, as far as this key can have it. It chooses which of 24 overtones is the loudest,
/// and one that is too high to hear would leave a high key silent.
pub(crate) fn organ_brightness(brightness: f32, note: f32) -> f32 {
    const HIGHEST: f32 = 12_000.0;
    const OVERTONES: f32 = 23.0;
    let hz = 440.0 * ((note - 69.0) / 12.0).exp2();
    brightness.min(((HIGHEST / hz - 1.0) / OVERTONES).max(0.0))
}

/// Decibels to add at the `LIFTED` keys, measured over all their knobs. No knob makes a high key much louder than a middle one.
fn lift(engine: Engine, knobs: [f32; KNOBS]) -> [f32; LIFTED.len()] {
    match engine {
        Engine::Plaits(ROBOT, _) if knobs[0] <= ROBOT_SINGS => [0.0, 0.0, 1.0, 2.0, 5.0, 6.0],
        Engine::Plaits(ROBOT, _) => [0.0, 0.0, 0.0, 0.0, 5.0, 10.0],
        Engine::Plaits(STRING_MACHINE, _) => [0.0, 1.0, 2.0, 4.0, 7.0, 10.0],
        Engine::Plaits(WAVETABLE, _) => [0.0, 1.0, 2.0, 3.0, 4.0, 6.0],
        Engine::Plaits(CHORDS, _) => [0.0, 0.0, 1.0, 2.0, 4.0, 7.0],
        Engine::Plaits(NOISE, _) => [0.0, 1.0, 2.0, 4.0, 5.0, 6.0],
        Engine::Plaits(BELLS, _) => [0.0, 1.0, 3.0, 6.0, 8.0, 9.0],
        Engine::Plaits(..) | Engine::Score(_) => [0.0; LIFTED.len()],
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
        engine: Engine::Plaits(engine, dials),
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
const CHORD: Dial = picks("Chord", List::Chords);
const WAVE: Dial = between("Wave", "A", "B");
const OVERTONES: Dial = between("Overtones", "Low", "High");
const LEAN: Dial = between("Lean", "Even", "Slanted");

const fn fm(bank: usize) -> [Dial; 3] {
    [picks("Sound", List::Presets(bank)), BRIGHTNESS, LENGTH]
}

/// A song knows a sound by its place here, so a new one goes at the end and none ever moves.
pub const SOUNDS: [Sound; BY_PLAITS.len() + BY_SCORE.len()] = {
    let [first, ..] = BY_PLAITS;
    let mut all = [first; BY_PLAITS.len() + BY_SCORE.len()];
    let (plaits, score) = all.split_at_mut(BY_PLAITS.len());
    plaits.copy_from_slice(&BY_PLAITS);
    score.copy_from_slice(&BY_SCORE);
    all
};

const BY_PLAITS: [Sound; 24] = [
    fading(
        2,
        "FM basses",
        "32 bass and synth sounds. Many of them play an octave below the key.",
        &fm(0),
        [0.0, 0.5, 0.5, 0.5],
    ),
    fading(
        3,
        "FM keys",
        "32 pianos, bells and plucked strings, with a few drums at the end of the list.",
        &fm(1),
        [0.291, 0.5, 0.5, 0.5],
    ),
    fading(
        4,
        "FM pads",
        "32 organs, strings, brass and slow, soft sounds. A few organs have no brightness to change.",
        &fm(2),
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
            picks("Says", List::Speech),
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
