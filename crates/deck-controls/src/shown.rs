//! What the window shows of the jobs.

use crate::action::Action;
use crate::handle::Handle;
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export, rename = "Job"))]
#[serde(rename_all = "camelCase")]
pub(crate) struct ShownJob {
    pub id: &'static str,
    pub name: &'static str,
    /// Whether it is for a button, key or pedal, and not for a knob.
    pub is_press: bool,
}

impl ShownJob {
    /// Nothing for an action that can not be given away.
    pub fn of(action: &Action) -> Option<Self> {
        Some(Self {
            id: action.id,
            name: action.job?,
            is_press: action.is_press(),
        })
    }
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export, rename = "Assigned"))]
#[serde(rename_all = "camelCase")]
pub(crate) struct ShownAssigned {
    pub handle: Handle,
    pub job: String,
    pub is_reversed: bool,
    pub is_plugged: bool,
}

/// All of it as the window shows it.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
pub struct Midi {
    pub(crate) jobs: Vec<ShownJob>,
    pub(crate) assigned: Vec<ShownAssigned>,
    /// The job that goes to whatever is touched next.
    pub(crate) learning: Option<&'static str>,
    /// How many half steps the pitch goes up and down.
    pub(crate) bend: u8,
}
