//! How long the ready-made sounds of the six-operator FM ring after their key is let go.

use crate::plaits::FM_ENGINES;
use crate::synth::Part;
use mi_plaits_dsp::fm::algorithms::Algorithms;
use mi_plaits_dsp::fm::dx_units::{operator_envelope_increment, rate_scaling};
use mi_plaits_dsp::fm::patch::{Envelope, Patch, SYX_SIZE};
use mi_plaits_dsp::resources::sysex::{SYX_BANK_0, SYX_BANK_1, SYX_BANK_2};

pub(crate) const PRESETS: usize = 32;
/// The end of the dial is reached a little early, for chords too.
pub(crate) const STRETCH: f32 = 1.02;
/// The envelopes were made for this rate.
const ENVELOPE_RATE: f32 = 44_100.0;
/// 60 dB. An envelope counts in halvings.
const HALVINGS: f32 = 10.0;
/// A sound that would be silent at the end of its key anyway falls all the way in the time of these.
const PLATEAU_HALVINGS: f32 = 1.0 / 0.6;
/// With its Length here a sound fades fastest.
const FASTEST_LENGTH: f32 = 0.3;

const NO_RING: Ring = Ring {
    seconds: 0.0,
    scaling: 0,
};

/// How fast one sound fades, as the numbers of an FM synth.
#[derive(Clone, Copy, Debug)]
struct Ring {
    /// Without what the note and the Length do to it.
    seconds: f32,
    scaling: u8,
}

impl Ring {
    fn new(envelope: &Envelope, scaling: u8) -> Self {
        let [_, _, held, end] = envelope.level;
        let [.., rate] = envelope.rate;
        let halvings = if held == end {
            PLATEAU_HALVINGS
        } else {
            HALVINGS
        };
        Self {
            seconds: halvings / (operator_envelope_increment(rate) * ENVELOPE_RATE),
            scaling,
        }
    }
}

#[derive(Debug)]
pub(crate) struct Rings([[Ring; PRESETS]; 3]);

/// The slowest operator that is heard and does not only bend another one.
fn ring(preset: &[u8]) -> Ring {
    let mut patch = Patch::new();
    patch.unpack(preset);
    let algorithms = Algorithms::<6, 32>::new();
    (0_u32..)
        .zip(&patch.op)
        .filter(|(at, op)| {
            op.level > 0 && !algorithms.is_modulator(u32::from(patch.algorithm), *at)
        })
        .map(|(_, op)| Ring::new(&op.envelope, op.rate_scaling))
        .max_by(|a, b| a.seconds.total_cmp(&b.seconds))
        .unwrap_or(NO_RING)
}

impl Rings {
    pub fn new() -> Self {
        Self([&SYX_BANK_0, &SYX_BANK_1, &SYX_BANK_2].map(|bank| {
            let (presets, _) = bank.as_chunks::<SYX_SIZE>();
            std::array::from_fn(|at| presets.get(at).map_or(NO_RING, |preset| ring(preset)))
        }))
    }

    /// Seconds until a sound is gone after its key is let go. Nothing for the sounds that are not FM.
    pub fn seconds(&self, engine: usize, part: &Part, note: u8) -> Option<f32> {
        let bank = engine.checked_sub(*FM_ENGINES.start())?;
        let [sound, _, length, _] = part.knobs;
        let preset = ((sound * STRETCH * PRESETS as f32) as usize).min(PRESETS - 1);
        let ring = self.0.get(bank)?.get(preset)?;
        let slower = (-8.0 * (length - FASTEST_LENGTH).abs()).exp2();
        Some(ring.seconds / (rate_scaling(f32::from(note), ring.scaling) * slower))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::synth::{BLOCK, Event, Synth, first_parts};

    const RATE: u32 = 48_000;

    fn part(preset: usize, length: f32) -> Part {
        let mut part = first_parts()[0];
        let sound = (preset as f32 + 0.5) / (STRETCH * PRESETS as f32);
        part.knobs = [sound, 0.5, length, 0.5];
        part
    }

    fn close(a: f32, b: f32) -> bool {
        (a / b - 1.0).abs() < 1e-3
    }

    /// Of a hundredth of a second.
    fn power(synth: &mut Synth) -> f32 {
        (0..480 / BLOCK)
            .map(|_| {
                let mut mix = [0.0; BLOCK];
                synth.render(&mut mix);
                mix.iter().map(|x| x * x).sum::<f32>()
            })
            .sum()
    }

    /// Seconds until a sound is 40 dB below what it was when its key was let go.
    fn heard(bank: u8, preset: usize, release: f32) -> f32 {
        let part = part(preset, 0.5);
        let mut synth = Synth::new(RATE, first_parts());
        synth.apply(Event::Ready {
            part: 0,
            sound: bank,
            knobs: part.knobs,
            shape: crate::Shape {
                release,
                ..part.shape
            },
        });
        synth.apply(Event::NoteOn {
            part: 0,
            note: 60,
            velocity: 0.8,
        });
        let before = (0..30).map(|_| power(&mut synth)).last().unwrap();
        synth.apply(Event::AllOff);
        let loud = (0..800).filter(|_| power(&mut synth) > before * 1e-4);
        loud.count() as f32 / 100.0
    }

    /// Strings and brass that are held at one loudness, and pianos that fade while they are held.
    #[test]
    fn a_sound_rings_about_as_long_as_is_said() {
        let rings = Rings::new();
        for (bank, preset) in [(2, 23), (2, 24), (2, 6), (2, 29), (1, 0), (1, 9), (0, 26)] {
            let said = rings
                .seconds(usize::from(bank) + 2, &part(preset, 0.5), 60)
                .unwrap();
            // 40 of 60 dB. What faded before its key was let go is gone sooner.
            let share = heard(bank, preset, 0.5) / said;
            assert!(
                (0.3..1.0).contains(&share),
                "{bank} {preset} {said} {share}"
            );
        }
    }

    #[test]
    fn a_long_release_makes_a_piano_last() {
        // Three quarters of the dial is a second.
        for preset in [0, 9, 10] {
            let [own, longer] = [0.5, 0.75].map(|release| heard(1, preset, release));
            assert!(own < 0.3 && longer > 0.4, "{preset} {own} {longer}");
        }
    }

    #[test]
    fn only_the_three_fm_sounds_ring() {
        let rings = Rings::new();
        let is_known =
            [0, 1, 2, 3, 4, 5, 23].map(|engine| rings.seconds(engine, &part(0, 0.5), 60).is_some());
        assert_eq!(is_known, [false, false, true, true, true, false, false]);
    }

    #[test]
    fn a_sound_rings_shortest_with_its_length_at_a_third() {
        let rings = Rings::new();
        let seconds = |length| rings.seconds(2, &part(0, length), 60).unwrap();
        let fastest = seconds(0.3);
        // Every eighth of the dial is twice as long.
        assert!(close(seconds(0.3 + 0.125), fastest * 2.0));
        assert!(close(seconds(0.3 + 0.25), fastest * 4.0));
        assert!(close(seconds(0.3 - 0.125), fastest * 2.0));
    }

    #[test]
    fn the_end_of_the_dial_is_the_last_sound() {
        let rings = Rings::new();
        for engine in FM_ENGINES {
            let mut end = part(0, 0.5);
            end.knobs[0] = 1.0;
            assert_eq!(
                rings.seconds(engine, &end, 60),
                rings.seconds(engine, &part(PRESETS - 1, 0.5), 60)
            );
        }
    }
}
