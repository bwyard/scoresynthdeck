//! Finds where the sound is in what a microphone heard, and makes it loud enough to play.

/// Anything softer is the noise of the microphone itself.
const SILENT: f32 = 0.003;
const LOUD_ENOUGH: f32 = 0.7;
const MOST_GAIN: f32 = 8.0;
/// The room is as loud as the softest tenth of the recording. A sound is this much louder.
const OVER_THE_ROOM: f32 = 2.5;
/// How loud a sound is, next to its loudest moment, when it begins and when it is over.
const BEGINS: f32 = 0.05;
const IS_OVER: f32 = 0.01;
/// The room never counts as louder than this, or a tone that goes on and on would be the room.
const MOST_ROOM: f32 = 0.3;
const PER_BLOCK: f32 = 0.005;
/// So that nothing of the first hit is lost, and the last tone can fade.
const BEFORE: f32 = 0.01;
const AFTER: f32 = 0.05;
/// The finger that ends the recording is heard too. That is no part of the sound.
const FINGER: f32 = 0.08;

/// A recording that is ready to be kept.
#[derive(Debug, PartialEq)]
pub struct Trimmed {
    /// All that was heard, louder if it was soft.
    pub sound: Vec<f32>,
    /// Where it begins and ends in that, from 0 to 1.
    pub between: (f32, f32),
}

fn loudest(sound: &[f32]) -> f32 {
    sound.iter().fold(0.0, |most, x| most.max(x.abs()))
}

/// How loud the room is when nobody makes a sound.
fn room(blocks: &[f32]) -> f32 {
    let mut sorted = blocks.to_vec();
    sorted.sort_unstable_by(f32::total_cmp);
    sorted.get(sorted.len() / 10).copied().unwrap_or_default()
}

/// Nothing when there was nothing to hear.
pub fn trimmed(sound: &[f32], sample_rate: u32) -> Option<Trimmed> {
    let rate = sample_rate as f32;
    let frames = |seconds: f32| (seconds * rate) as usize;
    // Some microphones have their silence beside zero, which would be a click at the start.
    let middle = sound.iter().map(|x| f64::from(*x)).sum::<f64>() / sound.len().max(1) as f64;
    let sound: Vec<f32> = sound.iter().map(|x| x - middle as f32).collect();
    let finger = frames(FINGER).min(sound.len() / 4);
    let (heard, _) = sound.split_at_checked(sound.len() - finger)?;
    let most = loudest(heard);
    if most < SILENT {
        return None;
    }
    let block = frames(PER_BLOCK).max(1);
    let blocks: Vec<f32> = heard.chunks(block).map(loudest).collect();
    let room = (room(&blocks) * OVER_THE_ROOM).min(most * MOST_ROOM);
    let is_heard = |part: f32| {
        let least = (most * part).max(room).max(SILENT);
        move |x: &f32| x.abs() >= least
    };
    let first = heard.iter().position(is_heard(BEGINS))?;
    let last = heard.iter().rposition(is_heard(IS_OVER))?;
    let from = first.saturating_sub(frames(BEFORE));
    let to = (last + 1 + frames(AFTER)).min(heard.len());
    let gain = (LOUD_ENOUGH / most).min(MOST_GAIN);
    let place = |at: usize| (at as f64 / sound.len() as f64) as f32;
    Some(Trimmed {
        between: (place(from), place(to)),
        sound: sound
            .into_iter()
            .map(|x| (x * gain).clamp(-1.0, 1.0))
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 10_000;

    /// Noise of a room that is so loud, always the same.
    fn noise(level: f32, frames: usize) -> Vec<f32> {
        (0..frames)
            .scan(1_u32, |seed, _| {
                *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                Some(((*seed >> 16) as f32 / 32_768.0 - 1.0) * level)
            })
            .collect()
    }

    /// A hit after a second, that fades for half a second, in a recording of three seconds.
    fn hit(level: f32, room: f32) -> Vec<f32> {
        let mut sound = noise(room, 30_000);
        for (at, x) in sound[10_000..].iter_mut().enumerate() {
            let seconds = at as f32 / RATE as f32;
            *x += level * (-12.0 * seconds).exp() * (seconds * 1_500.0).cos();
        }
        sound
    }

    fn seconds(trimmed: &Trimmed) -> (f32, f32) {
        let whole = trimmed.sound.len() as f32 / RATE as f32;
        (trimmed.between.0 * whole, trimmed.between.1 * whole)
    }

    #[test]
    fn a_hit_begins_where_it_is_heard_and_ends_when_it_has_faded() {
        for (level, room) in [(0.9, 0.0), (0.5, 0.004), (0.2, 0.01), (0.05, 0.002)] {
            let trimmed = trimmed(&hit(level, room), RATE).unwrap();
            let (from, to) = seconds(&trimmed);
            assert!((0.985..=0.995).contains(&from), "{level} {room}: {from}");
            assert!((1.15..=1.5).contains(&to), "{level} {room}: {to}");
            assert_eq!(trimmed.sound.len(), 30_000);
        }
    }

    #[test]
    fn a_tone_that_goes_on_is_kept_whole_up_to_the_finger() {
        let tone: Vec<f32> = (0..20_000)
            .map(|at| (at as f32 * 0.2).sin() * 0.4)
            .collect();
        let trimmed = trimmed(&tone, RATE).unwrap();
        let (from, to) = seconds(&trimmed);
        assert!(from == 0.0 && (to - 1.92).abs() < 1e-3, "{from} {to}");
    }

    #[test]
    fn the_finger_that_ends_it_does_not_count() {
        let mut sound = hit(0.5, 0.001);
        let clean = trimmed(&sound, RATE).unwrap();
        for x in &mut sound[29_500..29_600] {
            *x = 0.9;
        }
        let with_finger = trimmed(&sound, RATE).unwrap();
        let (one, two) = (seconds(&clean), seconds(&with_finger));
        assert!((one.0 - two.0).abs() < 0.01 && (one.1 - two.1).abs() < 0.05);
    }

    #[test]
    fn silence_and_nothing_at_all_are_no_sound() {
        assert_eq!(trimmed(&[], RATE), None);
        assert_eq!(trimmed(&vec![0.2; 9_000], RATE), None);
        assert_eq!(trimmed(&noise(0.002, 9_000), RATE), None);
    }

    #[test]
    fn a_soft_sound_gets_louder_but_not_more_than_eight_times() {
        let most = |level| loudest(&trimmed(&hit(level, 0.0), RATE).unwrap().sound);
        assert!((most(0.3) - LOUD_ENOUGH).abs() < 0.02);
        assert!((most(0.02) - 0.16).abs() < 0.01);
    }

    #[test]
    fn a_single_moment_is_enough() {
        for frames in 1..40 {
            let mut sound = vec![0.0; frames];
            sound[0] = 0.5;
            if let Some(trimmed) = trimmed(&sound, RATE) {
                let (from, to) = trimmed.between;
                assert!(from < to && to <= 1.0, "{frames}: {from} {to}");
            }
        }
    }
}
