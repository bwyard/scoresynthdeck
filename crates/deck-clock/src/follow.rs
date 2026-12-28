use crate::{Message, Reader, TICKS_PER_BEAT, TICKS_PER_STEP, read, ticks_to_bpm};
use prime_tempo::{bar_and_beat, beats_to_ticks, samples_to_beats, ticks_to_beats};
use std::num::NonZeroU32;

/// Without a tick for this many seconds, the clock is lost. At 5 beats per minute ticks are this far apart.
pub const LOST_AFTER: f64 = 0.5;

/// The speed comes from the last two beats.
const TIMES: usize = 49;
/// Half a beat. With fewer ticks, shaky times would show as a wrong speed.
const FEWEST_TIMES: usize = 13;

/// How far a gap can be from a whole number of ticks when ticks were lost in it, in ticks.
const NEARLY: f64 = 0.25;
/// This many gaps in a row can have lost ticks. After more of them it is another speed.
const MOST_GAPS: u8 = 3;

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
    gaps: Gaps,
    begun: u32,
}

/// Gaps that ticks may have been lost in. Only the tick after them can tell: when it comes in the old time, they
/// were lost, and otherwise the speed is another one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Gaps {
    count: u8,
    missing: i64,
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
            gaps: Gaps::default(),
            begun: 0,
        }
    }

    /// How often the song began to run from a place that it was told: by a start, a continue or a position.
    pub fn begun(&self) -> u32 {
        self.begun
    }

    /// Where the song is at a time, also one that is still to come, if it goes on at this speed. Unlike the place
    /// of `look` it comes from all of the last two beats, so one late tick hardly moves it.
    ///
    /// Gives nothing while the song does not run, or without a speed.
    pub fn beats_at(&self, time: f64) -> Option<f64> {
        let bpm = self.bpm?;
        if self.motion != Motion::Running || self.is_ahead {
            return None;
        }
        let times = self.times.get(TIMES - self.count..)?;
        let ticks = |seconds| beats_to_ticks(samples_to_beats(seconds, bpm, 1.0), TICKS_PER_BEAT);
        // The middle of all of them, which is half as many ticks ago.
        let first = times.first()?;
        let middle = times.iter().map(|at| at - first).sum::<f64>() / self.count as f64;
        let ago = (self.count - 1) as f64 / 2.0;
        let since = ticks(time - first - middle) - ago;
        Some(ticks_to_beats(self.tick as f64 + since, TICKS_PER_BEAT))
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
                gaps: Gaps::default(),
                ..self
            },
            Message::Continue if self.motion == Motion::Stopped => Self {
                motion: Motion::Ready,
                gaps: Gaps::default(),
                ..self
            },
            Message::Continue => self,
            Message::Stop => Self {
                motion: Motion::Stopped,
                gaps: Gaps::default(),
                ..self
            },
            Message::Position(steps) => Self {
                tick: i64::from(steps) * TICKS_PER_STEP,
                is_ahead: true,
                gaps: Gaps::default(),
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
            begun: self.begun.wrapping_add(u32::from(self.begins())),
            motion: Motion::Running,
            tick: self.tick + i64::from(!self.is_ahead),
            is_ahead: false,
            ..self
        }
    }

    /// How many ticks of the last speed fit between two times, if that is nearly a whole number.
    fn ticks_between(&self, from: f64, to: f64) -> Option<i64> {
        let bpm = self.bpm.filter(|_| self.count >= FEWEST_TIMES)?;
        let ticks = beats_to_ticks(samples_to_beats(to - from, bpm, 1.0), TICKS_PER_BEAT);
        ((ticks - ticks.round()).abs() < NEARLY).then_some(ticks.round() as i64)
    }

    /// Counts ticks that were lost on the way, once it is clear that they were.
    fn timed(self, at: f64) -> Self {
        let Gaps { count, missing } = self.gaps;
        let since = self
            .last_time()
            .filter(|_| self.goes_on(at))
            .and_then(|last| self.ticks_between(last, at));
        match since {
            Some(1) if missing > 0 => self.with_the_missing().heard_at(at),
            // The gap before a start says nothing about the song after it.
            Some(ticks @ 2..) if count < MOST_GAPS && !self.begins() => Self {
                gaps: Gaps {
                    count: count + 1,
                    missing: missing + ticks - 1,
                },
                // Until that is clear, the speed stays.
                bpm: self.bpm,
                ..self.heard_at(at)
            },
            _ => Self {
                gaps: Gaps::default(),
                ..self.heard_at(at)
            },
        }
    }

    /// Goes on as if the lost ticks had come in time.
    fn with_the_missing(self) -> Self {
        let heard = self.times.iter().rev().take(self.count).copied();
        let before = heard.clone().skip(1).map(Some).chain([None]);
        // From the newest back, with the lost ones evenly in their gaps.
        let all = heard.zip(before).flat_map(|(time, before)| {
            let gap = before.and_then(|before| {
                let ticks = self
                    .ticks_between(before, time)
                    .filter(|ticks| *ticks > 1)?;
                Some((ticks, (time - before) / ticks as f64))
            });
            let (ticks, step) = gap.unwrap_or((1, 0.0));
            (0..ticks).map(move |back| time - back as f64 * step)
        });
        let mut times = [0.0; TIMES];
        let count = times
            .iter_mut()
            .rev()
            .zip(all)
            .map(|(place, time)| *place = time)
            .count();
        let is_running = self.motion == Motion::Running;
        Self {
            tick: self.tick + i64::from(is_running) * self.gaps.missing,
            times,
            count,
            gaps: Gaps::default(),
            ..self
        }
    }

    /// Whether the next tick is the first one from some place.
    fn begins(&self) -> bool {
        self.motion == Motion::Ready || self.is_ahead
    }

    fn goes_on(&self, at: f64) -> bool {
        self.last_time()
            .is_some_and(|last| (0.0..=LOST_AFTER).contains(&(at - last)))
    }

    /// After a gap, or when time went back, the times before it say nothing about the speed.
    fn heard_at(self, at: f64) -> Self {
        let goes_on = self.goes_on(at);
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
