//! How long the ready-made sounds of the six-operator FM ring after their key is let go.

use crate::sounds::FM_ENGINES;
use crate::synth::Part;
use mi_plaits_dsp::fm::algorithms::Algorithms;
use mi_plaits_dsp::fm::dx_units::{operator_envelope_increment, rate_scaling};
use mi_plaits_dsp::fm::patch::{Patch, SYX_SIZE};
use mi_plaits_dsp::resources::sysex::{SYX_BANK_0, SYX_BANK_1, SYX_BANK_2};

pub(crate) const PRESETS: usize = 32;
/// The end of the dial is reached a little early, for chords too.
pub(crate) const STRETCH: f32 = 1.02;
/// The envelopes were made for this rate.
const ENVELOPE_RATE: f32 = 44_100.0;
/// 60 dB. An envelope counts in halvings.
const HALVINGS: f32 = 10.0;
/// With its Length here a sound fades fastest.
const FASTEST_LENGTH: f32 = 0.3;

/// How fast one sound fades, as the numbers of an FM synth.
#[derive(Clone, Copy, Debug)]
struct Ring {
    rate: u8,
    scaling: u8,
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
        .map(|(_, op)| Ring {
            rate: op.envelope.rate[3],
            scaling: op.rate_scaling,
        })
        .min_by_key(|ring| ring.rate)
        .unwrap_or(Ring {
            rate: 0,
            scaling: 0,
        })
}

impl Rings {
    pub fn new() -> Self {
        Self([&SYX_BANK_0, &SYX_BANK_1, &SYX_BANK_2].map(|bank| {
            let (presets, _) = bank.as_chunks::<SYX_SIZE>();
            std::array::from_fn(|at| {
                presets.get(at).map_or(
                    Ring {
                        rate: 0,
                        scaling: 0,
                    },
                    |preset| ring(preset),
                )
            })
        }))
    }

    /// Seconds until a sound is gone after its key is let go. Nothing for the sounds that are not FM.
    pub fn seconds(&self, engine: usize, part: &Part, note: u8) -> Option<f32> {
        let bank = engine.checked_sub(*FM_ENGINES.start())?;
        let [sound, _, length, _] = part.knobs;
        let preset = ((sound * STRETCH * PRESETS as f32) as usize).min(PRESETS - 1);
        let ring = self.0.get(bank)?.get(preset)?;
        let slower = (-8.0 * (length - FASTEST_LENGTH).abs()).exp2();
        let halvings_a_second = operator_envelope_increment(ring.rate)
            * ENVELOPE_RATE
            * rate_scaling(f32::from(note), ring.scaling)
            * slower;
        Some(HALVINGS / halvings_a_second)
    }
}
