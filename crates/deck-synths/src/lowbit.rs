//! The parts of an old game's sound chip: waves of 32 steps with 16 heights, noise from a register that shifts,
//! and a loudness that falls one step at a time. How they work is from the Pan Docs (`gbdev.io/pandocs`, CC0).
//! The waves are drawn by us.

use prime_osc::saw_step;

pub(crate) const STEPS: usize = ROUND as usize;
const ROUND: i32 = 32;
pub(crate) type Drawn = [u8; STEPS];
/// Heights and loudnesses go from 0 to this.
const HIGHEST: f32 = 15.0;

/// Up for this many of the steps.
pub(crate) const fn pulse(up: usize) -> Drawn {
    let mut all = [0; STEPS];
    let (first, _) = all.split_at_mut(up);
    let mut rest: &mut [u8] = first;
    while let [one, others @ ..] = rest {
        *one = HIGHEST as u8;
        rest = others;
    }
    all
}

/// A height of the wave, around zero. It goes round.
fn height(drawn: &Drawn, middle: f32, step: i32) -> f32 {
    let step = step.rem_euclid(ROUND);
    let height = drawn.get(step as usize).copied().map_or(0.0, f32::from);
    2.0 * height / HIGHEST - middle
}

/// The average of [`height`] before it is taken away.
pub(crate) fn middle(drawn: &Drawn) -> f32 {
    let sum: f32 = drawn.iter().copied().map(f32::from).sum();
    2.0 * sum / HIGHEST / STEPS as f32
}

/// The next sample of a drawn wave. Every jump from one height to the next is as clean as the one of a saw.
///
/// Only the jumps within two samples matter, so a low note costs little.
pub(crate) fn drawn_step(drawn: &Drawn, middle: f32, phase: f32, hz: f32, rate: f32) -> (f32, f32) {
    let far = (hz / rate).max(0.0);
    let now = (phase + far).fract();
    // More than half a turn away the next one is nearer.
    let near = (2.0 * far).min(0.49);
    let step = |phase: f32| (phase * STEPS as f32).floor() as i32;
    let (first, last) = (step(now - near), step(now + near));
    let jumps = (first..last).map(|before| {
        let (from, to) = (
            height(drawn, middle, before),
            height(drawn, middle, before + 1),
        );
        if (from - to).abs() < f32::EPSILON {
            return 0.0;
        }
        // How far the wave is past the jump. The saw falls by 2 there, and is rounded off.
        let past = now - (before + 1) as f32 / STEPS as f32;
        let (saw, turn) = saw_step((past - far + 2.0).fract(), hz, rate);
        let is_over = if turn < 0.5 { 1.0 } else { -1.0 };
        (to - from) / 2.0 * (2.0 * turn - saw + is_over)
    });
    (height(drawn, middle, first) + jumps.sum::<f32>(), now)
}

/// A register of 15 bits.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Shifts {
    bits: u16,
    /// How much of the next shift is over.
    part: f32,
}

/// More would cost too much. Above that the noise stays as it is.
pub(crate) const MOST_SHIFTS: f32 = 6.0;

impl Shifts {
    pub const START: Self = Self { bits: 0, part: 0.0 };

    fn shifted(self, is_short: bool) -> u16 {
        let new = !(self.bits ^ (self.bits >> 1)) & 1;
        let bits = self.bits | new << 15;
        let bits = if is_short {
            bits & !(1 << 7) | new << 7
        } else {
            bits
        };
        bits >> 1
    }
}

/// The next sample of the noise, for so many shifts in a sample. A short register repeats after 127 shifts,
/// which is a tone, and a long one after 32767. What happens within the sample counts as long as it lasts.
pub(crate) fn hiss_step(shifts: Shifts, each: f32, is_short: bool) -> (f32, Shifts) {
    let each = each.clamp(1e-6, MOST_SHIFTS);
    let mut now = shifts;
    let mut left = each;
    let mut sum = 0.0;
    while left > 0.0 {
        let lasts = (1.0 - now.part).min(left);
        sum += lasts * f32::from(now.bits & 1);
        left -= lasts;
        now.part += lasts;
        if now.part >= 1.0 {
            now = Shifts {
                bits: now.shifted(is_short),
                part: 0.0,
            };
        }
    }
    (2.0 * sum / each - 1.0, now)
}

/// How loud a note still is after so many ticks of the clock that makes it one step softer.
pub(crate) fn stepped(ticks: f32) -> f32 {
    (HIGHEST - ticks.floor()).max(0.0) / HIGHEST
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    fn hissed(each: f32, is_short: bool, samples: usize) -> Vec<f32> {
        (0..samples)
            .scan(Shifts::START, |shifts, _| {
                let (sound, after) = hiss_step(*shifts, each, is_short);
                *shifts = after;
                Some(sound)
            })
            .collect()
    }

    /// A register that goes through all it can hold but one, before it begins again.
    #[test]
    fn the_noise_repeats_after_as_many_shifts_as_the_real_one() {
        for (is_short, turn) in [(true, 127), (false, 32_767)] {
            let sound = hissed(1.0, is_short, 3 * turn + 200);
            let later = |by: usize| {
                let (from, to) = (&sound[100..], &sound[100 + by..]);
                from.iter().zip(to).all(|(a, b)| (a - b).abs() < 0.01)
            };
            assert!(later(turn));
            let sooner = if is_short { 1..turn } else { 1..200 };
            assert!(sooner.into_iter().all(|by| !later(by)));
        }
    }

    #[test]
    fn a_low_wave_has_exactly_the_heights_that_were_drawn() {
        let drawn: Drawn = std::array::from_fn(|at| (at * 7 % 16) as u8);
        let middle = middle(&drawn);
        let hz = RATE / 3200.0;
        let mut phase = 0.0;
        let sound: Vec<_> = (0..3200)
            .map(|_| {
                let (sound, after) = drawn_step(&drawn, middle, phase, hz, RATE);
                phase = after;
                sound
            })
            .collect();
        // Each step lasts 100 samples, and in the middle of it no jump is near.
        for (at, height) in drawn.iter().enumerate() {
            let wanted = f32::from(*height) / 7.5 - middle;
            let heard = sound[at * 100 + 50];
            assert!((heard - wanted).abs() < 1e-4, "{at}: {heard} {wanted}");
        }
    }

    #[test]
    fn a_square_is_the_one_of_prime() {
        let drawn = pulse(16);
        let mut ours = 0.0;
        let mut theirs = 0.0;
        for hz in [40.0, 441.0, 3000.0, 9000.0] {
            for at in 0..4_000 {
                let (a, after) = drawn_step(&drawn, middle(&drawn), ours, hz, RATE);
                ours = after;
                let (b, after) = prime_osc::pulse_step(theirs, hz, RATE, 0.5);
                theirs = after;
                assert!((a - b).abs() < 0.01, "{hz} {at}: {a} {b}");
            }
        }
    }

    #[test]
    fn it_gets_softer_in_fifteen_steps() {
        assert!((stepped(0.9) - 1.0).abs() < f32::EPSILON);
        assert!((stepped(1.0) - 14.0 / 15.0).abs() < f32::EPSILON);
        assert!(stepped(15.0).abs() < f32::EPSILON);
        assert!(stepped(1e9).abs() < f32::EPSILON);
    }
}
