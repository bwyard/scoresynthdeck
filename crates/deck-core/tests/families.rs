//! How the ready-made sounds are divided over groups and families, so that somebody finds one and no list is long.
//! A sound can only be written in a family, and a synth without a switch does not build.

#![allow(clippy::unwrap_used)]

use deck_core::{GROUPS, Group, SOUNDS, SWITCHES, switch_of};
use std::collections::{BTreeMap, BTreeSet};

/// Rows of three.
const AT_ONCE: usize = 5 * 3;
const IN_A_FAMILY: usize = 5 * 3;

#[test]
fn a_group_shows_a_few_sounds_at_once() {
    for group in GROUPS {
        let starters = group.placed().filter(|placed| placed.is_starter).count();
        assert!(
            (4..=AT_ONCE).contains(&starters),
            "{} {starters}",
            group.name
        );
        for family in group.families {
            let count = family.starters.len() + family.more.len();
            assert!(count > 0, "{} has nothing", family.name);
            assert!(family.more.len() <= IN_A_FAMILY, "{}", family.name);
        }
    }
}

#[test]
fn every_family_of_a_group_has_its_own_name() {
    for group in GROUPS {
        let names: BTreeSet<_> = group.families.iter().map(|family| family.name).collect();
        assert_eq!(names.len(), group.families.len(), "{}", group.name);
    }
}

/// So that the knobs and the buttons go through a group in the order of the screen.
#[test]
fn what_shows_at_once_comes_first() {
    for group in GROUPS {
        let is_starter: Vec<_> = group.placed().map(|placed| placed.is_starter).collect();
        assert!(
            is_starter.is_sorted_by(|before, after| before >= after),
            "{}",
            group.name
        );
        let presets = group.presets().map(|preset| preset.name);
        assert!(presets.eq(group.placed().map(|placed| placed.preset.name)));
        let written = group.families.iter();
        let count: usize = written.map(|it| it.starters.len() + it.more.len()).sum();
        assert_eq!(group.presets().count(), count);
    }
}

/// Or else it is only in "Make your own", where few look.
#[test]
fn every_synth_has_a_ready_made_sound() {
    let used: BTreeSet<_> = GROUPS
        .iter()
        .flat_map(Group::presets)
        .map(|it| it.sound)
        .collect();
    let without: Vec<_> = (0_u8..)
        .zip(&SOUNDS)
        .filter(|(sound, _)| !used.contains(sound))
        .map(|(_, synth)| synth.name)
        .collect();
    assert_eq!(without, NOT_READY_MADE);
}
const NOT_READY_MADE: [&str; 1] = ["Organ"];

#[test]
fn every_synth_has_one_switch_and_its_name_is_kept() {
    let mut found = BTreeMap::<_, Vec<_>>::new();
    for sound in 0..u8::try_from(SOUNDS.len()).unwrap() {
        found
            .entry(switch_of(sound).unwrap().id)
            .or_default()
            .push(sound);
    }
    for switch in &SWITCHES {
        let mut synths = switch.synths.to_vec();
        synths.sort_unstable();
        assert_eq!(found.remove(switch.id).unwrap(), synths, "{}", switch.name);
    }
    assert!(found.is_empty());
    // These are in the settings of people, so another name would turn a switch on again.
    let kept = [
        "fm", "beepbox", "big", "dance", "waves", "struck", "games", "weather", "drums",
    ];
    assert!(
        kept.iter()
            .all(|id| SWITCHES.iter().any(|switch| switch.id == *id))
    );
    assert!(switch_of(deck_core::SAMPLE).is_none());
}
