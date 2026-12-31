//! Echo and reverb over the whole song: what somebody can set of them.

use serde::{Deserialize, Serialize};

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
    pub fn of(self, dial: EffectDial) -> f32 {
        match dial {
            EffectDial::Echo => self.echo,
            EffectDial::EchoTime => self.echo_time,
            EffectDial::Reverb => self.reverb,
            EffectDial::Room => self.room,
        }
    }

    #[must_use]
    pub fn with(mut self, dial: EffectDial, value: f32) -> Self {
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

    pub fn is_sound(&self) -> bool {
        [self.echo, self.echo_time, self.reverb, self.room]
            .iter()
            .all(|x| (0.0..=1.0).contains(x))
    }

    pub fn is_on(self) -> bool {
        self.echo > 0.0 || self.reverb > 0.0
    }
}
