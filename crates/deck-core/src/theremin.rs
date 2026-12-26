use prime_osc::{lfo_sine, osc_step};
use prime_signal::low_pass;

/// How quickly the sound follows a hand. Slower than this it feels late, faster it crackles.
const FOLLOW_SECONDS: f32 = 0.02;
const LOUDEST: f32 = 0.6;
const SILENT: f32 = 1e-4;
const HIGHEST: f32 = 108.0;

/// A round tone with a little edge, so that small speakers can play the low notes too.
fn tone(phase: f32) -> f32 {
    (lfo_sine(phase) + 0.3 * lfo_sine(phase * 2.0) + 0.12 * lfo_sine(phase * 3.0)) / 1.42
}

fn hertz(pitch: f32) -> f32 {
    440.0 * ((pitch - 69.0) / 12.0).exp2()
}

/// One tone that glides wherever a hand goes, and stops when the hand is gone.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Theremin {
    sample_rate: f32,
    phase: f32,
    pitch: f32,
    volume: f32,
    /// Where the hand is.
    hand: (f32, f32),
}

impl Theremin {
    pub fn new(sample_rate: u32) -> Self {
        Self {
            sample_rate: sample_rate as f32,
            phase: 0.0,
            pitch: 0.0,
            volume: 0.0,
            hand: (0.0, 0.0),
        }
    }

    /// The pitch is a note, with everything between two notes too. A volume of zero lets go.
    pub fn follow(&mut self, pitch: f32, volume: f32) {
        if !pitch.is_finite() || !volume.is_finite() {
            return;
        }
        self.hand = (pitch.clamp(0.0, HIGHEST), volume.clamp(0.0, 1.0));
        // A new tone begins where the hand is. It does not glide there from the last one.
        if self.volume < SILENT {
            self.pitch = self.hand.0;
        }
    }

    pub fn let_go(&mut self) {
        self.hand.1 = 0.0;
    }

    pub fn is_silent(&self) -> bool {
        self.hand.1 <= 0.0 && self.volume < SILENT
    }

    pub fn next(&mut self) -> f32 {
        let (pitch, volume) = self.hand;
        if volume <= 0.0 && self.volume < SILENT {
            self.volume = 0.0;
            return 0.0;
        }
        let seconds = 1.0 / self.sample_rate;
        self.volume = low_pass(self.volume, volume, FOLLOW_SECONDS, seconds);
        // While it dies away, it stays at its last note.
        self.pitch = low_pass(self.pitch, pitch, FOLLOW_SECONDS, seconds);
        let (x, phase) = osc_step(self.phase, hertz(self.pitch), self.sample_rate, tone);
        self.phase = phase;
        x * self.volume * LOUDEST
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 48_000;

    fn played(theremin: &mut Theremin, seconds: f32) -> Vec<f32> {
        (0..(seconds * RATE as f32) as usize)
            .map(|_| theremin.next())
            .collect()
    }

    fn loudest(sound: &[f32]) -> f32 {
        sound.iter().fold(0.0, |top, x| top.max(x.abs()))
    }

    /// How often it goes up through zero in a second.
    fn pitch_of(sound: &[f32]) -> f32 {
        let ups = sound.windows(2).filter(|two| two[0] < 0.0 && two[1] >= 0.0);
        ups.count() as f32 * RATE as f32 / sound.len() as f32
    }

    #[test]
    fn it_plays_the_note_under_the_hand_and_the_ones_between() {
        for (pitch, wanted) in [(69.0, 440.0), (69.5, 452.9), (57.0, 220.0)] {
            let mut theremin = Theremin::new(RATE);
            theremin.follow(pitch, 1.0);
            let heard = pitch_of(&played(&mut theremin, 1.0));
            assert!((heard - wanted).abs() < 2.0, "{heard} is not {wanted}");
        }
    }

    #[test]
    fn higher_up_is_louder_and_letting_go_is_silent() {
        let mut theremin = Theremin::new(RATE);
        assert_eq!(loudest(&played(&mut theremin, 0.1)), 0.0);
        theremin.follow(60.0, 0.3);
        played(&mut theremin, 0.2);
        let soft = loudest(&played(&mut theremin, 0.1));
        theremin.follow(60.0, 1.0);
        played(&mut theremin, 0.2);
        let loud = loudest(&played(&mut theremin, 0.1));
        assert!(soft > 0.05 && loud > soft * 3.0 && loud <= LOUDEST);
        theremin.let_go();
        played(&mut theremin, 0.4);
        assert_eq!(loudest(&played(&mut theremin, 0.1)), 0.0);
    }

    #[test]
    fn a_jump_does_not_crackle() {
        let mut theremin = Theremin::new(RATE);
        let sound: Vec<f32> = [(48.0, 1.0), (84.0, 0.2), (84.0, 1.0), (50.0, 0.0)]
            .into_iter()
            .flat_map(|(pitch, volume)| {
                theremin.follow(pitch, volume);
                played(&mut theremin, 0.2)
            })
            .collect();
        let steepest = sound
            .windows(2)
            .fold(0.0_f32, |most, two| most.max((two[1] - two[0]).abs()));
        // The highest note by itself moves this fast at most: every part of the tone at its steepest.
        let highest = LOUDEST * std::f32::consts::TAU * hertz(84.0) / RATE as f32 * 1.96 / 1.42;
        assert!(
            steepest <= highest * 1.05,
            "{steepest} is more than {highest}"
        );
    }

    #[test]
    fn nonsense_changes_nothing() {
        let mut theremin = Theremin::new(RATE);
        theremin.follow(f32::NAN, 1.0);
        theremin.follow(60.0, f32::INFINITY);
        assert_eq!(loudest(&played(&mut theremin, 0.1)), 0.0);
    }
}
