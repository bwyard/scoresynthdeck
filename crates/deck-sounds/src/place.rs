/// The end of a knob is reached a little early, so that the last of a list is as easy to find as the others.
/// Saved songs have where a knob is, so this never changes.
const STRETCH: f32 = 1.02;

/// Which one of an even list a knob is at, from 0 to 1.
pub fn place_of(knob: f32, count: usize) -> usize {
    ((knob * STRETCH * count as f32) as usize).min(count.saturating_sub(1))
}

/// Where on the knob the middle of one of an even list is.
pub const fn middle_of(at: usize, count: usize) -> f32 {
    (at as f32 + 0.5) / (count as f32 * STRETCH)
}

/// Where on the knob one of an even list begins.
pub(crate) fn begin_of(at: usize, count: usize) -> f32 {
    at as f32 / (count as f32 * STRETCH)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn a_knob_is_at_the_one_whose_middle_it_is_in() {
        for count in 1..=64 {
            for at in 0..count {
                assert_eq!(place_of(middle_of(at, count), count), at, "{at} of {count}");
            }
        }
    }

    #[test]
    fn the_last_one_is_reached_before_the_end() {
        assert_eq!(place_of(0.99, 32), 31);
        assert_eq!(place_of(1.0, 32), 31);
        assert_eq!(place_of(0.0, 32), 0);
    }

    proptest! {
        #[test]
        fn it_is_always_one_of_the_list(knob in any::<f32>(), count in 1_usize..100) {
            prop_assert!(place_of(knob, count) < count);
        }
    }
}
