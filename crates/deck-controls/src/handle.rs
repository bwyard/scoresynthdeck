use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum HandleKind {
    Control,
    /// A key or a pad.
    Note,
}

/// One thing on a MIDI device that can be turned or pressed.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
pub struct Handle {
    pub device: String,
    pub kind: HandleKind,
    pub channel: u8,
    pub number: u8,
}

/// Which job somebody gave to what. It belongs to this computer or deck, and not to the song.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Assigned {
    pub handle: Handle,
    pub job: String,
    /// Some pedals send their highest number when nobody stands on them.
    #[serde(default)]
    pub is_reversed: bool,
}

/// What something does as long as nobody gave it a job.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Usual {
    /// The pedal that lets notes sound on.
    Sustain,
    /// Mod, and how far it is, from 0 to 1.
    Mod(f32),
}

/// What was touched, and how far it is, from 0 to 1.
#[derive(Clone, Debug, PartialEq)]
pub struct Touch {
    pub handle: Handle,
    pub place: f32,
    pub usual: Option<Usual>,
}
