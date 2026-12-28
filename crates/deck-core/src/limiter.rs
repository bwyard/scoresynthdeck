use score_effects::Past;

/// How many samples get one stretch of loudness, about a millisecond.
const STRETCH: usize = 64;
/// It hears what comes this much earlier, so that it is ready before a peak.
const AHEAD: usize = STRETCH * 2;
/// How quickly it lets go after a peak.
const LET_GO_SECONDS: f32 = 0.25;

/// Keeps a sound at or below 1 without a corner in it. What goes in comes out about 3 ms later.
#[derive(Debug)]
pub(crate) struct Limiter {
    past: Past<f32>,
    /// Where it is in the stretch.
    at: usize,
    /// The highest peak of the stretch that comes in now, and of the one before.
    peaks: [f32; 2],
    /// The gain at the start and at the end of the stretch that goes out now.
    gains: [f32; 2],
    /// Part of the way back that it goes in one stretch.
    let_go: f32,
}

/// The most that a sound with this peak can be turned up, and never more than it was.
fn most(peak: f32) -> f32 {
    1.0 / peak.max(1.0)
}

/// From 0 to 1, level at both ends.
fn eased(x: f32) -> f32 {
    x * x * (3.0 - 2.0 * x)
}

impl Limiter {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            past: Past::silent(AHEAD),
            at: 0,
            peaks: [0.0; 2],
            gains: [1.0; 2],
            let_go: STRETCH as f32 / (LET_GO_SECONDS * sample_rate),
        }
    }

    /// Forgets all sound that is in it.
    pub fn silence(&mut self) {
        self.past.silence();
        self.peaks = [0.0; 2];
    }

    /// Makes it as good as new.
    pub fn clear(&mut self) {
        self.silence();
        self.gains = [1.0; 2];
        self.at = 0;
    }

    pub fn next(&mut self, x: f32) -> f32 {
        let late = self.past.ago(AHEAD);
        self.past.append(x);
        self.peaks[0] = self.peaks[0].max(x.abs());
        let [start, end] = self.gains;
        let gain = start + (end - start) * eased(self.at as f32 / STRETCH as f32);
        self.at += 1;
        if self.at == STRETCH {
            self.turn();
        }
        late * gain
    }

    /// The next stretch. Its gain ends low enough for itself and for the one after it.
    fn turn(&mut self) {
        let [new, leaving] = self.peaks;
        let [_, now] = self.gains;
        let back = now + (1.0 - now) * self.let_go;
        self.gains = [now, back.min(most(new)).min(most(leaving))];
        self.peaks = [0.0, new];
        self.at = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    #[test]
    fn it_eases_in_and_out_the_same_way() {
        for (x, wanted) in [(0.0, 0.0), (0.25, 0.156_25), (0.5, 0.5), (1.0, 1.0)] {
            assert_eq!(eased(x), wanted);
        }
    }

    fn limited(sound: impl Iterator<Item = f32>) -> Vec<f32> {
        let mut limiter = Limiter::new(RATE);
        sound.map(|x| limiter.next(x)).collect()
    }

    fn tone(loudness: impl Fn(usize) -> f32) -> impl Iterator<Item = f32> {
        (0..48_000_usize).map(move |n| (n as f32 * 0.05).sin() * loudness(n))
    }

    #[test]
    fn what_is_soft_enough_only_comes_later() {
        let sound: Vec<f32> = tone(|_| 0.9).collect();
        let heard = limited(sound.iter().copied());
        assert!(heard[..AHEAD].iter().all(|x| *x == 0.0));
        assert_eq!(heard[AHEAD..], sound[..sound.len() - AHEAD]);
    }

    #[test]
    fn nothing_gets_through_that_is_too_loud() {
        let jumps = |n: usize| [0.5, 7.0, 0.0, 40.0, 1.0][n / 1_111 % 5];
        let heard = limited(tone(jumps));
        assert!(heard.iter().all(|x| x.abs() <= 1.0 + 1e-6));
    }

    #[test]
    fn it_turns_down_without_a_corner() {
        let bend = |sound: &[f32]| {
            let bends = sound.windows(3).map(|x| (x[2] - 2.0 * x[1] + x[0]).abs());
            bends.fold(0.0, f32::max)
        };
        let loud = limited(tone(|n| 1.0 + n as f32 / 12_000.0));
        let plain: Vec<f32> = tone(|_| 1.0).collect();
        assert!(
            bend(&loud[AHEAD..]) < bend(&plain) * 1.5,
            "{}",
            bend(&loud[AHEAD..])
        );
    }
}
