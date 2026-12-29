//! Effects in a row: where the sound of each one goes on.

use crate::effects::toward;
use crate::rig::RIGS;
use crate::shape::glide;
use crate::strip::Through;
use std::cmp::Reverse;

const IN_ORDER: [u8; RIGS] = [0, 1, 2, 3, 4, 5, 6, 7];

/// This effect and all that come after it, from 1. In a circle it ends at some time.
pub(crate) fn follow(rig: u8, next: impl Fn(u8) -> u8) -> impl Iterator<Item = u8> {
    let is_one = |rig: &u8| (1..=RIGS).contains(&usize::from(*rig));
    std::iter::successors(Some(rig).filter(is_one), move |rig| {
        Some(next(*rig)).filter(is_one)
    })
    .take(RIGS)
}

/// From one effect to the next. It comes and goes without a step.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Link {
    /// From 1. At 0 it goes nowhere.
    pub to: u8,
    /// How much goes there before this block and after it.
    before: f32,
    now: f32,
}

impl Link {
    pub fn is_open(self) -> bool {
        self.before.max(self.now) > 0.0
    }

    /// How much goes there in each frame of the block.
    pub fn shares(self) -> impl Iterator<Item = f32> {
        glide(self.before, self.now)
    }

    /// A block later. It closes when the sound should go somewhere else.
    fn passed(self, wanted: Through, step: f32) -> Self {
        let is_right = self.to != 0 && self.to == wanted.rig;
        let share = if is_right { wanted.share } else { 0.0 };
        Self {
            before: self.now,
            now: toward(self.now, share, step),
            ..self
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Row {
    links: [Link; RIGS],
    /// The effects in such an order that each comes before the one where it goes on.
    pub order: [u8; RIGS],
}

impl Default for Row {
    fn default() -> Self {
        Self {
            links: [Link::default(); RIGS],
            order: IN_ORDER,
        }
    }
}

impl Row {
    /// As if it had been there for a while.
    pub fn begun(wanted: &[Through; RIGS]) -> Self {
        let row = Self::default().joined(wanted).passed(wanted, 1.0);
        row.passed(wanted, 1.0)
    }

    /// A block later, where a share can change by one step.
    pub fn next(self, wanted: &[Through; RIGS], step: f32) -> Self {
        self.joined(wanted).passed(wanted, step)
    }

    /// The link of an effect, from 1.
    pub fn link(&self, rig: u8) -> Link {
        link(&self.links, rig)
    }

    fn passed(self, wanted: &[Through; RIGS], step: f32) -> Self {
        let mut links = self.links;
        for (link, wanted) in links.iter_mut().zip(wanted) {
            *link = link.passed(*wanted, step);
        }
        Self { links, ..self }
    }

    /// Links that are closed lead to where they should. One that would close a circle waits until another one is gone.
    fn joined(self, wanted: &[Through; RIGS]) -> Self {
        let links = (1..).zip(wanted).fold(self.links, |links, (rig, wanted)| {
            if link(&links, rig).now > 0.0 || after(&links, wanted.rig).any(|after| after == rig) {
                links
            } else {
                led(links, rig, wanted.rig)
            }
        });
        if links == self.links {
            return self;
        }
        let mut order = IN_ORDER;
        order.sort_unstable_by_key(|at| Reverse(after(&links, at + 1).count()));
        Self { links, order }
    }
}

fn link(links: &[Link; RIGS], rig: u8) -> Link {
    let own = usize::from(rig).checked_sub(1).and_then(|at| links.get(at));
    own.copied().unwrap_or_default()
}

fn after(links: &[Link; RIGS], rig: u8) -> impl Iterator<Item = u8> {
    follow(rig, |rig| link(links, rig).to)
}

/// The same links, with one that leads somewhere else.
fn led(mut links: [Link; RIGS], rig: u8, to: u8) -> [Link; RIGS] {
    if let Some(link) = links.get_mut(usize::from(rig) - 1) {
        link.to = to;
    }
    links
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wanted(ways: [u8; 3]) -> [Through; RIGS] {
        let mut wanted = [Through::default(); RIGS];
        for (wanted, rig) in wanted.iter_mut().zip(ways) {
            *wanted = Through { rig, share: 0.5 };
        }
        wanted
    }

    fn to(row: &Row) -> [u8; 3] {
        [1, 2, 3].map(|rig| row.link(rig).to)
    }

    #[test]
    fn it_begins_with_its_full_share_and_the_right_order() {
        let row = Row::begun(&wanted([0, 1, 2]));
        assert_eq!(to(&row), [0, 1, 2]);
        assert!(row.link(3).shares().all(|share| (share - 0.5).abs() < 1e-6));
        assert!(!row.link(1).is_open());
        let place = |at| row.order.iter().position(|own| *own == at);
        assert!(place(2) < place(1) && place(1) < place(0));
    }

    #[test]
    fn a_link_closes_before_it_leads_elsewhere() {
        let row = Row::begun(&wanted([2, 0, 0]));
        let turned = wanted([3, 0, 0]);
        let row = row.next(&turned, 0.3);
        assert_eq!((to(&row), row.link(1).is_open()), ([2, 0, 0], true));
        let row = (0..2).fold(row, |row, _| row.next(&turned, 0.3));
        assert_eq!(to(&row), [3, 0, 0]);
    }

    #[test]
    fn a_row_that_turns_around_is_never_a_circle() {
        let around = wanted([0, 1, 0]);
        let row = (0..9).fold(Row::begun(&wanted([2, 0, 0])), |row, _| {
            let row = row.next(&around, 0.1);
            assert!(after(&row.links, 1).count() < RIGS);
            row
        });
        assert_eq!(to(&row), [0, 1, 0]);
    }

    #[test]
    fn a_circle_is_left_open() {
        assert_eq!(to(&Row::begun(&wanted([2, 3, 1]))), [2, 3, 0]);
        assert_eq!(to(&Row::begun(&wanted([1, 0, 0]))), [0, 0, 0]);
    }
}
