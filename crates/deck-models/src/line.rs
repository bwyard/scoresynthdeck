//! A delay line: the memory of a string or a tube.

use crate::hands::safe_rate;

/// Nothing sounds lower than this, so no wave needs more memory.
const LOWEST_HZ: f32 = 50.0;
/// A string is also heard from its other end, which is further back than one wave.
const WAVES: f32 = 1.6;

/// Reads a ring of samples this long before the newest one, also between two samples: a cubic through the four
/// around it. It never makes a tone louder, so a loop with it in stays calm.
///
/// The length must be a power of two. The delay goes from 1 to the length less 3.
fn delay_read(ring: &[f32], newest: usize, delay: f32) -> f32 {
    let mask = ring.len().wrapping_sub(1);
    let ago = |samples| {
        let place = newest.wrapping_sub(samples) & mask;
        ring.get(place).copied().unwrap_or(0.0)
    };
    // Not `clamp`, which can panic.
    let delay = delay.min(ring.len().saturating_sub(3) as f32).max(1.0);
    let whole = delay as usize;
    let way = delay - whole as f32;
    let [a, b, c, d] = [whole - 1, whole, whole + 1, whole + 2].map(ago);
    let first = c - a / 3.0 - b / 2.0 - d / 6.0;
    let second = f32::midpoint(a, c) - b;
    let third = (d - a) / 6.0 + (b - c) / 2.0;
    ((third * way + second) * way + first) * way + b
}

/// Its memory is set aside once. A step takes the line and gives it back, so nobody else sees it change.
#[derive(Clone, Debug)]
pub struct Line {
    memory: Box<[f32]>,
    at: usize,
}

/// All the memory one voice needs, whatever it plays.
pub type Lines = [Line; 2];

/// Sets the memory aside. Do this before playing.
pub fn lines(sample_rate: f32) -> Lines {
    let longest = (safe_rate(sample_rate) / LOWEST_HZ * WAVES) as usize;
    let line = Line::new(longest);
    [line.clone(), line]
}

impl Line {
    fn new(longest: usize) -> Self {
        Self {
            memory: vec![0.0; (longest + 3).next_power_of_two()].into_boxed_slice(),
            at: 0,
        }
    }

    pub(crate) fn emptied(mut self) -> Self {
        self.memory.fill(0.0);
        Self { at: 0, ..self }
    }

    /// What went in this many samples ago. One is the last. Two is the shortest it can read.
    pub(crate) fn read(&self, delay: f32) -> f32 {
        delay_read(&self.memory, self.at.wrapping_sub(1), delay - 1.0)
    }

    pub(crate) fn push(mut self, x: f32) -> Self {
        let mask = self.memory.len().wrapping_sub(1);
        if let Some(place) = self.memory.get_mut(self.at & mask) {
            *place = x;
        }
        Self {
            at: self.at.wrapping_add(1) & mask,
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_went_in_also_between_samples() {
        let line = (0_u8..100).fold(Line::new(20), |line, x| line.push(f32::from(x)));
        assert_eq!(line.read(2.0), 98.0);
        assert!((line.read(7.25) - 92.75).abs() < 1e-4);
        assert_eq!(line.read(0.0), 98.0);
        assert_eq!(line.read(1e9), 100.0 - (line.memory.len() - 2) as f32);
    }

    #[test]
    fn has_room_for_the_lowest_note_at_every_rate() {
        for rate in [8_000.0, 44_100.0, 192_000.0] {
            assert!(lines(rate)[0].memory.len() as f32 > rate / LOWEST_HZ * 1.5);
        }
    }
}
