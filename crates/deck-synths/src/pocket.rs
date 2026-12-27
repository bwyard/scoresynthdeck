//! The sound of a game from a pocket. It is rough on purpose: few heights, few loudnesses, and noise that repeats.

use crate::lowbit::{Drawn, MOST_SHIFTS, Shifts, drawn_step, hiss_step, middle, pulse, stepped};
use crate::past::Past;
use crate::source::{Place, Source, choice, evenly, playable};
use crate::voice::Envelope;
use prime_osc::AdsrParams;

#[derive(Clone, Copy, Debug)]
enum Wave {
    Drawn(Drawn),
    Hiss,
    /// A short noise that repeats so soon that it has a pitch.
    Metal,
}

pub(crate) const NAMES: [&str; 9] = [
    "Thin", "Nasal", "Square", "Round", "Buzzy", "Bell", "Voice", "Hiss", "Metal",
];

const FIRST: (Wave, f32) = (Wave::Drawn(pulse(4)), 1.2);
/// With how loud each one is made.
const WAVES: [(Wave, f32); NAMES.len()] = [
    FIRST,
    (Wave::Drawn(pulse(8)), 0.9),
    (Wave::Drawn(pulse(16)), 0.8),
    (Wave::Drawn(ROUND), 1.3),
    (Wave::Drawn(BUZZY), 1.2),
    (Wave::Drawn(BELL), 1.65),
    (Wave::Drawn(VOICE), 1.65),
    (Wave::Hiss, 0.6),
    (Wave::Metal, 0.6),
];

const ROUND: Drawn = [
    8, 10, 11, 12, 13, 14, 15, 15, 15, 15, 14, 13, 12, 11, 10, 8, 7, 5, 4, 3, 2, 1, 0, 0, 0, 0, 1,
    2, 3, 4, 5, 7,
];
const BUZZY: Drawn = [
    14, 15, 15, 15, 15, 14, 13, 11, 10, 9, 8, 7, 7, 7, 7, 7, 8, 8, 8, 8, 8, 7, 6, 5, 4, 2, 1, 0, 0,
    0, 0, 1,
];
const BELL: Drawn = [
    11, 10, 9, 10, 10, 9, 9, 12, 15, 15, 11, 9, 9, 9, 8, 7, 8, 10, 8, 4, 1, 2, 4, 4, 4, 5, 6, 5, 3,
    2, 5, 9,
];
const VOICE: Drawn = [
    11, 10, 8, 7, 7, 8, 9, 9, 10, 11, 11, 12, 12, 11, 9, 6, 4, 2, 3, 5, 8, 10, 10, 8, 5, 2, 0, 1,
    3, 7, 10, 11,
];

/// Shifts of the noise in a turn of the note. The short one repeats once in a turn.
const HISS_SHIFTS: f32 = 64.0;
const METAL_SHIFTS: f32 = 127.0;

/// The second one beside the first, in cents, and how loud it gets.
const NEAR: f32 = 4.0;
const APART: f32 = 24.0;
const SECOND: f32 = 0.8;
/// From here on the second one is as loud as it gets, and only goes further away.
const ALL_THERE: f32 = 0.25;

/// How far a sweep goes, in octaves, and how soon it is most of the way there.
const FARTHEST: f32 = 4.0;
const SWEEP_SECONDS: f32 = 0.25;
/// This near the middle it stands still, so that it is easy to find.
const STILL: f32 = 0.03;

/// Seconds until the note is one step softer.
const QUICKEST: f32 = 0.004;
const SLOWEST: f32 = 0.2;
const ENDLESS: f32 = 0.95;

/// What a real one loses of anything that stands still, in every turn of its clock.
const KEPT: f32 = 0.999_958;
const CLOCK: f32 = 4_194_304.0;

pub(crate) const ENVELOPE: Envelope = Envelope {
    times: AdsrParams {
        attack: 0.001,
        decay: 0.0,
        sustain: 1.0,
        release: 0.02,
    },
    bend: 4.0,
    fading: 0.0,
};

/// Down at 0, up at 1, and in tune between them.
fn sweep(knob: f32, age: f32) -> f32 {
    let off = 2.0 * knob - 1.0;
    let far = ((off.abs() - STILL) / (1.0 - STILL)).max(0.0);
    FARTHEST * off.signum() * far * far * (1.0 - (-age / SWEEP_SECONDS).exp())
}

fn loudness(knob: f32, age: f32) -> f32 {
    if knob >= ENDLESS {
        return 1.0;
    }
    stepped(age / (QUICKEST * (SLOWEST / QUICKEST).powf(knob / ENDLESS)))
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Pocket {
    phases: [f32; 2],
    shifts: [Shifts; 2],
    /// What stands still, and is taken away.
    still: f32,
}

impl Source<8> for Pocket {
    fn new(_: u32) -> Self {
        Self {
            // Not at the same place, or they would begin twice as loud.
            phases: [0.0, 0.37],
            shifts: [Shifts::START; 2],
            still: 0.0,
        }
    }

    fn settings(place: Place, rate: f32) -> [f32; 8] {
        let [kind, thick, swept, length] = place.knobs;
        let hz = playable(place.hz * sweep(swept, place.age).exp2(), rate);
        let second = SECOND * (thick / ALL_THERE).min(1.0);
        let apart = NEAR + (APART - NEAR) * thick;
        let (wave, level) = choice(&WAVES, kind).unwrap_or(FIRST);
        // Many shifts in one sample come to nothing between them. That is made up for.
        let hissed = |each: f32| {
            let each = (hz * each / rate).clamp(1.0, MOST_SHIFTS);
            (0.0, each.sqrt() * evenly(place.hz, [1.0, 0.3]))
        };
        let (middle, evened) = match &wave {
            Wave::Drawn(drawn) => (middle(drawn), evenly(place.hz, [1.0, 1.0])),
            Wave::Hiss => hissed(HISS_SHIFTS),
            Wave::Metal => hissed(METAL_SHIFTS),
        };
        [
            kind,
            middle,
            hz,
            hz * (apart / 1200.0).exp2(),
            second,
            level * evened / (1.0 + second * second).sqrt(),
            loudness(length, place.age),
            KEPT.powf(CLOCK / rate),
        ]
    }

    fn step(self, settings: [f32; 8], _: &Past, rate: f32) -> (f32, Self) {
        let [kind, middle, hz, beside, second, level, loudness, kept] = settings;
        let (wave, _) = choice(&WAVES, kind).unwrap_or(FIRST);
        let one = |phase: f32, shifts: Shifts, hz: f32| {
            let hissed = |each: f32, is_short: bool| {
                let each = (hz * each / rate).min(MOST_SHIFTS);
                let (sound, shifts) = hiss_step(shifts, each, is_short);
                (sound, phase, shifts)
            };
            match &wave {
                Wave::Drawn(drawn) => {
                    let (sound, phase) = drawn_step(drawn, middle, phase, hz, rate);
                    (sound, phase, shifts)
                }
                Wave::Hiss => hissed(HISS_SHIFTS, false),
                Wave::Metal => hissed(METAL_SHIFTS, true),
            }
        };
        let ([first, other], [shifts, others]) = (self.phases, self.shifts);
        let (sound, first, shifts) = one(first, shifts, hz);
        let (more, other, others) = if second > 0.0 {
            one(other, others, beside)
        } else {
            (0.0, other, others)
        };
        let both = loudness * (sound + second * more);
        let heard = both - self.still;
        let after = Self {
            phases: [first, other],
            shifts: [shifts, others],
            still: both - kept * heard,
        };
        (level * heard, after)
    }
}
