//! The row of an effect: a ready one with all its boxes, and single boxes before and after it.

use super::BOXES;
use score_cables::{Cable, End, Id, Mover, Patch, Target};
use serde::{Deserialize, Serialize};

/// One thing in the row. The sound goes through one after another.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct RigUnit {
    /// The number of its box. Without one it is the ready effect, with every box that is not in the row by itself.
    pub id: Option<u8>,
    /// The sound goes past it.
    #[serde(default)]
    pub is_off: bool,
}

impl RigUnit {
    pub(super) fn new(id: Option<u8>) -> Self {
        Self { id, is_off: false }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Units([Option<RigUnit>; BOXES]);

impl FromIterator<RigUnit> for Units {
    /// As many as there is a place for.
    fn from_iter<I: IntoIterator<Item = RigUnit>>(units: I) -> Self {
        let mut places = [None; BOXES];
        for (place, unit) in places.iter_mut().zip(units) {
            *place = Some(unit);
        }
        Self(places)
    }
}

impl Units {
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = RigUnit> + '_ {
        self.0.iter().flatten().copied()
    }

    pub fn has(&self, id: Option<u8>) -> bool {
        self.iter().any(|unit| unit.id == id)
    }

    pub fn with(self, id: u8) -> Self {
        self.iter().chain([RigUnit::new(Some(id))]).collect()
    }

    /// One place later or earlier. At the end of the row it stays.
    pub fn shifted(self, id: Option<u8>, is_later: bool) -> Self {
        let Some(at) = self.iter().position(|unit| unit.id == id) else {
            return self;
        };
        let first = if is_later {
            Some(at)
        } else {
            at.checked_sub(1)
        };
        let Some(first) = first.filter(|first| first + 1 < self.iter().count()) else {
            return self;
        };
        let mut next = self.0;
        next.swap(first, first + 1);
        Self(next)
    }

    pub fn switched(self, id: Option<u8>, is_off: bool) -> Self {
        let switch = |unit: RigUnit| {
            if unit.id == id {
                RigUnit { is_off, ..unit }
            } else {
                unit
            }
        };
        self.iter().map(switch).collect()
    }

    /// The row of these boxes: what is not there is gone, and nothing is in it twice.
    pub fn of(self, patch: &Patch) -> Self {
        let has_ready = self.boxes_of(patch, None).next().is_some();
        let is_there = |unit: &RigUnit| match unit.id {
            Some(id) => patch.boxes().any(|(own, _)| own.0 == id),
            None => has_ready,
        };
        let is_first =
            |at: usize, unit: &RigUnit| self.iter().take(at).all(|own| own.id != unit.id);
        let kept = self
            .iter()
            .enumerate()
            .filter(|(at, unit)| is_there(unit) && is_first(*at, unit))
            .map(|(_, unit)| unit);
        let new = (has_ready && !self.has(None)).then(|| RigUnit::new(None));
        new.into_iter().chain(kept).collect()
    }

    /// The boxes of one thing in the row.
    pub fn boxes_of<'a>(
        &'a self,
        patch: &'a Patch,
        unit: Option<u8>,
    ) -> impl Iterator<Item = Id> + 'a {
        patch
            .boxes()
            .map(|(id, _)| id)
            .filter(move |id| match unit {
                Some(own) => id.0 == own,
                None => !self.has(Some(id.0)),
            })
    }

    /// The boxes with all cables of the row, without those that are left out. Nothing when there are too many cables.
    pub fn wired(&self, patch: &Patch, is_on: impl Fn(RigUnit) -> bool) -> Option<Patch> {
        // Only the ready one: its cables are those of the whole effect.
        if self.iter().all(|unit| unit.id.is_none() && is_on(unit)) {
            return Some(*patch);
        }
        let on = || self.iter().filter(|unit| is_on(*unit));
        let ids = on().flat_map(|unit| self.boxes_of(patch, unit.id));
        let boxes = ids.filter_map(|id| patch.boxes().find(|(own, _)| *own == id));
        let put = |next: Patch, (id, module)| next.put_as(id, module).ok();
        let boxes = { boxes }.try_fold(Patch::default(), put)?;
        let single = |unit: RigUnit| unit.id.map(|id| End::Box(Id(id)));
        // Two neighbors at a time. The cables of the ready one lead to its neighbors by themselves.
        let before = std::iter::once(Some(End::In)).chain(on().map(single));
        let after = on().map(single).chain([Some(End::Out)]);
        let joined = { before.zip(after) }.try_fold(boxes, |next, pair| match pair {
            (Some(from), Some(to)) => next.join(from, to, 1.0).ok(),
            _ => Some(next),
        })?;
        let Some(at) = on().position(|unit| unit.id.is_none()) else {
            return Some(with_movers(&joined, patch, |end| end));
        };
        let from = at
            .checked_sub(1)
            .and_then(|at| on().nth(at))
            .and_then(single);
        let to = on().nth(at + 1).and_then(single);
        let (from, to) = (from.unwrap_or(End::In), to.unwrap_or(End::Out));
        let led = |end| match end {
            End::In => from,
            End::Out => to,
            End::Box(_) => end,
        };
        let joined = patch.cables().try_fold(joined, |next, cable| {
            let Cable { from, to, level } = cable;
            next.join(led(from), led(to), level).ok()
        })?;
        Some(with_movers(&joined, patch, led))
    }
}

/// With the movers of another patch, as far as what they move is here.
fn with_movers(to: &Patch, from: &Patch, led: impl Fn(End) -> End) -> Patch {
    from.movers().fold(*to, |next, mover| {
        let target = match mover.to {
            Target::Cable(from, to) => Target::Cable(led(from), led(to)),
            dial @ Target::Dial(..) => dial,
        };
        let mover = Mover {
            to: target,
            ..mover
        };
        next.moving(mover).unwrap_or(next)
    })
}

#[cfg(test)]
mod tests {
    use super::super::{BoxKind, Rig, RigChange};
    use super::*;
    use crate::ready::READY;
    use score_cables::Dial;

    const OUT: Option<u8> = None;

    fn put(rig: &Rig, kind_of_box: BoxKind) -> Rig {
        rig.changed(RigChange::Put { kind_of_box })
    }

    fn row(rig: &Rig) -> Vec<Option<u8>> {
        rig.row.iter().map(|unit| unit.id).collect()
    }

    fn ways(rig: &Rig) -> Vec<(Option<u8>, Option<u8>)> {
        let number = |end| match end {
            End::Box(Id(id)) => Some(id),
            End::In | End::Out => None,
        };
        let patch = rig.patch(120.0);
        let mut ways: Vec<_> = patch
            .cables()
            .map(|cable| (number(cable.from), number(cable.to)))
            .collect();
        ways.sort_unstable();
        ways
    }

    #[test]
    fn boxes_come_one_after_another() {
        let rig = put(&put(&Rig::default(), BoxKind::Filter), BoxKind::Echo);
        assert_eq!(row(&rig), [Some(0), Some(1)]);
        assert_eq!(
            ways(&rig),
            [(None, Some(0)), (Some(0), Some(1)), (Some(1), OUT)]
        );
        let (id, later) = (Some(1), false);
        let turned = rig.changed(RigChange::Shift { id, later });
        assert_eq!(
            ways(&turned),
            [(None, Some(1)), (Some(0), OUT), (Some(1), Some(0))]
        );
        // It is the first one already.
        assert_eq!(turned.changed(RigChange::Shift { id, later }), turned);
        let none = [0, 1].into_iter().fold(rig, |rig, id| {
            rig.changed(RigChange::TakeOut { id: Some(id) })
        });
        assert_eq!(none, Rig::default());
    }

    #[test]
    fn the_sound_goes_past_what_is_off() {
        let rig = put(&put(&Rig::default(), BoxKind::Filter), BoxKind::Echo);
        let off = |rig: Rig, id| rig.changed(RigChange::Off { id, off: true });
        let one = off(rig, Some(0));
        assert_eq!(ways(&one), [(None, Some(1)), (Some(1), OUT)]);
        assert!(
            one.patch(120.0)
                .boxes()
                .eq(rig.patch(120.0).boxes().skip(1))
        );
        assert_eq!(ways(&off(one, Some(1))), [(None, OUT)]);
        let id = Some(0);
        assert_eq!(one.changed(RigChange::Off { id, off: false }), rig);
        assert_eq!(ways(&off(Rig::ready(0).unwrap(), None)), [(None, OUT)]);
    }

    #[test]
    fn every_ready_effect_can_stand_anywhere_in_a_row() {
        for ready in (0..READY.len() as u8).filter_map(Rig::ready) {
            let has = |rig: &Rig| {
                let patch = rig.patch(120.0);
                [
                    patch.boxes().count(),
                    patch.cables().count(),
                    patch.movers().count(),
                ]
            };
            let [boxes, cables, movers] = has(&ready);
            let after = put(&ready, BoxKind::Filter);
            let id = Some(boxes as u8);
            assert_eq!(row(&after), [None, id]);
            assert_eq!(has(&after), [boxes + 1, cables + 1, movers]);
            let first = after.changed(RigChange::Shift {
                id: None,
                later: true,
            });
            assert_eq!(row(&first), [id, None]);
            assert_eq!(has(&first), [boxes + 1, cables + 1, movers]);
            for rig in [after, first] {
                // Its sliders still turn the same things.
                let (slider, value) = (0, 1.0);
                let turn = RigChange::Slider { slider, value };
                let alone = rig.changed(turn).changed(RigChange::TakeOut { id });
                assert_eq!(alone, ready.changed(turn));
                let rest = rig.changed(RigChange::TakeOut { id: None });
                assert_eq!(ways(&rest), [(None, id), (id, OUT)]);
                assert_eq!(rest.ready, None);
                let text = serde_json::to_string(&rig).unwrap();
                assert_eq!(serde_json::from_str::<Rig>(&text).unwrap(), rig);
            }
        }
    }

    #[test]
    fn it_ends_where_there_is_no_room_and_stays_whole() {
        let more = |rig: &Rig| put(rig, BoxKind::Level);
        for start in (0..READY.len() as u8)
            .filter_map(Rig::ready)
            .chain([Rig::default()])
        {
            let full = (0..BOXES + 2).fold(start, |rig, _| more(&rig));
            assert_eq!(more(&full), full);
            assert!(full.patch.boxes().count() <= BOXES);
            assert!(full.row.wired(&full.patch, |_| true).is_some());
        }
    }

    #[test]
    fn a_new_box_can_be_turned_at_once() {
        let rig = put(&Rig::ready(0).unwrap(), BoxKind::Filter);
        let id = row(&rig)[1].unwrap();
        let turned = rig.changed(RigChange::Dial {
            id,
            dial: 2,
            value: 300.0,
        });
        let patch = turned.patch(120.0);
        let (_, filter) = patch.boxes().find(|(own, _)| own.0 == id).unwrap();
        assert_eq!(filter.value(Dial::Pitch), Some(300.0));
    }

    #[test]
    fn a_broken_row_is_put_right() {
        let twice = r#"{"boxes":[{"id":0,"kind":"echo","dials":{}},{"id":4,"kind":"svf","dials":{}}],
            "cables":[],"row":[{"id":4},{"id":9},{"id":4,"isOff":true},{"id":0}]}"#;
        let rig: Rig = serde_json::from_str(twice).unwrap();
        assert_eq!(row(&rig), [Some(4), Some(0)]);
        let lost = twice.replace(r#",{"id":0}]"#, "]");
        let rig: Rig = serde_json::from_str(&lost).unwrap();
        assert_eq!(row(&rig), [None, Some(4)]);
    }
}
