//! More sounds that Score makes. They come after our own synths, because a song knows a sound by its place.

use crate::dials::{Dial, List, between, picks};
use crate::score::{Knob, Live, PLACES, Recipe, Turns};
use crate::score_sounds::{DROP, GRIT, SPREAD, TOUCH, drum, held, length, live, sets};
use crate::sounds::{BRIGHTNESS, Sound};
use score_voices::Setting;

const fn turns(dial: Dial, turns: Turns) -> Knob {
    Knob {
        dial,
        turns,
        places: PLACES,
    }
}

/// For an instrument without a filter of its own. In octaves above the key.
const fn tone(low: f32, high: f32) -> Knob {
    turns(BRIGHTNESS, Turns::Tone(low, high))
}

const TONE: Knob = tone(0.0, 8.0);
const VIBRATO: Knob = turns(between("Vibrato", "None", "Deep"), Turns::Vibrato(0.8));
const BEGINS: Knob = turns(
    between("Begins", "At once", "Slowly"),
    Turns::Swell(0.002, 2.0),
);
const EDGE: Dial = between("Edge", "Round", "Sharp");
const SQUELCH: Dial = between("Squelch", "None", "Lots");
const OPENING: Dial = between("Opening", "None", "Wide");
const CLOSING: Dial = between("Closing", "None", "Lots");
const FALLS: Dial = between("Falls", "Quickly", "Slowly");
const LEAN: Dial = between("Lean", "Even", "Slanted");
const RATTLE: Dial = between("Rattle", "Little", "Lots");
const RING: Dial = between("Ring", "Dry", "Ringing");
const NOTE: Dial = between("Note", "Hidden", "Clear");

/// `words` are what the screen says for each of the `choices` of Score.
const fn one_of(
    name: &'static str,
    setting: &'static str,
    words: &'static [&'static str],
    choices: &'static [&'static str],
) -> Knob {
    turns(
        picks(name, List::Words(words)),
        Turns::Pick(setting, choices),
    )
}

const SHORT_STRING: &[Knob] = &[TONE, length("envelope.decay", 0.15, 5.0), VIBRATO];
const LONG_STRING: &[Knob] = &[TONE, length("envelope.decay", 0.4, 12.0), VIBRATO];
const BLOWN: &[Knob] = &[TONE, VIBRATO, BEGINS];

const fn plain(instrument: &'static str, knobs: &'static [Knob], level: f32) -> Recipe {
    Recipe {
        instrument,
        settings: &[],
        knobs,
        level,
    }
}

pub(crate) const MORE_BY_SCORE: [Sound; 47] = [
    held(
        "Stab",
        "A short, thick chord sound for dance music. Play a few keys at once.",
        &plain(
            "stab",
            &[
                live(BRIGHTNESS, Live::Filter, -2.0, 3.5),
                length("envelope.decay", 0.08, 1.5),
                SPREAD,
            ],
            6.9,
        ),
        [0.5, 0.45, 0.4, 0.2],
    ),
    held(
        "Wobble bass",
        "A fat bass that opens and closes all the time. Play it low and hold the key.",
        &plain(
            "wobble",
            &[
                turns(between("Wobble", "Slow", "Fast"), Turns::Wobble(0.5, 12.0)),
                live(BRIGHTNESS, Live::Filter, -1.0, 4.0),
                live(EDGE, Live::Resonance, 0.0, 3.0),
            ],
            1.47,
        ),
        [0.6, 0.5, 0.4, 0.2],
    ),
    held(
        "Acid bass",
        "A sharp bass that quacks at the start of every note. Turn Brightness and Squelch while it plays.",
        &plain(
            "bass-303",
            &[
                turns(BRIGHTNESS, Turns::Following(-3.0, 2.0)),
                live(SQUELCH, Live::Resonance, 0.0, 1.6),
                sets(FALLS, "filterAdsr.decay", 0.05, 2.0),
            ],
            0.78,
        ),
        [0.6, 0.5, 0.5, 0.15],
    ),
    held(
        "Rubbery acid",
        "The hollow brother of Acid bass, with a softer, more rubbery filter.",
        &Recipe {
            instrument: "bass-303",
            settings: &[
                ("wave", Setting::Word("square")),
                ("filterType", Setting::Word("diode")),
            ],
            knobs: &[
                turns(BRIGHTNESS, Turns::Following(-2.5, 2.0)),
                live(SQUELCH, Live::Resonance, 0.0, 1.6),
                sets(FALLS, "filterAdsr.decay", 0.05, 2.0),
            ],
            level: 0.617,
        },
        [0.4, 0.6, 0.6, 0.15],
    ),
    held(
        "Drifting saws",
        "Eight buzzing waves that wander around their note, like a slow crowd.",
        &plain(
            "swarm",
            &[
                SPREAD,
                live(BRIGHTNESS, Live::Filter, -4.0, 2.0),
                sets(between("Drift", "Calm", "Restless"), "speed", 0.0, 1.0),
            ],
            3.21,
        ),
        [0.4, 0.67, 0.5, 0.5],
    ),
    held(
        "Filter synth",
        "Two buzzing waves and a filter that opens on every note.",
        &plain(
            "subsynth",
            &[
                live(BRIGHTNESS, Live::Filter, -2.0, 4.0),
                sets(OPENING, "filter.envDepth", 0.0, 6_000.0),
                SPREAD,
            ],
            2.27,
        ),
        [0.35, 0.4, 0.4, 0.3],
    ),
    held(
        "Moving waves",
        "A wave that slowly turns into another, from soft to buzzing and back.",
        &plain(
            "wavetable",
            &[
                live(BRIGHTNESS, Live::Filter, -4.0, 1.5),
                sets(EDGE, "filter.Q", -3.0, 20.0),
                SPREAD,
            ],
            2.54,
        ),
        [0.7, 0.2, 0.5, 0.5],
    ),
    held(
        "Drifting pad",
        "Six waves that slowly open up. For long chords.",
        &Recipe {
            instrument: "pad",
            settings: &[("envelope.attack", Setting::Number(0.01))],
            knobs: &[live(BRIGHTNESS, Live::Filter, -1.5, 4.0), SPREAD, BEGINS],
            level: 2.45,
        },
        [0.4, 0.4, 0.8, 0.75],
    ),
    drum(
        "Crunching kick",
        "A kick that is pressed until it crunches, for hard and fast music. Lower keys make it lower.",
        &plain(
            "kickHardcore",
            &[
                sets(GRIT, "drive", 1.0, 40.0).in_places(8),
                length("decay", 0.12, 1.2).in_places(10),
                // The only one of the three that is a pitch.
                sets(DROP, "startFreq", 80.0, 3_000.0),
            ],
            0.45,
        ),
        [0.7, 0.45, 0.65, 0.5],
    ),
    drum(
        "Round kick",
        "A plain, soft kick without a click. Lower keys make it lower.",
        &plain(
            "kick",
            &[
                sets(FALLS, "synth.pitchDrop", 0.02, 0.5),
                length("decay", 0.1, 1.5),
            ],
            0.85,
        ),
        [0.5, 0.46, 0.5, 0.5],
    ),
    drum(
        "Deep snare",
        "The snare of an old drum machine: two low tones and a rattle to mix.",
        &plain(
            "snare808",
            &[
                sets(BRIGHTNESS, "brightness", 0.0, 0.6).in_places(12),
                length("decay", 0.08, 1.2).in_places(12),
                sets(RATTLE, "snappy", 0.0, 1.0).in_places(12),
            ],
            3.56,
        ),
        [0.8, 0.4, 0.5, 0.5],
    ),
    drum(
        "Crisp snare",
        "A short snare that is mostly hiss.",
        &plain(
            "snare",
            &[
                sets(BRIGHTNESS, "tone", 800.0, 12_000.0),
                length("decay", 0.05, 0.8),
            ],
            2.83,
        ),
        [0.68, 0.32, 0.5, 0.5],
    ),
    drum(
        "Dusty clap",
        "The clap of an old drum machine, darker and with more room behind it than Clap.",
        &plain(
            "clap808",
            &[
                sets(BRIGHTNESS, "tone", 400.0, 4_000.0),
                length("decay", 0.1, 3.0),
            ],
            3.27,
        ),
        [0.3, 0.65, 0.5, 0.5],
    ),
    drum(
        "Humming tom",
        "A round tom that hums on. Play a few keys for a roll from high to low.",
        &plain(
            "tom808",
            &[
                sets(DROP, "pitchFrom", 0.0, 24.0),
                length("decay", 0.1, 2.5),
            ],
            1.75,
        ),
        [0.1, 0.5, 0.5, 0.5],
    ),
    drum(
        "Tall conga",
        "A conga that is hit in the middle, so that it sings.",
        &plain(
            "conga808",
            &[
                sets(DROP, "pitchFrom", 0.0, 24.0),
                length("decay", 0.07, 1.5),
            ],
            1.35,
        ),
        [0.0, 0.62, 0.5, 0.5],
    ),
    drum(
        "Wooden rim",
        "A dry knock on the rim of a drum, with a hollow tone in it.",
        &plain(
            "rimshot808",
            &[tone(1.0, 7.0), length("decay", 0.006, 0.12)],
            1.86,
        ),
        [0.55, 0.3, 0.5, 0.5],
    ),
    drum(
        "Claves",
        "Two hard sticks against each other: a short, high ping.",
        &plain("claves808", &[length("decay", 0.015, 0.4)], 2.44),
        [0.35, 0.5, 0.5, 0.5],
    ),
    drum(
        "Dry maracas",
        "A short burst of seeds in a ball, drier than Shaker.",
        &plain(
            "maracas808",
            &[tone(2.0, 8.0), length("decay", 0.015, 0.3)],
            2.16,
        ),
        [0.55, 0.3, 0.5, 0.5],
    ),
    drum(
        "Buzzing cymbal",
        "The metal buzz of an old drum machine, for the start of something new.",
        &plain(
            "cymbal808",
            &[
                sets(BRIGHTNESS, "brightness", 0.0, 1.0),
                length("decay", 0.3, 6.0),
            ],
            1.32,
        ),
        [0.5, 0.6, 0.5, 0.5],
    ),
    drum(
        "Tin hat",
        "A thin, buzzing hat, closed and very short.",
        &plain(
            "hihat808",
            &[tone(2.0, 8.0), length("decay", 0.02, 0.4)],
            11.0,
        ),
        [0.95, 0.4, 0.5, 0.5],
    ),
    drum(
        "Open tin hat",
        "The same thin hat, left to ring. For between the beats.",
        &plain(
            "hihatopen808",
            &[tone(2.0, 8.0), length("decay", 0.1, 2.0)],
            2.94,
        ),
        [0.95, 0.45, 0.5, 0.5],
    ),
    drum(
        "Whispering hat",
        "A soft hat made of noise, that stays behind the others.",
        &plain("hihat", &[tone(2.0, 8.0), length("decay", 0.02, 0.6)], 8.23),
        [0.55, 0.4, 0.5, 0.5],
    ),
    held(
        "Plain synth",
        "One wave and one filter. A good place to start when you want to make your own.",
        &Recipe {
            instrument: "synth",
            settings: &[("filter.frequency", Setting::Number(1_500.0))],
            knobs: &[
                one_of("Wave", "wave", &["Saw", "Square"], &["sawtooth", "square"]),
                live(BRIGHTNESS, Live::Filter, -2.5, 3.5),
                sets(EDGE, "filter.Q", 0.0, 24.0),
            ],
            level: 2.1,
        },
        [0.245, 0.6, 0.45, 0.3],
    ),
    held(
        "Quick synth",
        "A soft, hollow note that is gone at once. For fast patterns.",
        &Recipe {
            instrument: "arp",
            settings: &[
                ("wave", Setting::Word("square")),
                ("envelope.sustain", Setting::Number(0.0)),
                ("filter.frequency", Setting::Number(1_500.0)),
            ],
            knobs: &[
                live(BRIGHTNESS, Live::Filter, -2.5, 3.5),
                length("envelope.decay", 0.08, 3.0),
                sets(EDGE, "filter.Q", 0.0, 24.0),
            ],
            level: 3.15,
        },
        [0.6, 0.45, 0.3, 0.2],
    ),
    held(
        "Clanging lead",
        "Two waves that bend each other out of tune, like a struck pipe that goes on.",
        &plain(
            "fmsynth",
            &[
                live(BRIGHTNESS, Live::Bending, 0.0, 3.0),
                sets(FALLS, "modAdsr.decay", 0.05, 4.0),
                sets(TOUCH, "touch", 0.0, 1.5),
            ],
            2.33,
        ),
        [0.33, 0.4, 0.5, 0.4],
    ),
    held(
        "Growling lead",
        "One wave that bends itself until it growls. Hard keys growl more.",
        &plain(
            "dx7-lead",
            &[
                live(BRIGHTNESS, Live::Bending, 0.0, 3.0),
                sets(GRIT, "feedback", 0.0, 1.0),
                sets(TOUCH, "touch", 0.0, 1.0),
            ],
            2.6,
        ),
        [0.5, 0.8, 0.5, 0.3],
    ),
    held(
        "Folding wave",
        "A pure wave that is folded like paper, more at the start of a note than later.",
        &plain(
            "folded",
            &[
                live(BRIGHTNESS, Live::Bending, 0.0, 3.0),
                sets(LEAN, "lean", 0.0, 1.0),
                sets(CLOSING, "sweep", 0.0, 1.0),
            ],
            2.09,
        ),
        [0.4, 0.3, 0.6, 0.35],
    ),
    held(
        "Singing saw",
        "A pure tone that trembles, like a bowed saw or a theremin.",
        &plain(
            "theremin",
            &[
                turns(
                    between("Vibrato", "None", "Deep"),
                    Turns::Setting("vibratoDepth", 0.0, 80.0),
                ),
                sets(between("Speed", "Slow", "Fast"), "vibratoRate", 2.0, 9.0),
                BEGINS,
            ],
            2.66,
        ),
        [0.25, 0.6, 0.4, 0.4],
    ),
    held(
        "Noise",
        "Plain noise through a filter. Turn Brightness while you hold a key to rise into the next part.",
        &Recipe {
            instrument: "noise",
            settings: &[("filter.frequency", Setting::Number(2_000.0))],
            knobs: &[
                live(BRIGHTNESS, Live::Filter, -4.0, 3.0),
                sets(between("Whistle", "Little", "Lots"), "filter.Q", 0.0, 26.0),
                BEGINS,
            ],
            level: 2.74,
        },
        [0.65, 0.3, 0.3, 0.4],
    ),
    held(
        "Old strings",
        "The strings of an old keyboard, with a slow shimmer.",
        &Recipe {
            instrument: "stringmachine",
            settings: &[("envelope.attack", Setting::Number(0.01))],
            knobs: &[
                live(BRIGHTNESS, Live::Filter, -3.0, 2.0),
                sets(between("Low end", "Thin", "Heavy"), "cello", 0.0, 1.0),
                BEGINS,
            ],
            level: 2.05,
        },
        [0.6, 0.0, 0.7, 0.6],
    ),
    held(
        "Round guitar",
        "A guitar with steel strings, plucked near the middle.",
        &plain("acoustic-guitar", LONG_STRING, 2.86),
        [0.8, 0.68, 0.0, 0.35],
    ),
    held(
        "Bright guitar",
        "An electric guitar without an amplifier, plucked close to its end.",
        &plain("guitar", LONG_STRING, 4.0),
        [0.9, 0.64, 0.0, 0.35],
    ),
    held(
        "Soft bass guitar",
        "A bass that is plucked with a finger. Play it low.",
        &plain("bass-guitar", LONG_STRING, 3.09),
        [0.65, 0.54, 0.0, 0.25],
    ),
    held(
        "Plucked keys",
        "A keyboard that plucks thin strings, sharp and funky. It stops as soon as you let go.",
        &plain("clavinet", LONG_STRING, 5.1),
        [1.0, 0.74, 0.0, 0.05],
    ),
    held(
        "Hollow string",
        "A string that is plucked in the middle, so that it sounds hollow.",
        &plain("karplus", SHORT_STRING, 2.47),
        [0.8, 0.74, 0.0, 0.35],
    ),
    held(
        "Short pluck",
        "A small, dry string for fast patterns.",
        &plain("pluck", SHORT_STRING, 5.2),
        [0.8, 0.6, 0.0, 0.2],
    ),
    held(
        "Warm electric piano",
        "Metal bars that are struck next to a magnet. Low and loud it growls a little.",
        &plain("rhodes", LONG_STRING, 3.57),
        [0.75, 0.75, 0.0, 0.35],
    ),
    held(
        "Barking electric piano",
        "Steel reeds that are struck next to a magnet. It barks when you play it low.",
        &plain("wurlitzer", LONG_STRING, 4.6),
        [0.85, 0.6, 0.0, 0.3],
    ),
    held(
        "Drawbar organ",
        "An electric organ for jazz and gospel, set round and full.",
        &plain("hammond", BLOWN, 2.39),
        [0.85, 0.15, 0.0, 0.1],
    ),
    held(
        "Struck bar",
        "A bar of wood, metal or steel that is hit with a mallet, from soft to hard.",
        &plain(
            "mallet",
            &[
                one_of(
                    "Kind",
                    "kind",
                    &["Wood", "Metal", "Steel"],
                    &["marimba", "vibraphone", "glockenspiel"],
                ),
                sets(BRIGHTNESS, "hardness", 0.0, 1.0),
                sets(RING, "ring", 0.0, 1.0),
            ],
            3.41,
        ),
        [0.163, 0.5, 0.5, 0.6],
    ),
    held(
        "Proud trumpet",
        "A trumpet that is played with force.",
        &plain("trumpet", BLOWN, 2.27),
        [0.95, 0.2, 0.1, 0.2],
    ),
    held(
        "Round trombone",
        "A trombone, broad and friendly.",
        &plain("trombone", BLOWN, 2.46),
        [0.8, 0.15, 0.2, 0.2],
    ),
    held(
        "Dark horn",
        "A horn from far behind in the orchestra.",
        &plain("french-horn", BLOWN, 2.68),
        [0.2, 0.1, 0.4, 0.4],
    ),
    held(
        "Mellow horn",
        "Between a trumpet and a horn, soft at its edges. Good for slow melodies.",
        &plain("flugelhorn", BLOWN, 2.59),
        [0.7, 0.3, 0.25, 0.3],
    ),
    held(
        "Buzzing reed",
        "A buzz through a narrow filter, like a cheap saxophone. Best in the middle of the keys.",
        &plain(
            "sax",
            &[live(BRIGHTNESS, Live::Filter, -1.5, 2.0), VIBRATO, BEGINS],
            3.31,
        ),
        [0.45, 0.25, 0.1, 0.15],
    ),
    held(
        "Tuned rain",
        "Drops that ring at the note of the key. It is a little different on every note.",
        &plain(
            "rain",
            &[
                live(between("Drops", "Few", "Many"), Live::Drive, 0.1, 2.0),
                live(BRIGHTNESS, Live::Filter, -3.0, 3.0),
                sets(NOTE, "ring", 0.0, 1.0),
            ],
            5.31,
        ),
        [0.5, 0.5, 0.5, 0.6],
    ),
    held(
        "Gusty wind",
        "Air that comes and goes in gusts, with a whistle at the note of the key.",
        &Recipe {
            instrument: "wind",
            settings: &[("envelope.attack", Setting::Number(0.05))],
            knobs: &[
                live(BRIGHTNESS, Live::Filter, -3.0, 3.0),
                live(between("Gusts", "None", "Strong"), Live::Drive, 0.0, 2.0),
                sets(between("Whistle", "Little", "Lots"), "whistle", 0.0, 1.0),
            ],
            level: 6.3,
        },
        [0.5, 0.5, 0.5, 0.7],
    ),
];
