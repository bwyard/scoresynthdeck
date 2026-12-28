//! The deck follows: another device says how fast the song goes, where it is, and when it plays.

use super::leading::Stretch;
use super::sound_clock::SoundClock;
use deck_clock::{Follow, LOST_AFTER, Message, Reader, Stamps, State, TICKS_PER_BEAT, read};
use deck_core::Led;
use std::num::NonZeroU32;

/// MIDI does not say how many beats a bar has. The songs of the deck have four.
const FOUR: NonZeroU32 = NonZeroU32::MIN.saturating_add(3);
const BAR: f64 = 4.0;
/// Beats per minute. What asks for more or less than this is no clock for music.
const SPEEDS: (f64, f64) = (30.0, 300.0);
/// How much of being late it makes up for in a second.
const CATCHES_UP: f64 = 2.0;
/// So much faster or slower it goes at most to be in time again.
const MOST_BENT: f64 = 0.1;
/// The speed is only another one when it is this much different. An echo should not follow every shake.
const SAME_SPEED: f64 = 0.002;
/// The deck is where it should be when it is no farther away than this, in beats.
const NEAR: f64 = 0.1;
/// Without any sound for so long, nothing waits for its bar.
const SILENT: f64 = 0.5;

/// What another device asks for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Asks {
    /// To play from this beat of the song.
    Begin(f64),
    Stop,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Hears {
    /// No clock comes, or none that could be music.
    #[default]
    Nothing,
    Clock,
    /// It came while the song played, and does not come any more.
    Lost,
}

/// The device that is followed. Another one only gets its turn when this one is quiet.
#[derive(Debug)]
struct Source {
    device: String,
    stamps: Stamps,
    follow: Follow,
    ticked: f64,
}

/// Something that waits for the beat of the other device at which it begins.
#[derive(Debug)]
struct Held<T> {
    what: T,
    /// At this beat of the other device.
    at: f64,
    /// Where the other device is when the song of the deck is at 0.
    base: f64,
}

/// `T` is what the deck is asked to do at the next bar.
#[derive(Debug)]
pub struct Following<T> {
    source: Option<Source>,
    clock: SoundClock,
    /// Where the song of the deck goes on, in beats.
    place: Option<f64>,
    /// Where the other device is when the song of the deck is at 0. It is not 0 when a loop went round before.
    base: Option<f64>,
    /// The same for the song that was asked for, but did not begin yet.
    next_base: Option<f64>,
    beats_per_second: f64,
    tempo: Option<f64>,
    bent: f64,
    hears: Hears,
    held: Option<Held<T>>,
    /// The clock was lost and came back.
    is_back: bool,
}

impl<T> Default for Following<T> {
    fn default() -> Self {
        Self {
            source: None,
            clock: SoundClock::default(),
            place: None,
            base: None,
            next_base: None,
            beats_per_second: 0.0,
            tempo: None,
            bent: 0.0,
            hears: Hears::Nothing,
            held: None,
            is_back: false,
        }
    }
}

impl<T> Following<T> {
    pub fn hears(&self) -> Hears {
        self.hears
    }

    /// Whom it follows.
    pub fn device(&self) -> Option<&str> {
        let source = self
            .source
            .as_ref()
            .filter(|_| self.hears != Hears::Nothing);
        source.map(|source| source.device.as_str())
    }

    /// How fast the song has to go. Nothing when that is up to the song.
    pub fn led(&self) -> Option<Led> {
        let tempo = self.tempo.filter(|_| self.hears != Hears::Nothing)?;
        let exact = self.source.as_ref().and_then(Source::speed);
        Some(Led {
            speed: exact.unwrap_or(tempo) * (1.0 + self.bent),
            tempo: tempo as f32,
        })
    }

    /// Hears bytes that came `now`, with the time that the driver gives them. All in seconds.
    pub fn hear(
        &mut self,
        device: &str,
        (now, stamp): (f64, f64),
        bytes: &[u8],
        mut ask: impl FnMut(Asks),
    ) {
        let is_followed = self.source.as_ref().is_some_and(|it| it.device == device);
        if !is_followed {
            let is_busy = |it: &Source| now - it.ticked <= LOST_AFTER;
            if self.source.as_ref().is_some_and(is_busy) {
                return;
            }
            self.source = Some(Source::new(device));
        }
        let Some(source) = &mut self.source else {
            return;
        };
        let (stamps, at) = source.stamps.heard(now, stamp);
        source.stamps = stamps;
        for byte in bytes {
            let begun = source.follow.begun();
            source.follow = source.follow.hear(at, std::slice::from_ref(byte));
            match read(Reader::Nothing, *byte).1 {
                Some(Message::Tick) => {
                    self.is_back |= at - source.ticked > LOST_AFTER;
                    source.ticked = at;
                    if source.follow.begun() != begun {
                        self.is_back = false;
                        ask(Asks::Begin(source.follow.look(at).beats));
                    }
                }
                Some(Message::Stop) => ask(Asks::Stop),
                _ => {}
            }
        }
    }

    /// Looks whether the clock still comes. When it does not, the speed only stays until the song stops.
    pub fn look(&mut self, now: f64, is_playing: bool) {
        let speed = self
            .source
            .as_ref()
            .filter(|source| now - source.ticked <= LOST_AFTER)
            .and_then(Source::speed);
        self.hears = match self.hears {
            _ if speed.is_some() => Hears::Clock,
            Hears::Clock | Hears::Lost if is_playing && self.was_running() => Hears::Lost,
            _ => Hears::Nothing,
        };
        if self.hears != Hears::Clock {
            self.bent = 0.0;
        }
        let is_same = |old: f64| speed.is_none_or(|new| (new / old - 1.0).abs() < SAME_SPEED);
        self.tempo = match self.hears {
            Hears::Nothing => None,
            _ => self.tempo.filter(|tempo| is_same(*tempo)).or(speed),
        };
    }

    fn was_running(&self) -> bool {
        let source = self.source.as_ref();
        source.is_some_and(|it| it.follow.look(it.ticked).state != State::Stopped)
    }

    /// Follows the next piece of sound, and finds out how much faster or slower the song has to go.
    #[allow(
        clippy::float_cmp,
        reason = "the next piece goes on from exactly the same place"
    )]
    pub fn follow(&mut self, piece: Stretch) {
        let heard = self.clock.heard(piece.heard, piece.seconds);
        let is_new = self.place != piece.from;
        self.place = piece.until;
        self.beats_per_second = piece.beats_per_second;
        self.bent = 0.0;
        let Some(from) = piece.from else {
            self.base = None;
            return;
        };
        if is_new {
            self.base = self.next_base.take();
        }
        let Some((target, speed)) = self.target(heard) else {
            return;
        };
        let base = self.base.unwrap_or_else(|| (target - from).round());
        let late = target - base - from;
        // Nobody knows how many ticks went by while the clock was lost, so the nearest one has to be right.
        let missed = if std::mem::take(&mut self.is_back) {
            (late * TICKS_PER_BEAT).round() / TICKS_PER_BEAT
        } else {
            0.0
        };
        self.base = Some(base + missed);
        let seconds = (late - missed) * 60.0 / speed;
        self.bent = (seconds * CATCHES_UP).clamp(-MOST_BENT, MOST_BENT);
    }

    /// Where the other device is at a time, in beats, and how fast it goes. Only while it plays.
    fn target(&self, at: f64) -> Option<(f64, f64)> {
        let source = self.source.as_ref()?;
        source.follow.beats_at(at).zip(source.speed())
    }

    /// When the sound is heard that is made next.
    fn next(&self, now: f64) -> Option<f64> {
        self.clock.next().filter(|next| now - next < SILENT)
    }

    /// Says where the other device is when the song that begins now is at 0. When the song is there already, it
    /// does not have to begin, and this gives false.
    pub fn begins(&mut self, beat: f64, base: f64, now: f64) -> bool {
        let own = self
            .place
            .zip(self.next(now))
            .map(|(place, next)| place - (next - now) * self.beats_per_second);
        if own.is_some_and(|own| (own + base - beat).abs() < NEAR) {
            self.base = Some(base);
            return false;
        }
        self.next_base = Some(base);
        true
    }

    /// Lets something wait for the next bar of the other device. It begins at this beat of the song of the deck.
    /// Gives it back when there is nothing to wait for.
    pub fn hold(&mut self, what: T, from: f64, now: f64) -> Option<T> {
        self.held = None;
        let next = self.next(now).filter(|_| self.hears == Hears::Clock);
        let Some((beat, _)) = next.and_then(|next| self.target(next)) else {
            return Some(what);
        };
        let base = ((beat - from) / BAR).ceil() * BAR;
        let at = base + from;
        self.held = Some(Held { what, at, base });
        None
    }

    /// Gives what waited, when its bar comes or nothing plays any more that it could wait for.
    pub fn release(&mut self, now: f64) -> Option<T> {
        let at = self.held.as_ref()?.at;
        let next = self.next(now).filter(|_| self.hears == Hears::Clock);
        let waits = next
            .and_then(|next| self.target(next))
            .is_some_and(|(beat, _)| beat < at);
        let held = self.held.take_if(|_| !waits)?;
        self.next_base = Some(held.base);
        Some(held.what)
    }

    pub fn into_held(self) -> Option<T> {
        self.held.map(|held| held.what)
    }

    /// Nothing waits any more.
    pub fn let_go(&mut self) {
        self.held = None;
    }
}

impl Source {
    fn new(device: &str) -> Self {
        Self {
            device: device.to_owned(),
            stamps: Stamps::default(),
            follow: Follow::new(FOUR),
            ticked: f64::MIN,
        }
    }

    fn speed(&self) -> Option<f64> {
        let speed = self.follow.look(self.ticked).bpm;
        speed.filter(|speed| (SPEEDS.0..=SPEEDS.1).contains(speed))
    }
}
