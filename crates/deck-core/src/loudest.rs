//! How loud a sound gets.

/// How far a sound is from silence at its loudest moment, up or down. What is no number does not count.
pub fn loudest(sound: &[f32]) -> f32 {
    sound.iter().fold(0.0, |most, x| most.max(x.abs()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_the_farthest_from_silence_on_either_side() {
        assert_eq!(loudest(&[0.2, -0.7, 0.5]), 0.7);
        assert_eq!(loudest(&[0.2, 0.9, -0.5]), 0.9);
        assert_eq!(loudest(&[]), 0.0);
        assert_eq!(loudest(&[f32::NAN, -0.3, f32::NAN]), 0.3);
    }
}
