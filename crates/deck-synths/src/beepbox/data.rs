//! The 91 FM sounds of [BeepBox](https://github.com/johnnesky/beepbox) (MIT) as plain data, taken from
//! `editor/EditorConfig.ts` at commit 355e510099d230d066d95074c16d748d59fe054c.
//! `docs/beepbox.md` says what every number does to the sound.

/// How a value moves while a note lasts. It is multiplied by this. The number is a speed, `t` is in seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Envelope {
    /// Follows how hard the note is played.
    NoteSize,
    /// From 2 to 1 in the first tenth of a second.
    Punch,
    /// `1 / (1 + speed t)`
    Twang(f32),
    /// `1 - 1 / (1 + speed t)`
    Swell(f32),
    /// Up in a straight line in `0.25 / sqrt(speed)` seconds, then as `Twang`.
    Flare(f32),
    /// `2^(-speed t)`
    Decay(f32),
    /// Between 0 and 1, `speed` times in a beat.
    Tremolo(f32),
    /// Between a half and 1, `speed` times in a beat.
    HalfTremolo(f32),
}

/// What an envelope moves. Operators are numbered from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moves {
    Level(u8),
    /// From its own multiple of the note at 1 down to the note itself at 0.
    Pitch(u8),
    Feedback,
    /// The place of every moving filter.
    Filter,
    Volume,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Operator {
    /// A multiple of the note.
    pub times: f32,
    /// This many Hz are added, whatever the note is. The wave is upside down when there are any.
    pub offset_hz: f32,
    /// From 0 to 15. See [`Operator::strength`].
    pub level: u8,
}

impl Operator {
    /// How loud it is, from 0 to 1, or its share of the [`MOST_BENDING`].
    pub fn strength(self) -> f32 {
        STRENGTHS
            .get(usize::from(self.level))
            .copied()
            .unwrap_or(1.0)
    }
}

/// `(16^(level / 15) - 1) / 15` for every level.
#[rustfmt::skip]
const STRENGTHS: [f32; 16] = [
    0.0, 0.013_535, 0.029_818, 0.049_407, 0.072_973, 0.101_323, 0.135_429, 0.176_459,
    0.225_820, 0.285_202, 0.356_640, 0.442_582, 0.545_972, 0.670_354, 0.819_987, 1.0,
];

/// How far an operator at level 15 bends another one, in turns of its wave.
pub const MOST_BENDING: f32 = 1.5;
/// How far a loop with feedback 15 bends, in turns. The level of the operator it comes from does not count.
pub const MOST_FEEDBACK: f32 = 0.3;
/// Semitones that the operators that are heard are apart, with all that bend them.
pub const APART: [f32; 4] = [0.0, 0.04, -0.073, 0.091];

/// Who bends whom. The first `heard` operators are heard.
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub name: &'static str,
    pub heard: u8,
    /// Those that bend each operator.
    pub bent_by: [&'static [u8]; 4],
}

/// Operators that bend one with the same or a higher number, one sample later.
#[derive(Clone, Copy, Debug)]
pub struct Loops {
    pub name: &'static str,
    /// The one whose last sound bends each operator, or 0 for none.
    pub from: [u8; 4],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterKind {
    LowPass,
    HighPass,
    Peak,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Filter {
    pub kind: FilterKind,
    pub hz: f32,
    /// How much is left of what is right at `hz`.
    pub gain: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vibrato {
    None,
    /// 0.15 semitones up and down, 7 times a second.
    Light,
    /// 0.3 semitones, from 37 ticks on.
    Delayed,
}

#[derive(Clone, Copy, Debug)]
pub struct FmSound {
    pub name: &'static str,
    /// Its place in [`LAYOUTS`].
    pub layout: u8,
    pub operators: [Operator; 4],
    /// Its place in [`LOOPS`].
    pub loops: u8,
    /// From 0 to 15, as a share of [`MOST_FEEDBACK`].
    pub feedback: u8,
    pub envelopes: &'static [(Moves, Envelope)],
    pub still: &'static [Filter],
    /// These are moved by [`Moves::Filter`].
    pub moving: &'static [Filter],
    /// Seconds.
    pub fade_in: f32,
    /// Ticks, of which a beat has 48. Below 0 it is over when the note ends.
    pub fade_out: i8,
    pub vibrato: Vibrato,
    /// How loud the copies of the chorus are, from 0 to 1.
    pub chorus: f32,
}

use Envelope::{Decay, Flare, HalfTremolo, NoteSize, Punch, Swell, Tremolo, Twang};
use Moves::{Feedback, Filter as Place, Level, Pitch, Volume};

const fn op(times: f32, level: u8) -> Operator {
    Operator {
        times,
        offset_hz: 0.0,
        level,
    }
}

/// A little beside a multiple of the note, so that it beats against the others.
const fn near(times: f32, level: u8) -> Operator {
    Operator {
        times,
        offset_hz: if times < 2.0 { 1.5 } else { -1.3 },
        level,
    }
}

const fn low(hz: f32, gain: f32) -> Filter {
    Filter {
        kind: FilterKind::LowPass,
        hz,
        gain,
    }
}

const fn high(hz: f32, gain: f32) -> Filter {
    Filter {
        kind: FilterKind::HighPass,
        hz,
        gain,
    }
}

const fn peak(hz: f32, gain: f32) -> Filter {
    Filter {
        kind: FilterKind::Peak,
        hz,
        gain,
    }
}

const fn layout(name: &'static str, heard: u8, bent_by: [&'static [u8]; 4]) -> Layout {
    Layout {
        name,
        heard,
        bent_by,
    }
}

const fn loops(name: &'static str, from: [u8; 4]) -> Loops {
    Loops { name, from }
}

#[rustfmt::skip]
pub const LAYOUTS: [Layout; 13] = [
    layout("1←(2 3 4)", 1, [&[2, 3, 4], &[], &[], &[]]),
    layout("1←(2 3←4)", 1, [&[2, 3], &[], &[4], &[]]),
    layout("1←2←(3 4)", 1, [&[2], &[3, 4], &[], &[]]),
    layout("1←(2 3)←4", 1, [&[2, 3], &[4], &[4], &[]]),
    layout("1←2←3←4", 1, [&[2], &[3], &[4], &[]]),
    layout("1←3 2←4", 2, [&[3], &[4], &[], &[]]),
    layout("1 2←(3 4)", 2, [&[], &[3, 4], &[], &[]]),
    layout("1 2←3←4", 2, [&[], &[3], &[4], &[]]),
    layout("(1 2)←3←4", 2, [&[3], &[3], &[4], &[]]),
    layout("(1 2)←(3 4)", 2, [&[3, 4], &[3, 4], &[], &[]]),
    layout("1 2 3←4", 3, [&[], &[], &[4], &[]]),
    layout("(1 2 3)←4", 3, [&[4], &[4], &[4], &[]]),
    layout("1 2 3 4", 4, [&[], &[], &[], &[]]),
];

#[rustfmt::skip]
pub const LOOPS: [Loops; 18] = [
    loops("1⟲", [1, 0, 0, 0]),
    loops("2⟲", [0, 2, 0, 0]),
    loops("3⟲", [0, 0, 3, 0]),
    loops("4⟲", [0, 0, 0, 4]),
    loops("1⟲ 2⟲", [1, 2, 0, 0]),
    loops("3⟲ 4⟲", [0, 0, 3, 4]),
    loops("1⟲ 2⟲ 3⟲", [1, 2, 3, 0]),
    loops("2⟲ 3⟲ 4⟲", [0, 2, 3, 4]),
    loops("1⟲ 2⟲ 3⟲ 4⟲", [1, 2, 3, 4]),
    loops("1→2", [0, 1, 0, 0]),
    loops("1→3", [0, 0, 1, 0]),
    loops("1→4", [0, 0, 0, 1]),
    loops("2→3", [0, 0, 2, 0]),
    loops("2→4", [0, 0, 0, 2]),
    loops("3→4", [0, 0, 0, 3]),
    loops("1→3 2→4", [0, 0, 1, 2]),
    loops("1→4 2→3", [0, 0, 2, 1]),
    loops("1→2→3→4", [0, 1, 2, 3]),
];

#[rustfmt::skip]
pub const FM_SOUNDS: [FmSound; 91] = [
    FmSound { name: "FM twang", layout: 0, operators: [op(1.0, 15), op(1.0, 15), op(1.0, 0), op(1.0, 0)], loops: 0, feedback: 0, envelopes: &[(Level(2), Twang(8.0))], still: &[], moving: &[], fade_in: 0.0, fade_out: -3, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "FM bass", layout: 1, operators: [op(2.0, 11), op(1.0, 7), op(1.0, 9), op(20.0, 3)], loops: 0, feedback: 0, envelopes: &[(Level(2), Twang(8.0)), (Level(3), Twang(2.0)), (Level(4), Twang(8.0))], still: &[], moving: &[], fade_in: 0.0, fade_out: -3, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "FM flute", layout: 0, operators: [op(1.0, 15), op(1.0, 6), op(1.0, 0), op(1.0, 0)], loops: 0, feedback: 0, envelopes: &[(Level(2), Twang(8.0))], still: &[], moving: &[], fade_in: 0.0263, fade_out: -3, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "FM organ", layout: 5, operators: [op(1.0, 14), op(2.0, 14), op(1.0, 11), op(2.0, 11)], loops: 4, feedback: 0, envelopes: &[], still: &[], moving: &[], fade_in: 0.0263, fade_out: -3, vibrato: Vibrato::Delayed, chorus: 0.0 },
    FmSound { name: "electric piano 2", layout: 5, operators: [op(1.0, 12), op(1.0, 6), op(1.0, 9), op(16.0, 6)], loops: 4, feedback: 0, envelopes: &[(Place, Twang(2.0)), (Level(4), Twang(2.0))], still: &[], moving: &[low(13454.3, 0.25)], fade_in: 0.0, fade_out: 48, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "clavinet", layout: 0, operators: [op(3.0, 15), near(1.0, 6), op(8.0, 4), op(1.0, 0)], loops: 2, feedback: 6, envelopes: &[(Place, Twang(8.0)), (Feedback, Twang(8.0))], still: &[], moving: &[low(19027.3, 0.354)], fade_in: 0.0, fade_out: -3, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "celesta", layout: 9, operators: [near(1.0, 11), op(8.0, 6), op(20.0, 3), op(3.0, 1)], loops: 4, feedback: 0, envelopes: &[(Place, Twang(8.0)), (Level(3), Twang(32.0)), (Level(4), Twang(8.0))], still: &[], moving: &[low(6727.1, 0.5)], fade_in: 0.0, fade_out: 48, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "glockenspiel", layout: 11, operators: [op(1.0, 7), op(5.0, 11), op(8.0, 7), op(20.0, 2)], loops: 6, feedback: 2, envelopes: &[(Place, Twang(8.0)), (Level(4), Twang(32.0)), (Feedback, Decay(10.0))], still: &[], moving: &[low(6727.1, 0.5)], fade_in: 0.0, fade_out: 48, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "vibraphone", layout: 12, operators: [op(1.0, 9), near(1.0, 9), op(9.0, 3), op(4.0, 9)], loops: 17, feedback: 3, envelopes: &[(Place, Twang(8.0)), (Feedback, Twang(32.0))], still: &[], moving: &[low(3363.5, 0.5)], fade_in: 0.0, fade_out: 48, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "marimba", layout: 6, operators: [op(1.0, 10), op(4.0, 6), op(13.0, 6), op(1.0, 0)], loops: 0, feedback: 0, envelopes: &[(Place, Decay(10.0)), (Level(3), Twang(32.0))], still: &[], moving: &[low(2378.4, 0.707)], fade_in: 0.0, fade_out: 48, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "kalimba", layout: 0, operators: [op(1.0, 11), op(5.0, 3), op(20.0, 3), op(1.0, 0)], loops: 0, feedback: 0, envelopes: &[(Place, Decay(10.0)), (Level(2), Twang(8.0)), (Level(3), Twang(32.0))], still: &[], moving: &[low(3363.5, 0.5)], fade_in: 0.0, fade_out: 48, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "xylophone", layout: 11, operators: [op(1.0, 9), op(6.0, 9), op(11.0, 9), op(20.0, 6)], loops: 6, feedback: 0, envelopes: &[(Place, Twang(32.0)), (Level(4), Twang(32.0))], still: &[], moving: &[low(2378.4, 0.5)], fade_in: 0.0, fade_out: -3, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "bell synth", layout: 0, operators: [near(2.0, 10), op(7.0, 6), op(20.0, 1), op(1.0, 0)], loops: 0, feedback: 0, envelopes: &[(Place, Twang(2.0)), (Level(2), Twang(2.0)), (Level(3), Twang(32.0))], still: &[], moving: &[low(2378.4, 0.707)], fade_in: 0.0, fade_out: 48, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "rain drop", layout: 9, operators: [op(1.0, 12), op(6.0, 4), op(20.0, 3), op(1.0, 6)], loops: 4, feedback: 0, envelopes: &[(Place, Twang(32.0)), (Level(3), Twang(32.0)), (Level(4), Tremolo(4.0))], still: &[], moving: &[low(4756.8, 0.5)], fade_in: 0.0, fade_out: 48, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "crystal", layout: 12, operators: [op(1.0, 10), op(3.0, 7), op(6.0, 4), op(13.0, 4)], loops: 8, feedback: 4, envelopes: &[(Place, Twang(8.0)), (Feedback, Twang(32.0))], still: &[], moving: &[low(3363.5, 0.5)], fade_in: 0.0, fade_out: 48, vibrato: Vibrato::Delayed, chorus: 0.0 },
    FmSound { name: "tinkle bell", layout: 12, operators: [near(2.0, 7), op(5.0, 7), op(7.0, 7), op(16.0, 7)], loops: 17, feedback: 5, envelopes: &[(Place, Twang(8.0)), (Feedback, Twang(2.0))], still: &[], moving: &[low(3363.5, 0.5)], fade_in: 0.0, fade_out: -3, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "agogo", layout: 12, operators: [op(2.0, 9), op(5.0, 6), op(8.0, 9), op(13.0, 11)], loops: 11, feedback: 15, envelopes: &[(Place, Decay(10.0)), (Feedback, Decay(10.0))], still: &[], moving: &[low(4756.8, 0.5)], fade_in: 0.0, fade_out: 48, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "nylon guitar", layout: 4, operators: [op(1.0, 15), op(1.0, 6), op(5.0, 2), op(7.0, 4)], loops: 2, feedback: 6, envelopes: &[(Place, Twang(32.0)), (Feedback, Twang(32.0))], still: &[], moving: &[low(6727.1, 0.5)], fade_in: 0.0, fade_out: 48, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "muted guitar", layout: 1, operators: [op(1.0, 13), op(1.0, 4), op(4.0, 4), op(16.0, 4)], loops: 0, feedback: 7, envelopes: &[(Place, Twang(32.0)), (Level(2), Twang(2.0)), (Level(3), Twang(8.0)), (Level(4), Twang(32.0)), (Feedback, Twang(8.0))], still: &[], moving: &[low(2378.4, 0.5)], fade_in: 0.0, fade_out: -3, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "picked bass", layout: 1, operators: [op(1.0, 15), op(1.0, 5), op(11.0, 1), op(1.0, 9)], loops: 2, feedback: 4, envelopes: &[(Place, Twang(32.0)), (Level(3), Twang(2.0)), (Feedback, Twang(32.0))], still: &[], moving: &[low(13454.3, 0.25)], fade_in: 0.0, fade_out: 48, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "slap bass 2", layout: 4, operators: [op(3.0, 13), op(1.0, 7), op(13.0, 3), op(1.0, 11)], loops: 2, feedback: 4, envelopes: &[(Place, Twang(32.0))], still: &[], moving: &[low(19027.3, 0.354)], fade_in: 0.0, fade_out: -3, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "bass synth 1", layout: 5, operators: [op(1.0, 15), op(1.0, 10), op(1.0, 14), near(1.0, 13)], loops: 5, feedback: 9, envelopes: &[(Place, Twang(8.0)), (Level(3), Twang(32.0)), (Level(4), Twang(8.0)), (Feedback, Twang(8.0))], still: &[], moving: &[low(4756.8, 1.0)], fade_in: 0.0, fade_out: -3, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "bass synth 2", layout: 0, operators: [op(1.0, 9), op(1.0, 9), op(3.0, 0), op(1.0, 0)], loops: 9, feedback: 4, envelopes: &[(Place, Punch), (Feedback, Twang(2.0))], still: &[], moving: &[low(1000.0, 1.414)], fade_in: 0.0, fade_out: 48, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "pizzicato strings", layout: 11, operators: [op(1.0, 14), op(3.0, 11), op(6.0, 9), near(1.0, 10)], loops: 8, feedback: 7, envelopes: &[(Place, Twang(32.0)), (Feedback, Twang(32.0))], still: &[], moving: &[low(1189.2, 0.5)], fade_in: 0.0125, fade_out: 72, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "harp", layout: 5, operators: [op(1.0, 15), op(4.0, 6), near(2.0, 3), op(1.0, 6)], loops: 2, feedback: 6, envelopes: &[(Place, Twang(32.0)), (Feedback, Twang(8.0))], still: &[], moving: &[low(13454.3, 0.25)], fade_in: 0.0, fade_out: 48, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "sitar", layout: 0, operators: [op(1.0, 15), op(1.0, 14), op(9.0, 3), op(16.0, 9)], loops: 0, feedback: 0, envelopes: &[(Place, Twang(8.0)), (Level(2), Twang(2.0)), (Level(3), Twang(2.0)), (Level(4), Swell(2.0))], still: &[], moving: &[low(8000.0, 1.414)], fade_in: 0.0, fade_out: 48, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "banjo", layout: 1, operators: [op(4.0, 14), op(1.0, 10), op(11.0, 3), op(1.0, 11)], loops: 1, feedback: 4, envelopes: &[(Place, Twang(8.0)), (Level(3), Twang(2.0))], still: &[], moving: &[low(3363.5, 0.5)], fade_in: 0.0, fade_out: 48, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "ukulele", layout: 1, operators: [op(2.0, 14), op(1.0, 6), op(9.0, 4), op(1.0, 11)], loops: 2, feedback: 5, envelopes: &[(Place, Twang(32.0)), (Level(3), Twang(8.0)), (Feedback, Twang(32.0))], still: &[], moving: &[low(11313.7, 0.177)], fade_in: 0.0, fade_out: 48, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "shamisen", layout: 1, operators: [op(1.0, 15), op(1.0, 12), op(16.0, 4), op(1.0, 7)], loops: 2, feedback: 9, envelopes: &[(Place, Twang(32.0)), (Level(3), Twang(2.0)), (Feedback, Twang(2.0))], still: &[], moving: &[low(9513.6, 0.5)], fade_in: 0.0, fade_out: 48, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "koto", layout: 5, operators: [near(1.0, 12), op(6.0, 10), op(4.0, 8), near(2.0, 8)], loops: 4, feedback: 5, envelopes: &[(Place, Twang(8.0)), (Level(3), Twang(2.0)), (Level(4), Twang(2.0)), (Feedback, Twang(8.0))], still: &[], moving: &[low(4756.8, 0.5)], fade_in: 0.0, fade_out: 48, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "charango synth", layout: 1, operators: [op(3.0, 13), near(1.0, 5), op(4.0, 6), op(3.0, 7)], loops: 17, feedback: 8, envelopes: &[(Feedback, Twang(2.0))], still: &[low(11313.7, 1.0)], moving: &[], fade_in: 0.0, fade_out: -3, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "guitar harmonics", layout: 3, operators: [op(4.0, 12), op(16.0, 5), op(1.0, 2), near(1.0, 12)], loops: 0, feedback: 2, envelopes: &[(Level(2), Swell(32.0)), (Level(3), Punch), (Level(4), Twang(32.0))], still: &[low(4000.0, 2.0)], moving: &[], fade_in: 0.0, fade_out: -3, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "FM overdrive", layout: 1, operators: [near(1.0, 15), op(1.0, 12), near(2.0, 6), op(1.0, 12)], loops: 9, feedback: 2, envelopes: &[(Level(3), Twang(32.0)), (Level(4), Swell(2.0)), (Feedback, Punch)], still: &[low(4756.8, 1.0)], moving: &[], fade_in: 0.0, fade_out: -3, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "FM distortion", layout: 1, operators: [near(1.0, 15), op(1.0, 11), op(1.0, 9), near(2.0, 4)], loops: 9, feedback: 4, envelopes: &[(Level(3), Swell(32.0)), (Level(4), Swell(2.0))], still: &[low(4000.0, 2.0)], moving: &[], fade_in: 0.0, fade_out: -3, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "percussive organ", layout: 12, operators: [op(1.0, 7), op(2.0, 7), op(3.0, 8), op(4.0, 8)], loops: 15, feedback: 7, envelopes: &[(Place, Punch), (Feedback, Decay(10.0))], still: &[], moving: &[low(2378.4, 0.5)], fade_in: 0.0, fade_out: -3, vibrato: Vibrato::Light, chorus: 0.0 },
    FmSound { name: "rock organ", layout: 11, operators: [op(1.0, 9), op(4.0, 9), op(6.0, 9), op(2.0, 5)], loops: 6, feedback: 2, envelopes: &[(Place, Punch), (Feedback, Flare(32.0))], still: &[], moving: &[low(5656.8, 0.5)], fade_in: 0.0, fade_out: -3, vibrato: Vibrato::Delayed, chorus: 1.0 },
    FmSound { name: "pipe organ", layout: 12, operators: [op(1.0, 8), op(2.0, 9), op(4.0, 9), op(8.0, 8)], loops: 8, feedback: 5, envelopes: &[], still: &[low(6727.1, 1.414)], moving: &[], fade_in: 0.0413, fade_out: 6, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "violin", layout: 9, operators: [op(4.0, 9), op(3.0, 9), op(2.0, 7), op(7.0, 5)], loops: 9, feedback: 5, envelopes: &[(Level(4), Swell(32.0)), (Feedback, Twang(2.0))], still: &[low(4000.0, 1.414), high(105.1, 0.354)], moving: &[], fade_in: 0.0413, fade_out: 6, vibrato: Vibrato::Delayed, chorus: 0.0 },
    FmSound { name: "viola", layout: 11, operators: [op(2.0, 11), op(7.0, 7), op(13.0, 4), op(1.0, 5)], loops: 6, feedback: 8, envelopes: &[(Feedback, Swell(32.0))], still: &[low(2378.4, 1.0)], moving: &[], fade_in: 0.0413, fade_out: 6, vibrato: Vibrato::Delayed, chorus: 0.0 },
    FmSound { name: "cello", layout: 8, operators: [op(16.0, 5), near(1.0, 10), op(1.0, 9), op(6.0, 3)], loops: 4, feedback: 3, envelopes: &[(Place, Swell(32.0)), (Level(4), Swell(32.0))], still: &[low(4000.0, 0.177), high(297.3, 0.707), peak(4756.8, 5.657)], moving: &[low(16000.0, 0.088)], fade_in: 0.0125, fade_out: 12, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "contrabass", layout: 8, operators: [op(16.0, 5), op(1.0, 10), op(1.0, 10), op(6.0, 3)], loops: 4, feedback: 0, envelopes: &[(Level(4), Swell(32.0))], still: &[low(2378.4, 1.0)], moving: &[], fade_in: 0.0413, fade_out: 6, vibrato: Vibrato::Delayed, chorus: 0.0 },
    FmSound { name: "fiddle", layout: 9, operators: [op(2.0, 10), op(8.0, 8), op(1.0, 8), op(16.0, 3)], loops: 5, feedback: 5, envelopes: &[(Feedback, Twang(32.0))], still: &[low(3363.5, 1.0)], moving: &[], fade_in: 0.0263, fade_out: -3, vibrato: Vibrato::Delayed, chorus: 0.0 },
    FmSound { name: "tremolo strings", layout: 12, operators: [op(1.0, 8), near(2.0, 8), op(4.0, 8), op(7.0, 8)], loops: 17, feedback: 12, envelopes: &[(Place, HalfTremolo(4.0))], still: &[], moving: &[low(11313.7, 0.177)], fade_in: 0.0125, fade_out: 72, vibrato: Vibrato::None, chorus: 1.0 },
    FmSound { name: "strings", layout: 9, operators: [op(4.0, 9), op(3.0, 9), op(2.0, 7), op(7.0, 3)], loops: 3, feedback: 5, envelopes: &[(Level(4), Swell(32.0)), (Feedback, Twang(2.0))], still: &[low(2828.4, 1.414)], moving: &[], fade_in: 0.0413, fade_out: 6, vibrato: Vibrato::None, chorus: 1.0 },
    FmSound { name: "slow strings", layout: 9, operators: [op(4.0, 10), op(3.0, 10), op(2.0, 7), op(7.0, 4)], loops: 3, feedback: 6, envelopes: &[(Place, Swell(8.0)), (Level(4), Swell(32.0)), (Feedback, Flare(2.0))], still: &[], moving: &[low(9513.6, 0.177)], fade_in: 0.0575, fade_out: 96, vibrato: Vibrato::None, chorus: 1.0 },
    FmSound { name: "strings synth 2", layout: 12, operators: [op(3.0, 6), op(2.0, 7), op(1.0, 8), op(1.0, 9)], loops: 8, feedback: 12, envelopes: &[(Feedback, Swell(32.0))], still: &[low(2000.0, 1.414)], moving: &[], fade_in: 0.0575, fade_out: 96, vibrato: Vibrato::None, chorus: 1.0 },
    FmSound { name: "orchestra hit 1", layout: 12, operators: [op(1.0, 15), op(2.0, 15), op(4.0, 15), op(8.0, 15)], loops: 8, feedback: 14, envelopes: &[(Place, NoteSize), (Level(1), Twang(2.0)), (Level(2), Flare(2.0)), (Level(3), Flare(8.0)), (Level(4), Flare(32.0)), (Feedback, Twang(2.0))], still: &[], moving: &[low(9513.6, 0.5)], fade_in: 0.0, fade_out: 48, vibrato: Vibrato::None, chorus: 1.0 },
    FmSound { name: "orchestra hit 2", layout: 12, operators: [op(1.0, 12), op(2.0, 14), op(3.0, 12), op(4.0, 14)], loops: 8, feedback: 14, envelopes: &[(Place, Decay(10.0))], still: &[], moving: &[low(19027.3, 0.5)], fade_in: 0.0125, fade_out: 72, vibrato: Vibrato::Delayed, chorus: 1.0 },
    FmSound { name: "vox synth lead", layout: 11, operators: [op(2.0, 10), op(9.0, 5), op(20.0, 1), near(1.0, 4)], loops: 17, feedback: 2, envelopes: &[(Feedback, Punch)], still: &[low(4000.0, 0.5)], moving: &[], fade_in: 0.0413, fade_out: 6, vibrato: Vibrato::Light, chorus: 1.0 },
    FmSound { name: "tiny robot", layout: 0, operators: [op(2.0, 15), op(1.0, 7), near(1.0, 7), op(1.0, 0)], loops: 0, feedback: 2, envelopes: &[(Level(2), Punch), (Feedback, Twang(2.0))], still: &[], moving: &[], fade_in: 0.0263, fade_out: -3, vibrato: Vibrato::Delayed, chorus: 0.0 },
    FmSound { name: "yowie", layout: 2, operators: [op(2.0, 12), op(16.0, 5), op(1.0, 5), op(1.0, 0)], loops: 0, feedback: 12, envelopes: &[(Place, HalfTremolo(2.0)), (Feedback, Tremolo(1.0))], still: &[], moving: &[low(2000.0, 4.0)], fade_in: 0.0413, fade_out: 6, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "mouse", layout: 12, operators: [op(2.0, 13), op(5.0, 12), op(1.0, 0), op(1.0, 0)], loops: 4, feedback: 5, envelopes: &[(Feedback, Flare(8.0))], still: &[], moving: &[], fade_in: 0.0263, fade_out: -3, vibrato: Vibrato::Light, chorus: 0.0 },
    FmSound { name: "gumdrop", layout: 11, operators: [op(2.0, 15), op(4.0, 15), op(7.0, 15), op(1.0, 10)], loops: 6, feedback: 0, envelopes: &[(Level(1), Punch), (Level(2), Punch), (Level(3), Punch), (Level(4), Twang(32.0))], still: &[], moving: &[], fade_in: 0.0, fade_out: -3, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "echo drop", layout: 1, operators: [near(2.0, 11), near(1.0, 5), op(11.0, 2), op(16.0, 5)], loops: 0, feedback: 2, envelopes: &[(Place, Punch), (Level(4), Swell(2.0))], still: &[], moving: &[low(4000.0, 0.5)], fade_in: 0.0, fade_out: -3, vibrato: Vibrato::None, chorus: 1.0 },
    FmSound { name: "trumpet", layout: 0, operators: [op(1.0, 14), op(1.0, 8), op(1.0, 5), op(1.0, 0)], loops: 0, feedback: 9, envelopes: &[(Level(3), Flare(8.0)), (Feedback, Swell(32.0))], still: &[low(2828.4, 1.414)], moving: &[], fade_in: 0.0263, fade_out: -3, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "trombone", layout: 0, operators: [op(1.0, 14), op(1.0, 8), op(1.0, 0), op(1.0, 0)], loops: 1, feedback: 7, envelopes: &[(Feedback, Swell(32.0))], still: &[low(2000.0, 1.414)], moving: &[], fade_in: 0.0263, fade_out: -3, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "tuba", layout: 0, operators: [op(1.0, 14), op(1.0, 6), op(1.0, 0), op(1.0, 0)], loops: 1, feedback: 8, envelopes: &[(Feedback, Swell(32.0))], still: &[low(2000.0, 1.414)], moving: &[], fade_in: 0.0263, fade_out: -3, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "muted trumpet", layout: 1, operators: [op(1.0, 13), op(1.0, 5), op(9.0, 5), op(13.0, 7)], loops: 0, feedback: 5, envelopes: &[(Place, Swell(32.0)), (Level(4), Swell(32.0)), (Feedback, Flare(8.0))], still: &[low(8000.0, 2.828), peak(4000.0, 2.828)], moving: &[low(3363.5, 1.0)], fade_in: 0.0263, fade_out: -3, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "french horn", layout: 5, operators: [op(1.0, 15), op(1.0, 12), op(1.0, 10), near(1.0, 8)], loops: 4, feedback: 3, envelopes: &[(Level(3), Swell(32.0)), (Level(4), Flare(8.0)), (Feedback, Swell(32.0))], still: &[low(4000.0, 1.0), peak(2378.4, 2.828)], moving: &[], fade_in: 0.0263, fade_out: -3, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "brass section", layout: 5, operators: [op(1.0, 14), op(1.0, 12), op(1.0, 10), near(1.0, 10)], loops: 4, feedback: 6, envelopes: &[(Place, Punch), (Level(3), Swell(32.0)), (Level(4), Swell(32.0)), (Feedback, Swell(32.0))], still: &[], moving: &[low(4000.0, 0.5)], fade_in: 0.0263, fade_out: -3, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "brass synth 1", layout: 5, operators: [op(1.0, 14), op(1.0, 14), op(1.0, 12), near(1.0, 8)], loops: 4, feedback: 11, envelopes: &[(Level(3), Flare(32.0)), (Level(4), Flare(8.0)), (Feedback, Swell(32.0))], still: &[low(4756.8, 1.0)], moving: &[], fade_in: 0.0263, fade_out: -3, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "brass synth 2", layout: 5, operators: [op(1.0, 15), op(1.0, 15), op(1.0, 10), near(1.0, 7)], loops: 4, feedback: 9, envelopes: &[(Place, Twang(2.0)), (Level(3), Flare(32.0)), (Level(4), Flare(32.0)), (Feedback, Swell(32.0))], still: &[], moving: &[low(4756.8, 1.0)], fade_in: 0.0263, fade_out: -3, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "soprano sax", layout: 4, operators: [op(1.0, 13), op(4.0, 4), op(1.0, 7), op(5.0, 4)], loops: 3, feedback: 5, envelopes: &[(Level(2), Swell(32.0)), (Level(4), Punch), (Feedback, Swell(32.0))], still: &[low(2378.4, 1.0)], moving: &[], fade_in: 0.0263, fade_out: -3, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "alto sax", layout: 1, operators: [op(1.0, 13), op(1.0, 6), op(4.0, 6), op(1.0, 12)], loops: 0, feedback: 4, envelopes: &[(Level(3), Swell(32.0)), (Feedback, Punch)], still: &[low(2000.0, 1.414)], moving: &[], fade_in: 0.0263, fade_out: -3, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "tenor sax", layout: 4, operators: [op(2.0, 12), op(3.0, 7), op(1.0, 3), op(8.0, 3)], loops: 0, feedback: 6, envelopes: &[(Feedback, Swell(32.0))], still: &[low(3363.5, 1.0)], moving: &[], fade_in: 0.0263, fade_out: -3, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "baritone sax", layout: 1, operators: [op(1.0, 12), op(8.0, 4), op(4.0, 5), op(1.0, 4)], loops: 0, feedback: 2, envelopes: &[(Level(4), Punch), (Feedback, Swell(8.0))], still: &[low(13454.3, 0.25)], moving: &[], fade_in: 0.0263, fade_out: -3, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "sax synth", layout: 0, operators: [op(4.0, 15), op(1.0, 15), op(1.0, 0), op(1.0, 0)], loops: 4, feedback: 4, envelopes: &[], still: &[], moving: &[], fade_in: 0.0263, fade_out: -3, vibrato: Vibrato::Light, chorus: 0.0 },
    FmSound { name: "shehnai", layout: 0, operators: [op(4.0, 15), op(1.0, 8), op(1.0, 0), op(1.0, 0)], loops: 0, feedback: 3, envelopes: &[], still: &[], moving: &[], fade_in: 0.0263, fade_out: -3, vibrato: Vibrato::Light, chorus: 0.0 },
    FmSound { name: "oboe", layout: 6, operators: [op(1.0, 7), op(4.0, 12), op(1.0, 6), op(6.0, 2)], loops: 1, feedback: 2, envelopes: &[(Place, Swell(32.0)), (Feedback, HalfTremolo(2.0))], still: &[], moving: &[low(5656.8, 0.5)], fade_in: 0.0413, fade_out: 6, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "english horn", layout: 6, operators: [op(4.0, 12), op(2.0, 10), op(1.0, 8), op(8.0, 4)], loops: 1, feedback: 2, envelopes: &[(Level(3), Punch)], still: &[low(2378.4, 0.5)], moving: &[], fade_in: 0.0413, fade_out: 6, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "bassoon", layout: 1, operators: [op(2.0, 11), op(1.0, 6), op(6.0, 6), op(1.0, 0)], loops: 0, feedback: 2, envelopes: &[(Level(3), Swell(32.0))], still: &[low(707.1, 1.414)], moving: &[], fade_in: 0.0263, fade_out: -3, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "harmonica", layout: 1, operators: [op(2.0, 14), op(1.0, 15), near(2.0, 2), op(1.0, 0)], loops: 0, feedback: 9, envelopes: &[(Place, Swell(32.0)), (Level(3), Twang(2.0)), (Feedback, HalfTremolo(2.0))], still: &[], moving: &[low(6727.1, 1.0)], fade_in: 0.0263, fade_out: -3, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "flute", layout: 0, operators: [op(1.0, 15), op(2.0, 4), op(1.0, 3), near(1.0, 1)], loops: 3, feedback: 7, envelopes: &[(Level(4), Punch), (Feedback, Decay(7.0))], still: &[low(9513.6, 0.5)], moving: &[], fade_in: 0.0263, fade_out: -3, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "piccolo", layout: 5, operators: [op(1.0, 15), op(1.0, 10), near(2.0, 3), near(1.0, 5)], loops: 3, feedback: 15, envelopes: &[(Level(3), Punch), (Level(4), Punch), (Feedback, Twang(32.0))], still: &[low(6727.1, 1.414)], moving: &[], fade_in: 0.0263, fade_out: -3, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "shakuhachi", layout: 1, operators: [op(1.0, 15), op(2.0, 3), near(1.0, 4), op(20.0, 15)], loops: 14, feedback: 15, envelopes: &[(Level(2), Punch), (Level(3), Twang(32.0))], still: &[low(5656.8, 0.5)], moving: &[], fade_in: 0.0263, fade_out: -3, vibrato: Vibrato::Delayed, chorus: 1.0 },
    FmSound { name: "blown bottle", layout: 12, operators: [op(1.0, 15), op(3.0, 4), op(6.0, 2), op(11.0, 2)], loops: 8, feedback: 7, envelopes: &[(Feedback, Twang(32.0))], still: &[low(5656.8, 2.828)], moving: &[], fade_in: 0.0413, fade_out: 6, vibrato: Vibrato::None, chorus: 1.0 },
    FmSound { name: "new age pad", layout: 1, operators: [op(2.0, 14), near(1.0, 4), op(6.0, 3), op(13.0, 3)], loops: 4, feedback: 3, envelopes: &[(Level(2), Swell(8.0)), (Level(3), Twang(2.0)), (Feedback, Swell(2.0))], still: &[], moving: &[], fade_in: 0.0, fade_out: 48, vibrato: Vibrato::None, chorus: 1.0 },
    FmSound { name: "warm pad", layout: 0, operators: [op(1.0, 14), op(1.0, 6), op(1.0, 0), op(1.0, 0)], loops: 0, feedback: 7, envelopes: &[(Place, Swell(2.0)), (Level(2), Swell(32.0))], still: &[], moving: &[low(3363.5, 1.0)], fade_in: 0.0575, fade_out: 96, vibrato: Vibrato::None, chorus: 1.0 },
    FmSound { name: "space voice pad", layout: 11, operators: [op(1.0, 10), op(2.0, 8), op(3.0, 7), op(11.0, 2)], loops: 8, feedback: 5, envelopes: &[(Level(4), Punch), (Feedback, Swell(8.0))], still: &[low(6727.1, 5.657), peak(2828.4, 5.657), peak(1414.2, 0.177)], moving: &[], fade_in: 0.0125, fade_out: 72, vibrato: Vibrato::None, chorus: 1.0 },
    FmSound { name: "bowed glass pad", layout: 5, operators: [op(1.0, 10), op(2.0, 12), op(3.0, 7), op(7.0, 4)], loops: 4, feedback: 0, envelopes: &[(Place, Twang(2.0)), (Level(3), Twang(2.0)), (Level(4), Flare(2.0))], still: &[], moving: &[low(4756.8, 0.5)], fade_in: 0.0575, fade_out: 96, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "metallic pad", layout: 5, operators: [op(1.0, 15), near(1.0, 9), op(1.0, 7), op(11.0, 7)], loops: 4, feedback: 13, envelopes: &[(Place, Twang(2.0)), (Level(3), Swell(8.0)), (Feedback, Twang(2.0))], still: &[], moving: &[low(6727.1, 0.5)], fade_in: 0.0125, fade_out: 72, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "atmosphere", layout: 0, operators: [op(1.0, 14), near(1.0, 10), op(3.0, 7), op(1.0, 7)], loops: 5, feedback: 3, envelopes: &[(Level(2), Swell(2.0)), (Level(3), Twang(8.0)), (Level(4), Twang(2.0))], still: &[low(4756.8, 1.0)], moving: &[], fade_in: 0.0, fade_out: 48, vibrato: Vibrato::None, chorus: 1.0 },
    FmSound { name: "goblins", layout: 4, operators: [op(1.0, 15), op(4.0, 5), op(1.0, 10), op(1.0, 0)], loops: 0, feedback: 10, envelopes: &[(Place, Swell(8.0)), (Level(2), Swell(2.0)), (Level(3), Tremolo(4.0)), (Feedback, Flare(2.0))], still: &[peak(2828.4, 11.314)], moving: &[low(1681.7, 0.5)], fade_in: 0.0575, fade_out: 96, vibrato: Vibrato::None, chorus: 1.0 },
    FmSound { name: "sci-fi", layout: 8, operators: [near(1.0, 13), op(2.0, 10), op(5.0, 5), op(11.0, 8)], loops: 8, feedback: 8, envelopes: &[(Place, Twang(2.0)), (Level(3), Twang(2.0)), (Level(4), HalfTremolo(2.0)), (Feedback, Twang(2.0))], still: &[peak(9513.6, 2.828)], moving: &[low(6727.1, 0.5)], fade_in: 0.0125, fade_out: 48, vibrato: Vibrato::None, chorus: 1.0 },
    FmSound { name: "flutter pad", layout: 9, operators: [op(1.0, 13), op(5.0, 7), op(7.0, 5), near(1.0, 6)], loops: 6, feedback: 9, envelopes: &[(Place, Twang(2.0)), (Level(3), Tremolo(4.0)), (Level(4), Punch)], still: &[], moving: &[low(4000.0, 4.0)], fade_in: 0.0, fade_out: 48, vibrato: Vibrato::Delayed, chorus: 1.0 },
    FmSound { name: "feedback pad", layout: 12, operators: [op(1.0, 15), op(1.0, 15), op(1.0, 15), near(1.0, 15)], loops: 8, feedback: 8, envelopes: &[(Feedback, Swell(8.0))], still: &[peak(2378.4, 8.0)], moving: &[], fade_in: 0.0575, fade_out: 96, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "steel pan", layout: 1, operators: [near(1.0, 14), op(7.0, 3), op(3.0, 5), op(4.0, 4)], loops: 0, feedback: 0, envelopes: &[(Place, Decay(7.0)), (Level(2), Flare(32.0)), (Level(3), Flare(8.0)), (Level(4), Swell(8.0))], still: &[high(62.5, 0.177)], moving: &[low(13454.3, 0.25)], fade_in: 0.0, fade_out: 24, vibrato: Vibrato::None, chorus: 0.435 },
    FmSound { name: "steel pan synth", layout: 10, operators: [near(1.0, 12), op(2.0, 15), op(4.0, 14), near(1.0, 3)], loops: 0, feedback: 5, envelopes: &[(Place, Twang(32.0)), (Level(3), Flare(32.0)), (Level(4), Flare(8.0)), (Feedback, Flare(32.0))], still: &[], moving: &[low(13454.3, 0.25)], fade_in: 0.0, fade_out: -3, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "synth kick", layout: 0, operators: [op(8.0, 15), op(1.0, 0), op(1.0, 0), op(1.0, 0)], loops: 0, feedback: 0, envelopes: &[(Pitch(1), Twang(32.0)), (Volume, Twang(8.0))], still: &[], moving: &[], fade_in: 0.0, fade_out: -6, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "telephone ring", layout: 0, operators: [op(2.0, 12), op(1.0, 4), op(20.0, 1), op(1.0, 0)], loops: 0, feedback: 0, envelopes: &[(Place, HalfTremolo(4.0)), (Level(2), Tremolo(4.0))], still: &[], moving: &[low(5656.8, 1.0)], fade_in: 0.0125, fade_out: -3, vibrato: Vibrato::None, chorus: 0.0 },
    FmSound { name: "buzz saw", layout: 4, operators: [op(5.0, 13), op(1.0, 10), near(1.0, 6), op(11.0, 12)], loops: 0, feedback: 4, envelopes: &[], still: &[low(9513.6, 0.5)], moving: &[], fade_in: 0.0263, fade_out: -3, vibrato: Vibrato::None, chorus: 0.0 },
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn every_number_is_one_that_beepbox_has() {
        const TIMES: [f32; 13] = [
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 11.0, 13.0, 16.0, 20.0,
        ];
        for sound in &FM_SOUNDS {
            let name = sound.name;
            assert!(usize::from(sound.layout) < LAYOUTS.len(), "{name}");
            assert!(usize::from(sound.loops) < LOOPS.len(), "{name}");
            assert!(sound.feedback <= 15, "{name}");
            assert!((0.0..=0.17).contains(&sound.fade_in), "{name}");
            for operator in sound.operators {
                assert!(operator.level <= 15, "{name}");
                assert!(TIMES.contains(&operator.times), "{name}");
                assert!([0.0, 1.5, -1.3].contains(&operator.offset_hz), "{name}");
            }
            for filter in sound.still.iter().chain(sound.moving) {
                assert!((60.0..=19_100.0).contains(&filter.hz), "{name}");
                assert!((0.08..=11.4).contains(&filter.gain), "{name}");
            }
        }
        let names: BTreeSet<_> = FM_SOUNDS.iter().map(|sound| sound.name).collect();
        assert_eq!(names.len(), FM_SOUNDS.len());
    }

    #[test]
    fn an_envelope_moves_something_that_is_there() {
        for sound in &FM_SOUNDS {
            for (moves, _) in sound.envelopes {
                let is_there = match *moves {
                    Level(at) | Pitch(at) => sound
                        .operators
                        .get(usize::from(at) - 1)
                        .is_some_and(|operator| operator.level > 0),
                    Feedback => sound.feedback > 0,
                    Place => !sound.moving.is_empty(),
                    Volume => true,
                };
                assert!(is_there, "{} {moves:?}", sound.name);
            }
        }
    }

    #[test]
    fn a_layout_uses_every_operator_and_its_name_says_who_is_heard() {
        for layout in &LAYOUTS {
            let bending: BTreeSet<u8> = layout.bent_by.concat().into_iter().collect();
            assert!(
                bending.into_iter().eq(layout.heard + 1..=4),
                "{}",
                layout.name
            );
            for (bent, by) in (1..).zip(layout.bent_by) {
                assert!(by.iter().all(|by| *by > bent), "{}", layout.name);
            }
        }
        for loops in &LOOPS {
            for (to, from) in (1..).zip(loops.from) {
                assert!(from <= to, "{}", loops.name);
            }
        }
    }

    /// The numbers in a part of a name, such as 3 and 4 in `(3 4)`.
    fn numbers(text: &str) -> Vec<u8> {
        text.chars()
            .filter_map(|letter| letter.to_digit(10))
            .map(|digit| digit as u8)
            .collect()
    }

    /// Every arrow in the name of a layout, as who is bent and who bends it.
    fn arrows(name: &str) -> BTreeSet<(u8, u8)> {
        let mut found = BTreeSet::new();
        let mut last: Vec<u8> = Vec::new();
        let mut open: Option<Vec<u8>> = None;
        let mut bent: Vec<u8> = Vec::new();
        for letter in name.chars() {
            match letter {
                '←' => bent.clone_from(&last),
                '(' => open = Some(Vec::new()),
                ')' => {
                    last = open.take().unwrap();
                    bent.clear();
                }
                ' ' if open.is_none() => bent.clear(),
                ' ' => {}
                digit => {
                    let digit = digit.to_digit(10).unwrap() as u8;
                    found.extend(bent.iter().map(|bent| (*bent, digit)));
                    last = vec![digit];
                    if let Some(group) = &mut open {
                        group.push(digit);
                    }
                }
            }
        }
        found
    }

    #[test]
    fn a_layout_bends_as_its_name_says() {
        for layout in &LAYOUTS {
            let bends: BTreeSet<_> = (1..)
                .zip(layout.bent_by)
                .flat_map(|(bent, by)| by.iter().map(move |by| (bent, *by)))
                .collect();
            assert_eq!(bends, arrows(layout.name), "{}", layout.name);
        }
    }

    #[test]
    fn a_loop_goes_as_its_name_says() {
        for loops in &LOOPS {
            let mut from = [0; 4];
            for part in loops.name.split(' ') {
                let steps = numbers(part);
                let pairs = if part.contains('⟲') {
                    vec![(steps[0], steps[0])]
                } else {
                    steps.windows(2).map(|two| (two[0], two[1])).collect()
                };
                for (source, bent) in pairs {
                    from[usize::from(bent) - 1] = source;
                }
            }
            assert_eq!(loops.from, from, "{}", loops.name);
        }
    }

    /// The counts that `docs/beepbox.md` gives. A sound that is changed by accident changes one of them.
    #[test]
    fn as_many_sounds_use_a_thing_as_the_docs_say() {
        let count = |uses: fn(&FmSound) -> bool| FM_SOUNDS.iter().filter(|x| uses(x)).count();
        let found = [
            count(|sound| sound.envelopes.iter().any(|(moves, _)| *moves == Feedback)),
            count(|sound| sound.envelopes.iter().any(|(moves, _)| *moves == Place)),
            count(|sound| {
                sound
                    .operators
                    .iter()
                    .any(|one| one.offset_hz != 0.0 && one.level > 0)
            }),
            count(|sound| {
                let mut all = sound.envelopes.iter();
                all.any(|(moves, how)| matches!((moves, how), (Level(_), Punch)))
            }),
            count(|sound| {
                let mut all = sound.envelopes.iter();
                all.any(|(_, how)| matches!(how, Tremolo(_) | HalfTremolo(_)))
            }),
            count(|sound| sound.layout == 9),
        ];
        assert_eq!(found, [55, 49, 35, 11, 9, 7]);
    }

    #[test]
    fn strength_goes_from_nothing_to_all() {
        let at = |level| op(1.0, level).strength();
        assert!(at(0).abs() < 1e-6);
        assert!((at(15) - 1.0).abs() < 1e-6);
        assert!((0..15).all(|level| at(level) < at(level + 1)));
        assert!((at(10) - 0.36).abs() < 0.005 && (at(5) - 0.10).abs() < 0.005);
    }
}
