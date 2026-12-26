use crate::past::Past;
use crate::source::{Place, Source, highest, mix};
use prime_osc::{lfo_sine, osc_step, pulse_step};
use prime_signal::high_pass;

/// The second wave goes from two octaves below the note to three above it.
const LOWEST_OCTAVE: f32 = -2.0;
const OCTAVES: f32 = 5.0;
/// Two waves of the same pitch also push the sound to one side. This takes that away.
const RUMBLE_SECONDS: f32 = 0.008;
const FASTEST_FADE: f32 = 30.0;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Ring {
    first: f32,
    second: f32,
    rumble: f32,
}

/// How fast it dies away: this many times e in a second. Never, with the knob all the way up.
pub(crate) fn fading(place: Place) -> f32 {
    let [.., length] = place.knobs;
    FASTEST_FADE * (1.0 - length).powi(3)
}

impl Source<4> for Ring {
    fn new(_: u32) -> Self {
        Self {
            first: 0.0,
            second: 0.0,
            rumble: 0.0,
        }
    }

    fn settings(place: Place, rate: f32) -> [f32; 4] {
        let [second, metal, grit, _] = place.knobs;
        let wanted = place.hz * (LOWEST_OCTAVE + OCTAVES * second).exp2();
        // Together they may not go past half the sample rate, or they come back down as other notes.
        let second_hz = wanted.min(highest(rate) - place.hz).max(1.0);
        [place.hz, second_hz, metal, grit]
    }

    fn step(self, [hz, second_hz, metal, grit]: [f32; 4], _: &Past, rate: f32) -> (f32, Self) {
        let (tone, first) = osc_step(self.first, hz, rate, lfo_sine);
        let (rough, second) = pulse_step(self.second, second_hz, rate, 0.5);
        let other = mix(lfo_sine(second), rough, grit);
        let sound = tone * mix(1.0, other, metal);
        let (sound, rumble) = high_pass(self.rumble, sound, RUMBLE_SECONDS, 1.0 / rate);
        let after = Self {
            first,
            second,
            rumble,
        };
        (sound, after)
    }
}
