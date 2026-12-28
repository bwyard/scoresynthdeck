//! How the ready-made sounds are laid out to choose from. Songs, pads and favorites depend on it that none is lost,
//! gets another name or plays differently.
//!
//! `known/sounds.txt` has all of them as they were when they got their families. A new sound needs no line there.
//! `KNOWN_SOUNDS=write cargo test --release --test choosing` writes it again.

#![allow(clippy::unwrap_used)]
#![allow(
    clippy::disallowed_methods,
    clippy::disallowed_macros,
    reason = "a test may write and use files. Only the sound thread may not"
)]

use deck_core::{GROUPS, Group, Preset};
use std::path::PathBuf;

fn ready_made() -> impl Iterator<Item = &'static Preset> {
    GROUPS.iter().flat_map(Group::presets)
}

/// The name, the synth, its knobs and its shape.
fn line(preset: &Preset) -> String {
    let shape = preset.shape;
    let shape = [shape.attack, shape.release, shape.cutoff, shape.resonance];
    format!(
        "{} | {} | {:?} | {shape:?}",
        preset.name, preset.sound, preset.knobs
    )
}

/// In order of the name, so that a sound can move to another place in the lists.
#[test]
fn no_ready_made_sound_is_lost_or_plays_differently() {
    let known = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/known/sounds.txt");
    let mut lines: Vec<_> = ready_made().map(line).collect();
    lines.sort_unstable();
    if std::env::var_os("KNOWN_SOUNDS").is_some_and(|how| how == "write") {
        std::fs::write(&known, lines.join("\n") + "\n").unwrap();
    }
    let kept = std::fs::read_to_string(&known).unwrap();
    let gone: Vec<_> = kept
        .lines()
        .filter(|line| !lines.iter().any(|now| now == line))
        .collect();
    assert!(gone.is_empty(), "{gone:#?}");
}
