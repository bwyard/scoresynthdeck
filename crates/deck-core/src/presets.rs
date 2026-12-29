use crate::fm::STRETCH;
use crate::shape::Shape;
use crate::sounds::{SOUNDS, Sound, sound_at};
use crate::synth::{KNOBS, Part};

/// A sound that is ready to play: one of the synths, with its knobs and its shape set.
#[derive(Clone, Copy, Debug)]
pub struct Preset {
    pub name: &'static str,
    /// Which of `SOUNDS` makes it.
    pub sound: u8,
    pub knobs: [f32; KNOBS],
    pub shape: Shape,
}

/// Sounds that belong together.
#[derive(Clone, Copy, Debug)]
pub struct Group {
    pub name: &'static str,
    pub families: &'static [Family],
}

/// Sounds of a group that are near to each other.
#[derive(Clone, Copy, Debug)]
pub struct Family {
    pub name: &'static str,
    /// These show as soon as somebody opens the group. No two of a group are alike.
    pub starters: &'static [Preset],
    /// These show when somebody opens the family.
    pub more: &'static [Preset],
}

/// A sound with its place in a group.
#[derive(Clone, Copy, Debug)]
pub struct Placed {
    pub preset: &'static Preset,
    pub family: &'static str,
    pub is_starter: bool,
}

impl Group {
    /// In the order of the screen, which the knobs and the buttons go through too: first what shows at once.
    pub fn placed(&self) -> impl Iterator<Item = Placed> + Clone + use<> {
        let families = self.families;
        [true, false].into_iter().flat_map(move |is_starter| {
            families.iter().flat_map(move |family| {
                let presets = if is_starter {
                    family.starters
                } else {
                    family.more
                };
                presets.iter().map(move |preset| Placed {
                    preset,
                    family: family.name,
                    is_starter,
                })
            })
        })
    }

    pub fn presets(&self) -> impl Iterator<Item = &'static Preset> + Clone + use<> {
        self.placed().map(|placed| placed.preset)
    }
}

/// Whether a switch is on for somebody who begins now. When `On` becomes `Off` later, it stays on for everybody who
/// ever touched a switch or has something with one of its synths. The window sees to that.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Starts {
    On,
    Off,
}

/// Synths that somebody turns on or off together. Off only hides their sounds where somebody looks for one.
#[derive(Clone, Copy, Debug)]
pub struct Switch {
    /// What is kept in the settings of somebody, so it never changes.
    pub id: &'static str,
    pub name: &'static str,
    pub about: &'static str,
    pub starts: Starts,
    /// Their places in `SOUNDS`.
    pub synths: &'static [u8],
}

const FM: &str = "fm";
const BEEPBOX: &str = "beepbox";
const BIG: &str = "big";
const DANCE: &str = "dance";
const WAVES: &str = "waves";
const STRUCK: &str = "struck";
const GAMES: &str = "games";
const WEATHER: &str = "weather";
const DRUMS: &str = "drums";

/// Every synth has its place in exactly one of these. Without one, nothing builds.
pub const SWITCHES: [Switch; 9] = [
    switch(
        FM,
        "FM synths",
        "Pianos, organs, strings, glassy pads",
        Starts::On,
        &[0, 1, 2, 3, 31],
    ),
    switch(
        BEEPBOX,
        "BeepBox FM",
        "Guitars, saxophones, flutes and more",
        Starts::On,
        &[BEEPBOX_FM],
    ),
    switch(
        BIG,
        "Big synths",
        "Big mono, Little mono, Warm poly, Royal poly",
        Starts::On,
        &[BIG_MONO, WARM_POLY, LITTLE_MONO, ROYAL_POLY],
    ),
    switch(
        DANCE,
        "Dance synths",
        "Supersaw, Hoover, House piano",
        Starts::On,
        &[24, 25, 26, 27, 28, 29, 30, 55, 56, 57, 58, 59],
    ),
    switch(
        WAVES,
        "Old and strange waves",
        "Leads, chords and bent waves",
        Starts::On,
        &[
            4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 16, 60, 61, 62, 77, 78, 79, 80, 81, 82, 84,
        ],
    ),
    switch(
        STRUCK,
        "Strings, bars and pipes",
        "Plucked, bowed, struck and blown",
        Starts::On,
        &[
            19, 20, 32, 33, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 102, 103,
            104, 105, 106,
        ],
    ),
    switch(
        GAMES,
        "Game chips",
        "Beeps, lasers, jumps",
        Starts::On,
        &[14, POCKET_CHIP],
    ),
    switch(
        WEATHER,
        "Wind, rain and robots",
        "Weather, and voices that say words",
        Starts::On,
        &[15, 17, 18, 83, 100, 101],
    ),
    switch(
        DRUMS,
        "Drum machines",
        "Kicks, snares, hats and hand drums",
        Starts::On,
        &[
            21, 22, 23, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 63, 64, 65, 66,
            67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 107, 108, 109, 110, 111, 112, 113, 114, 115,
            116, 117, 118, 119,
        ],
    ),
];

const _: () = {
    let mut sound = 0;
    while sound < SOUNDS.len() {
        let places = switches_with(&SWITCHES, sound);
        assert!(places > 0, "a synth is in none of the SWITCHES");
        assert!(places == 1, "a synth is in more than one of the SWITCHES");
        sound += 1;
    }
};

const fn switches_with(mut switches: &[Switch], sound: usize) -> usize {
    let mut found = 0;
    while let [switch, others @ ..] = switches {
        let mut synths = switch.synths;
        while let [synth, more @ ..] = synths {
            if *synth as usize == sound {
                found += 1;
            }
            synths = more;
        }
        switches = others;
    }
    found
}

/// The switch of a synth, or nothing for a sample.
pub fn switch_of(sound: u8) -> Option<&'static Switch> {
    SWITCHES
        .iter()
        .find(|switch| switch.synths.contains(&sound))
}

const BIG_MONO: u8 = 49;
const WARM_POLY: u8 = 50;
const POCKET_CHIP: u8 = 51;
const LITTLE_MONO: u8 = 52;
const ROYAL_POLY: u8 = 53;
const BEEPBOX_FM: u8 = 54;

type Setting = (u8, [f32; KNOBS]);

/// How far a knob may be from its place and still be the same sound.
const CLOSE: f32 = 0.002;

/// The middle of a place in a list, on its dial.
const fn middle(at: u8, count: u8) -> f32 {
    (at as f32 + 0.5) / (count as f32 * STRETCH)
}

/// One of the 32 sounds of an FM synth.
const fn fm(sound: u8, at: u8) -> Setting {
    (sound, [middle(at, 32), 0.5, 0.5, 0.5])
}

const fn own(sound: u8, knobs: [f32; KNOBS]) -> Setting {
    (sound, knobs)
}

/// One of the waves of Big mono, with its other knobs.
const fn big(waves: u8, [brightness, punch, glide]: [f32; 3]) -> Setting {
    (BIG_MONO, [middle(waves, 6), brightness, punch, glide])
}

/// One of the waves of Warm poly, with its other knobs.
const fn warm(wave: u8, [brightness, swirl, fades]: [f32; 3]) -> Setting {
    (WARM_POLY, [middle(wave, 5), brightness, swirl, fades])
}

/// One of the waves of Pocket chip, with its other knobs.
const fn chip(wave: u8, [thick, sweep, length]: [f32; 3]) -> Setting {
    (POCKET_CHIP, [middle(wave, 9), thick, sweep, length])
}

/// One of the waves of Little mono, with its other knobs.
const fn little(waves: u8, [brightness, squelch, glide]: [f32; 3]) -> Setting {
    (LITTLE_MONO, [middle(waves, 7), brightness, squelch, glide])
}

/// One of the waves of Royal poly, with its other knobs.
const fn royal(waves: u8, [brightness, apart, punch]: [f32; 3]) -> Setting {
    (ROYAL_POLY, [middle(waves, 7), brightness, apart, punch])
}

/// One of the sounds of `BeepBox` FM, as it is in `BeepBox`.
const fn four(at: u8, name: &'static str) -> Preset {
    preset(name, (BEEPBOX_FM, [middle(at, 91), 0.5, 0.5, 0.5]))
}

/// The same sound, which takes a while to begin.
const fn rising(attack: f32, preset: Preset) -> Preset {
    Preset {
        shape: Shape {
            attack,
            ..preset.shape
        },
        ..preset
    }
}

const fn preset(name: &'static str, (sound, knobs): Setting) -> Preset {
    Preset {
        name,
        sound,
        knobs,
        shape: Shape::PLAIN,
    }
}

/// A sound with its own name and knobs. None has the number of one that is not there, which has no name either.
const fn as_it_comes(sound: u8) -> Preset {
    match SOUNDS.split_at(sound as usize) {
        (_, [it, ..]) => preset(it.name, own(sound, it.knobs)),
        _ => preset("", own(sound, [0.0; KNOBS])),
    }
}

/// The settings of these were worked out from the sounds of `BeepBox`. `docs/beepbox.md` says how near they are.
const fn from_beepbox(
    name: &'static str,
    (sound, knobs): Setting,
    [attack, cutoff, resonance]: [f32; 3],
) -> Preset {
    Preset {
        name,
        sound,
        knobs,
        shape: Shape {
            attack,
            cutoff,
            resonance,
            ..Shape::PLAIN
        },
    }
}

/// Where the sound with this name is, or behind the last one when there is none.
const fn place_of(name: &str) -> u8 {
    let mut place = 0;
    let mut rest: &[Sound] = &SOUNDS;
    while let [sound, others @ ..] = rest {
        if is_same(sound.name, name) {
            return place;
        }
        place += 1;
        rest = others;
    }
    place
}

const fn is_same(a: &str, b: &str) -> bool {
    let (mut a, mut b) = (a.as_bytes(), b.as_bytes());
    while let ([x, xs @ ..], [y, ys @ ..]) = (a, b) {
        if *x != *y {
            return false;
        }
        (a, b) = (xs, ys);
    }
    a.is_empty() && b.is_empty()
}

const fn as_the_sound_is(sound: &str) -> Preset {
    as_it_comes(place_of(sound))
}

const fn more(name: &'static str, sound: &str, knobs: [f32; KNOBS]) -> Preset {
    preset(name, own(place_of(sound), knobs))
}

const fn switch(
    id: &'static str,
    name: &'static str,
    about: &'static str,
    starts: Starts,
    synths: &'static [u8],
) -> Switch {
    Switch {
        id,
        name,
        about,
        starts,
        synths,
    }
}

const fn group(name: &'static str, families: &'static [Family]) -> Group {
    Group { name, families }
}

/// First what shows at once, and then what shows when the family is opened.
const fn family(
    name: &'static str,
    starters: &'static [Preset],
    more: &'static [Preset],
) -> Family {
    Family {
        name,
        starters,
        more,
    }
}

/// A new sound goes in one of these families, and a new synth in `SWITCHES` too. Nothing else has to know.
pub const GROUPS: [Group; 10] = [
    group(
        "Keys",
        &[
            family(
                "Pianos",
                &[
                    preset("Grand piano", fm(1, 9)),
                    preset("Soft piano", fm(1, 8)),
                    as_it_comes(30),
                ],
                &[preset("Concert piano", fm(1, 10))],
            ),
            family(
                "Electric pianos",
                &[
                    preset("Electric piano", fm(1, 0)),
                    preset("Glassy electric piano", fm(1, 2)),
                ],
                &[
                    preset("Bright electric piano", fm(1, 1)),
                    preset("Old electric piano", fm(1, 4)),
                    four(4, "FM electric piano"),
                    as_the_sound_is("Warm electric piano"),
                    more(
                        "Dark electric piano",
                        "Warm electric piano",
                        [0.2, 0.75, 0.0, 0.35],
                    ),
                    more(
                        "Seasick electric piano",
                        "Warm electric piano",
                        [0.4, 0.8, 0.7, 0.45],
                    ),
                    as_the_sound_is("Barking electric piano"),
                    more(
                        "Short electric piano",
                        "Barking electric piano",
                        [0.85, 0.35, 0.0, 0.15],
                    ),
                ],
            ),
            family(
                "Clavinets",
                &[
                    preset("Harpsichord", fm(1, 14)),
                    preset("Funky clavinet", fm(1, 7)),
                ],
                &[
                    preset("Soft clavinet", fm(1, 15)),
                    preset("Synth clavinet", fm(1, 6)),
                    four(5, "FM clavinet"),
                    as_the_sound_is("Plucked keys"),
                    more("Muted keys", "Plucked keys", [0.75, 0.5, 0.0, 0.05]),
                ],
            ),
            family(
                "Organs",
                &[
                    preset("Jazz organ", fm(2, 1)),
                    preset("Sixties organ", fm(2, 3)),
                    preset("Church organ", fm(2, 5)),
                ],
                &[
                    preset("Electric organ", fm(2, 2)),
                    four(35, "Rock organ"),
                    four(34, "Percussive organ"),
                    four(3, "FM organ"),
                    preset("Big church organ", fm(2, 7)),
                    four(36, "Pipe organ"),
                    as_the_sound_is("Drawbar organ"),
                    more("Swaying organ", "Drawbar organ", [0.85, 0.5, 0.0, 0.1]),
                    more("Hidden organ", "Drawbar organ", [0.25, 0.3, 0.6, 0.45]),
                ],
            ),
            family(
                "Synth keys",
                &[
                    preset("Soft keys", warm(1, [0.3, 0.35, 0.35])),
                    preset("Shining keys", royal(0, [0.35, 0.4, 0.65])),
                ],
                &[
                    preset("Glowing keys", warm(0, [0.5, 0.6, 0.4])),
                    preset("Hollow keys", royal(1, [0.3, 0.35, 0.6])),
                ],
            ),
        ],
    ),
    group(
        "Bells and bars",
        &[
            family(
                "Bars",
                &[
                    preset("Vibraphone", fm(1, 18)),
                    preset("Marimba", fm(1, 17)),
                    preset("Xylophone", fm(1, 16)),
                    preset("Glockenspiel", fm(1, 19)),
                ],
                &[
                    four(8, "FM vibraphone"),
                    four(9, "FM marimba"),
                    four(11, "FM xylophone"),
                    four(7, "FM glockenspiel"),
                    preset("Wooden bar", own(20, [0.27, 0.3, 0.25, 0.5])),
                    as_the_sound_is("Struck bar"),
                    more("Soft mallet", "Struck bar", [0.163, 0.15, 0.6, 0.6]),
                    more("Metal bar", "Struck bar", [0.49, 0.45, 0.6, 0.75]),
                    more("Steel bar", "Struck bar", [0.817, 0.6, 0.5, 0.7]),
                ],
            ),
            family(
                "Small bells",
                &[
                    preset("Music box", own(20, [0.27, 0.6, 0.6, 0.5])),
                    four(10, "Kalimba"),
                    preset("Wine glass", fm(0, 23)),
                ],
                &[
                    four(6, "Celesta"),
                    preset("Tiny bell", own(20, [0.3, 0.85, 0.6, 0.5])),
                    four(15, "Tinkling bell"),
                    preset("Pocket bell", chip(5, [0.0, 0.5, 0.85])),
                    preset("Short bell", own(20, [0.3, 0.6, 0.3, 0.4])),
                    preset("Soft bell", own(31, [middle(1, 5), 0.33, 0.5, 0.4])),
                    four(12, "Synth bell"),
                    four(14, "Crystal"),
                ],
            ),
            family(
                "Big bells",
                &[
                    preset("Handbells", fm(1, 21)),
                    preset("Big bell", fm(1, 20)),
                    preset("Tubular bells", fm(1, 22)),
                    preset("Gong", fm(1, 23)),
                ],
                &[
                    preset("Clanging bell", own(20, [0.8, 0.5, 0.8, 0.8])),
                    preset("Clanging metal", own(20, [0.9, 0.6, 0.7, 0.5])),
                ],
            ),
            family(
                "Steel pans",
                &[four(86, "Steel pan")],
                &[four(87, "Synth steel pan"), four(16, "Agogo bell")],
            ),
        ],
    ),
    group(
        "Plucked",
        &[
            family(
                "Guitars",
                &[
                    preset("Acoustic guitar", fm(1, 11)),
                    four(17, "Nylon guitar"),
                    preset("Steel string", own(19, [0.28, 0.7, 0.7, 0.5])),
                    preset("Muted string", own(19, [0.27, 0.4, 0.15, 0.5])),
                ],
                &[
                    four(18, "Muted guitar"),
                    four(31, "Guitar harmonics"),
                    as_the_sound_is("Round guitar"),
                    more("Sleepy guitar", "Round guitar", [0.45, 0.6, 0.2, 0.4]),
                    as_the_sound_is("Bright guitar"),
                    more("Damped guitar", "Bright guitar", [0.65, 0.38, 0.0, 0.15]),
                ],
            ),
            family(
                "Banjo, ukulele",
                &[four(26, "Banjo")],
                &[
                    four(27, "Ukulele"),
                    four(30, "Synth charango"),
                    as_the_sound_is("Mandolin"),
                    more("Old mandolin", "Mandolin", [0.6, 0.75, 0.8, 0.45]),
                ],
            ),
            family(
                "Harps, strings",
                &[
                    preset("Harp", own(19, [0.2, 0.5, 0.8, 0.5])),
                    four(23, "Pizzicato strings"),
                ],
                &[
                    four(24, "FM harp"),
                    as_the_sound_is("Hollow string"),
                    more("Dreamy string", "Hollow string", [0.6, 1.0, 0.35, 0.7]),
                ],
            ),
            family(
                "Koto, sitar",
                &[preset("Koto", fm(1, 13)), preset("Sitar", fm(1, 12))],
                &[
                    four(29, "FM koto"),
                    four(28, "Shamisen"),
                    four(25, "FM sitar"),
                    as_the_sound_is("Buzzing sitar"),
                    more("Clean sitar", "Buzzing sitar", [0.1, 0.3, 0.7, 0.5]),
                ],
            ),
            family(
                "Synth plucks",
                &[
                    preset("Soft pluck", own(19, [0.15, 0.25, 0.5, 0.5])),
                    preset("Bubble pluck", little(1, [0.2, 0.75, 0.0])),
                    preset("Diamond pluck", royal(2, [0.25, 0.45, 1.0])),
                ],
                &[
                    preset("Pocket pluck", chip(1, [0.0, 0.5, 0.72])),
                    preset("Synth pluck", own(31, [middle(4, 5), 0.4, 0.5, 0.3])),
                    as_the_sound_is("Short pluck"),
                    more("Dry pluck", "Short pluck", [0.6, 0.4, 0.0, 0.15]),
                    as_the_sound_is("Quick synth"),
                    more("Quick drop", "Quick synth", [0.45, 0.6, 0.7, 0.4]),
                ],
            ),
        ],
    ),
    group(
        "Bass",
        &[
            family(
                "Bass guitars",
                &[
                    preset("Electric bass", fm(0, 7)),
                    preset("Finger bass", fm(0, 6)),
                    four(20, "Slap bass"),
                ],
                &[
                    four(19, "Picked bass"),
                    four(1, "FM bass"),
                    as_the_sound_is("Soft bass guitar"),
                    more(
                        "Dull bass guitar",
                        "Soft bass guitar",
                        [0.4, 0.35, 0.0, 0.15],
                    ),
                ],
            ),
            family(
                "Deep, round",
                &[
                    preset("Pure bass", own(3, [0.5, 0.0, 0.5, 0.3])),
                    preset("Big bass", big(0, [0.28, 0.5, 0.0])),
                    as_it_comes(26),
                ],
                &[
                    preset("Round bass", own(31, [middle(2, 5), 0.33, 0.5, 0.2])),
                    preset("Smooth bass", big(2, [0.3, 0.15, 0.0])),
                    preset("Warm bass", warm(4, [0.25, 0.0, 0.2])),
                    preset("Dark bass", own(4, [0.2, 0.4, 0.2, 0.3])),
                    preset("Low bass", fm(0, 1)),
                    preset("Deep bass", fm(0, 4)),
                    preset("Solid bass", fm(0, 0)),
                ],
            ),
            family(
                "Bouncy",
                &[
                    preset("Punchy bass", big(4, [0.2, 0.9, 0.0])),
                    preset("Rubber bass", little(1, [0.12, 0.65, 0.15])),
                    preset("Squelchy bass", fm(0, 3)),
                ],
                &[
                    preset("Bouncy bass", little(3, [0.2, 0.45, 0.0])),
                    preset("Dance bass", little(4, [0.3, 0.35, 0.0])),
                    as_it_comes(27),
                    preset("Chewy bass", little(0, [0.2, 0.9, 0.2])),
                    preset("Sliding bass", big(3, [0.3, 0.7, 0.35])),
                    as_the_sound_is("Acid bass"),
                    more("Sleepy acid", "Acid bass", [0.38, 0.35, 0.85, 0.2]),
                    more("Screaming acid", "Acid bass", [0.6, 0.9, 0.55, 0.2]),
                    as_the_sound_is("Rubbery acid"),
                    more("Deep rubber", "Rubbery acid", [0.25, 0.75, 0.75, 0.2]),
                    more("Filter bass", "Filter synth", [0.15, 0.55, 0.3, 0.2]),
                ],
            ),
            family(
                "Buzzing",
                &[
                    preset("Synth bass", fm(0, 10)),
                    as_it_comes(25),
                    preset("Pocket bass", chip(3, [0.0, 0.5, 1.0])),
                ],
                &[
                    four(21, "Sharp synth bass"),
                    four(22, "Round synth bass"),
                    preset("Buzzy bass", own(5, [0.485, 0.5, 0.8, 0.3])),
                    preset("Wide bass", big(5, [0.35, 0.55, 0.0])),
                    preset("Pocket buzz bass", chip(4, [0.0, 0.5, 0.8])),
                    as_the_sound_is("Wobble bass"),
                    more("Slow wobble", "Wobble bass", [0.3, 0.55, 0.3, 0.2]),
                    more("Screaming wobble", "Wobble bass", [0.7, 0.6, 0.85, 0.15]),
                ],
            ),
        ],
    ),
    group(
        "Strings, brass",
        &[
            family(
                "One string",
                &[preset("Violin", own(32, [middle(0, 4), 0.4, 0.67, 0.35]))],
                &[
                    preset("Cello", own(32, [middle(2, 4), 0.4, 0.67, 0.4])),
                    four(37, "FM violin"),
                    four(41, "Fiddle"),
                    preset("Viola", own(32, [middle(1, 4), 0.45, 0.6, 0.35])),
                    four(38, "FM viola"),
                    four(39, "FM cello"),
                    preset("Double bass", own(32, [middle(3, 4), 0.5, 0.67, 0.4])),
                    four(40, "Contrabass"),
                ],
            ),
            family(
                "Many strings",
                &[
                    preset("String section", fm(2, 24)),
                    preset("Orchestra", fm(2, 28)),
                ],
                &[
                    preset("Soft strings", fm(2, 25)),
                    preset("Bright strings", fm(2, 26)),
                    preset("Dark strings", fm(2, 23)),
                    preset("Big strings", fm(2, 27)),
                    four(44, "Slow strings"),
                    four(45, "Thick strings"),
                    four(43, "FM strings"),
                    four(42, "Tremolo strings"),
                ],
            ),
            family(
                "Synth strings",
                &[preset("String machine", own(7, [0.045, 0.6, 0.4, 0.7]))],
                &[
                    from_beepbox(
                        "Synth strings",
                        own(5, [0.508, 0.045, 0.56, 0.53]),
                        [0.19, 0.539, 0.04],
                    ),
                    rising(0.3, preset("Silk strings", warm(2, [0.6, 0.8, 0.6]))),
                    rising(0.3, preset("Shimmering strings", royal(6, [0.6, 0.7, 0.0]))),
                    as_the_sound_is("Old strings"),
                    more("Heavy old strings", "Old strings", [0.55, 0.8, 0.75, 0.65]),
                    more("Quick old strings", "Old strings", [0.75, 0.0, 0.2, 0.3]),
                ],
            ),
            family(
                "Brass",
                &[
                    preset("Trumpet", fm(2, 31)),
                    preset("Brass", fm(2, 29)),
                    four(57, "Muted trumpet"),
                ],
                &[
                    four(58, "French horn"),
                    four(54, "FM trumpet"),
                    four(55, "Trombone"),
                    four(56, "Tuba"),
                    preset("Bright brass", fm(2, 30)),
                    four(59, "Brass section"),
                    as_the_sound_is("Proud trumpet"),
                    more("Lonely trumpet", "Proud trumpet", [0.45, 0.5, 0.45, 0.4]),
                    as_the_sound_is("Round trombone"),
                    more("Slow trombone", "Round trombone", [0.35, 0.35, 0.6, 0.4]),
                    as_the_sound_is("Dark horn"),
                    more("Hunting horn", "Dark horn", [1.0, 0.0, 0.05, 0.25]),
                    as_the_sound_is("Mellow horn"),
                ],
            ),
            family(
                "Synth brass",
                &[rising(
                    0.15,
                    preset("Soft brass", warm(0, [0.38, 0.25, 0.35])),
                )],
                &[
                    rising(0.1, preset("Royal brass", royal(0, [0.32, 0.45, 0.5]))),
                    four(60, "Synth brass"),
                    four(61, "Fading synth brass"),
                ],
            ),
            family(
                "Saxophones",
                &[four(63, "Alto sax")],
                &[
                    four(62, "Soprano sax"),
                    four(64, "Tenor sax"),
                    four(65, "Baritone sax"),
                    as_the_sound_is("Saxophone"),
                    more("Hollow saxophone", "Saxophone", [0.45, 0.4, 0.9, 0.3]),
                ],
            ),
            family(
                "Flutes",
                &[
                    preset("Flute", own(33, [middle(0, 2), 0.67, 0.3, 0.3])),
                    four(74, "Shakuhachi"),
                ],
                &[
                    four(2, "FM flute"),
                    four(72, "Airy flute"),
                    four(73, "Piccolo"),
                    from_beepbox("Ocarina", own(4, [0.6, 0.235, 0.5, 0.1]), [0.13, 1.0, 0.0]),
                    four(75, "Blown bottle"),
                    as_the_sound_is("Empty bottle"),
                    more("Windy bottle", "Empty bottle", [0.6, 0.85, 0.4, 0.4]),
                ],
            ),
            family(
                "Reeds",
                &[four(71, "Harmonica")],
                &[
                    preset("Clarinet", own(33, [middle(1, 2), 0.67, 0.2, 0.3])),
                    four(68, "Oboe"),
                    four(69, "English horn"),
                    four(70, "Bassoon"),
                    four(67, "Shehnai"),
                    as_the_sound_is("Buzzing reed"),
                    more("Nasal reed", "Buzzing reed", [0.7, 0.35, 0.1, 0.15]),
                ],
            ),
        ],
    ),
    group(
        "Leads",
        &[
            family(
                "Bright",
                &[
                    from_beepbox(
                        "Saw lead",
                        own(4, [0.2, 0.875, 0.25, 0.1]),
                        [0.0, 0.73, 0.0],
                    ),
                    as_it_comes(24),
                ],
                &[
                    preset("Bright lead", own(4, [0.1, 0.8, 0.0, 0.4])),
                    preset("Full lead", own(4, [0.7, 0.7, 0.5, 0.4])),
                    preset("Harsh lead", own(4, [0.0, 0.8, 0.0, 0.4])),
                    preset("Fat saw", own(5, [0.515, 0.5, 0.1, 0.4])),
                    four(90, "Buzz saw"),
                    preset("Huge lead", big(5, [0.75, 0.3, 0.0])),
                    as_the_sound_is("Plain synth"),
                    as_the_sound_is("Filter synth"),
                    more("Sweeping lead", "Filter synth", [0.4, 0.85, 0.5, 0.3]),
                    as_the_sound_is("Stab"),
                    more("Short stab", "Stab", [0.5, 0.3, 0.3, 0.1]),
                    more("Bright stab", "Stab", [0.75, 0.5, 0.6, 0.2]),
                ],
            ),
            family(
                "Soft",
                &[
                    preset("Soft lead", own(4, [0.2, 0.4, 0.5, 0.4])),
                    preset("Hollow lead", warm(1, [0.6, 0.3, 0.3])),
                ],
                &[
                    from_beepbox(
                        "Triangle wave",
                        own(10, [0.7, 1.0, 0.875, 0.1]),
                        [0.0, 0.85, 0.0],
                    ),
                    preset("Soft solo", big(2, [0.5, 0.0, 0.3])),
                    preset("Hollow solo", big(1, [0.45, 0.35, 0.25])),
                    preset("Breathy lead", little(6, [0.4, 0.5, 0.2])),
                    from_beepbox(
                        "Reedy lead",
                        own(5, [0.5, 0.25, 1.0, 0.1]),
                        [0.0, 0.805, 0.77],
                    ),
                    preset("Swirling lead", warm(3, [0.5, 1.0, 0.4])),
                    more("Hollow synth", "Plain synth", [0.735, 0.45, 0.05, 0.3]),
                    more("Clean lead", "Growling lead", [0.27, 0.1, 0.5, 0.3]),
                ],
            ),
            family(
                "Solos",
                &[
                    preset("Big solo", big(0, [0.62, 0.3, 0.25])),
                    preset("Cheeky lead", little(2, [0.45, 0.3, 0.2])),
                ],
                &[
                    as_it_comes(BIG_MONO),
                    preset("Singing solo", big(3, [0.5, 0.2, 0.3])),
                    as_it_comes(LITTLE_MONO),
                    preset("Tiny solo", little(1, [0.6, 0.15, 0.25])),
                    as_the_sound_is("Singing saw"),
                    more("Nervous saw", "Singing saw", [0.45, 0.95, 0.2, 0.3]),
                ],
            ),
            family(
                "Screaming",
                &[as_it_comes(29), as_it_comes(28)],
                &[
                    preset("Tearing lead", royal(5, [0.6, 0.3, 0.6])),
                    four(0, "FM twang"),
                    four(32, "FM overdrive"),
                    four(33, "FM distortion"),
                    as_the_sound_is("Growling lead"),
                    more("Whining synth", "Plain synth", [0.245, 0.55, 0.75, 0.3]),
                ],
            ),
            family(
                "Old synths",
                &[
                    preset("Old synth", fm(0, 13)),
                    preset("Fanfare", royal(3, [0.5, 0.4, 0.5])),
                ],
                &[
                    preset("Fat synth", fm(0, 16)),
                    preset("Spiral", fm(0, 18)),
                    preset("Bounce", fm(0, 31)),
                    four(66, "Synth sax"),
                    four(48, "Voice lead"),
                ],
            ),
            family(
                "Strange waves",
                &[preset("Glass wave", own(10, [0.2, 0.6, 0.4, 0.5]))],
                &[
                    preset("Paper wave", own(13, [0.4, 0.6, 0.5, 0.5])),
                    preset("Metal wave", own(3, [0.7, 0.6, 0.5, 0.5])),
                    preset("Bent wave", own(12, [0.6, 0.6, 0.5, 0.5])),
                    preset("Hills", own(11, [0.3, 0.6, 0.5, 0.5])),
                    as_the_sound_is("Moving waves"),
                    more("Whistling waves", "Moving waves", [0.55, 0.75, 0.3, 0.5]),
                    as_the_sound_is("Clanging lead"),
                    as_the_sound_is("Folding wave"),
                    more("Slanted wave", "Folding wave", [0.55, 0.9, 0.3, 0.35]),
                ],
            ),
            family(
                "Games",
                &[preset("Game beep", own(14, [0.045, 0.2, 0.2, 0.3]))],
                &[
                    preset("Game buzz", own(14, [0.045, 0.2, 0.8, 0.3])),
                    as_it_comes(POCKET_CHIP),
                    preset("Thin beep", chip(0, [0.0, 0.5, 1.0])),
                    preset("Wide beep", chip(1, [0.6, 0.5, 1.0])),
                    preset("Pocket voice", chip(6, [0.3, 0.5, 1.0])),
                ],
            ),
        ],
    ),
    group(
        "Soft pads",
        &[
            family(
                "Warm",
                &[
                    as_it_comes(WARM_POLY),
                    rising(0.45, preset("Velvet pad", warm(4, [0.28, 0.5, 0.8]))),
                    rising(0.55, preset("Morning pad", warm(2, [0.42, 0.6, 0.9]))),
                ],
                &[
                    preset("Warm pad", own(4, [0.1, 0.5, 0.3, 0.9])),
                    four(77, "Slow warm pad"),
                    rising(0.5, preset("Sunrise pad", royal(4, [0.4, 0.7, 0.0]))),
                    preset("Soft touch", fm(2, 13)),
                ],
            ),
            family(
                "Wide",
                &[
                    as_it_comes(ROYAL_POLY),
                    rising(0.4, preset("Wide pad", warm(3, [0.5, 1.0, 0.75]))),
                    preset("Swarm pad", own(6, [0.2, 0.3, 0.9, 0.9])),
                ],
                &[
                    rising(0.5, preset("Palace pad", royal(2, [0.35, 0.6, 0.1]))),
                    four(76, "New age pad"),
                    as_the_sound_is("Drifting pad"),
                    more("Bright drifting pad", "Drifting pad", [0.65, 0.6, 0.6, 0.7]),
                    as_the_sound_is("Drifting saws"),
                    more("Restless crowd", "Drifting saws", [0.7, 0.55, 0.9, 0.7]),
                ],
            ),
            family(
                "Glass, ice",
                &[
                    rising(0.45, preset("Glass pad", royal(6, [0.45, 0.8, 0.0]))),
                    preset("Ice", fm(2, 10)),
                ],
                &[four(79, "Bowed glass pad"), four(80, "Metallic pad")],
            ),
            family(
                "Voices",
                &[from_beepbox(
                    "Soft voice",
                    own(3, [0.508, 0.125, 0.0, 0.1]),
                    [0.13, 0.494, 0.0],
                )],
                &[
                    from_beepbox(
                        "Synth voice",
                        own(11, [0.87, 0.425, 0.0, 0.47]),
                        [0.09, 0.73, 0.8],
                    ),
                    four(78, "Space voice pad"),
                ],
            ),
            family(
                "Air, film",
                &[
                    preset("Clouds", fm(2, 15)),
                    preset("Planets", fm(2, 14)),
                    preset("Soundtrack", fm(2, 9)),
                ],
                &[
                    preset("Airy", fm(2, 20)),
                    preset("Floating", fm(2, 19)),
                    four(81, "Atmosphere"),
                    preset("Texture", fm(2, 18)),
                    four(84, "Flutter pad"),
                    four(85, "Feedback pad"),
                    preset("Old film", fm(2, 22)),
                    more("Slow waves", "Moving waves", [0.45, 0.2, 0.8, 0.85]),
                ],
            ),
        ],
    ),
    group(
        "Chords",
        &[
            family(
                "Synth chords",
                &[
                    preset("Happy chord", own(8, [0.936, 0.4, 0.4, 0.6])),
                    preset("Sad chord", own(8, [0.312, 0.4, 0.4, 0.6])),
                    preset("Dreamy chord", own(8, [0.847, 0.4, 0.4, 0.7])),
                    preset("Cool chord", own(8, [0.401, 0.4, 0.4, 0.6])),
                    preset("Jazzy chord", own(8, [0.49, 0.4, 0.4, 0.6])),
                    preset("Open chord", own(8, [0.134, 0.4, 0.4, 0.6])),
                    preset("Waiting chord", own(8, [0.223, 0.4, 0.4, 0.6])),
                ],
                &[],
            ),
            family(
                "String chords",
                &[
                    preset("Happy strings", own(7, [0.936, 0.6, 0.4, 0.8])),
                    preset("Sad strings", own(7, [0.312, 0.6, 0.4, 0.8])),
                ],
                &[],
            ),
            family(
                "Game chords",
                &[
                    preset("Happy game", own(14, [0.936, 0.4, 0.5, 0.4])),
                    preset("Sad game", own(14, [0.312, 0.4, 0.5, 0.4])),
                ],
                &[],
            ),
        ],
    ),
    group(
        "Effects",
        &[
            family(
                "Voices, robots",
                &[
                    preset("Singing robot", own(15, [0.1, 0.5, 0.3, 0.4])),
                    preset("Counting robot", own(15, [0.585, 0.5, 0.3, 0.4])),
                    preset("Buzzing voice", own(16, [0.4, 0.4, 0.5, 0.5])),
                ],
                &[
                    preset("Deep robot", own(15, [0.1, 0.15, 0.3, 0.4])),
                    preset("Squeaky robot", own(15, [0.1, 0.85, 0.3, 0.4])),
                    four(49, "Tiny robot"),
                    four(50, "Yowling voice"),
                    four(51, "Squeaky mouse"),
                ],
            ),
            family(
                "Games, space",
                &[
                    preset("Laser", chip(1, [0.0, 0.1, 0.7])),
                    preset("Jump", chip(2, [0.0, 0.85, 0.65])),
                    preset("Falling star", chip(5, [0.5, 0.25, 0.95])),
                    preset("Explosion", chip(7, [0.0, 0.15, 0.94])),
                ],
                &[
                    four(83, "Sci-fi"),
                    four(82, "Goblins"),
                    preset("Broken radio", chip(8, [0.8, 0.5, 1.0])),
                    four(89, "Telephone ring"),
                ],
            ),
            family(
                "Weather",
                &[
                    preset("Wind", own(17, [0.5, 0.8, 0.3, 0.5])),
                    preset("Storm", own(17, [0.1, 0.9, 0.1, 0.8])),
                    preset("Rain", own(18, [0.6, 0.6, 0.6, 0.6])),
                ],
                &[
                    preset("Howling wind", own(17, [0.5, 0.8, 0.9, 0.7])),
                    preset("Drizzle", own(18, [0.6, 0.25, 0.6, 0.6])),
                    preset("Heavy rain", own(18, [0.6, 0.95, 0.6, 0.6])),
                    as_the_sound_is("Tuned rain"),
                    more("Ringing drops", "Tuned rain", [0.15, 0.6, 0.95, 0.7]),
                    as_the_sound_is("Gusty wind"),
                    more("Whistling wind", "Gusty wind", [0.5, 0.8, 1.0, 0.8]),
                    as_the_sound_is("Noise"),
                    more("Rising noise", "Noise", [0.75, 0.2, 0.9, 0.3]),
                    more("Whistling noise", "Noise", [0.5, 0.85, 0.4, 0.4]),
                ],
            ),
            family(
                "Drops, hits",
                &[four(13, "Raindrop"), four(46, "Orchestra hit")],
                &[
                    four(52, "Gumdrop"),
                    four(53, "Echo drop"),
                    four(47, "Short orchestra hit"),
                ],
            ),
            family(
                "Everyday things",
                &[as_the_sound_is("Referee whistle")],
                &[
                    more("Clear whistle", "Referee whistle", [0.6, 0.1, 0.0, 0.4]),
                    as_the_sound_is("Drinks can"),
                    as_the_sound_is("Coin in a mug"),
                    as_the_sound_is("Breaking sticks"),
                    as_the_sound_is("Step in snow"),
                    as_the_sound_is("Step on gravel"),
                ],
            ),
        ],
    ),
    group(
        "Drums",
        &[
            family(
                "Kicks",
                &[
                    preset("Kick", own(21, [0.4, 0.5, 0.5, 0.5])),
                    as_it_comes(35),
                ],
                &[
                    as_it_comes(34),
                    preset("Deep kick", own(21, [0.3, 0.3, 0.8, 0.5])),
                    preset("Hard kick", own(21, [0.9, 0.7, 0.4, 0.5])),
                    preset("Long kick", own(21, [0.7, 0.7, 0.8, 0.5])),
                    as_it_comes(36),
                    preset("Pocket kick", chip(3, [0.0, 0.05, 0.68])),
                    four(88, "Synth kick"),
                    as_the_sound_is("Crunching kick"),
                    more("Broken kick", "Crunching kick", [1.0, 0.7, 0.9, 0.5]),
                    as_the_sound_is("Round kick"),
                    more("Long round kick", "Round kick", [0.75, 0.8, 0.5, 0.5]),
                ],
            ),
            family(
                "Snares, claps",
                &[
                    preset("Snare", own(22, [0.5, 0.5, 0.4, 0.5])),
                    as_it_comes(37),
                    as_it_comes(38),
                ],
                &[
                    preset("Tight snare", own(22, [0.6, 0.6, 0.15, 0.5])),
                    preset("Noisy snare", own(22, [0.95, 0.6, 0.5, 0.5])),
                    preset("Rattling snare", own(22, [0.9, 0.6, 0.2, 0.3])),
                    preset("Pocket snare", chip(7, [0.0, 0.4, 0.6])),
                    as_it_comes(46),
                    as_the_sound_is("Deep snare"),
                    more("Loose snare", "Deep snare", [0.95, 0.6, 0.7, 0.5]),
                    as_the_sound_is("Crisp snare"),
                    as_the_sound_is("Dusty clap"),
                    more("Long clap", "Dusty clap", [0.4, 0.95, 0.5, 0.5]),
                ],
            ),
            family(
                "Hats",
                &[
                    preset("Closed hat", own(23, [0.4, 0.6, 0.3, 0.4])),
                    preset("Open hat", own(23, [0.4, 0.6, 0.8, 0.5])),
                ],
                &[
                    preset("Half open hat", own(23, [0.4, 0.6, 0.7, 0.7])),
                    preset("Hissing hat", own(23, [0.9, 0.7, 0.3, 0.4])),
                    as_it_comes(40),
                    as_it_comes(41),
                    preset("Pocket hat", chip(7, [0.0, 0.7, 0.2])),
                    as_the_sound_is("Tin hat"),
                    as_the_sound_is("Open tin hat"),
                    as_the_sound_is("Whispering hat"),
                    more(
                        "Open whispering hat",
                        "Whispering hat",
                        [0.95, 0.9, 0.5, 0.5],
                    ),
                ],
            ),
            family(
                "Cymbals",
                &[as_it_comes(42)],
                &[
                    preset("Cymbal", fm(1, 29)),
                    as_it_comes(43),
                    as_the_sound_is("Buzzing cymbal"),
                    more(
                        "Short buzzing cymbal",
                        "Buzzing cymbal",
                        [0.7, 0.15, 0.5, 0.5],
                    ),
                ],
            ),
            family(
                "Toms, big drums",
                &[as_it_comes(44)],
                &[
                    preset("Tom", fm(1, 25)),
                    preset("Big drum", fm(1, 26)),
                    preset("Kettle drum", fm(1, 24)),
                    preset("Synth drum", fm(1, 30)),
                    as_the_sound_is("Humming tom"),
                    more("Falling tom", "Humming tom", [0.7, 0.75, 0.5, 0.5]),
                ],
            ),
            family(
                "Hand drums",
                &[as_it_comes(45), as_it_comes(39), as_it_comes(47)],
                &[
                    preset("Latin drum", fm(1, 28)),
                    preset("Wood block", fm(1, 27)),
                    as_it_comes(48),
                    as_the_sound_is("Tall conga"),
                    as_the_sound_is("Wooden rim"),
                    as_the_sound_is("Claves"),
                    as_the_sound_is("Dry maracas"),
                ],
            ),
            family(
                "Shakers, jingles",
                &[as_the_sound_is("Maraca")],
                &[
                    as_the_sound_is("Cabasa"),
                    as_the_sound_is("Shekere"),
                    as_the_sound_is("Jingle ring"),
                    as_the_sound_is("Sleigh bells"),
                    as_the_sound_is("Bamboo chimes"),
                    as_the_sound_is("Angklung"),
                    as_the_sound_is("Sandpaper"),
                ],
            ),
        ],
    ),
];

/// Whether the knobs that do something are at these places.
fn is_at(part: &Part, sound: &Sound, knobs: [f32; KNOBS]) -> bool {
    let dials = sound.dials().count();
    let mut knobs = knobs.iter().zip(&part.knobs).take(dials);
    knobs.all(|(a, b)| (a - b).abs() < CLOSE)
}

fn preset_of(part: &Part) -> Option<&'static Preset> {
    let sound = sound_at(part.sound)?;
    let mut presets = GROUPS.iter().flat_map(Group::presets);
    presets.find(|preset| preset.sound == part.sound && is_at(part, sound, preset.knobs))
}

/// The name of the ready-made sound it plays, or of its synth when no knob was turned.
pub(crate) fn ready_made(part: &Part) -> Option<&'static str> {
    let as_it_comes = || sound_at(part.sound).filter(|sound| is_at(part, sound, sound.knobs));
    let ready = preset_of(part).map(|preset| preset.name);
    ready.or_else(|| as_it_comes().map(|sound| sound.name))
}

/// What a part is called: the ready-made sound it plays, or else its synth.
pub fn name_of(part: &Part) -> &'static str {
    let synth = || sound_at(part.sound).map(|sound| sound.name);
    let ready = preset_of(part).map(|preset| preset.name);
    ready.or_else(synth).unwrap_or_default()
}
