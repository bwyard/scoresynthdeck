use crate::sounds::{Dial, between};

/// How long the slide from one note to the next takes. It goes with every sound.
pub const GLIDE: Dial = between("Glide", "At once", "Slow");
const LONGEST_GLIDE: f32 = 2.0;

/// The seconds a slide takes when [`GLIDE`] is at `knob`.
pub fn glide_seconds(knob: f32) -> f32 {
    let knob = if knob.is_finite() { knob } else { 0.0 };
    LONGEST_GLIDE * knob.clamp(0.0, 1.0).powi(2)
}

/// A pitch on its way to another one. Any voice can follow it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slide {
    from: f32,
    to: f32,
    seconds: f32,
    passed: f32,
}

impl Slide {
    /// Stands still at a pitch.
    pub fn at(hz: f32) -> Self {
        Self {
            from: hz,
            to: hz,
            seconds: 0.0,
            passed: 0.0,
        }
    }

    pub fn hz(self) -> f32 {
        if self.passed < self.seconds {
            prime_osc::glide(self.from, self.to, self.passed / self.seconds)
        } else {
            self.to
        }
    }

    /// Goes to another pitch from where it is now.
    #[must_use]
    pub fn toward(self, hz: f32, seconds: f32) -> Self {
        Self {
            from: self.hz(),
            to: hz,
            seconds,
            passed: 0.0,
        }
    }

    #[must_use]
    pub fn after(self, seconds: f32) -> Self {
        Self {
            passed: self.passed + seconds,
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_near(slide: Slide, hz: f32) -> bool {
        (slide.hz() - hz).abs() < 0.01
    }

    #[test]
    fn goes_by_equal_intervals_and_stays_where_it_arrives() {
        let slide = Slide::at(110.0).toward(440.0, 1.0);
        assert!(is_near(slide, 110.0));
        assert!(is_near(slide.after(0.5), 220.0));
        assert!(is_near(slide.after(0.5).after(9.0), 440.0));
    }

    #[test]
    fn a_new_goal_does_not_jump() {
        let halfway = Slide::at(110.0).toward(440.0, 1.0).after(0.5);
        assert!(is_near(halfway.toward(55.0, 1.0), 220.0));
        assert!(is_near(halfway.toward(55.0, 0.0), 55.0));
    }

    #[test]
    fn the_knob_goes_from_at_once_to_slow() {
        assert!(glide_seconds(0.0).abs() < f32::EPSILON);
        assert!(glide_seconds(0.4) < glide_seconds(0.6));
        assert!((glide_seconds(7.0) - LONGEST_GLIDE).abs() < f32::EPSILON);
        assert!(glide_seconds(f32::NAN).abs() < f32::EPSILON);
    }
}
