//! Echo and reverb over everything that is heard.

use crate::limiter::Limiter;
use score_effects::{Echo, EchoSettings, Reverb, ReverbSettings, beats};
use serde::{Deserialize, Serialize};

/// How far apart the echoes are, in beats. The screen has a name for each of them.
const ECHO_BEATS: [f32; 6] = [0.25, 1.0 / 3.0, 0.5, 0.75, 1.0, 2.0];
/// Two beats of the slowest song.
const LONGEST_ECHO: f32 = 3.0;
/// How loud every echo is next to the one before, with little echo and what much echo adds.
const REPEATS: (f32, f32) = (0.3, 0.35);
/// Seconds that the smallest room rings, and how many times longer the largest one does.
const RINGING: (f32, f32) = (0.8, 8.0);
/// Makes a full reverb about as present as a full echo.
const REVERB_LEVEL: f32 = 1.5;
/// How long a level takes from nothing to full.
const LEVEL_SECONDS: f32 = 0.03;
/// About 70 dB down.
pub(crate) const SILENT: f32 = 3e-4;
/// The reverb can be silent for this long before it sounds again.
const REVERB_GAP: f32 = 0.3;

/// What is done to the whole song. Every value goes from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(default, rename_all = "camelCase")]
pub struct Effects {
    pub echo: f32,
    /// Goes through six parts of a beat, so that the echoes stay in time with the song.
    pub echo_time: f32,
    pub reverb: f32,
    /// From a small room to a hall.
    pub room: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum EffectDial {
    Echo,
    EchoTime,
    Reverb,
    Room,
}

impl Default for Effects {
    /// Changes nothing.
    fn default() -> Self {
        Self {
            echo: 0.0,
            echo_time: 7.0 / 12.0,
            reverb: 0.0,
            room: 0.5,
        }
    }
}

impl Effects {
    #[must_use]
    pub(crate) fn with(mut self, dial: EffectDial, value: f32) -> Self {
        if value.is_finite() {
            let place = match dial {
                EffectDial::Echo => &mut self.echo,
                EffectDial::EchoTime => &mut self.echo_time,
                EffectDial::Reverb => &mut self.reverb,
                EffectDial::Room => &mut self.room,
            };
            *place = value.clamp(0.0, 1.0);
        }
        self
    }

    pub(crate) fn is_sound(&self) -> bool {
        [self.echo, self.echo_time, self.reverb, self.room]
            .iter()
            .all(|x| (0.0..=1.0).contains(x))
    }

    pub(crate) fn is_on(self) -> bool {
        self.echo > 0.0 || self.reverb > 0.0
    }

    fn echo_seconds(self, tempo: f32) -> f32 {
        let last = ECHO_BEATS.len() - 1;
        let at = (self.echo_time * ECHO_BEATS.len() as f32) as usize;
        let count = ECHO_BEATS.get(at.min(last)).copied().unwrap_or(1.0);
        beats(count, tempo).min(LONGEST_ECHO)
    }
}

/// What the effects of a song come down to at its tempo.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Wanted {
    is_on: bool,
    echo: f32,
    reverb: f32,
    /// Both give only what they add. The sound itself goes around them.
    echoes: EchoSettings,
    room: ReverbSettings,
}

impl Wanted {
    pub fn of(effects: Effects, tempo: f32) -> Self {
        let is_on = effects.is_on();
        let (shortest, longer) = RINGING;
        let (few, more) = REPEATS;
        Self {
            is_on,
            echo: effects.echo,
            reverb: effects.reverb * REVERB_LEVEL,
            echoes: EchoSettings {
                amount: 1.0,
                time: effects.echo_seconds(tempo),
                repeats: if is_on {
                    few + more * effects.echo
                } else {
                    0.0
                },
            },
            room: ReverbSettings {
                amount: 1.0,
                // Switched off it has to be empty soon.
                length: if is_on {
                    shortest * longer.powf(effects.room)
                } else {
                    0.0
                },
                size: effects.room,
                ..ReverbSettings::default()
            },
        }
    }
}

/// The effects, and the sound that is still in them.
#[derive(Debug)]
pub(crate) struct Rack {
    sample_rate: f32,
    echo: Echo,
    reverb: Reverb,
    echo_level: f32,
    reverb_level: f32,
    /// How much of the sound goes in.
    open: f32,
    /// Keeps what they add from piling up.
    limiter: Limiter,
    /// Frames since anything was heard from the effects.
    quiet: usize,
    /// Frames until nothing old is left in them. Without any they rest.
    draining: usize,
}

/// One frame closer, in a straight line, so that it arrives.
fn toward(now: f32, wanted: f32, step: f32) -> f32 {
    now + (wanted - now).clamp(-step, step)
}

impl Rack {
    /// Takes all of its memory here, because the sound thread can't.
    pub fn new(sample_rate: u32) -> Self {
        let rate = sample_rate as f32;
        let off = Wanted::of(Effects::default(), 100.0);
        Self {
            sample_rate: rate,
            echo: Echo::new(off.echoes, LONGEST_ECHO, rate),
            reverb: Reverb::new(off.room, rate),
            echo_level: 0.0,
            reverb_level: 0.0,
            open: 0.0,
            limiter: Limiter::new(rate),
            quiet: 0,
            draining: 0,
        }
    }

    /// The sound with its effects. `click` is the part of it that gets none.
    pub fn after(&mut self, sound: f32, click: f32, wanted: &Wanted) -> f32 {
        if !wanted.is_on && self.draining == 0 {
            return sound;
        }
        self.follow(wanted);
        let entering = (sound - click) * self.open;
        let [echo, _] = self.echo.step([entering; 2], wanted.echoes);
        let echo = echo * self.echo_level;
        let [left, right] = self.reverb.step([entering + echo; 2], wanted.room);
        let added = self
            .limiter
            .next(echo + f32::midpoint(left, right) * self.reverb_level);
        self.quiet = if added.abs() > SILENT {
            0
        } else {
            self.quiet.saturating_add(1)
        };
        sound + added
    }

    /// Whether they have nothing more to say.
    pub fn is_silent(&self, wanted: &Wanted) -> bool {
        let gap = wanted.echoes.time + REVERB_GAP;
        !wanted.is_on || self.quiet as f32 > gap * self.sample_rate
    }

    fn follow(&mut self, wanted: &Wanted) {
        self.draining = if wanted.is_on {
            // The memory of the echo is a power of two, and this is never less.
            (LONGEST_ECHO * self.sample_rate) as usize * 2 + 2
        } else {
            self.draining.saturating_sub(1)
        };
        let step = 1.0 / (LEVEL_SECONDS * self.sample_rate);
        self.open = toward(self.open, f32::from(u8::from(wanted.is_on)), step);
        self.echo_level = toward(self.echo_level, wanted.echo, step);
        self.reverb_level = toward(self.reverb_level, wanted.reverb, step);
    }
}
