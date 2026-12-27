//! Finds the hits in a recording, to cut it there. A hit is where one of three ranges, from low to high, gets louder
//! within a few hundredths of a second.

use crate::sample::Wave;

/// More pieces than this can't be told apart on the screen.
pub const MOST_PIECES: usize = 64;

/// How often it looks, in seconds.
const HOP: f64 = 0.0025;
/// How long after a moment is compared with twice that before it, in looks. Low tones and low noise go up and down more
/// slowly by themselves.
const AFTER: [usize; 3] = [8, 4, 4];
/// Two hits are never closer than this, in looks.
const APART: usize = 24;
/// Between the ranges, in Hz.
const SPLITS: [f32; 2] = [200.0, 2_500.0];
/// In decibels under the loudest moment. What is softer is silence.
const FLOOR: f32 = 50.0;
/// How many decibels louder it has to get, for the least and the most sensitivity.
const RISES: (f32, f32) = (30.0, 3.0);
/// A cut is so long before a hit, in seconds, because a sample fades in over that time.
const EARLY: f64 = 0.001;

type Bands = [f32; 3];

fn low_pass(state: &mut f32, x: f32, share: f32) -> f32 {
    *state += (x - *state) * share;
    *state
}

/// The power in each range, at every look.
fn powers(sound: &[f32], rate: f32, hop: usize) -> Vec<Bands> {
    let shares = SPLITS.map(|hz| 1.0 - (-std::f32::consts::TAU * hz / rate).exp());
    let mut states = [[0.0_f32; 2]; 2];
    let mut split = |x: f32| {
        let [low, middle] = [0, 1].map(|at| {
            let share = shares.get(at).copied().unwrap_or(1.0);
            let Some([first, second]) = states.get_mut(at) else {
                return x;
            };
            let once = low_pass(first, x, share);
            low_pass(second, once, share)
        });
        [low, middle - low, x - middle]
    };
    let power = |hop: &[f32]| {
        let sum = |sums: Bands, x: &f32| {
            let mut next = split(*x).into_iter();
            sums.map(|sum| sum + next.next().map_or(0.0, |x| x * x))
        };
        hop.iter().fold([0.0; 3], sum)
    };
    sound.chunks(hop).map(power).collect()
}

/// How much louder it gets at every look, in decibels, in the range where that is the most.
fn rises(powers: &[Bands]) -> Vec<f32> {
    let loudest = powers
        .iter()
        .map(|bands| bands.iter().sum::<f32>())
        .fold(f32::MIN_POSITIVE, f32::max);
    let floor = 10.0_f32.powf(-FLOOR / 10.0);
    let level = |looks: &[Bands], count: usize, band: usize| {
        let sum: f32 = looks.iter().filter_map(|bands| bands.get(band)).sum();
        10.0 * (sum / count as f32 / loudest + floor).log10()
    };
    let rise = |at: usize| {
        let louder = |(band, count): (usize, usize)| {
            let before = powers.get(at.saturating_sub(2 * count)..at);
            let after = powers.get(at..(at + count).min(powers.len()));
            let (before, after) = (before.unwrap_or_default(), after.unwrap_or_default());
            level(after, count, band) - level(before, before.len().max(1), band)
        };
        AFTER
            .into_iter()
            .enumerate()
            .map(louder)
            .fold(0.0, f32::max)
    };
    (0..powers.len()).map(rise).collect()
}

/// The looks with a hit, and how strong each is.
fn peaks(rises: &[f32], least: f32) -> Vec<(usize, f32)> {
    let mut found: Vec<(usize, f32)> = Vec::new();
    for (at, rise) in rises.iter().copied().enumerate() {
        if rise < least {
            continue;
        }
        let near = rises.get(at.saturating_sub(APART / 2)..(at + APART / 2).min(rises.len()));
        let is_top = near.unwrap_or_default().iter().all(|other| *other <= rise);
        let is_apart = found.last().is_none_or(|(last, _)| at - last >= APART);
        if is_top && is_apart {
            found.push((at, rise));
        }
    }
    found
}

/// The first moment of a hit, that is somewhere around this one: where it gets louder than it was.
fn begin(sound: &[f32], around: usize, hop: usize) -> usize {
    let loudest = |from: usize, to: usize| {
        let part = sound.get(from.min(sound.len())..to.min(sound.len()));
        let part = part.unwrap_or_default();
        part.iter().fold(0.0_f32, |top, x| top.max(x.abs()))
    };
    let from = around.saturating_sub(hop);
    let before = loudest(from.saturating_sub(2 * hop), from);
    let after = loudest(around, around + 4 * hop);
    let limit = before + (after - before).max(0.0) * 0.1;
    let here = sound.iter().enumerate().skip(from).take(5 * hop);
    let mut louder = here.filter(|(_, x)| x.abs() > limit).map(|(at, _)| at);
    louder.next().unwrap_or(around)
}

/// Where the pieces begin that a recording has between two places, both from 0 to 1. More `sensitivity`, from 0 to 1,
/// finds softer hits too. Silence before the first hit is no piece.
pub fn hits(wave: &Wave, (from, to): (f32, f32), sensitivity: f32) -> Vec<f32> {
    let frames = wave.frames() as f64;
    let frame = |place: f32| (f64::from(place) * frames) as usize;
    let first = frame(from).min(wave.frames());
    let sound = wave.sound().get(first..frame(to).min(wave.frames()));
    let sound = sound.unwrap_or_default();
    let rate = f64::from(wave.rate());
    let hop = ((HOP * rate) as usize).max(1);
    let powers = powers(sound, rate as f32, hop);
    let least = RISES.0 * (RISES.1 / RISES.0).powf(sensitivity.clamp(0.0, 1.0));
    let mut found = peaks(&rises(&powers), least);
    if found.len() > MOST_PIECES {
        found.sort_by(|(_, a), (_, b)| b.total_cmp(a));
        found.truncate(MOST_PIECES);
        found.sort_by_key(|(at, _)| *at);
    }
    let early = (EARLY * rate) as usize;
    let mut starts: Vec<usize> = found
        .iter()
        .map(|(at, _)| begin(sound, at * hop, hop).saturating_sub(early))
        .collect();
    let lead = starts.first().copied().unwrap_or(sound.len());
    let top = |part: &[f32]| part.iter().fold(0.0_f32, |top, x| top.max(x.abs()));
    let is_heard = top(sound.get(..lead).unwrap_or_default()) > 0.01 * top(sound);
    if (is_heard && lead > hop * APART) || starts.is_empty() {
        starts.insert(0, 0);
        starts.truncate(MOST_PIECES);
    }
    starts
        .into_iter()
        .map(|at| ((first + at) as f64 / frames.max(1.0)) as f32)
        .collect()
}
