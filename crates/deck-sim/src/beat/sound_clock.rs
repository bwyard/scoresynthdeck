/// How fast it corrects itself, in seconds.
const CALM: f64 = 1.0;
/// Farther off than this is not a shake. The sound had a gap, or began anew.
const TOO_FAR: f64 = 0.05;

/// When every piece of sound is heard, without the shaking of the thread that says so. The sound card counts
/// evenly, so each piece begins where the last one ended, and that only slowly follows what is said.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SoundClock {
    next: Option<f64>,
    passed: f64,
}

impl SoundClock {
    /// When the next piece is heard, which is said to be `heard` and takes so many seconds.
    pub fn heard(&mut self, heard: f64, seconds: f64) -> f64 {
        let next = self.next.filter(|next| (heard - next).abs() < TOO_FAR);
        if next.is_none() {
            self.passed = 0.0;
        }
        self.passed = (self.passed + seconds).min(CALM);
        let part = (seconds / self.passed).min(1.0);
        let at = next.map_or(heard, |next| next + (heard - next) * part);
        self.next = Some(at + seconds);
        at
    }

    /// When the first sound is heard that was not made yet.
    pub fn next(&self) -> Option<f64> {
        self.next
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn it_shakes_far_less_than_what_it_is_told(
            shakes in prop::collection::vec(-0.003..0.003, 1_000),
            drift in -1e-4_f64..1e-4,
        ) {
            let mut clock = SoundClock::default();
            let mut last = f64::MIN;
            for (at, shake) in (0_u32..).zip(shakes) {
                let right = f64::from(at) * 0.01 * (1.0 + drift);
                let heard = clock.heard(right + shake, 0.01);
                prop_assert!(heard > last);
                last = heard;
                if at > 100 {
                    prop_assert!((heard - right).abs() < 0.001, "{}", heard - right);
                }
            }
        }
    }

    #[test]
    fn after_a_gap_it_begins_anew() {
        let mut clock = SoundClock::default();
        assert_eq!(clock.next(), None);
        assert_eq!(
            [clock.heard(1.0, 0.01), clock.heard(1.01, 0.01)],
            [1.0, 1.01]
        );
        assert_eq!(clock.heard(5.0, 0.01), 5.0);
        assert_eq!(clock.next(), Some(5.01));
    }
}
