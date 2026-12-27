//! The filter of synths with four steps on one chip. Each step bends by itself, so a loud sound gets rounder
//! at every one of them. With a ladder that happens once, at the start.
//!
//! Every step is an integrator that a current charges, and the current follows a tanh of what the step still
//! has to go. For a quiet sound that is a plain filter: `1 / (k + (1 + s)^4)`.

use std::f32::consts::PI;

/// The loop bends this much sooner than the steps. A whistle stays small then, and small ones are in tune.
const LOOP_BENDS: f32 = 3.0;

/// What the four steps hold, how far each still had to go, and what came out.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ChipState {
    held: [f32; 4],
    gaps: [f32; 4],
    out: f32,
}

impl ChipState {
    pub const REST: Self = Self {
        held: [0.0; 4],
        gaps: [0.0; 4],
        out: 0.0,
    };
}

/// The settings of [`chip_step`]: how far a step goes in a sample, how much of the end goes back to the start
/// upside down, and how loud the sound goes in.
///
/// At 4 `back` whistles for ever. It makes what is below the cutoff quieter, and `given_back` is how much of
/// that is made up for, from 0 to 1.
pub(crate) fn chip_tuning(cutoff: f32, back: f32, given_back: f32, rate: f32) -> [f32; 3] {
    let step = (PI * cutoff / rate).tan();
    [step, back, 1.0 + given_back * back]
}

/// `tanh(x) / x`: what is left of a sound this loud. A fraction that is near enough up to 3, where it is 1 / 3,
/// and from there on nothing gets louder.
fn bent(x: f32) -> f32 {
    let square = x * x;
    if square < 9.0 {
        (27.0 + square) / (27.0 + 9.0 * square)
    } else {
        square.sqrt().recip()
    }
}

/// The sound after each of the four steps: 6, 12, 18 and 24 decibels an octave.
///
/// The end is worked out before the start, so nothing goes back a sample too late, and it stays in tune. Only
/// how much a step bends is known from the sample before.
pub(crate) fn chip_step(
    ChipState { held, gaps, out }: ChipState,
    input: f32,
    [step, back, ahead]: [f32; 3],
) -> ([f32; 4], ChipState) {
    let shares = gaps.map(|gap| {
        let far = step * bent(gap);
        far / (1.0 + far)
    });
    // What the last step gives is `through` times what goes in, and `rest`.
    let (through, rest) = shares
        .iter()
        .zip(held)
        .fold((1.0, 0.0), |(through, rest), (share, held)| {
            (through * share, rest * share + (1.0 - share) * held)
        });
    let back = back * bent(LOOP_BENDS * out);
    let mut sound = (input * ahead - back * rest) / (1.0 + back * through);
    let mut shares = shares.into_iter();
    let steps = held.map(|held| {
        let gap = sound - held;
        sound = held + shares.next().unwrap_or(0.0) * gap;
        (sound, 2.0 * sound - held, held + gap - sound)
    });
    let after = ChipState {
        held: steps.map(|(_, held, _)| held),
        gaps: steps.map(|(_, _, gap)| gap),
        out: sound,
    };
    (steps.map(|(sound, ..)| sound), after)
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    /// How much louder a wave is after a number of steps, in decibels.
    fn left(hz: f32, size: f32, steps: usize, [cutoff, back]: [f32; 2]) -> f32 {
        let tuning = chip_tuning(cutoff, back, 0.0, RATE);
        let power: f64 = (0_u32..48_000)
            .map(|at| f64::from(hz) * f64::from(at) / f64::from(RATE))
            .map(|turns| (turns.fract() * std::f64::consts::TAU).sin() as f32 * size)
            .scan(ChipState::REST, |state, x| {
                let (steps, after) = chip_step(*state, x, tuning);
                *state = after;
                Some(steps)
            })
            .skip(24_000)
            .map(|all| f64::from(*all.get(steps - 1).unwrap_or(&0.0)).powi(2))
            .sum();
        (10.0 * (power / 12_000.0).log10() - 20.0 * f64::from(size).log10()) as f32
    }

    /// `(1 + s)^(4 - steps) / (k + (1 + s)^4)`: Stilson and Smith, "Analyzing the Moog VCF with Considerations
    /// for Digital Implementation". It holds for any four equal steps in a loop.
    fn on_paper(hz: f32, steps: usize, [cutoff, back]: [f32; 2]) -> f32 {
        let s = f64::from(hz) / f64::from(cutoff);
        let (size, turn) = ((1.0 + s * s).sqrt(), s.atan());
        let round = (f64::from(back) + size.powi(4) * (4.0 * turn).cos())
            .hypot(size.powi(4) * (4.0 * turn).sin());
        (20.0 * (size.powf(4.0 - steps as f64) / round).log10()) as f32
    }

    /// Up to where, and by how many decibels it may differ there from paper. The samples are the reason: near the
    /// end of what they can hold, every filter of this kind takes away too much.
    const LIMITS: [(f32, f32); 5] = [
        (3_000.0, 0.5),
        (4_000.0, 0.9),
        (6_000.0, 1.9),
        (8_000.0, 3.3),
        (10_000.0, 5.4),
    ];
    const PITCHES: [f32; 14] = [
        30.0, 75.0, 150.0, 200.0, 500.0, 1000.0, 1400.0, 2000.0, 3000.0, 3200.0, 4000.0, 6000.0,
        8000.0, 10_000.0,
    ];
    const CUTOFFS: [f32; 9] = [
        150.0, 435.0, 565.0, 870.0, 1130.0, 1465.0, 3000.0, 6000.0, 16_000.0,
    ];

    fn limit(hz: f32) -> f32 {
        let place = LIMITS.iter().find(|(end, _)| hz <= *end);
        place.map_or(f32::MAX, |(_, most)| *most)
    }

    #[test]
    fn a_quiet_sound_is_filtered_as_on_paper_after_every_step_and_above_3_kilohertz_nearly() {
        for cutoff in CUTOFFS {
            for back in [0.0, 1.0, 2.5, 3.5] {
                for hz in PITCHES {
                    for steps in 1..=4 {
                        let paper = on_paper(hz, steps, [cutoff, back]);
                        let off = left(hz, 0.001, steps, [cutoff, back]) - paper;
                        // What is hardly there drowns in the rounding.
                        let is_heard = paper > -70.0;
                        let what = format!("{hz} Hz, {cutoff}, {back}, {steps} steps: {off}");
                        assert!(!is_heard || off.abs() < limit(hz), "{what}");
                    }
                }
            }
        }
    }

    #[test]
    fn what_the_loop_takes_away_can_be_given_back() {
        let low = |given_back: f32| {
            let tuning = chip_tuning(2000.0, 2.0, given_back, RATE);
            let mut state = ChipState::REST;
            let mut last = 0.0;
            for _ in 0..4_800 {
                let ([.., sound], after) = chip_step(state, 0.01, tuning);
                (last, state) = (sound, after);
            }
            last / 0.01
        };
        assert!((low(0.0) - 1.0 / 3.0).abs() < 0.01);
        assert!((low(1.0) - 1.0).abs() < 0.01);
    }

    #[test]
    fn a_loud_sound_is_rounder_and_nothing_runs_away() {
        let tuning = [1000.0, 0.0];
        let lost = left(1000.0, 0.01, 4, tuning) - left(1000.0, 3.0, 4, tuning);
        assert!(lost > 1.0, "{lost}");
        for cutoff in [30.0, 1000.0, 21_600.0] {
            let tuning = chip_tuning(cutoff, 4.4, 1.0, RATE);
            let mut state = ChipState::REST;
            for at in 0_u32..96_000 {
                let input = if at / 37 % 2 == 0 { 3.0 } else { -3.0 };
                let (steps, after) = chip_step(state, input, tuning);
                assert!(steps.iter().all(|x| x.abs() < 60.0), "{cutoff}: {steps:?}");
                state = after;
            }
        }
    }

    /// For a synth that uses the whistle as a wave of its own. The more past 4, the louder and the flatter it is: a
    /// third of a semitone at 4.2.
    #[test]
    fn past_4_it_whistles_in_tune() {
        for cutoff in [110.0, 880.0, 3520.0] {
            let tuning = chip_tuning(cutoff, 4.1, 0.0, RATE);
            let mut state = ChipState::REST;
            let mut before = 0.0;
            let mut ups = vec![];
            let mut loudest = 0.0_f32;
            for at in 0_u32..96_000 {
                let input = if at == 0 { 0.5 } else { 0.0 };
                let ([.., sound], after) = chip_step(state, input, tuning);
                state = after;
                if at > 48_000 {
                    loudest = loudest.max(sound.abs());
                    if before < 0.0 && sound >= 0.0 {
                        ups.push(at);
                    }
                }
                before = sound;
            }
            let turns = (ups.len() - 1) as f32;
            let hz = turns * RATE / (ups.last().unwrap() - ups.first().unwrap()) as f32;
            assert!((hz / cutoff - 1.0).abs() < 0.015, "{cutoff}: {hz}");
            assert!((0.02..1.0).contains(&loudest), "{cutoff}: {loudest}");
        }
    }
}
