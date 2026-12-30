//! The effects of a song: how many fit, what goes through each, and how one comes along from another song.

use super::boxes::BoxKind;
use super::change::RigChange;
use super::{RIGS, Rig};
use crate::mix::SoundGroup;
use crate::mixer::Mixer;
use crate::row::follow;
use crate::song::{Change, Song};
use crate::strip::Through;
use serde::{Deserialize, Serialize};

/// What all of them together may take. One is a thousandth of a core of a PC, as it was measured.
pub const MOST_POINTS: u16 = 100;
/// What an effect takes before there is a box in it.
const EMPTY_POINTS: u16 = 5;

/// What can go through an effect of the song.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Sent {
    /// The keys or a pad.
    Part { part: u8 },
    /// A layer of the open part, whatever is in it.
    Layer { layer: usize },
    /// Every sound of a group that has no effect of its own.
    Group { group: SoundGroup },
    /// Everything that is heard.
    Song,
}

/// What all effects of a song take.
#[must_use]
pub fn points(rigs: &[Rig]) -> u16 {
    let used = rigs.iter().filter(|rig| !rig.is_empty());
    used.map(|rig| {
        let boxes = rig.patch.boxes();
        let boxes = boxes.map(|(_, module)| BoxKind::of(&module).points());
        boxes.fold(EMPTY_POINTS, u16::saturating_add)
    })
    .fold(0, u16::saturating_add)
}

/// Whether they can all play at once.
pub(crate) fn fits(rigs: &[Rig]) -> bool {
    let count = |kind: BoxKind| {
        let boxes = rigs.iter().flat_map(|rig| rig.patch.boxes());
        boxes
            .filter(|(_, module)| BoxKind::of(module) == kind)
            .count()
    };
    rigs.len() <= RIGS
        && points(rigs) <= MOST_POINTS
        && BoxKind::ALL
            .iter()
            .all(|kind| count(*kind) <= kind.most().into())
}

/// The effect with this number, from 1.
fn numbered(rigs: &[Rig], rig: u8) -> Option<&Rig> {
    rigs.get(usize::from(rig.checked_sub(1)?))
}

/// Another list with an effect of this one, and with all that it goes on into. Says where it is there.
pub(crate) fn taken(from: &[Rig], to: Vec<Rig>, through: Through) -> (Vec<Rig>, Through) {
    let next = |rig: u8| numbered(from, rig).map_or(0, |own| own.next.rig);
    let row: Vec<_> = follow(through.rig, next).collect();
    let (to, first) = row.into_iter().rev().fold((to, 0), |(to, after), rig| {
        let Some(own) = numbered(from, rig).filter(|own| !own.is_empty()) else {
            return (to, 0);
        };
        let next = going_on(own.next, after);
        placed(to, &Rig { next, ..*own })
    });
    (to, going_on(through, first))
}

/// The same way into another effect. At 0 it goes nowhere.
fn going_on(through: Through, rig: u8) -> Through {
    if rig == 0 {
        return Through::default();
    }
    Through { rig, ..through }
}

/// The list with this effect in it, and its number there. One that is the same already does for both.
fn placed(rigs: Vec<Rig>, rig: &Rig) -> (Vec<Rig>, u8) {
    let same = rigs.iter().position(|own| own == rig);
    let free = || rigs.iter().position(Rig::is_empty);
    let at = same.or_else(free).unwrap_or(rigs.len());
    let number = u8::try_from(at + 1).unwrap_or(0);
    (with_rig(rigs, at, rig), number)
}

/// The list with another effect at this place, and empty ones up to there.
fn with_rig(rigs: Vec<Rig>, at: usize, rig: &Rig) -> Vec<Rig> {
    let count = rigs.len().max(at + 1);
    let all = rigs.into_iter().chain(std::iter::repeat(Rig::default()));
    let with = all
        .take(count)
        .enumerate()
        .map(|(place, own)| if place == at { *rig } else { own });
    with.collect()
}

/// Another effect that comes to this place later has nothing to do with what went on into it.
fn without_ways_to(rigs: Vec<Rig>, rig: u8) -> Vec<Rig> {
    let cut = |own: Rig| Rig {
        next: Some(own.next)
            .filter(|next| next.rig != rig)
            .unwrap_or_default(),
        ..own
    };
    rigs.into_iter().map(cut).collect()
}

fn without_empty_ends(rigs: &[Rig]) -> Vec<Rig> {
    let used = rigs.iter().rposition(|rig| !rig.is_empty());
    let count = used.map_or(0, |last| last + 1);
    rigs.iter().take(count).copied().collect()
}

impl Song {
    /// Where an effect goes on, from 1.
    pub(crate) fn goes_on(&self, rig: u8) -> Through {
        let own = numbered(&self.rigs, rig).filter(|own| !own.is_empty());
        own.map_or(Through::default(), |own| own.next)
    }

    /// With these effects. It keeps the pad that is the kick when one of them needs it, because to guess it takes too
    /// long while it plays.
    fn with_rigs(self, rigs: Vec<Rig>) -> Self {
        let song = Self { rigs, ..self };
        if !song.rigs.iter().any(Rig::follows_the_kick) {
            return song;
        }
        let kick = Some(song.kick());
        let mixer = Mixer { kick, ..song.mixer };
        Self { mixer, ..song }
    }

    /// Takes an effect of another song along, and says where it is now. Without a free place there is none.
    #[must_use]
    pub fn with_rig_of(self, rigs: &[Rig], through: Through) -> (Self, Through) {
        let (own, through) = taken(rigs, self.rigs.clone(), through);
        if through.rig == 0 || !fits(&own) {
            return (self, Through::default());
        }
        (self.with_rigs(own), through)
    }

    /// What a change of its effects makes of it. The same when it doesn't fit.
    pub(crate) fn rigged(self, change: Change) -> Self {
        match change {
            Change::Rig { rig, how } => self.with_rig_changed(rig, how),
            Change::Through { what, to } if to.is_sound() => self.sent_through(what, to),
            _ => self,
        }
    }

    fn with_rig_changed(self, rig: u8, how: RigChange) -> Self {
        let at = usize::from(rig);
        if at >= RIGS || self.would_go_in_a_circle(rig, how) {
            return self;
        }
        let own = self.rigs.get(at).copied().unwrap_or_default().changed(how);
        let all = with_rig(self.rigs.clone(), at, &own);
        let all = if own.is_empty() {
            without_ways_to(all, rig + 1)
        } else {
            all
        };
        let rigs = without_empty_ends(&all);
        // What was too full in a file can still be made smaller.
        if fits(&rigs) || points(&rigs) < points(&self.rigs) {
            self.with_rigs(rigs)
        } else {
            self
        }
    }

    fn would_go_in_a_circle(&self, rig: u8, how: RigChange) -> bool {
        let RigChange::GoOn { to } = how else {
            return false;
        };
        follow(to.rig, |rig| self.goes_on(rig).rig).any(|after| after - 1 == rig)
    }

    fn sent_through(mut self, what: Sent, to: Through) -> Self {
        match what {
            Sent::Part { part } => {
                if let Some(part) = self.parts.get_mut(usize::from(part)) {
                    part.strip.through = to;
                }
            }
            Sent::Layer { layer } => {
                if let Some(layer) = self.layers.get_mut(layer) {
                    layer.strip.through = to;
                }
            }
            Sent::Group { group } => self.mixer = self.mixer.with_group_through(group, to),
            Sent::Song => self.mixer.through = to,
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ready::READY;

    #[test]
    fn more_than_fits_is_refused_and_less_is_not() {
        let mut song = Song::default();
        for rig in 0..RIGS as u8 {
            for _ in 0..12 {
                let how = RigChange::Add {
                    kind_of_box: BoxKind::Reverb,
                    after: None,
                };
                song = song.changed(Change::Rig { rig, how });
            }
        }
        assert!(fits(&song.rigs));
        let most = usize::from(BoxKind::Reverb.most());
        let boxes = song.rigs.iter().map(|rig| rig.patch.boxes().count());
        assert_eq!(boxes.sum::<usize>(), most);
        let none = song.changed(Change::Rig {
            rig: 0,
            how: RigChange::Ready { ready: None },
        });
        assert_eq!(none.rigs, []);
    }

    #[test]
    fn an_effect_that_follows_the_kick_keeps_which_pad_that_is() {
        let ready = |name| {
            let at = READY.iter().position(|ready| ready.name == name);
            let how = RigChange::Ready {
                ready: at.map(|at| at as u8),
            };
            Song::default().changed(Change::Rig { rig: 0, how })
        };
        assert_eq!(ready("Big hall").mixer.kick, None);
        let song = ready("Pumping room");
        assert_eq!(song.mixer.kick, Some(Song::default().kick()));
    }
}
