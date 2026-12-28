//! Finding the hits of made-up beats, whose times are known.
#![allow(clippy::indexing_slicing)]

use deck_core::{MOST_PIECES, Wave, hits};
use proptest::prelude::*;

const RATE: u32 = 44_100;

#[derive(Clone, Copy, Debug)]
enum Drum {
    Kick,
    Snare,
    Hat,
    Pluck,
}
use Drum::{Hat, Kick, Pluck, Snare};

/// The same rubbish every time, from -1 to 1.
fn noise(at: usize) -> f32 {
    let mixed = (at as u32).wrapping_mul(2_654_435_769).rotate_left(13);
    let mixed = (mixed ^ (mixed >> 15)).wrapping_mul(2_246_822_519);
    ((mixed >> 8) as f32 / 8_388_608.0) - 1.0
}

fn sound_of(drum: Drum, at: usize) -> f32 {
    let seconds = at as f32 / RATE as f32;
    let tone = |hz: f32| (seconds * hz * std::f32::consts::TAU).sin();
    let fades = |per_second: f32| (-seconds * per_second).exp();
    match drum {
        Kick => tone(50.0 + 60.0 * fades(40.0)) * fades(12.0) * 0.8,
        Snare => (noise(at) * 0.4 + tone(190.0) * 0.4) * fades(18.0),
        Hat => (noise(at) - noise(at + 1)) * 0.12 * fades(50.0),
        Pluck => (tone(330.0) + 0.5 * tone(660.0) + 0.3 * tone(990.0)) * 0.3 * fades(5.0),
    }
}

/// These drums at these seconds, with a little hiss under it.
fn beat(drums: &[(f32, Drum, f32)], seconds: f32) -> Wave {
    let mut sound: Vec<f32> = (0..(seconds * RATE as f32) as usize)
        .map(|at| noise(at + 77) * 0.000_5)
        .collect();
    for (when, drum, loud) in drums {
        let begin = (when * RATE as f32) as usize;
        for (at, x) in sound[begin..].iter_mut().enumerate() {
            *x += sound_of(*drum, at) * loud;
        }
    }
    Wave::new(RATE, sound)
}

fn seconds(wave: &Wave, sensitivity: f32) -> Vec<f32> {
    let hits = hits(wave, (0.0, 1.0), sensitivity);
    hits.iter().map(|at| at * wave.seconds()).collect()
}

/// Whether each cut is at most this long before its hit, and never after it has begun.
fn is_at(cuts: &[f32], times: &[f32]) -> bool {
    cuts.len() == times.len()
        && cuts
            .iter()
            .zip(times)
            .all(|(cut, time)| (-0.0005..0.006).contains(&(time - cut)))
}

#[test]
fn every_hit_of_a_beat_is_found_at_its_time() {
    for tempo in [70.0, 96.0, 124.0, 174.0] {
        let step = 15.0 / tempo;
        let bar: Vec<(f32, Drum, f32)> = (0..16)
            .filter_map(|at| {
                let drum = match at {
                    0 | 6 | 10 => Kick,
                    4 | 12 => Snare,
                    at if at % 2 == 0 => Hat,
                    _ => return None,
                };
                Some((0.02 + at as f32 * step, drum, 1.0))
            })
            .collect();
        let times: Vec<f32> = bar.iter().map(|(time, ..)| *time).collect();
        let cuts = seconds(&beat(&bar, 16.0 * step + 0.1), 0.6);
        assert!(is_at(&cuts, &times), "{tempo}: {cuts:?} and not {times:?}");
    }
}

#[test]
fn notes_that_ring_into_each_other_are_cut_too() {
    let notes: Vec<_> = (0..8)
        .map(|at| (0.05 + at as f32 * 0.3, Pluck, 1.0))
        .collect();
    let times: Vec<f32> = notes.iter().map(|(time, ..)| *time).collect();
    let cuts = seconds(&beat(&notes, 2.6), 0.6);
    assert!(is_at(&cuts, &times), "{cuts:?}");
}

#[test]
fn soft_hits_are_found_when_somebody_asks_for_more() {
    let drums = [(0.1, Kick, 1.0), (0.6, Hat, 0.06), (1.1, Kick, 1.0)];
    let wave = beat(&drums, 1.6);
    assert!(is_at(&seconds(&wave, 0.2), &[0.1, 1.1]));
    assert!(is_at(&seconds(&wave, 0.95), &[0.1, 0.6, 1.1]));
}

#[test]
fn what_has_no_hits_is_one_piece() {
    let whole = |sound: Vec<f32>| hits(&Wave::new(RATE, sound), (0.0, 1.0), 0.6);
    let count = RATE as usize * 2;
    let grows = |at: usize| at as f32 / count as f32;
    let tone = |at: usize| (at as f32 * 0.03).sin() * 0.5;
    assert_eq!(whole(vec![0.0; count]), [0.0]);
    assert_eq!(whole(Vec::new()), [0.0]);
    assert_eq!(
        whole((0..count).map(|at| noise(at) * 0.3).collect()).len(),
        1
    );
    assert_eq!(whole((0..count).map(tone).collect()).len(), 1);
    assert_eq!(
        whole((0..count).map(|at| tone(at) * grows(at)).collect()).len(),
        1
    );
}

#[test]
fn only_what_is_between_two_places_is_cut() {
    let drums = [0.1, 0.5, 0.9, 1.3].map(|time| (time, Snare, 1.0));
    let wave = beat(&drums, 1.7);
    let part = |seconds: f32| seconds / wave.seconds();
    let cuts = hits(&wave, (part(0.45), part(1.2)), 0.6);
    let cuts: Vec<f32> = cuts.iter().map(|at| at * wave.seconds()).collect();
    assert!(is_at(&cuts, &[0.5, 0.9]), "{cuts:?}");
}

#[test]
fn a_very_long_beat_has_no_more_pieces_than_fit() {
    let drums: Vec<_> = (0..100).map(|at| (at as f32 * 0.2, Kick, 1.0)).collect();
    let cuts = seconds(&beat(&drums, 20.5), 0.6);
    assert_eq!(cuts.len(), MOST_PIECES);
    assert!(cuts.is_sorted());
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(40))]

    #[test]
    fn whatever_it_is_the_pieces_are_in_order_and_inside(
        sound in prop::collection::vec(-1.0_f32..=1.0, 0..3_000),
        from in 0.0_f32..1.0,
        to in 0.0_f32..1.0,
        sensitivity in -1.0_f32..2.0,
        rate in 4_000_u32..200_000,
    ) {
        let cuts = hits(&Wave::new(rate, sound), (from, to), sensitivity);
        prop_assert!(!cuts.is_empty() && cuts.len() <= MOST_PIECES);
        prop_assert!(cuts.windows(2).all(|two| two[0] < two[1]));
        prop_assert!(cuts.iter().all(|at| (0.0..=1.0).contains(at)));
    }

    /// How loud somebody recorded it makes no difference.
    #[test]
    fn a_soft_recording_has_the_same_hits(loud in 0.01_f32..1.0) {
        let drums = [(0.1, Kick, 1.0), (0.4, Hat, 1.0), (0.7, Snare, 1.0)];
        let wave = beat(&drums, 1.0);
        let soft = Wave::new(RATE, wave.sound().iter().map(|x| x * loud).collect());
        prop_assert_eq!(seconds(&soft, 0.6), seconds(&wave, 0.6));
    }
}
