//! Lets a sound wobble or drift by itself.

use crate::sounds::Sound;
use crate::synth::Part;
use deck_sounds::KNOBS;
use prime_interp::smoothstep;
use prime_osc::{lfo_sine, lfo_square, lfo_triangle};
use prime_random::prng_next;
use prime_signal::low_pass;
use serde::{Deserialize, Serialize};

/// What can be moved: these three, and after them the knobs of the sound that are not a list.
const PITCH: usize = 0;
const FILTER: usize = 1;
const LOUDNESS: usize = 2;
const FIRST_KNOB: usize = 3;
const TARGETS: usize = FIRST_KNOB + KNOBS;

/// How many notes up and down the pitch goes at most.
const MOST_NOTES: f32 = 5.0;
/// How much of its dial the filter moves over at most.
const FILTER_WIDTH: f32 = 0.8;
/// Just below open, because an open filter is taken out.
const ALMOST_OPEN: f32 = 0.999;
/// How quickly a jump arrives. At once would crackle.
const JUMP_SECONDS: f32 = 0.004;
/// Some sounds thump when one of their knobs moves faster than this.
pub(crate) const KNOB_SECONDS: f32 = 0.02;
const NOTHING: f32 = 1e-4;
const BEATS_IN_A_BAR: f64 = 4.0;

/// How long one round takes. The screen has a name for each of them.
#[derive(Clone, Copy, Debug)]
enum Speed {
    /// Rounds in a second, from the start of the note.
    Free(f64),
    /// Beats in a round, along with the song.
    Beats(f64),
}

const SPEEDS: [Speed; 11] = [
    Speed::Free(0.1),
    Speed::Free(0.4),
    Speed::Free(1.5),
    Speed::Free(5.0),
    Speed::Free(9.0),
    Speed::Beats(2.0 * BEATS_IN_A_BAR),
    Speed::Beats(BEATS_IN_A_BAR),
    Speed::Beats(2.0),
    Speed::Beats(1.0),
    Speed::Beats(0.5),
    Speed::Beats(0.25),
];

/// How a part moves by itself. Every value goes from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(default)]
pub struct Movement {
    /// Goes through the pitch, the filter, the loudness and the knobs of the sound that are not a list.
    pub what: f32,
    /// At 0 nothing moves.
    pub amount: f32,
    /// Goes through five free speeds, and then six that keep time with the song.
    pub speed: f32,
    /// Goes through smooth, zigzag, jump and drift.
    pub kind: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum MovementDial {
    What,
    Amount,
    Speed,
    Kind,
}

impl Default for Movement {
    /// Moves nothing. The rest is a wobble of the pitch, for when the amount is turned up.
    fn default() -> Self {
        Self {
            what: 0.1,
            amount: 0.0,
            speed: 3.5 / SPEEDS.len() as f32,
            kind: 0.125,
        }
    }
}

impl Movement {
    #[must_use]
    pub(crate) fn with(mut self, dial: MovementDial, value: f32) -> Self {
        if value.is_finite() {
            let place = match dial {
                MovementDial::What => &mut self.what,
                MovementDial::Amount => &mut self.amount,
                MovementDial::Speed => &mut self.speed,
                MovementDial::Kind => &mut self.kind,
            };
            *place = value.clamp(0.0, 1.0);
        }
        self
    }

    pub(crate) fn values(&self) -> [f32; 4] {
        [self.what, self.amount, self.speed, self.kind]
    }

    fn is_on(self) -> bool {
        self.amount > 0.0
    }

    /// Whether it is the pitch that moves, or would.
    pub(crate) fn is_of_pitch(self, sound: &Sound) -> bool {
        self.target(sound) == PITCH
    }

    fn target(self, sound: &Sound) -> usize {
        let knobs = sound.moving_knobs();
        let at = chosen(self.what, FIRST_KNOB + knobs.clone().count());
        at.checked_sub(FIRST_KNOB)
            .and_then(|at| knobs.clone().nth(at))
            .map_or(at, |knob| FIRST_KNOB + knob)
    }

    /// How many rounds it has gone, `blocks` after its note began.
    fn rounds(self, blocks: u32, clock: Clock, block_seconds: f32) -> f64 {
        let speed = SPEEDS.get(chosen(self.speed, SPEEDS.len()));
        match speed.copied().unwrap_or(Speed::Free(1.0)) {
            Speed::Free(rounds) => f64::from(blocks) * f64::from(block_seconds) * rounds,
            Speed::Beats(beats) => {
                let now = clock.beat;
                now.unwrap_or_else(|| f64::from(blocks) * clock.beats_per_block) / beats
            }
        }
    }

    /// Where it is in its round, from -1 to 1.
    fn place(self, rounds: f64, seed: u32) -> f32 {
        let phase = rounds.rem_euclid(1.0) as f32;
        match chosen(self.kind, 4) {
            0 => lfo_sine(phase),
            1 => lfo_triangle(phase),
            2 => lfo_square(phase, 0.5),
            _ => drift(seed, rounds.floor() as i64 as u32, phase),
        }
    }
}

/// Which of `count` a dial is at.
fn chosen(value: f32, count: usize) -> usize {
    ((value * count as f32) as usize).min(count.saturating_sub(1))
}

/// From one random place to the next in every round.
fn drift(seed: u32, round: u32, phase: f32) -> f32 {
    let place = |round: u32| {
        let (_, mixed) = prng_next(seed.wrapping_mul(0x9E37_79B9));
        2.0 * prng_next(mixed ^ round.wrapping_mul(0x85EB_CA6B)).0 - 1.0
    };
    let (from, to) = (place(round), place(round.wrapping_add(1)));
    from + (to - from) * smoothstep(0.0, 1.0, phase)
}

/// How far to move something that is at `base`, so that all of `width` stays between `least` and `most`.
fn around(base: f32, width: f32, (least, most): (f32, f32), place: f32) -> f32 {
    let width = width.min(most - least);
    let low = (base - width / 2.0).clamp(least, most - width);
    low + width * f32::midpoint(place, 1.0) - base
}

/// Where the song is, for what keeps time with it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Clock {
    /// Beats since the song began. Nothing while it stands still.
    pub beat: Option<f64>,
    pub beats_per_block: f64,
}

impl Clock {
    pub fn next(self) -> Self {
        Self {
            beat: self.beat.map(|beat| beat + self.beats_per_block),
            ..self
        }
    }
}

/// What is added to a part for one block. All zero when nothing moves.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Moved([f32; TARGETS]);

impl Moved {
    fn wanted(part: &Part, sound: &Sound, place: f32) -> Self {
        let Movement { amount, .. } = part.movement;
        let target = part.movement.target(sound);
        let by = match target {
            PITCH => MOST_NOTES * amount * amount * place,
            FILTER => around(
                part.shape.cutoff,
                FILTER_WIDTH * amount,
                (0.0, ALMOST_OPEN),
                place,
            ),
            LOUDNESS => -amount * f32::midpoint(1.0, -place),
            knob => {
                let knob = knob - FIRST_KNOB;
                let base = part.knobs.get(knob).copied().unwrap_or(0.5);
                around(base, amount, sound.moving_range(knob, base), place)
            }
        };
        let mut all = [0.0; TARGETS];
        if let Some(own) = all.get_mut(target) {
            *own = by;
        }
        Self(all)
    }

    pub fn notes(self) -> f32 {
        self.0[PITCH]
    }

    pub fn gain(self) -> f32 {
        1.0 + self.0[LOUDNESS]
    }

    /// The part as it sounds in this block.
    pub fn applied(self, mut part: Part) -> Part {
        if self.0[FILTER] != 0.0 {
            part.shape.cutoff = (part.shape.cutoff + self.0[FILTER]).clamp(0.0, 1.0);
        }
        for (knob, by) in part.knobs.iter_mut().zip(self.0.iter().skip(FIRST_KNOB)) {
            if *by != 0.0 {
                *knob = (*knob + by).clamp(0.0, 1.0);
            }
        }
        part
    }
}

/// Moves one voice.
#[derive(Debug, Default)]
pub(crate) struct Mover {
    now: Moved,
    /// Set until the first block of a note.
    begins: bool,
    /// Whether the voice still played something else when the note began.
    taken_over: bool,
    seed: u32,
}

impl Mover {
    /// The loudness at the end of the last block.
    pub fn gain(&self) -> f32 {
        self.now.gain()
    }

    pub fn begin(&mut self, taken_over: bool, seed: u32) {
        self.begins = true;
        self.taken_over = taken_over;
        self.seed = seed;
    }

    /// The next block. A note begins where it should be, and after that everything gets there quickly.
    pub fn step(
        &mut self,
        part: &Part,
        sound: &Sound,
        blocks: u32,
        clock: Clock,
        block_seconds: f32,
    ) -> Moved {
        let movement = part.movement;
        if !movement.is_on() && self.now == Moved::default() {
            self.begins = false;
            return self.now;
        }
        let wanted = if movement.is_on() {
            let rounds = movement.rounds(blocks, clock, block_seconds);
            Moved::wanted(part, sound, movement.place(rounds, self.seed))
        } else {
            Moved::default()
        };
        if self.begins {
            self.begins = false;
            let loudness = self.now.0[LOUDNESS];
            self.now = wanted;
            if self.taken_over {
                self.now.0[LOUDNESS] = loudness;
            }
        }
        for (at, (now, wanted)) in self.now.0.iter_mut().zip(wanted.0).enumerate() {
            let seconds = if at < FIRST_KNOB {
                JUMP_SECONDS
            } else {
                KNOB_SECONDS
            };
            let next = low_pass(*now, wanted, seconds, block_seconds);
            *now = if (next - wanted).abs() < NOTHING {
                wanted
            } else {
                next
            };
        }
        self.now
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sounds::SOUNDS;

    #[test]
    fn drifting_goes_everywhere_without_a_jump_and_every_note_its_own_way() {
        let way = |seed: u32| -> Vec<f32> {
            (0..20_000_u32)
                .map(|at| drift(seed, at / 100, (at % 100) as f32 / 100.0))
                .collect()
        };
        let one = way(1);
        assert_eq!(one, way(1));
        assert_ne!(one, way(2));
        assert!(one.iter().all(|x| (-1.0..=1.0).contains(x)));
        assert!(one.iter().any(|x| *x > 0.8) && one.iter().any(|x| *x < -0.8));
        assert!(one.windows(2).all(|two| (two[1] - two[0]).abs() < 0.04));
        let average = one.iter().sum::<f32>() / one.len() as f32;
        assert!(average.abs() < 0.2, "{average}");
    }

    #[test]
    fn what_is_near_an_end_moves_as_far_and_stays_on_its_dial() {
        for base in [0.0, 0.1, 0.5, 0.95, 1.0] {
            for width in [0.1, 0.5, 1.0] {
                let [low, high] =
                    [-1.0, 1.0].map(|place| base + around(base, width, (0.0, 1.0), place));
                assert!(low >= -1e-6 && high <= 1.0 + 1e-6);
                assert!((high - low - width).abs() < 1e-6);
            }
        }
    }

    #[test]
    fn a_list_is_never_moved() {
        for sound in &SOUNDS {
            let dials: Vec<_> = sound.dials().collect();
            for knob in sound.moving_knobs() {
                assert!(dials[knob].choices().is_empty(), "{}", sound.name);
            }
        }
    }

    const BLOCK_SECONDS: f32 = 0.000_25;
    const STILL: Clock = Clock {
        beat: None,
        beats_per_block: 0.000_5,
    };

    fn moving(what: f32, kind: f32) -> Movement {
        Movement {
            what,
            amount: 1.0,
            speed: 0.0,
            kind,
        }
    }

    fn classic(movement: Movement) -> Part {
        let sound = &SOUNDS[4];
        Part {
            sound: 4,
            knobs: sound.knobs,
            movement,
            ..crate::synth::first_parts()[0]
        }
    }

    #[test]
    fn every_kind_has_its_own_way_through_a_round() {
        let way = |kind: f32| {
            [0.0, 0.125, 0.25, 0.375, 0.5, 0.75, 0.875, 1.125]
                .map(|rounds| moving(0.0, kind).place(rounds, 1))
        };
        let half = 0.5_f32.sqrt();
        let ways = [
            (0.0, [0.0, half, 1.0, half, 0.0, -1.0, -half, half]),
            (0.25, [0.0, 0.5, 1.0, 0.5, 0.0, -1.0, -0.5, 0.5]),
            (0.5, [1.0, 1.0, 1.0, 1.0, -1.0, -1.0, -1.0, 1.0]),
        ];
        for (kind, expected) in ways {
            for kind in [kind, kind + 0.24] {
                let found = way(kind);
                let near = |(a, b): (&f32, &f32)| (a - b).abs() < 1e-5;
                assert!(found.iter().zip(&expected).all(near), "{kind} {found:?}");
            }
        }
        for kind in [0.75, 1.0] {
            let drifting = moving(0.0, kind);
            assert_eq!(drifting.place(2.25, 7), drift(7, 2, 0.25));
            // The count-in is before the first beat.
            assert_eq!(drifting.place(-0.75, 7), drift(7, u32::MAX, 0.25));
        }
    }

    #[test]
    fn every_speed_takes_as_long_as_its_name_says() {
        let after_a_second = [0.1, 0.4, 1.5, 5.0, 9.0, 0.25, 0.5, 1.0, 2.0, 4.0, 8.0];
        let second = 4_000;
        let playing = Clock {
            beat: Some(3.0),
            ..STILL
        };
        for (at, expected) in after_a_second.into_iter().enumerate() {
            let movement = Movement {
                speed: (at as f32 + 0.5) / 11.0,
                ..Movement::default()
            };
            let rounds = |clock| movement.rounds(second, clock, BLOCK_SECONDS);
            assert!((rounds(STILL) - expected).abs() < 1e-3, "{at}");
            // The song has gone on for 3 beats, and the note for 2.
            let with_song = if at < 5 { expected } else { expected * 1.5 };
            assert!((rounds(playing) - with_song).abs() < 1e-3, "{at}");
        }
    }

    #[test]
    fn every_place_of_the_first_dial_moves_one_thing() {
        for sound in &SOUNDS {
            let knobs: Vec<_> = sound.moving_knobs().map(|knob| FIRST_KNOB + knob).collect();
            let all = [vec![PITCH, FILTER, LOUDNESS], knobs].concat();
            for (at, target) in all.iter().enumerate() {
                let what = (at as f32 + 0.5) / all.len() as f32;
                assert_eq!(moving(what, 0.0).target(sound), *target, "{}", sound.name);
            }
            assert_eq!(moving(1.0, 0.0).target(sound), all[all.len() - 1]);
        }
    }

    #[test]
    fn only_what_is_picked_moves_and_as_far_as_the_amount() {
        let sound = &SOUNDS[4];
        let ends = |at: usize, cutoff: f32, amount: f32| {
            let what = (at as f32 + 0.5) / 6.0;
            let mut part = classic(Movement {
                amount,
                ..moving(what, 0.0)
            });
            part.shape.cutoff = cutoff;
            [-1.0, 1.0].map(|place| {
                let Moved(all) = Moved::wanted(&part, sound, place);
                let others = all.iter().enumerate().filter(|(other, _)| *other != at);
                assert!(others.map(|(_, by)| *by).all(|by| by == 0.0));
                all[at]
            })
        };
        let cases = [
            (PITCH, 1.0, 1.0, [-5.0, 5.0]),
            (PITCH, 1.0, 0.5, [-1.25, 1.25]),
            (FILTER, 1.0, 1.0, [-0.801, -0.001]),
            (FILTER, 0.5, 0.5, [-0.2, 0.2]),
            (FILTER, 0.0, 0.5, [0.0, 0.4]),
            (LOUDNESS, 1.0, 1.0, [-1.0, 0.0]),
            (LOUDNESS, 1.0, 0.5, [-0.5, 0.0]),
            // The knobs of the classic synth are at 0.3, 0.6 and 0.3.
            (FIRST_KNOB, 1.0, 0.4, [-0.2, 0.2]),
            (FIRST_KNOB + 1, 1.0, 1.0, [-0.6, 0.4]),
            (FIRST_KNOB + 2, 1.0, 0.8, [-0.3, 0.5]),
        ];
        for (at, cutoff, amount, expected) in cases {
            let found = ends(at, cutoff, amount);
            let near = |(a, b): (&f32, &f32)| (a - b).abs() < 1e-5;
            assert!(found.iter().zip(&expected).all(near), "{at} {found:?}");
        }
    }

    #[test]
    fn what_moved_is_added_to_the_dial_and_stops_at_its_ends() {
        let mut part = classic(Movement::default());
        part.shape.cutoff = 0.5;
        assert_eq!(Moved::default().applied(part), part);
        let by = |filter, knob| {
            let mut all = [0.0; TARGETS];
            (all[FILTER], all[FIRST_KNOB + 1]) = (filter, knob);
            let after = Moved(all).applied(part);
            assert_eq!([after.knobs[0], after.knobs[2]], [0.3, 0.3]);
            [after.shape.cutoff, after.knobs[1]]
        };
        assert_eq!(by(0.25, 0.25), [0.75, 0.85]);
        assert_eq!(by(-0.25, -0.5), [0.25, 0.6 - 0.5]);
        assert_eq!(by(2.0, 2.0), [1.0, 1.0]);
        assert_eq!(by(-2.0, -2.0), [0.0, 0.0]);
    }

    /// What a note does at first, and then in every block after its movement is turned off.
    fn left_behind(at: usize, taken_over: bool) -> (f32, Vec<f32>) {
        let sound = &SOUNDS[4];
        let mut part = classic(moving((at as f32 + 0.5) / 6.0, 0.75));
        let mut mover = Mover::default();
        mover.begin(taken_over, 3);
        let first = mover.step(&part, sound, 0, STILL, BLOCK_SECONDS).0[at];
        part.movement.amount = 0.0;
        let rest = (1..=2_000)
            .map(|block| mover.step(&part, sound, block, STILL, BLOCK_SECONDS).0[at])
            .collect();
        (first, rest)
    }

    #[test]
    fn a_note_begins_where_it_should_and_a_knob_takes_longer_than_the_rest() {
        for (at, blocks) in [
            (PITCH, 16),
            (FILTER, 16),
            (LOUDNESS, 16),
            (FIRST_KNOB, 80),
            (FIRST_KNOB + 1, 80),
        ] {
            let (first, rest) = left_behind(at, false);
            let part = classic(moving((at as f32 + 0.5) / 6.0, 0.75));
            let wanted = Moved::wanted(&part, &SOUNDS[4], drift(3, 0, 0.0)).0[at];
            assert!((first - wanted).abs() < 1e-6 && wanted.abs() > 0.05);
            // As long as it is given, it has come 63% of the way.
            let left = rest[blocks - 1] / first;
            assert!((left - (-1.0_f32).exp()).abs() < 0.01, "{at} {left}");
            assert_eq!(rest[1_999], 0.0, "{at}");
        }
    }

    #[test]
    fn only_the_loudness_goes_on_from_the_note_that_was_taken_over() {
        let (first, _) = left_behind(LOUDNESS, true);
        let (wanted, _) = left_behind(LOUDNESS, false);
        assert!(first.abs() < wanted.abs() * 0.1, "{first} {wanted}");
        for at in [PITCH, FILTER, FIRST_KNOB] {
            assert_eq!(left_behind(at, true).0, left_behind(at, false).0);
        }
    }

    #[test]
    fn the_loudness_is_only_ever_turned_down() {
        for kind in [0.0, 0.25, 0.5, 0.75] {
            let movement = Movement {
                speed: 0.4,
                ..moving(2.5 / 6.0, kind)
            };
            let part = classic(movement);
            let mut mover = Mover::default();
            mover.begin(false, 5);
            let gains: Vec<_> = (0..40_000)
                .map(|block| {
                    let now = mover.step(&part, &SOUNDS[4], block, STILL, BLOCK_SECONDS);
                    assert_eq!(now.gain(), mover.gain());
                    now.gain()
                })
                .collect();
            assert!(gains.iter().all(|gain| (0.0..=1.0).contains(gain)));
            assert!(gains.iter().any(|gain| *gain > 0.85), "{kind}");
            assert!(gains.iter().any(|gain| *gain < 0.15), "{kind}");
        }
    }
}
