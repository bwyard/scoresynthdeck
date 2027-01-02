//! An effect of a song. It is made of boxes with cables between them.

mod boxes;
mod change;
mod in_song;
mod moves;
mod saved;
mod units;

use crate::ready::{BEATS, READY, Slider};
use crate::strip::Through;
pub use boxes::{BoxDial, BoxKind, BoxSpec, box_specs};
pub use change::RigChange;
pub use in_song::{MOST_POINTS, Sent, points};
pub(crate) use in_song::{sent, taken};
pub(crate) use moves::{KICK, OWN, part_number};
pub use moves::{RigCause, RigEvery, RigFrom, RigShape, RigTarget};
pub use saved::SavedRig;
use score_cables::effects::beats;
use score_cables::{Cause, Dial, End, Id, Mover, Patch};
use serde::{Deserialize, Serialize};
pub use units::RigUnit;
use units::Units;

/// Effects in a song.
pub const RIGS: usize = 8;
const BOXES: usize = 12;

/// An effect of a song.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(from = "SavedRig", into = "SavedRig")]
pub struct Rig {
    /// The ready one that it was, and where its sliders are.
    ready: Option<u8>,
    sliders: [f32; 4],
    beats: [Option<u8>; BOXES],
    /// All boxes, with the cables of the ready one. The row says where the others are.
    patch: Patch,
    row: Units,
    /// The effect that its sound goes on into.
    next: Through,
}

fn start(id: Option<u8>) -> End {
    id.map_or(End::In, |id| End::Box(Id(id)))
}

fn end(id: Option<u8>) -> End {
    id.map_or(End::Out, |id| End::Box(Id(id)))
}

impl Rig {
    /// A ready one, by its place in the list.
    #[must_use]
    pub fn ready(at: u8) -> Option<Self> {
        let ready = READY.get(usize::from(at))?;
        let sliders = ready.sliders.map(|slider| slider.first);
        let first = Self {
            ready: Some(at),
            sliders,
            patch: ready.patch(),
            ..Self::default()
        }
        .in_a_row();
        let turned = ready.sliders.iter().zip(sliders);
        Some(turned.fold(first, |rig, (slider, value)| rig.slid(slider, value)))
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.patch == Patch::default()
    }

    /// Whether an app that knows only one ready effect for each would lose something of it.
    #[must_use]
    pub fn needs_its_row(&self) -> bool {
        self.row.iter().any(|unit| unit.id.is_some() || unit.is_off)
    }

    #[must_use]
    pub fn next(&self) -> Through {
        self.next
    }

    fn follows_the_kick(&self) -> bool {
        let is_kick = |mover: Mover| matches!(mover.cause, Cause::Hit { from: KICK, .. });
        self.patch.movers().any(is_kick)
    }

    /// With a row that has every box in it.
    fn in_a_row(self) -> Self {
        Self {
            row: self.row.of(&self.patch),
            ..self
        }
    }

    /// The boxes and cables that play in a song with this tempo.
    pub(crate) fn patch(&self, tempo: f32) -> Patch {
        let wired = self.row.wired(&self.patch, |unit| !unit.is_off);
        let timed = (0_u8..).zip(self.beats);
        timed.fold(wired.unwrap_or(self.patch), |patch, (id, at)| {
            let count = at.and_then(|at| BEATS.get(usize::from(at)));
            let own = patch.boxes().find(|(own, _)| own.0 == id);
            match (count, own) {
                (Some(count), Some((id, module))) => {
                    patch.set(id, module.with(Dial::Time, beats(*count, tempo)))
                }
                _ => patch,
            }
        })
    }

    fn slid(self, slider: &Slider, value: f32) -> Self {
        let timed = slider.beats(value);
        let rig = timed.fold(self, |rig, (id, at)| rig.with_beats(id, Some(at)));
        Self {
            patch: slider.turned(self.patch, value),
            ..rig
        }
    }
}
