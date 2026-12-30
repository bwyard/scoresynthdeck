//! Four sine waves that are heard or bend each other, with the settings of the 91 FM sounds of
//! [BeepBox](https://github.com/johnnesky/beepbox).
//!
//! How they bend each other, how everything moves in a note, and how the filters are set was adapted from
//! `synth/synth.ts` and `synth/filtering.ts` of `BeepBox` at commit 355e510099d230d066d95074c16d748d59fe054c,
//! copyright 2012-2024 John Nesky and contributing authors, MIT. The licence is in `licences/beepbox.txt`, and
//! `docs/beepbox.md` says what is different here.

pub mod data;
mod levels;
mod names;

use crate::chorus::{ChorusState, chorus_step, chorus_tuning};
use crate::past::Past;
use crate::source::{Place, Source, choice, playable};
use crate::voice::Envelope as Loudness;
use data::{
    Envelope, FM_SOUNDS, Filter, FilterKind, FmSound, LAYOUTS, LOOPS, Layout, Loops, MOST_BENDING,
    MOST_FEEDBACK, Moves, Operator, Vibrato,
};
use deck_sounds::KNOBS;
pub use levels::LEVELS;
pub(crate) use names::NAMES;
use prime_osc::{AdsrParams, lfo_cosine, lfo_sine};
use prime_signal::{SvfState, high_pass, svf_step};
use std::f32::consts::{FRAC_1_SQRT_2, TAU};

/// The speed a song of `BeepBox` begins with, in beats and in ticks a second. The sounds were made at it.
const BEATS: f32 = 2.5;
const TICKS: f32 = 120.0;

/// Where every knob leaves the sound as it is.
const MIDDLE: f32 = 0.5;
/// How much less and how much more the waves bend each other at the ends of Brightness, in octaves, and how far
/// the filters go along.
const BENDS_LESS: f32 = 3.0;
const BENDS_MORE: f32 = 1.2;
/// Above this note they bend each other less far at the bright end, because that would only add wrong tones.
const HIGH_NOTE: f32 = 440.0;
const DARKER: f32 = 2.0;
const BRIGHTER: f32 = 1.5;
/// How many times as fast and as slowly a note settles, in octaves.
const SETTLES: f32 = 2.5;
const SHORTEST_FADE: f32 = 0.02;
const LONGEST_FADE: f32 = 3.0;
/// A sound that begins at once does so in this time, or it would click.
const SHORTEST_ATTACK: f32 = 0.002;
/// The fade after a key goes as `(1 - t)^1.5` there, and this is as near as the envelope of Prime gets.
const FADE_BEND: f32 = 1.2;
const SLOW_FADE_BEND: f32 = 3.0;

/// A cutoff never goes further than this in `BeepBox`. The lowest is that of all voices here.
const HIGHEST_CUTOFF: f32 = 19_027.3;

const VIBRATO_SECONDS: f32 = 0.14;
/// Ticks until the delayed one begins, and how many more until it is all there.
const VIBRATO_COMES: f32 = 35.0;
const VIBRATO_GROWS: f32 = 2.0;

/// A wave this high, as a share of the sample rate, would come back as a wrong tone. It is faded out before.
const TOO_HIGH: f32 = 0.47;
const FADES_FROM: f32 = 0.4;

/// Where the chorus is slow.
const CHORUS: f32 = 0.5;
/// `BeepBox` has three copies that are as loud as the sound itself, and the chorus here has two.
const COPIES: f32 = 3.0;

/// Waves of the same pitch that bend each other also move the whole sound up and down, some times a second. Nobody
/// hears that, but it takes the room of what is heard. What is below 10 Hz is taken out.
const RUMBLE_SECONDS: f32 = 0.016;
/// A filter that rings at the pitch of the note can make it far louder than on every other key. It bends from here
/// on, and never gets above the most. The voice makes about half of this.
const BENDS_FROM: f32 = 3.0;
const MOST: f32 = 4.0;

const FOUR: usize = 4;
type Four = [f32; FOUR];

/// How far a knob is from its middle, from -1 to 1.
fn turned(knob: f32) -> f32 {
    (knob - MIDDLE) / MIDDLE
}

/// So many octaves up or down, for each half of a knob.
fn octaves(knob: f32, [down, up]: [f32; 2]) -> f32 {
    let turned = turned(knob);
    (turned * if turned < 0.0 { down } else { up }).exp2()
}

impl Envelope {
    /// What a value is multiplied by. `settled` counts the seconds slower or faster than they are, but the beat
    /// goes on as it is.
    fn at(self, age: f32, settled: f32) -> f32 {
        let twang = |speed: f32, seconds: f32| (1.0 + speed * seconds).recip();
        match self {
            // How hard a key is hit only makes a note louder here.
            Self::NoteSize => 1.0,
            Self::Punch => (2.0 - 10.0 * settled).max(1.0),
            Self::Twang(speed) => twang(speed, settled),
            Self::Swell(speed) => 1.0 - twang(speed, settled),
            Self::Flare(speed) => {
                let rises = 0.25 / speed.sqrt();
                if settled < rises {
                    settled / rises
                } else {
                    twang(speed, settled - rises)
                }
            }
            Self::Decay(speed) => (-speed * settled).exp2(),
            Self::Tremolo(speed) => 0.5 - 0.5 * lfo_cosine((age * BEATS * speed).fract()),
            Self::HalfTremolo(speed) => 0.75 - 0.25 * lfo_cosine((age * BEATS * speed).fract()),
        }
    }
}

/// A sound at one moment of a note.
#[derive(Clone, Copy)]
struct Moment<'a> {
    sound: &'a FmSound,
    age: f32,
    settled: f32,
}

impl Moment<'_> {
    fn moved(&self, what: Moves) -> f32 {
        let all = self.sound.envelopes.iter();
        all.filter(|(moves, _)| *moves == what)
            .map(|(_, envelope)| envelope.at(self.age, self.settled))
            .product()
    }

    /// How far the pitch is moved, as a share.
    fn wobbled(&self) -> f32 {
        let (notes, comes) = match self.sound.vibrato {
            Vibrato::None => return 1.0,
            Vibrato::Light => (0.15, 1.0),
            Vibrato::Delayed => {
                let since = self.settled * TICKS - VIBRATO_COMES;
                (0.3, (since / VIBRATO_GROWS).clamp(0.0, 1.0))
            }
        };
        let turn = (self.age / VIBRATO_SECONDS).fract();
        (notes * comes * lfo_sine(turn) / 12.0).exp2()
    }

    fn hz(&self, number: u8, operator: Operator, note: f32) -> f32 {
        let hz = operator.times * note + operator.offset_hz;
        match self.moved(Moves::Pitch(number)) {
            1.0 => hz,
            share => note * (hz / note).powf(share),
        }
    }
}

/// A wave with an offset is upside down.
fn side(operator: Operator) -> f32 {
    if operator.offset_hz == 0.0 { 1.0 } else { -1.0 }
}

fn clean(hz: f32, rate: f32) -> f32 {
    ((TOO_HIGH - hz / rate) / (TOO_HIGH - FADES_FROM)).clamp(0.0, 1.0)
}

/// The heard wave that each one is out of tune with: itself, or the last one that it bends.
fn belongs_to(layout: &Layout, number: u8) -> u8 {
    if number <= layout.heard {
        return number;
    }
    let mut bends = (1..=layout.heard).zip(layout.bent_by);
    bends
        .rfind(|(_, by)| by.contains(&number))
        .map_or(layout.heard, |(heard, _)| heard)
}

/// [`APART`](data::APART) as shares of the note.
const APART_TIMES: Four = [1.0, 1.002_313, 0.995_792, 1.005_27];

fn apart(layout: &Layout, number: u8) -> f32 {
    let place = usize::from(belongs_to(layout, number) - 1);
    APART_TIMES.get(place).copied().unwrap_or(1.0)
}

fn settled(age: f32, knob: f32) -> f32 {
    age / octaves(knob, [SETTLES; 2])
}

fn sound_of(knobs: [f32; KNOBS]) -> FmSound {
    let [first, ..] = FM_SOUNDS;
    let [sound, ..] = knobs;
    choice(&FM_SOUNDS, sound).unwrap_or(first)
}

/// Seconds that a sound takes to fade, with the last knob in its middle.
fn own_fade(sound: &FmSound) -> f32 {
    f32::from(sound.fade_out.unsigned_abs()) / TICKS
}

pub(crate) fn envelope(place: Place) -> Loudness {
    let sound = sound_of(place.knobs);
    let [.., fades] = place.knobs;
    let (own, turned) = (own_fade(&sound), turned(fades));
    let end = if turned < 0.0 {
        SHORTEST_FADE
    } else {
        LONGEST_FADE
    };
    let bend = if sound.fade_out < 0 { 0.0 } else { FADE_BEND };
    Loudness {
        times: AdsrParams {
            attack: sound.fade_in.max(SHORTEST_ATTACK),
            decay: 0.0,
            sustain: 1.0,
            release: own * (end / own).powf(turned.abs()),
        },
        bend: bend + SLOW_FADE_BEND * turned.max(0.0),
        fading: 0.0,
    }
}

/// What the waves do at one moment.
#[derive(Clone, Copy)]
struct Waves {
    /// Nothing for one that is not used.
    hz: Four,
    /// How loud each is heard.
    heard: Four,
    /// How far each is bent by each of the others, in turns.
    bent: [Four; FOUR],
}

fn waves(moment: Moment, note: f32, brightness: f32, rate: f32) -> Waves {
    let sound = moment.sound;
    let [first_layout, ..] = LAYOUTS;
    let [first_loops, ..] = LOOPS;
    let layout = LAYOUTS
        .get(usize::from(sound.layout))
        .unwrap_or(&first_layout);
    let loops: &Loops = LOOPS.get(usize::from(sound.loops)).unwrap_or(&first_loops);
    let more = BENDS_MORE * (HIGH_NOTE / note).min(1.0);
    let bends = octaves(brightness, [BENDS_LESS, more]);
    let feedback =
        bends * MOST_FEEDBACK * (f32::from(sound.feedback) / 15.0) * moment.moved(Moves::Feedback);

    let numbers = [1_u8, 2, 3, 4];
    let mut operators = sound.operators.into_iter();
    // Its pitch, how strong it is, and how much of it is not too high.
    let all = numbers.map(|number| {
        let operator = operators.next().unwrap_or(NONE);
        let hz = moment.hz(number, operator, note * apart(layout, number));
        let strength = side(operator) * operator.strength() * moment.moved(Moves::Level(number));
        (number, hz, strength, clean(hz, rate))
    });
    let mut bent_by = layout.bent_by.into_iter().zip(loops.from);
    let bent = numbers.map(|_| {
        let (by, from) = bent_by.next().unwrap_or((&[], 0));
        all.map(|(number, _, strength, clean)| {
            let straight = if by.contains(&number) {
                bends * MOST_BENDING * strength
            } else {
                0.0
            };
            let back = if from == number { feedback } else { 0.0 };
            clean * (straight + back)
        })
    });
    let heard = all.map(|(number, _, strength, clean)| {
        if number <= layout.heard {
            clean * strength
        } else {
            0.0
        }
    });
    // One that begins silent has to turn from the start all the same.
    let goes_back = |number| sound.feedback > 0 && loops.from.contains(&number);
    let mut operators = sound.operators.into_iter();
    let hz = all.map(|(number, hz, ..)| {
        let has_level = operators.next().is_some_and(|operator| operator.level > 0);
        if has_level || goes_back(number) {
            hz
        } else {
            0.0
        }
    });
    Waves { hz, heard, bent }
}

/// Cutoff, resonance, and how much is heard of what goes in, of what is low, of the middle and of what is high.
type Pass = [f32; 6];
const OPEN: Pass = [HIGHEST_CUTOFF, FRAC_1_SQRT_2, 1.0, 0.0, 0.0, 0.0];

fn pass(filter: Filter, moved: f32, (brighter, note): (f32, f32), rate: f32) -> Pass {
    let Filter { kind, hz, gain } = filter;
    let cutoff = |hz: f32| playable(hz.min(HIGHEST_CUTOFF), rate);
    match kind {
        FilterKind::LowPass => {
            let own = hz * moved;
            // Brightness alone never closes it below the note, or nothing would be left of a high one.
            let hz = (own * brighter).max(own.min(note));
            [cutoff(hz), gain, 0.0, 1.0, 0.0, 0.0]
        }
        FilterKind::HighPass => [cutoff(hz * moved), gain, 0.0, 0.0, 0.0, 1.0],
        FilterKind::Peak => {
            let hz = cutoff(hz * moved);
            let turn = TAU * hz / rate;
            let lifts = gain.sqrt();
            // The band is narrower the more it is lifted or lowered.
            let width = (turn * lifts.min(lifts.recip()) / 2.0).tan();
            let q = turn.sin() * lifts / (2.0 * width);
            [hz, q, 1.0, 0.0, (gain - 1.0) / q, 0.0]
        }
    }
}

fn passes(moment: Moment, note: f32, brightness: f32, rate: f32) -> [Pass; FOUR] {
    let sound = moment.sound;
    let brighter = octaves(brightness, [DARKER, BRIGHTER]);
    let follows = moment.moved(Moves::Filter);
    let still = sound.still.iter().map(|filter| (*filter, 1.0));
    let moving = sound.moving.iter().map(|filter| (*filter, follows));
    let mut all = still
        .chain(moving)
        .map(|(filter, moved)| pass(filter, moved, (brighter, note), rate));
    [(); FOUR].map(|()| all.next().unwrap_or(OPEN))
}

/// All settings in one row, as a voice moves them: the waves, the filters and the chorus.
pub(crate) const SETTINGS: usize = 4 + 4 + 16 + 24 + 5;

#[derive(Clone, Copy, Debug)]
pub(crate) struct BeepBox {
    phases: Four,
    /// What each wave was one sample ago.
    last: Four,
    filters: [SvfState; FOUR],
    chorus: ChorusState,
    kept: f32,
    rumble: f32,
}

const NONE: Operator = Operator {
    times: 1.0,
    offset_hz: 0.0,
    level: 0,
};

fn held_down(x: f32) -> f32 {
    let room = MOST - BENDS_FROM;
    let over = x.abs() - BENDS_FROM;
    if over > 0.0 {
        (BENDS_FROM + room * (over / room).tanh()).copysign(x)
    } else {
        x
    }
}

fn dot(a: Four, b: Four) -> f32 {
    let ([a1, a2, a3, a4], [b1, b2, b3, b4]) = (a, b);
    a1 * b1 + a2 * b2 + a3 * b3 + a4 * b4
}

/// The four waves, from the last to the first. One that bends an earlier one does so at once, and otherwise one
/// sample later.
fn bent_waves(phases: Four, hz: Four, bent: [Four; FOUR], last: Four) -> Four {
    let ([p1, p2, p3, p4], [hz1, hz2, hz3, hz4]) = (phases, hz);
    let [by1, by2, by3, by4] = bent;
    let [last1, last2, last3, _] = last;
    let wave = |hz: f32, phase: f32, by: Four, others: Four| {
        if hz == 0.0 {
            0.0
        } else {
            lfo_sine(phase + dot(by, others))
        }
    };
    let fourth = wave(hz4, p4, by4, last);
    let third = wave(hz3, p3, by3, [last1, last2, last3, fourth]);
    let second = wave(hz2, p2, by2, [last1, last2, third, fourth]);
    let first = wave(hz1, p1, by1, [last1, second, third, fourth]);
    [first, second, third, fourth]
}

fn pass_step(state: SvfState, sound: f32, pass: Pass, rate: f32) -> (f32, SvfState) {
    let [hz, q, whole, low, band, high] = pass;
    let changes = [whole - 1.0, low, band, high].iter().any(|x| x.abs() > 0.0);
    if !changes {
        return (sound, state);
    }
    let (out, state) = svf_step(state, sound, hz, q, rate);
    let sound = whole * sound + low * out.low + band * out.band + high * out.high;
    (sound, state)
}

impl Source<SETTINGS> for BeepBox {
    fn new(_: u32) -> Self {
        Self {
            phases: [0.0; FOUR],
            last: [0.0; FOUR],
            filters: [SvfState::REST; FOUR],
            chorus: ChorusState::START,
            kept: 0.0,
            rumble: 0.0,
        }
    }

    fn settings(place: Place, rate: f32) -> [f32; SETTINGS] {
        let [knob, brightness, settles, _] = place.knobs;
        let sound = sound_of(place.knobs);
        let moment = Moment {
            sound: &sound,
            age: place.age,
            settled: settled(place.age, settles),
        };
        let Waves { hz, heard, bent } =
            waves(moment, place.hz * moment.wobbled(), brightness, rate);
        let [_, onward, soonest, latest, share] = if sound.chorus > 0.0 {
            chorus_tuning(CHORUS, rate)
        } else {
            [0.0; 5]
        };
        let wet = sound.chorus * (COPIES / 2.0).sqrt();
        // The copies make it louder.
        let level = levels::even(knob, place.hz, turned(brightness)) * moment.moved(Moves::Volume)
            / (1.0 + 2.0 * wet * wet).sqrt();
        let filters = passes(moment, place.hz, brightness, rate);
        let heard = heard.map(|x| x * level);
        let chorus = [wet, onward, soonest, latest, share];
        let mut row = [0.0; SETTINGS];
        let [waves @ .., _, _, _, _, _] = &mut row;
        let (waves, passes) = waves.split_at_mut(6 * FOUR);
        let rows = [hz, heard].into_iter().chain(bent);
        for (place, four) in waves.as_chunks_mut().0.iter_mut().zip(rows) {
            *place = four;
        }
        for (place, pass) in passes.as_chunks_mut().0.iter_mut().zip(filters) {
            *place = pass;
        }
        let [.., wet, onward, soonest, latest, share] = &mut row;
        [*wet, *onward, *soonest, *latest, *share] = chorus;
        row
    }

    fn step(self, settings: [f32; SETTINGS], past: &Past, rate: f32) -> (f32, Self) {
        #[rustfmt::skip]
        let [
            h1, h2, h3, h4, l1, l2, l3, l4,
            a1, a2, a3, a4, b1, b2, b3, b4, c1, c2, c3, c4, d1, d2, d3, d4,
            filters @ ..,
            wet, onward, soonest, latest, share,
        ] = settings;
        let hz = [h1, h2, h3, h4];
        let bent = [
            [a1, a2, a3, a4],
            [b1, b2, b3, b4],
            [c1, c2, c3, c4],
            [d1, d2, d3, d4],
        ];
        let last = bent_waves(self.phases, hz, bent, self.last);
        let mut passes = filters.as_chunks::<6>().0.iter();
        let mut sound = dot([l1, l2, l3, l4], last);
        let filters = self.filters.map(|state| {
            let after;
            (sound, after) = pass_step(state, sound, *passes.next().unwrap_or(&OPEN), rate);
            after
        });
        let (sound, rumble) = high_pass(self.rumble, sound, RUMBLE_SECONDS, 1.0 / rate);
        let mut speeds = hz.into_iter();
        let phases = self
            .phases
            .map(|phase| (phase + speeds.next().unwrap_or(0.0) / rate).fract());
        let after = Self {
            phases,
            last,
            filters,
            rumble,
            ..self
        };
        if wet == 0.0 {
            return (held_down(sound), after);
        }
        let tuning = [wet, onward, soonest, latest, share];
        let (output, chorus) = chorus_step(self.chorus, sound, tuning, |far| past.read(far));
        // One side, as in Warm poly.
        let [left, right] = output.copies;
        let after = Self {
            chorus,
            kept: output.kept,
            ..after
        };
        (held_down(sound + left - right), after)
    }

    fn kept(&self, _: f32) -> f32 {
        self.kept
    }
}

/// Against values that were worked out by hand from the formulas of `BeepBox`.
#[cfg(test)]
mod tests {
    use super::*;
    use Envelope::{Decay, Flare, HalfTremolo, Punch, Swell, Tremolo, Twang};

    fn is_near(a: f32, b: f32) -> bool {
        (a - b).abs() <= b.abs() * 1e-3 + 1e-6
    }

    fn at(number: usize, age: f32) -> Moment<'static> {
        Moment {
            sound: &FM_SOUNDS[number],
            age,
            settled: age,
        }
    }

    #[test]
    fn envelopes_take_as_long_as_in_beepbox() {
        let cases = [
            (Punch, 0.0, 2.0),
            (Punch, 0.05, 1.5),
            (Punch, 0.2, 1.0),
            (Twang(8.0), 0.125, 0.5),
            (Twang(2.0), 4.5, 0.1),
            (Swell(32.0), 0.0, 0.0),
            (Swell(32.0), 1.0 / 32.0, 0.5),
            // Up in 0.25 / sqrt(8) seconds.
            (Flare(8.0), 0.044_194, 0.5),
            (Flare(8.0), 0.088_388, 1.0),
            (Flare(8.0), 0.213_388, 0.5),
            (Decay(10.0), 0.1, 0.5),
            // A beat is 0.4 seconds.
            (Tremolo(1.0), 0.2, 1.0),
            (Tremolo(4.0), 0.1, 0.0),
            (HalfTremolo(2.0), 0.0, 0.5),
            (HalfTremolo(2.0), 0.1, 1.0),
        ];
        for (envelope, age, wanted) in cases {
            let value = envelope.at(age, age);
            assert!(is_near(value, wanted), "{envelope:?} {age}: {value}");
        }
    }

    /// The celesta has two that are heard, both bent by the same two, and one of them is 1.5 Hz too high.
    #[test]
    fn waves_have_the_pitch_and_the_strength_of_beepbox() {
        let Waves { hz, heard, bent } = waves(at(6, 0.0), 440.0, MIDDLE, 48_000.0);
        let near = |found: Four, wanted: Four| {
            let all = found.into_iter().zip(wanted);
            assert!(
                all.into_iter().all(|(a, b)| is_near(a, b)),
                "{found:?}, not {wanted:?}"
            );
        };
        near(hz, [441.5, 3528.14, 8820.36, 1323.05]);
        near(heard, [-0.442_57, 0.135_43, 0.0, 0.0]);
        let both = [0.0, 0.0, 0.074_11, 0.020_3];
        near(bent[0], both);
        near(bent[1], both);
        near(bent[2], [0.0; 4]);
        // The third has fallen to a half by now.
        let later = waves(at(6, 1.0 / 32.0), 440.0, MIDDLE, 48_000.0);
        near(later.bent[0], [0.0, 0.0, 0.037_055, 0.020_3 / 1.25]);
    }

    /// Loop 15 of 15 bends by 0.3 turns, and in the FM twang there is none.
    #[test]
    fn a_loop_bends_as_far_as_in_beepbox() {
        let most = |number| {
            let bent = waves(at(number, 0.0), 220.0, MIDDLE, 48_000.0).bent;
            bent.as_flattened().iter().copied().fold(0.0, f32::max)
        };
        assert!(is_near(most(16), 0.3), "{}", most(16));
        assert!(is_near(most(36), 0.3 * 5.0 / 15.0), "{}", most(36));
    }

    #[test]
    fn a_vibrato_goes_as_far_and_begins_as_late_as_in_beepbox() {
        let furthest = |number, from: f32| {
            let all = (0..1000_u16).map(|step| at(number, from + f32::from(step) * 1e-3));
            all.map(|moment| moment.wobbled().log2() * 12.0)
                .fold(0.0, f32::max)
        };
        // The violin has it late, the shehnai at once and the celesta never.
        assert!(is_near(furthest(37, 0.4), 0.3));
        assert!((0..290_u16).all(|ms| is_near(at(37, f32::from(ms) * 1e-3).wobbled(), 1.0)));
        assert!(is_near(furthest(67, 0.0), 0.15));
        assert!(is_near(furthest(6, 0.0), 0.0));
    }

    #[test]
    fn a_wave_that_is_too_high_is_faded_out_before_it_turns_back() {
        assert!(is_near(clean(19_000.0, 48_000.0), 1.0));
        assert!((0.0..1.0).contains(&clean(21_000.0, 48_000.0)));
        assert!(is_near(clean(23_000.0, 48_000.0), 0.0));
    }

    #[test]
    fn waves_are_as_far_apart_as_the_data_says() {
        for (times, semitones) in APART_TIMES.into_iter().zip(data::APART) {
            assert!((times.log2() * 12.0 - semitones).abs() < 1e-4);
        }
    }

    #[test]
    fn every_sound_has_a_name_of_its_own() {
        for (at, name) in NAMES.iter().enumerate() {
            assert!(!NAMES[at + 1..].contains(name), "{name}");
        }
    }
}
