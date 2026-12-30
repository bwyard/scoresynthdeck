//! Plays notes and measures what comes out.

use deck_models::{Hands, Instrument, Knobs, Note, Voice, lines};

pub const RATE: f32 = 48_000.0;

pub fn named(name: &str) -> Instrument {
    *deck_models::INSTRUMENTS
        .iter()
        .find(|instrument| instrument.sound.name == name)
        .unwrap()
}

pub fn note(hz: f32) -> Note {
    Note {
        hz,
        velocity: 0.8,
        seed: 7,
        sample_rate: RATE,
    }
}

/// Plays a note with hands that may do something else at every second in time.
pub fn play(
    instrument: &Instrument,
    note: Note,
    seconds: f32,
    hands: impl Fn(f32) -> Hands,
) -> Vec<f32> {
    let first = Voice::start(instrument, note, hands(0.0).knobs, lines(note.sample_rate));
    let frames = (seconds * note.sample_rate) as usize;
    (0..frames)
        .scan(Some(first), |voice, at| {
            let (next, sound) = voice.take()?.step(hands(at as f32 / note.sample_rate));
            *voice = Some(next);
            Some(sound)
        })
        .collect()
}

pub fn held(instrument: &Instrument, note: Note, knobs: Knobs, seconds: f32) -> Vec<f32> {
    play(instrument, note, seconds, |_| Hands { knobs, held: true })
}

pub fn peak(sound: &[f32]) -> f32 {
    sound.iter().fold(0.0, |most, x| most.max(x.abs()))
}

pub fn loudness(sound: &[f32]) -> f32 {
    (sound.iter().map(|x| x * x).sum::<f32>() / sound.len() as f32).sqrt()
}

/// How different the sound is from itself this much later: 0 when it repeats, about 1 when it does not.
pub fn unlike(sound: &[f32], later: usize) -> f64 {
    let pairs = sound.iter().zip(&sound[later..]);
    let (apart, whole) = pairs.fold((0.0, 0.0), |(apart, whole), (&a, &b)| {
        let (a, b) = (f64::from(a), f64::from(b));
        (apart + (a - b) * (a - b), whole + a * a + b * b)
    });
    if whole > 0.0 { apart / whole } else { 1.0 }
}

/// The place of a dip between its neighbours.
fn dip(sound: &[f32], at: usize) -> f64 {
    let [a, b, c] = [at - 1, at, at + 1].map(|later| unlike(sound, later));
    let bend = a - 2.0 * b + c;
    let shift = if bend.abs() > 1e-12 {
        0.5 * (a - c) / bend
    } else {
        0.0
    };
    at as f64 + shift.clamp(-1.0, 1.0)
}

fn lowest(sound: &[f32], from: usize, to: usize) -> usize {
    (from.max(2)..=to)
        .map(|later| (later, unlike(sound, later)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap()
        .0
}

/// The pitch in Hz: the shortest time after which the sound repeats itself, measured over many waves. Nothing
/// when it does not repeat.
pub fn pitch(sound: &[f32], rate: f32, about: f32) -> Option<f32> {
    // Something that stands still is not heard, but it looks alike at every distance.
    let still = sound.iter().sum::<f32>() / sound.len() as f32;
    let sound: &[f32] = &sound.iter().map(|x| x - still).collect::<Vec<_>>();
    let wave = rate / about;
    let (from, to) = ((wave / 4.5).max(2.0) as usize, (wave * 4.5) as usize);
    let all: Vec<_> = (from..=to).map(|later| unlike(sound, later)).collect();
    let best = all.iter().copied().fold(f64::MAX, f64::min);
    if best > 0.4 {
        return None;
    }
    // Two waves later it is just as alike, or more so when one wave ends between two samples. So take the first dip
    // that is nearly the best.
    let first = all.iter().position(|&x| x < best * 1.5 + 0.08)?;
    let bottom = (first..all.len() - 1)
        .find(|&at| all[at + 1] >= all[at])
        .unwrap_or(first);
    let once = dip(sound, from + bottom);
    let waves = (0.08 * f64::from(rate) / once).clamp(1.0, 24.0).round();
    // Doubling the number of waves keeps the guess within the right dip.
    let mut long = once;
    let mut count = 1.0;
    while count < waves {
        let next = (count * 2.0_f64).min(waves);
        let guess = long / count * next;
        let reach = (once * 0.2).max(1.0);
        let at = lowest(sound, (guess - reach) as usize, (guess + reach) as usize);
        long = dip(sound, at);
        count = next;
    }
    Some((f64::from(rate) * count / long) as f32)
}

pub fn cents(hz: f32, wanted: f32) -> f32 {
    1_200.0 * (hz / wanted).log2()
}

/// How much of the sound is in the highest tones: from 0, dark, up.
pub fn sharpness(sound: &[f32]) -> f32 {
    let steps: Vec<_> = sound.windows(2).map(|two| two[1] - two[0]).collect();
    loudness(&steps) / loudness(sound).max(1e-9)
}

/// How much of one tone there is.
pub fn tone(sound: &[f32], hz: f32) -> f32 {
    let turn = std::f64::consts::TAU * f64::from(hz) / f64::from(RATE);
    let (re, im) = sound
        .iter()
        .enumerate()
        .fold((0.0, 0.0), |(re, im), (at, &x)| {
            let (sin, cos) = (turn * at as f64).sin_cos();
            (re + f64::from(x) * cos, im + f64::from(x) * sin)
        });
    (re.hypot(im) / sound.len() as f64) as f32
}

/// Where the middle of the sound is between low and high, in Hz. Every octave counts the same.
pub fn middle(sound: &[f32]) -> f32 {
    let (sum, weights) = (0_u8..36).fold((0.0, 0.0), |(sum, weights), step| {
        let octaves = f32::from(step) / 5.0;
        let hz = 120.0 * octaves.exp2();
        let weight = tone(sound, hz).powi(2) * hz;
        (sum + octaves * weight, weights + weight)
    });
    120.0 * (sum / weights).exp2()
}

/// How loud it is in each short piece, and in the middle.
fn pieces(sound: &[f32], frames: usize) -> (Vec<f32>, f32) {
    let parts: Vec<_> = sound.chunks_exact(frames).map(loudness).collect();
    let middle = parts.iter().sum::<f32>() / parts.len() as f32;
    (parts, middle)
}

/// How much the loudness goes up and down, as a part of itself.
pub fn wobble(sound: &[f32]) -> f32 {
    let (parts, middle) = pieces(sound, 960);
    let apart: Vec<_> = parts.iter().map(|x| x - middle).collect();
    loudness(&apart) / middle
}

/// How often in a second the loudness goes up and down.
pub fn wobbles(sound: &[f32]) -> f32 {
    let (parts, middle) = pieces(sound, 240);
    let ups = parts
        .windows(2)
        .filter(|two| two[0] < middle && two[1] >= middle);
    ups.count() as f32 / parts.len() as f32 * 200.0
}

/// The pitch of something close to one tone, also when that moves.
pub fn waves(sound: &[f32], rate: f32) -> f32 {
    let ups: Vec<_> = (1..sound.len())
        .filter(|&at| sound[at - 1] <= 0.0 && sound[at] > 0.0)
        .collect();
    (ups.len() - 1) as f32 * rate / (ups[ups.len() - 1] - ups[0]) as f32
}

/// The biggest corner in the sound: how far a sample is from where its neighbours point.
pub fn corner(sound: &[f32]) -> f32 {
    sound.windows(4).fold(0.0, |most, w| {
        most.max((w[0] - 3.0 * w[1] + 3.0 * w[2] - w[3]).abs())
    })
}
