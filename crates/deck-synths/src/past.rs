//! What a voice has played, to be heard again a little later. The only state that is too big to copy.

use crate::source::LOWEST_HZ;

/// Reading between samples needs a few more.
const SPARE: f32 = 4.0;
/// Reading between four samples needs one that is newer.
pub(crate) const SHORTEST: f32 = 2.0;

#[derive(Clone, Debug)]
pub(crate) struct Past {
    memory: Box<[f32]>,
    now: usize,
    /// How much of the memory belongs to this note.
    known: usize,
}

impl Past {
    /// Room for half a turn of the lowest note.
    pub fn new(rate: f32) -> Self {
        let longest = (rate / (2.0 * LOWEST_HZ) + SPARE) as usize;
        Self {
            memory: vec![0.0; longest.next_power_of_two()].into_boxed_slice(),
            now: 0,
            known: 0,
        }
    }

    #[must_use]
    pub fn forgotten(mut self) -> Self {
        if cfg!(feature = "delay") {
            self.memory.fill(0.0);
        }
        Self { known: 0, ..self }
    }

    pub fn push(&mut self, x: f32) {
        if let Some(place) = self.memory.get_mut(self.now) {
            *place = x;
        }
        self.now = (self.now + 1) & (self.memory.len() - 1);
        self.known = (self.known + 1).min(self.memory.len());
    }

    fn back(&self, samples: usize) -> f32 {
        if samples > self.known {
            return 0.0;
        }
        let place = self.now.wrapping_sub(samples) & (self.memory.len() - 1);
        self.memory.get(place).copied().unwrap_or(0.0)
    }

    /// Between samples, along the curve through the four around it. A straight line would take away
    /// the top end of some notes and not of others.
    pub fn read(&self, delay: f32) -> f32 {
        if cfg!(feature = "delay") {
            let newest = self.now.wrapping_sub(1) & (self.memory.len() - 1);
            return prime_signal::delay_read(&self.memory, newest, delay - 1.0);
        }
        let whole = delay as usize;
        let x = delay - whole as f32;
        let (before, after, last) = (x + 1.0, x - 1.0, x - 2.0);
        -self.back(whole.saturating_sub(1)) * x * after * last / 6.0
            + self.back(whole) * before * after * last / 2.0
            - self.back(whole + 1) * before * x * last / 2.0
            + self.back(whole + 2) * before * x * after / 6.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_between_samples_and_forgets() {
        let mut past = Past::new(48_000.0);
        for at in 0_u16..10_000 {
            past.push(f32::from(at));
        }
        assert!((past.read(2.0) - 9998.0).abs() < 0.01);
        assert!((past.read(100.25) - 9899.75).abs() < 0.01);
        assert!((past.read(3000.0) - 7000.0).abs() < 0.01);
        let mut past = past.forgotten();
        past.push(1.0);
        assert!(past.read(3.0).abs() < f32::EPSILON);
    }
}
