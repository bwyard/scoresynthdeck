use crate::{Message, Reader, TICKS_PER_BEAT, TICKS_PER_STEP, read, ticks_to_bpm};
use prime_tempo::{bar_and_beat, beats_to_ticks, samples_to_beats, ticks_to_beats};
use std::num::NonZeroU32;

/// Without a tick for this many seconds, the clock is lost. At 5 beats per minute ticks are this far apart.
pub const LOST_AFTER: f64 = 0.5;

/// The speed comes from the last two beats.
const TIMES: usize = 49;
/// Half a beat. With fewer ticks, shaky times would show as a wrong speed.
const FEWEST_TIMES: usize = 13;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// Also after a start or a continue, until the tick that belongs to it.
    Stopped,
    Running,
    /// It was running, and the ticks stopped coming. The next tick makes it run again.
    Lost,
}

/// What another device plays at some moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub state: State,
    /// The last speed that was heard. Nothing until there was half a beat of ticks.
    pub bpm: Option<f64>,
    /// Since the beginning of the song.
    pub beats: f64,
    /// A whole number, from 0.
    pub bar: f64,
    /// Inside the bar, from 0, with the part of the beat that has passed.
    pub beat: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Motion {
    Stopped,
    /// Runs with the next tick.
    Ready,
    Running,
}

/// Follows the clock of another device. Times are in seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Follow {
    beats_per_bar: NonZeroU32,
    reader: Reader,
    motion: Motion,
    /// The tick the song is at.
    tick: i64,
    /// The next tick is `tick` itself, not the one after it.
    is_ahead: bool,
    /// The newest is last. Only the last `count` are filled.
    times: [f64; TIMES],
    count: usize,
    bpm: Option<f64>,
}

impl Follow {
    pub fn new(beats_per_bar: NonZeroU32) -> Self {
        Self {
            beats_per_bar,
            reader: Reader::Nothing,
            motion: Motion::Stopped,
            tick: 0,
            is_ahead: true,
            times: [0.0; TIMES],
            count: 0,
            bpm: None,
        }
    }

    /// Hears bytes that came at a time. They can be anything, and a message can be spread over several calls.
    ///
    /// A time that is not finite is not used, and neither are its bytes.
    #[must_use]
    pub fn hear(self, at: f64, bytes: &[u8]) -> Self {
        if !at.is_finite() {
            return self;
        }
        bytes.iter().fold(self, |follow, byte| {
            let (reader, message) = read(follow.reader, *byte);
            let follow = Self { reader, ..follow };
            message.map_or(follow, |message| follow.obey(at, message))
        })
    }

    /// Where the song is now. Between two ticks it goes on at the last speed, but never past the next tick.
    pub fn look(&self, now: f64) -> Place {
        let since = self.last_time().map_or(0.0, |last| now - last);
        let is_running = self.motion == Motion::Running;
        let beats = ticks_to_beats(self.tick as f64 + self.part_of_tick(since), TICKS_PER_BEAT);
        let (bar, beat) = bar_and_beat(beats, f64::from(self.beats_per_bar.get()));
        Place {
            state: match is_running {
                true if since > LOST_AFTER => State::Lost,
                true => State::Running,
                false => State::Stopped,
            },
            bpm: self.bpm,
            beats,
            bar,
            beat,
        }
    }

    fn part_of_tick(&self, since: f64) -> f64 {
        match self.bpm {
            Some(bpm) if self.motion == Motion::Running && !self.is_ahead => {
                // With one sample per second, samples are seconds.
                let beats = samples_to_beats(since, bpm, 1.0);
                beats_to_ticks(beats, TICKS_PER_BEAT).clamp(0.0, 1.0)
            }
            _ => 0.0,
        }
    }

    fn last_time(&self) -> Option<f64> {
        let [.., last] = self.times;
        (self.count > 0).then_some(last)
    }

    fn obey(self, at: f64, message: Message) -> Self {
        match message {
            Message::Tick => self.timed(at).moved(),
            Message::Start => Self {
                motion: Motion::Ready,
                tick: 0,
                is_ahead: true,
                ..self
            },
            Message::Continue if self.motion == Motion::Stopped => Self {
                motion: Motion::Ready,
                ..self
            },
            Message::Continue => self,
            Message::Stop => Self {
                motion: Motion::Stopped,
                ..self
            },
            Message::Position(steps) => Self {
                tick: i64::from(steps) * TICKS_PER_STEP,
                is_ahead: true,
                ..self
            },
        }
    }

    /// Ticks keep telling the speed while the song is stopped, but do not move it.
    fn moved(self) -> Self {
        if self.motion == Motion::Stopped {
            return self;
        }
        Self {
            motion: Motion::Running,
            tick: self.tick + i64::from(!self.is_ahead),
            is_ahead: false,
            ..self
        }
    }

    /// After a gap, or when time went back, the times before it say nothing about the speed.
    fn timed(self, at: f64) -> Self {
        let goes_on = self
            .last_time()
            .is_some_and(|last| (0.0..=LOST_AFTER).contains(&(at - last)));
        let mut times = self.times;
        times.rotate_left(1);
        let [.., last] = &mut times;
        *last = at;
        let count = if goes_on {
            (self.count + 1).min(TIMES)
        } else {
            1
        };
        let heard = times
            .get(TIMES - count..)
            .filter(|_| count >= FEWEST_TIMES)
            .and_then(|times| ticks_to_bpm(times, TICKS_PER_BEAT));
        Self {
            times,
            count,
            bpm: heard.or(self.bpm),
            ..self
        }
    }
}
