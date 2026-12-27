//! Plays samples at any pitch. A window looks at the sound around each moment, longer for higher keys, so that
//! nothing that is too high to hear comes back as a false tone.

use crate::dials::{Dial, between};
use crate::family::{Ask, Engine, Tools};
use crate::sample::{Cut, RETURN, Sample, WHOLE, Wave, range_of, sinc, window};
use crate::score::fade_seconds;
use crate::shape::{glide, left};
use crate::sounds::Sound;
use crate::synth::{BLOCK, Part};
use std::sync::LazyLock;

pub(crate) const SAMPLER: Sound = Sound {
    name: "Sample",
    about: "A recording, or a piece of one.",
    knobs: WHOLE,
    engine: Engine::Sample,
    fades: false,
};

/// A drum that was recorded as loud as a file can be is about as loud as the kick of a new song.
pub(crate) const LEVEL: f32 = 0.7;

const DIALS: [Dial; 3] = [
    between("Start", "At its beginning", "At its end"),
    between("End", "At its beginning", "At its end"),
    between("Comes back to", "Start", "End"),
];

pub(crate) fn dial(knob: usize) -> Option<Dial> {
    DIALS.get(knob).copied()
}

/// How far a window looks to each side when nothing has to be taken out.
const REACH: usize = 16;
const MOST: usize = 4 * REACH;
/// How finely a place between two samples is known. Between two of them it is a straight line.
const PLACES: usize = 512;
/// Steps in an octave for how much is taken out.
const STEPS: usize = 12;
/// How much of what can be heard is kept.
const KEPT: f64 = 0.92;
const STOPS: f64 = 9.0;
const LANES: usize = 8;

const IN_SECONDS: f32 = 0.001;
const OUT_SECONDS: f32 = 0.003;
/// How long the end of a round goes over into its beginning.
const SEAM_SECONDS: f64 = 0.01;
const HIGHEST: f64 = 512.0;
const GONE: f32 = 1e-4;

/// The windows for every place between two samples.
struct Windows {
    taps: usize,
    all: Vec<f32>,
}

impl Windows {
    /// For something that plays so many times faster, from 1 to 2.
    fn new(faster: f64) -> Self {
        let taps = ((2 * REACH) as f64 * faster).ceil() as usize;
        let taps = taps.next_multiple_of(LANES).min(MOST);
        let reach = taps as f64 / 2.0;
        let share = KEPT / faster;
        let row = |place: usize| {
            let between = place as f64 / PLACES as f64;
            let weights: Vec<f64> = (1..=taps)
                .map(|tap| tap as f64 - reach - between)
                .map(|far| share * sinc(far * share) * window(far / reach, STOPS))
                .collect();
            let sum: f64 = weights.iter().sum();
            weights.into_iter().map(move |x| (x / sum) as f32)
        };
        Self {
            taps,
            all: (0..=PLACES).flat_map(row).collect(),
        }
    }

    fn row(&self, place: usize) -> &[f32] {
        let from = place * self.taps;
        self.all.get(from..from + self.taps).unwrap_or_default()
    }
}

static WINDOWS: LazyLock<Vec<Windows>> = LazyLock::new(|| {
    let faster = |step| (step as f64 / STEPS as f64).exp2();
    (0..=STEPS).map(faster).map(Windows::new).collect()
});

/// Works the windows out the first time, so it has to be called before anything plays.
pub(crate) fn ready() {
    LazyLock::force(&WINDOWS);
}

fn dot(sound: &[f32], weights: &[f32]) -> f32 {
    let mut sums = [0.0_f32; LANES];
    let (sound, _) = sound.as_chunks::<LANES>();
    let (weights, _) = weights.as_chunks::<LANES>();
    for (sound, weights) in sound.iter().zip(weights) {
        for ((sum, x), weight) in sums.iter_mut().zip(sound).zip(weights) {
            *sum += x * weight;
        }
    }
    sums.iter().sum()
}

/// A way to read a sample at one speed.
#[derive(Clone, Copy)]
struct Reader<'a> {
    sound: &'a [f32],
    windows: &'a Windows,
    /// How many of the first frames go into one of these.
    shrunk: f64,
}

impl<'a> Reader<'a> {
    fn new(wave: &'a Wave, speed: f64) -> Option<Self> {
        let octaves = speed.log2().max(0.0);
        let last = wave.levels().len().checked_sub(1)?;
        let level = (octaves as usize).min(last);
        let step = ((octaves - level as f64) * STEPS as f64 - 1e-6).ceil();
        Some(Self {
            sound: wave.levels().get(level)?,
            windows: WINDOWS.get((step as usize).min(STEPS))?,
            shrunk: (level as f64).exp2(),
        })
    }

    /// The sound at a place, in frames from the beginning. It is silent before and after itself.
    fn at(&self, place: f64) -> f32 {
        let place = place / self.shrunk;
        let before = place.floor();
        let fine = (place - before) * PLACES as f64;
        let row = fine as usize;
        let taps = self.windows.taps;
        let first = before as i64 + 1 - (taps / 2).cast_signed() as i64;
        let here = usize::try_from(first)
            .ok()
            .and_then(|first| self.sound.get(first..first + taps));
        let mut edge = [0.0; MOST];
        let sound = here.unwrap_or_else(|| {
            for (at, x) in (first..).zip(edge.iter_mut().take(taps)) {
                let sample = usize::try_from(at).ok().and_then(|at| self.sound.get(at));
                *x = sample.copied().unwrap_or(0.0);
            }
            &edge
        });
        let low = dot(sound, self.windows.row(row));
        let high = dot(sound, self.windows.row(row + 1));
        low + (high - low) * (fine - row as f64) as f32
    }
}

/// From 0 to 1 without a corner.
fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// A sample that sounds. How it is cut was settled when it began.
#[derive(Clone, Copy, Debug)]
struct Playing {
    cut: Cut,
    start: f64,
    /// Frames from the start to the end.
    length: f64,
    /// Where a round begins again, from the start.
    back_to: f64,
    /// Frames of the end that go over into the beginning.
    seam: f64,
    /// How far it is, in frames from its start.
    now: f64,
    /// Samples since it began, as far as that matters.
    age: f32,
    /// What is left of it since its key was let go.
    left: f32,
    is_over: bool,
}

impl Playing {
    fn new(cut: Cut, part: &Part, wave: Option<&Wave>) -> Self {
        let frames = wave.map_or(0, Wave::frames);
        let (start, end) = range_of(part.knobs, frames);
        let length = (end - start) as f64;
        let round = length * (1.0 - f64::from(part.knobs[RETURN]));
        let round = round.clamp(length.min(2.0), length.max(2.0));
        let rate = wave.map_or(1, Wave::rate);
        Self {
            cut,
            start: start as f64,
            length,
            back_to: length - round,
            seam: (SEAM_SECONDS * f64::from(rate)).min(round / 2.0),
            now: 0.0,
            age: 0.0,
            left: 1.0,
            is_over: frames == 0,
        }
    }

    /// The sound so many frames after the start. Before the recording begins and after it ends, it goes on as if it
    /// was turned round there, so that a round has something to go over into without a corner.
    fn read(&self, reader: &Reader, now: f64, frames: f64) -> f32 {
        let last = (frames - 1.0).max(0.0);
        let place = if self.cut.backwards {
            self.start + self.length - 1.0 - now
        } else {
            self.start + now
        };
        let edge = place.clamp(0.0, last);
        if (place - edge).abs() < f64::EPSILON {
            return reader.at(place);
        }
        let turned = (2.0 * edge - place).clamp(0.0, last);
        (2.0 * reader.at(edge) - reader.at(turned)).clamp(-1.0, 1.0)
    }

    fn sound(&self, reader: &Reader, frames: f64) -> f32 {
        let here = self.read(reader, self.now, frames);
        let into = self.now - (self.length - self.seam);
        if !self.cut.play.goes_round() || into <= 0.0 {
            return here;
        }
        let round = self.length - self.back_to;
        let next = self.read(reader, self.now - round, frames);
        here + (next - here) * smooth((into / self.seam) as f32)
    }

    /// Keeps its two ends from clicking.
    fn edges(&self, speed: f64, rate: f32) -> f32 {
        let begun = smooth((self.age + 1.0) / (IN_SECONDS * rate));
        if self.cut.play.goes_round() {
            return begun;
        }
        let to_go = ((self.length - self.now) / speed) as f32;
        begun * smooth(to_go / (OUT_SECONDS * rate))
    }

    fn step(&mut self, speed: f64) {
        self.age += 1.0;
        self.now += speed;
        if self.now < self.length {
            return;
        }
        if self.cut.play.goes_round() {
            let round = self.length - self.back_to;
            self.now = self.back_to + (self.now - self.length) % round;
        } else {
            self.is_over = true;
        }
    }

    fn next(&mut self, ask: &Ask, wave: &Wave, tools: &Tools) -> [f32; BLOCK] {
        let mut out = [0.0; BLOCK];
        let notes = f64::from(ask.note) - f64::from(self.cut.root)
            + f64::from(ask.notes)
            + f64::from(self.cut.fine);
        let rates = f64::from(wave.rate()) / f64::from(tools.sample_rate);
        let speed = ((notes / 12.0).exp2() * rates).min(HIGHEST);
        let Some(reader) = Reader::new(wave, speed) else {
            self.is_over = true;
            return out;
        };
        let before = self.left;
        if ask.lasting <= 0.0 && self.cut.play != crate::sample::Play::Once {
            self.left *= left(tools.block_seconds, fade_seconds(ask.part.knobs));
        }
        let frames = wave.frames() as f64;
        for (x, faded) in out.iter_mut().zip(glide(before, self.left)) {
            if self.is_over {
                break;
            }
            *x = self.sound(&reader, frames) * self.edges(speed, tools.sample_rate) * faded;
            self.step(speed);
        }
        self.is_over |= self.left < GONE;
        out.map(|x| x * ask.velocity)
    }
}

/// One voice that plays a sample.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct SamplerBody(Option<Playing>);

impl SamplerBody {
    pub fn is_playing(&self) -> bool {
        self.0.is_some_and(|playing| !playing.is_over)
    }

    pub fn stop(&mut self) {
        self.0 = None;
    }

    /// The next block, and whether another note began in it.
    pub fn block(&mut self, ask: &Ask, tools: &Tools) -> ([f32; BLOCK], bool) {
        let find = |id: u64| tools.samples.iter().find(|sample| sample.id == id);
        let begins = ask.begins || (ask.lasting > 0.0 && self.0.is_none());
        if begins {
            let new = |cut: Cut| {
                let wave = find(cut.id).map(|sample: &Sample| &*sample.wave);
                Playing::new(cut, &ask.part, wave)
            };
            self.0 = ask.part.sample.map(new);
        }
        let Some(playing) = self.0.as_mut().filter(|playing| !playing.is_over) else {
            return ([0.0; BLOCK], begins);
        };
        match find(playing.cut.id) {
            Some(sample) if !sample.is_missing() => {
                (playing.next(ask, &sample.wave, tools), begins)
            }
            // It was taken out of the song while it played.
            _ => {
                playing.is_over = true;
                ([0.0; BLOCK], true)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample::Play;
    use crate::score::Instruments;
    use crate::synth::first_parts;
    use std::f64::consts::TAU;
    use std::sync::Arc;

    const RATE: f32 = 48_000.0;

    fn tone(hz: f64, rate: u32, seconds: f64) -> Vec<f32> {
        let count = (seconds * f64::from(rate)) as usize;
        let turn = TAU * hz / f64::from(rate);
        (0..count)
            .map(|at| ((at as f64 * turn).sin() * 0.5) as f32)
            .collect()
    }

    fn part(play: Play, knobs: [f32; 4]) -> Part {
        Part {
            sound: crate::sample::SAMPLE,
            knobs,
            sample: Some(Cut {
                id: 1,
                root: 60,
                fine: 0.0,
                play,
                backwards: false,
                piece: 0,
            }),
            ..first_parts()[0]
        }
    }

    struct Hand {
        note: u8,
        /// Blocks that the key is held.
        held: usize,
        blocks: usize,
    }

    fn played(rate: u32, sound: Vec<f32>, part: Part, hand: &Hand) -> Vec<f32> {
        ready();
        let samples = [Sample {
            id: 1,
            name: "Test".into(),
            wave: Arc::new(Wave::new(rate, sound)),
            is_changed: false,
        }];
        let tools = Tools {
            instruments: Instruments::ready(),
            samples: &samples,
            sample_rate: RATE,
            block_seconds: BLOCK as f32 / RATE,
        };
        let mut body = SamplerBody::default();
        (0..hand.blocks)
            .flat_map(|block| {
                let ask = Ask {
                    sound: &SAMPLER,
                    part,
                    note: hand.note,
                    notes: 0.0,
                    velocity: 1.0,
                    lasting: f32::from(u8::from(block < hand.held)),
                    begins: block == 0,
                    follows: false,
                    restarts: false,
                    seed: 0,
                };
                body.block(&ask, &tools).0
            })
            .collect()
    }

    /// How loud the tone is, and how much there is of everything else, in decibels below 0.5.
    #[allow(clippy::many_single_char_names)]
    fn purity(sound: &[f32], hz: f64) -> (f64, f64) {
        let turn = TAU * hz / f64::from(RATE);
        let count = sound.len() as f64;
        // A window, so that the length does not have to fit the tone.
        let weight = |at: usize| (0.5 - 0.5 * (TAU * at as f64 / count).cos()).powi(2);
        let (mut a, mut b, mut c, mut d, mut e) = (0.0, 0.0, 0.0, 0.0, 0.0);
        for (at, x) in sound.iter().enumerate() {
            let (sin, cos) = (at as f64 * turn).sin_cos();
            let (w, x) = (weight(at), f64::from(*x));
            a += w * sin * sin;
            b += w * sin * cos;
            c += w * cos * cos;
            d += w * x * sin;
            e += w * x * cos;
        }
        let whole = a * c - b * b;
        let (sin_share, cos_share) = ((d * c - e * b) / whole, (e * a - d * b) / whole);
        let (mut rest, mut all) = (0.0, 0.0);
        for (at, x) in sound.iter().enumerate() {
            let (sin, cos) = (at as f64 * turn).sin_cos();
            let left = f64::from(*x) - sin_share * sin - cos_share * cos;
            rest += weight(at) * left * left;
            all += weight(at) * 0.125;
        }
        let loud = 20.0 * (sin_share.hypot(cos_share) / 0.5).log10();
        (loud, 10.0 * (rest / all).max(1e-20).log10())
    }

    fn one_tone(hz: f64, rate: u32, note: u8) -> (f64, f64, f64) {
        let hand = Hand {
            note,
            held: 9_999,
            blocks: 1_000,
        };
        let higher = 2.0_f64.powf((f64::from(note) - 60.0) / 12.0);
        let seconds = 0.4 * higher.max(1.0);
        let part = part(Play::Held, WHOLE);
        let sound = played(rate, tone(hz, rate, seconds), part, &hand);
        let (loud, rest) = purity(&sound[1_000..11_000], hz * higher);
        (hz * higher, loud, rest)
    }

    #[test]
    fn every_key_has_its_pitch_and_nothing_else_is_heard() {
        let mut worst = (0.0_f64, -200.0_f64);
        for rate in [22_050, 44_100, 48_000, 96_000] {
            for hz in [55.0, 440.0, 1_000.0, 3_000.0, 7_000.0, 9_000.0] {
                for note in [24, 41, 55, 59, 60, 61, 64, 67, 71, 72, 73, 79, 84, 90, 96] {
                    let (hz, loud, rest) = one_tone(hz, rate, note);
                    if hz > 17_000.0 || (rate == 22_050 && hz * 1.1 > 9_500.0 && note < 60) {
                        continue;
                    }
                    worst = (worst.0.min(loud), worst.1.max(rest));
                }
            }
        }
        assert!(worst.0 > -0.5 && worst.1 < -90.0, "{worst:?}");
    }

    #[test]
    fn what_gets_too_high_to_hear_does_not_come_back() {
        let mut worst = -200.0_f64;
        for (rate, hz) in [(48_000, 15_000.0), (48_000, 20_000.0), (44_100, 12_500.0)] {
            for note in 60..=107 {
                let higher = 2.0_f64.powf((f64::from(note) - 60.0) / 12.0);
                // Above 20 kHz up to half the rate nobody hears anything, but it is not wrong either.
                if hz * higher < 28_000.0 {
                    continue;
                }
                let hand = Hand {
                    note,
                    held: 9_999,
                    blocks: 500,
                };
                let sound = tone(hz, rate, 0.2 * higher);
                let out = played(rate, sound, part(Play::Held, WHOLE), &hand);
                let heard = &out[1_000..5_000];
                let power = heard.iter().map(|x| f64::from(x * x)).sum::<f64>() / 4_000.0;
                let loud = 10.0 * (power / 0.125).max(1e-20).log10();
                worst = worst.max(loud);
            }
        }
        assert!(worst < -75.0, "{worst}");
    }
}
