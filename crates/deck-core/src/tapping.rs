//! The speed that somebody taps, and how far a song can be pushed to fit a record. Only sums, so they are the same
//! whatever is tapped on. All times are in seconds, from any moment on.

/// How much faster or slower a song goes while it is pushed.
pub const PUSH: f32 = 0.04;

/// Fewer taps than this can be an accident.
const FEWEST: usize = 4;
/// The ones before these do not count any more.
const MOST: usize = 9;
/// The slowest and the fastest it gets, as with the slider of the speed.
const SLOWEST: f64 = 60.0;
const FASTEST: f64 = 180.0;
/// Nobody taps twice so quickly. It is one tap of a button that bounces.
const BOUNCE: f64 = 0.12;
/// After a longer wait somebody begins again.
const LONGEST: f64 = 2.0;
/// How far a tap can be from its time, as a part of a beat. Otherwise it is another speed, or a beat was left out.
const UNEVEN: f64 = 0.3;

/// How fast a song goes for a push from -1 to 1. At 0, or when it is no number, it goes as it says itself.
pub fn pushed(how: f32) -> f32 {
    let how = if how.is_finite() { how } else { 0.0 };
    1.0 + how.clamp(-1.0, 1.0) * PUSH
}

/// The last taps, from the first to the last.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Taps {
    times: [f64; MOST],
    count: usize,
}

impl Taps {
    fn times(&self) -> &[f64] {
        self.times.get(..self.count).unwrap_or_default()
    }

    /// With one more, or with only this one when it does not belong to those before.
    #[must_use]
    pub fn tapped(self, now: f64) -> Self {
        if !now.is_finite() {
            return self;
        }
        let passed = self.times().last().map(|last| now - last);
        if passed.is_some_and(|passed| (0.0..BOUNCE).contains(&passed)) {
            return self;
        }
        let is_next = passed.is_some_and(|passed| (0.0..=LONGEST).contains(&passed));
        let begun = if is_next { self } else { Self::default() };
        let is_even = begun.beat().is_none_or(|beat| {
            let off = passed.unwrap_or_default() / beat - 1.0;
            off.abs() <= UNEVEN
        });
        // At another speed the tap before is its first one.
        let kept = if is_even { MOST - 1 } else { 1 };
        let times = begun.times();
        let kept = times.iter().skip(times.len().saturating_sub(kept));
        let mut next = kept.copied().chain([now]);
        let count = times.len().min(if is_even { MOST - 1 } else { 1 }) + 1;
        Self {
            times: std::array::from_fn(|_| next.next().unwrap_or_default()),
            count,
        }
    }

    pub fn count(&self) -> usize {
        self.count
    }

    /// Seconds from one tap to the next: the straight line that is nearest to all of them, so that one that is a
    /// little early or late hardly counts.
    fn beat(&self) -> Option<f64> {
        let times = self.times();
        if times.len() < 2 {
            return None;
        }
        let count = times.len() as f64;
        let middle = (count - 1.0) / 2.0;
        let mean = times.iter().sum::<f64>() / count;
        let places = (0..times.len()).map(|at| at as f64 - middle);
        let (up, along) = places
            .zip(times)
            .fold((0.0, 0.0), |(up, along), (place, time)| {
                (up + place * (time - mean), along + place * place)
            });
        Some(up / along)
    }

    /// Beats in a minute, to a tenth. It is nothing until there are enough taps. Somebody who taps every second
    /// beat, or two for each, gets the speed between that a song can have.
    pub fn tempo(&self) -> Option<f32> {
        if self.count < FEWEST {
            return None;
        }
        let tempo = 60.0 / self.beat()?;
        let tempo = if tempo < SLOWEST { tempo * 2.0 } else { tempo };
        let tempo = if tempo > FASTEST { tempo / 2.0 } else { tempo };
        let tempo = if tempo > FASTEST { tempo / 2.0 } else { tempo };
        Some((tempo.clamp(SLOWEST, FASTEST) as f32 * 10.0).round() / 10.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn taps(times: impl IntoIterator<Item = f64>) -> Taps {
        times.into_iter().fold(Taps::default(), Taps::tapped)
    }

    fn even(tempo: f64, count: u8) -> impl Iterator<Item = f64> {
        (0..count).map(move |at| 1_000.0 + f64::from(at) * 60.0 / tempo)
    }

    #[test]
    fn four_taps_are_a_speed_and_three_are_not() {
        assert_eq!(taps(even(120.0, 3)).tempo(), None);
        assert_eq!(taps(even(120.0, 4)).tempo(), Some(120.0));
        assert_eq!(taps(even(92.5, 6)).tempo(), Some(92.5));
    }

    #[test]
    fn every_second_beat_and_two_for_each_are_also_a_speed() {
        for (tapped, tempo) in [(45.0, 90.0), (59.0, 118.0), (181.0, 90.5), (400.0, 100.0)] {
            assert_eq!(taps(even(tapped, 6)).tempo(), Some(tempo), "{tapped}");
        }
    }

    #[test]
    fn a_long_wait_and_a_clock_that_goes_back_begin_again() {
        for next in [1_004.1, 900.0] {
            let all = taps(even(120.0, 5).chain([next]));
            assert_eq!((all.count(), all.tempo()), (1, None));
        }
    }

    #[test]
    fn a_button_that_bounces_taps_once() {
        let bouncing = even(120.0, 6).flat_map(|at| [at, at, at + 0.02, at + 0.1]);
        assert_eq!(taps(bouncing), taps(even(120.0, 6)));
    }

    #[test]
    fn at_another_speed_the_old_taps_do_not_count() {
        let last = even(80.0, 8).last().unwrap_or_default();
        let faster = |count: u8| (1..=count).map(move |at| last + f64::from(at) * 0.4);
        assert_eq!(taps(even(80.0, 8).chain(faster(2))).tempo(), None);
        assert_eq!(taps(even(80.0, 8).chain(faster(3))).tempo(), Some(150.0));
    }

    #[test]
    fn what_is_no_number_is_no_tap_and_no_push() {
        let all = taps(even(120.0, 4));
        assert_eq!(all.tapped(f64::NAN).tapped(f64::INFINITY), all);
        assert_eq!([0.0, f32::NAN, f32::INFINITY].map(pushed), [1.0; 3]);
        assert_eq!([1.0, -1.0, 7.0].map(pushed), [1.04, 0.96, 1.04]);
    }

    proptest! {
        /// A hand is some hundredths of a second early or late.
        #[test]
        fn a_hand_that_is_not_exact_is_near(
            tempo in 62.0_f64..176.0,
            off in prop::collection::vec(-0.02_f64..0.02, 9),
        ) {
            let times = even(tempo, 9).zip(off).map(|(at, off)| at + off);
            let tapped = f64::from(taps(times).tempo().unwrap());
            prop_assert!((tapped / tempo - 1.0).abs() < 0.02, "{} for {}", tapped, tempo);
        }

        /// Whatever is tapped, it is a speed that the slider has too, or none.
        #[test]
        fn it_is_never_out_of_range(times in prop::collection::vec(-5.0_f64..5.0, 0..40)) {
            let now = times.iter().scan(0.0, |now, passed| {
                *now += passed.abs() * 0.4;
                Some(*now)
            });
            let all = taps(now);
            prop_assert!(all.count() <= MOST);
            prop_assert!(all.tempo().is_none_or(|tempo| (60.0..=180.0).contains(&tempo)));
        }
    }
}
