/// About one step of a MIDI knob, on a dial from 0 to 1.
const NEAR: f32 = 0.01;
/// How many places of a knob can be on their way to the sound at once.
const ON_THEIR_WAY: usize = 64;

/// Lets a knob change something only once it has come to where that is now, so nothing jumps.
#[derive(Clone, Debug, Default)]
pub(crate) struct Grip {
    last: Option<f32>,
    /// What the knob asked for lately. The sound answers a moment later, with one of these.
    asked: Vec<f32>,
}

impl Grip {
    /// For a knob that is known to be here.
    pub fn at(place: f32) -> Self {
        Self {
            last: Some(place),
            ..Self::default()
        }
    }

    pub fn takes(&mut self, value: f32, now: f32) -> bool {
        let last = self.last.replace(value);
        let answer = self.asked.iter().position(|at| (at - now).abs() <= NEAR);
        if let Some(answer) = answer {
            self.asked.drain(..answer);
        } else {
            // It never had it, or something else has moved it since.
            self.asked.clear();
            let is_near = (value - now).abs() <= NEAR;
            let has_passed = last.is_some_and(|last| (last - now) * (value - now) <= 0.0);
            if !is_near && !has_passed {
                return false;
            }
            self.asked.push(now);
        }
        if self.asked.len() == ON_THEIR_WAY {
            self.asked.remove(1);
        }
        self.asked.push(value);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_does_not_remember_more_and_more_without_an_answer() {
        let mut grip = Grip::at(1.0);
        for step in (0..200).chain((0..200).rev()) {
            assert!(grip.takes(step as f32 / 200.0, 1.0));
            assert!(grip.asked.len() <= ON_THEIR_WAY);
        }
    }
}
