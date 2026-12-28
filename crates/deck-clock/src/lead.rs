use crate::{LAST_POSITION, Message, STEPS_PER_BEAT, TICKS_PER_BEAT, TICKS_PER_STEP};
use prime_tempo::{
    beats_to_nearest_tick, beats_to_samples, beats_to_ticks, samples_to_beats, ticks_to_beats,
};

/// A place this close to a sixteenth note, in sixteenth notes, is that sixteenth note.
const SAME_STEP: f64 = 1e-6;

/// A message and when to send it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Timed {
    pub at: f64,
    pub message: Message,
}

/// A song that plays at one speed, and tells others where it is.
///
/// Times are in samples. With a rate of 1 they are in seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lead {
    bpm: f64,
    rate: f64,
    /// The song is at `beats` at the time `from`.
    from: f64,
    beats: f64,
    /// The first tick that is still to be sent.
    next: i64,
    /// The tick with which the others start playing.
    entry: i64,
}

impl Lead {
    /// Plays from the place `beats` at the time `from`. Place 0 begins with a start, any other place with a
    /// song position and a continue.
    ///
    /// A song position can only name a sixteenth note. From a place between two of them the others join at
    /// the next one, and from a place below 0, a count-in, they join at 0. Until then they only hear ticks.
    ///
    /// Gives nothing if the speed or the rate is not above 0, a number is not finite, or the place is
    /// further than a song position can say, which is 4095.75 beats.
    pub fn new(bpm: f64, rate: f64, from: f64, beats: f64) -> Option<Self> {
        let is_fine = is_above_0(bpm) && is_above_0(rate) && from.is_finite() && beats.is_finite();
        let steps = beats_to_ticks(beats, STEPS_PER_BEAT);
        let nearest = beats_to_nearest_tick(beats, STEPS_PER_BEAT);
        let is_on_step = (steps - nearest).abs() < SAME_STEP;
        let step = if is_on_step { nearest } else { steps.ceil() }.max(0.0);
        if !is_fine || step > f64::from(LAST_POSITION) {
            return None;
        }
        let entry = step as i64 * TICKS_PER_STEP;
        let next = beats_to_ticks(beats, TICKS_PER_BEAT).ceil() as i64;
        Some(Self {
            bpm,
            rate,
            from,
            beats,
            next: next.min(entry),
            entry,
        })
    }

    /// Goes on at another speed from the time `from`. No tick is lost or sent twice.
    ///
    /// Gives nothing if the speed is not above 0 or the time is not finite.
    pub fn with_bpm(self, bpm: f64, from: f64) -> Option<Self> {
        (is_above_0(bpm) && from.is_finite()).then(|| Self {
            bpm,
            from,
            beats: self.beats_at(from),
            next: self.first_tick(from),
            ..self
        })
    }

    /// The place in the song at a time.
    pub fn beats_at(self, time: f64) -> f64 {
        self.beats + samples_to_beats(time - self.from, self.bpm, self.rate)
    }

    /// Everything to send from the time `from` up to but not including `to`, in order.
    ///
    /// Stretches that follow each other give every tick once, however time is cut. A start or a continue has
    /// the same time as the tick after it.
    pub fn messages(self, from: f64, to: f64) -> impl Iterator<Item = Timed> {
        let ticks = if from.is_finite() && to.is_finite() {
            self.first_tick(from)..self.first_tick(to)
        } else {
            0..0
        };
        ticks.flat_map(move |tick| {
            let at = self.time_of(tick);
            self.opening(tick)
                .into_iter()
                .flatten()
                .chain([Message::Tick])
                .map(move |message| Timed { at, message })
        })
    }

    fn opening(self, tick: i64) -> [Option<Message>; 2] {
        match tick {
            _ if tick != self.entry => [None, None],
            0 => [Some(Message::Start), None],
            _ => {
                let position = Message::Position((tick / TICKS_PER_STEP) as u16);
                [Some(position), Some(Message::Continue)]
            }
        }
    }

    /// Always worked out from the place in the song, so it cannot drift.
    fn time_of(self, tick: i64) -> f64 {
        let beats = ticks_to_beats(tick as f64, TICKS_PER_BEAT) - self.beats;
        (self.from + beats_to_samples(beats, self.bpm, self.rate)).max(self.from)
    }

    /// The first tick at or after a time. The place is rounded, so the ticks beside it are looked at too.
    fn first_tick(self, time: f64) -> i64 {
        if time <= self.from {
            return self.next;
        }
        let near = beats_to_ticks(self.beats_at(time), TICKS_PER_BEAT).ceil() as i64;
        let after = near.saturating_add(1);
        [near.saturating_sub(1), near]
            .into_iter()
            .find(|tick| self.time_of(*tick) >= time)
            .unwrap_or(after)
            .max(self.next)
    }
}

fn is_above_0(x: f64) -> bool {
    x.is_finite() && x > 0.0
}
