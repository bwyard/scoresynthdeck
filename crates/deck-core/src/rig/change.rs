//! What can be done with an effect.

use super::boxes::{BoxKind, chosen, dial};
use super::moves::{RigCause, RigTarget};
use super::{Rig, end, start};
use crate::ready::{BEATS, READY};
use crate::strip::Through;
use score_cables::{Cable, Dial, End, Id, Module, Mover, Patch};
use serde::{Deserialize, Serialize};

/// A new echo in the row keeps time with the song. This is three quarters of a beat.
const FIRST_BEATS: u8 = 3;

/// Something to do with an effect of the song.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum RigChange {
    /// One of the ready ones, by its place in the list, or none.
    Ready {
        ready: Option<u8>,
    },
    /// One of its four main sliders, from 0 to 1.
    Slider {
        slider: u8,
        value: f32,
    },
    /// A new box behind another one, or first of all. What went from there to others goes through it now.
    Add {
        kind_of_box: BoxKind,
        after: Option<u8>,
    },
    /// What came to it goes on to where it went.
    Remove {
        id: u8,
    },
    /// A new box at the end of the row. Everything goes through it.
    Put {
        kind_of_box: BoxKind,
    },
    /// Something in the row goes one place later or earlier. Without a number it is the ready effect.
    Shift {
        id: Option<u8>,
        later: bool,
    },
    /// The sound goes past it, or through it again.
    Off {
        id: Option<u8>,
        off: bool,
    },
    /// Takes something out of the row, with all its boxes.
    TakeOut {
        id: Option<u8>,
    },
    Dial {
        id: u8,
        dial: u8,
        value: f32,
    },
    Choice {
        id: u8,
        choice: u8,
    },
    /// Lets an echo keep time with the song, by its place in the list of beats, or not.
    Beats {
        id: u8,
        beats: Option<u8>,
    },
    /// Without a box at its start it brings what comes in, and without one at its end it leads out.
    Cable {
        from: Option<u8>,
        to: Option<u8>,
        level: f32,
    },
    Cut {
        from: Option<u8>,
        to: Option<u8>,
    },
    /// Lets something move. It has one movement at most here.
    Move {
        what: RigTarget,
        toward: f32,
        cause: RigCause,
    },
    Still {
        what: RigTarget,
    },
    /// What comes out of it goes on into another effect. That can't be a circle.
    GoOn {
        to: Through,
    },
}

impl RigChange {
    /// Whether something that somebody made is gone after it.
    #[must_use]
    pub fn takes_away(self) -> bool {
        matches!(
            self,
            Self::Ready { .. }
                | Self::Remove { .. }
                | Self::TakeOut { .. }
                | Self::Cut { .. }
                | Self::Still { .. }
        )
    }

    /// Whether it is one moment of a turn.
    pub(crate) fn is_turn(self) -> bool {
        matches!(
            self,
            Self::Slider { .. }
                | Self::Dial { .. }
                | Self::Cable { .. }
                | Self::Move { .. }
                | Self::GoOn { .. }
        )
    }

    pub(crate) fn goes_on_from(self, last: Self) -> bool {
        match (self, last) {
            (Self::Slider { slider, .. }, Self::Slider { slider: before, .. }) => slider == before,
            (
                Self::Cable { from, to, .. },
                Self::Cable {
                    from: start,
                    to: end,
                    ..
                },
            ) => (from, to) == (start, end),
            (
                Self::Dial { id, dial, .. },
                Self::Dial {
                    id: other,
                    dial: before,
                    ..
                },
            ) => (id, dial) == (other, before),
            (Self::Move { what, .. }, Self::Move { what: before, .. }) => what == before,
            (Self::GoOn { to }, Self::GoOn { to: before }) => to.rig == before.rig,
            _ => false,
        }
    }
}

impl Rig {
    /// The same when it can't be done.
    #[must_use]
    pub fn changed(self, change: RigChange) -> Self {
        let next = self.done(change).in_a_row();
        let has_all_cables = next.row.wired(&next.patch, |_| true).is_some();
        if has_all_cables { next } else { self }
    }

    fn done(self, change: RigChange) -> Self {
        match change {
            RigChange::Ready { ready: None } => Self::default(),
            // Another effect in its place stays in the row.
            RigChange::Ready { ready: Some(at) } => Self::ready(at).map_or(self, |rig| Self {
                next: self.next,
                ..rig
            }),
            RigChange::Slider { slider, value } if value.is_finite() => {
                self.with_slider(slider, value.clamp(0.0, 1.0))
            }
            RigChange::Add { kind_of_box, after } => {
                self.with_patch(|patch| with_box(patch, kind_of_box, after))
            }
            RigChange::Remove { id } => self
                .with_patch(|patch| Some(without(patch, id)))
                .with_beats(id, None),
            RigChange::Put { kind_of_box } => self.with_last(kind_of_box),
            RigChange::Shift { id, later } => Self {
                row: self.row.shifted(id, later),
                ..self
            },
            RigChange::Off { id, off } => Self {
                row: self.row.switched(id, off),
                ..self
            },
            RigChange::TakeOut { id } => self.without_unit(id),
            RigChange::Dial {
                id,
                dial: at,
                value,
            } if value.is_finite() => dial(at).map_or(self, |dial| self.with_dial(id, dial, value)),
            RigChange::Choice { id, choice } => {
                self.with_module(id, |module| chosen(module, choice))
            }
            RigChange::Beats { id, beats } => self.in_time(id, beats),
            RigChange::Cable { from, to, level } if level.is_finite() => {
                self.with_patch(|patch| patch.join(start(from), end(to), level).ok())
            }
            RigChange::Cut { from, to } => {
                self.with_patch(|patch| Some(patch.cut(start(from), end(to))))
            }
            RigChange::Move {
                what,
                toward,
                cause,
            } if toward.is_finite() => self.with_patch(|patch| moving(patch, what, toward, cause)),
            RigChange::Still { what } => self.with_patch(|patch| Some(patch.still(what.target()?))),
            RigChange::GoOn { to } if to.is_sound() && !self.is_empty() => {
                Self { next: to, ..self }
            }
            _ => self,
        }
    }

    /// The same when the change gives none.
    fn with_patch(self, change: impl FnOnce(&Patch) -> Option<Patch>) -> Self {
        Self {
            patch: change(&self.patch).unwrap_or(self.patch),
            ..self
        }
    }

    fn with_last(self, kind: BoxKind) -> Self {
        let Ok((patch, Id(id))) = self.patch.put(kind.fresh()) else {
            return self;
        };
        Self {
            patch,
            row: self.row.with(id),
            ..self
        }
        .with_beats(id, None)
        .in_time(id, Some(FIRST_BEATS))
    }

    fn without_unit(self, unit: Option<u8>) -> Self {
        if !self.row.has(unit) {
            return self;
        }
        let boxes = self.row.boxes_of(&self.patch, unit);
        let rest = boxes.fold(self, |rest, id| {
            Self {
                patch: rest.patch.remove(id),
                ..rest
            }
            .with_beats(id.0, None)
        });
        let rest = if unit.is_none() {
            // Nothing is left that the sliders could turn.
            Self {
                ready: None,
                sliders: Self::default().sliders,
                patch: rest.patch.cut(End::In, End::Out),
                ..rest
            }
        } else {
            rest
        };
        if rest.is_empty() {
            Self::default()
        } else {
            rest
        }
    }

    fn with_slider(self, slider: u8, value: f32) -> Self {
        let at = usize::from(slider);
        let ready = self.ready.and_then(|at| READY.get(usize::from(at)));
        let Some(slider) = ready.and_then(|ready| ready.sliders.get(at)) else {
            return self;
        };
        Self {
            sliders: with_at(self.sliders, at, value),
            ..self
        }
        .slid(slider, value)
    }

    fn with_dial(self, id: u8, dial: Dial, value: f32) -> Self {
        // Seconds that somebody set do not follow the song any more.
        let own = if dial == Dial::Time {
            self.with_beats(id, None)
        } else {
            self
        };
        own.with_module(id, |module| module.with(dial, value))
    }

    /// Only an echo keeps time with the song.
    pub(super) fn in_time(self, id: u8, beats: Option<u8>) -> Self {
        let is_echo = matches!(self.module(id), Some(Module::Echo(_)));
        let is_there = beats.is_none_or(|at| usize::from(at) < BEATS.len());
        if is_echo && is_there {
            self.with_beats(id, beats)
        } else {
            self
        }
    }

    pub(super) fn with_beats(self, id: u8, beats: Option<u8>) -> Self {
        Self {
            beats: with_at(self.beats, usize::from(id), beats),
            ..self
        }
    }

    fn module(&self, id: u8) -> Option<Module> {
        let found = self.patch.boxes().find(|(own, _)| own.0 == id);
        found.map(|(_, module)| module)
    }

    fn with_module(self, id: u8, change: impl FnOnce(Module) -> Module) -> Self {
        self.with_patch(|patch| {
            let module = self.module(id)?;
            Some(patch.set(Id(id), change(module)))
        })
    }
}

fn moving(patch: &Patch, what: RigTarget, toward: f32, cause: RigCause) -> Option<Patch> {
    let (to, cause) = (what.target()?, cause.cause()?);
    let mover = Mover { cause, to, toward };
    patch.still(to).moving(mover).ok()
}

/// With a new box in the cables that leave this place. The sound itself beside everything stays as it is.
fn with_box(patch: &Patch, kind: BoxKind, after: Option<u8>) -> Option<Patch> {
    let (patch, id) = patch.put(kind.fresh()).ok()?;
    let (from, own) = (start(after), End::Box(id));
    let leaving = |cable: &Cable| cable.from == from && !patch.is_loop(*cable);
    let has_others = patch
        .cables()
        .any(|cable| leaving(&cable) && cable.to != End::Out);
    let taken =
        |cable: &Cable| leaving(cable) && !(after.is_none() && has_others && cable.to == End::Out);
    let led = patch.cables().filter(taken).try_fold(patch, |led, cable| {
        led.cut(cable.from, cable.to)
            .join(own, cable.to, cable.level)
            .ok()
    })?;
    let led = if patch.cables().any(|cable| taken(&cable)) {
        led
    } else {
        led.join(own, End::Out, 1.0).ok()?
    };
    led.join(from, own, 1.0).ok()
}

/// Without this box. What came to it goes on to where it went, unless that has a cable already.
fn without(patch: &Patch, id: u8) -> Patch {
    let own = End::Box(Id(id));
    let comes = |cable: &Cable| cable.to == own && !patch.is_loop(*cable);
    let goes = |cable: &Cable| cable.from == own && cable.to != own;
    let ways = patch.cables().filter(comes).flat_map(|before| {
        let after = patch.cables().filter(goes);
        after.map(move |after| (before.from, after.to, before.level * after.level))
    });
    ways.fold(patch.remove(Id(id)), |next, (from, to, level)| {
        let has = next
            .cables()
            .any(|cable| cable.from == from && cable.to == to);
        if has {
            next
        } else {
            next.join(from, to, level).unwrap_or(next)
        }
    })
}

/// The same with another one at this place, if there is such a place.
fn with_at<T: Copy, const COUNT: usize>(all: [T; COUNT], at: usize, new: T) -> [T; COUNT] {
    let mut next = all;
    if let Some(own) = next.get_mut(at) {
        *own = new;
    }
    next
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_box_goes_into_the_cable_and_out_again() {
        let rig = Rig::ready(5).unwrap();
        let more = rig.changed(RigChange::Add {
            kind_of_box: BoxKind::Filter,
            after: None,
        });
        let has = |rig: &Rig, from, to| {
            let mut cables = rig.patch.cables();
            cables.any(|own| own.from == start(from) && own.to == end(to))
        };
        assert!(has(&more, None, Some(1)) && has(&more, Some(1), Some(0)));
        assert!(has(&more, None, None) && !has(&more, None, Some(0)));
        let less = more.changed(RigChange::Remove { id: 1 });
        assert!(has(&less, None, Some(0)) && has(&less, Some(0), None));
    }

    #[test]
    fn echoes_keep_time_until_somebody_sets_seconds() {
        let rig = Rig::ready(0).unwrap();
        let time = |rig: &Rig, tempo| {
            let patch = rig.patch(tempo);
            let (_, module) = patch.boxes().next().unwrap();
            module.value(Dial::Time).unwrap()
        };
        assert!((time(&rig, 120.0) - 0.375).abs() < 1e-6);
        assert!((time(&rig, 60.0) - 0.75).abs() < 1e-6);
        let free = rig.changed(RigChange::Dial {
            id: 0,
            dial: 1,
            value: 0.2,
        });
        assert_eq!(time(&free, 60.0), 0.2);
    }
}
