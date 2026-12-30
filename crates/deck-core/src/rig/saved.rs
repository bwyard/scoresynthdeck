//! How an effect is written down in the file of a song, and read again.

use super::boxes::{BoxKind, DIALS, choice_of, chosen, name_of, named};
use super::moves::RigCause;
use super::units::RigUnit;
use super::{Rig, end, start};
use crate::mix::is_first;
use crate::ready::READY;
use crate::strip::Through;
use score_cables::{End, Id, Mover, Patch, Target};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

fn number(end: End) -> Option<u8> {
    match end {
        End::Box(Id(id)) => Some(id),
        End::In | End::Out => None,
    }
}

/// How an effect is written down.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export, rename = "Rig"))]
#[serde(rename_all = "camelCase")]
pub struct SavedRig {
    /// The name of the ready one that it was.
    #[serde(default)]
    ready: Option<String>,
    #[serde(default)]
    sliders: [f32; 4],
    boxes: Vec<SavedBox>,
    /// In the order of the sound.
    #[serde(default)]
    row: Vec<RigUnit>,
    cables: Vec<SavedCable>,
    #[serde(default)]
    movers: Vec<SavedMover>,
    /// The effect that its sound goes on into.
    #[serde(default, skip_serializing_if = "is_first")]
    next: Through,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export, rename = "RigBox"))]
#[serde(rename_all = "camelCase")]
pub struct SavedBox {
    id: u8,
    kind: BoxKind,
    dials: BTreeMap<String, f32>,
    #[serde(default)]
    choice: u8,
    #[serde(default)]
    beats: Option<u8>,
}

/// Without a start it brings what comes in. Without an end it leads out.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export, rename = "RigCable"))]
#[serde(rename_all = "camelCase")]
pub struct SavedCable {
    from: Option<u8>,
    to: Option<u8>,
    level: f32,
    /// Whether it goes around again. The page asks that; a file does not have to say it.
    #[serde(default)]
    is_loop: bool,
}

/// A setting is written with its name, so that the list of them can grow.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export, rename = "RigMoved"))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SavedTarget {
    Dial { id: u8, dial: String },
    Cable { from: Option<u8>, to: Option<u8> },
}

impl From<Target> for SavedTarget {
    fn from(target: Target) -> Self {
        match target {
            Target::Dial(Id(id), dial) => Self::Dial {
                id,
                dial: name_of(dial).to_owned(),
            },
            Target::Cable(from, to) => Self::Cable {
                from: number(from),
                to: number(to),
            },
        }
    }
}

impl SavedTarget {
    fn target(self) -> Option<Target> {
        Some(match self {
            Self::Dial { id, dial } => Target::Dial(Id(id), named(&dial)?),
            Self::Cable { from, to } => Target::Cable(start(from), end(to)),
        })
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export, rename = "RigMover"))]
#[serde(rename_all = "camelCase")]
pub struct SavedMover {
    what: SavedTarget,
    toward: f32,
    cause: RigCause,
}

impl From<Rig> for SavedRig {
    fn from(rig: Rig) -> Self {
        let boxes = rig.patch.boxes().map(|(Id(id), module)| SavedBox {
            id,
            kind: BoxKind::of(&module),
            dials: DIALS
                .iter()
                .filter_map(|(dial, name)| Some(((*name).to_owned(), module.value(*dial)?)))
                .collect(),
            choice: choice_of(&module),
            beats: rig.beats.get(usize::from(id)).copied().flatten(),
        });
        let ready = rig.ready.and_then(|at| READY.get(usize::from(at)));
        Self {
            ready: ready.map(|ready| ready.name.to_owned()),
            sliders: rig.sliders,
            boxes: boxes.collect(),
            row: rig.row.iter().collect(),
            cables: rig
                .patch
                .cables()
                .map(|cable| SavedCable {
                    from: number(cable.from),
                    to: number(cable.to),
                    level: cable.level,
                    is_loop: rig.patch.is_loop(cable),
                })
                .collect(),
            movers: rig
                .patch
                .movers()
                .map(|mover| SavedMover {
                    what: mover.to.into(),
                    toward: mover.toward,
                    cause: mover.cause.into(),
                })
                .collect(),
            next: rig.next,
        }
    }
}

impl SavedBox {
    fn put_in(self, rig: &Rig) -> Rig {
        let dials = self.dials.iter();
        let module = dials.fold(self.kind.fresh(), |module, (name, value)| {
            named(name).map_or(module, |dial| module.with(dial, *value))
        });
        let module = chosen(module, self.choice);
        rig.patch.put_as(Id(self.id), module).map_or(*rig, |patch| {
            Rig { patch, ..*rig }.in_time(self.id, self.beats)
        })
    }
}

impl SavedMover {
    fn put_in(self, patch: &Patch) -> Option<Patch> {
        let mover = Mover {
            cause: self.cause.cause()?,
            to: self.what.target()?,
            toward: self.toward,
        };
        patch.moving(mover).ok()
    }
}

impl From<SavedRig> for Rig {
    /// What this app doesn't know, or what doesn't fit, is left out.
    fn from(saved: SavedRig) -> Self {
        let ready = saved.ready.and_then(|name| {
            let at = READY.iter().position(|ready| ready.name == name)?;
            u8::try_from(at).ok()
        });
        let empty = Self {
            ready,
            sliders: saved
                .sliders
                .map(|x| if x.is_nan() { 0.0 } else { x.clamp(0.0, 1.0) }),
            next: Some(saved.next)
                .filter(|next| next.is_sound())
                .unwrap_or_default(),
            row: saved.row.into_iter().collect(),
            ..Self::default()
        };
        let boxes = saved.boxes.into_iter();
        let rig = boxes.fold(empty, |rig, own| own.put_in(&rig));
        let joined = saved.cables.iter().fold(rig.patch, |patch, own| {
            let joined = patch.join(start(own.from), end(own.to), own.level);
            joined.unwrap_or(patch)
        });
        let movers = saved.movers.into_iter();
        let patch = movers.fold(joined, |patch, own| own.put_in(&patch).unwrap_or(patch));
        Self { patch, ..rig }.in_a_row()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_written_down_is_read_as_it_was() {
        for rig in (0..READY.len() as u8).filter_map(Rig::ready) {
            let text = serde_json::to_string(&rig).unwrap();
            assert_eq!(serde_json::from_str::<Rig>(&text).unwrap(), rig, "{text}");
        }
    }

    #[test]
    fn a_broken_file_gives_what_can_be_read_of_it() {
        for text in [
            r#"{"boxes":[],"cables":[]}"#,
            r#"{"ready":"Nobody","boxes":[{"id":99,"kind":"echo","dials":{}}],"cables":[{"from":3,"to":4,"level":1}]}"#,
            r#"{"boxes":[{"id":0,"kind":"echo","dials":{"time":1e30,"wings":2},"beats":77}],"cables":[{"from":null,"to":0,"level":-4}],
                "movers":[{"what":{"kind":"dial","id":0,"dial":"time"},"toward":2,"cause":{"kind":"hit","from":{"kind":"own"},"up":-1,"stay":0,"down":0}}]}"#,
        ] {
            let rig: Rig = serde_json::from_str(text).unwrap();
            assert_eq!(rig.patch.movers().count(), 0);
            assert!(rig.patch.boxes().count() <= 1);
        }
    }
}
