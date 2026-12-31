use deck_core::{
    BEATS, BoxSpec, Choice, Dial, GROUPS, KNOBS, MOST_POINTS, Placed, READY, Ready, SAMPLE, SOUNDS,
    SWITCHES, Shape, Sound, Starts, Switch, box_specs, sound_at, switch_of,
};
use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Serialize, TS)]
#[ts(export, rename = "Choice")]
struct ShownChoice {
    name: &'static str,
    /// Where on the dial it begins, from 0 to 1.
    from: f32,
    /// What the third dial picks from while this is chosen.
    words: &'static [&'static str],
}

impl From<Choice> for ShownChoice {
    fn from(Choice { name, from, words }: Choice) -> Self {
        Self { name, from, words }
    }
}

#[derive(Debug, Serialize, TS)]
#[ts(export, rename = "Dial")]
struct ShownDial {
    name: &'static str,
    #[ts(type = "[string, string]")]
    ends: [&'static str; 2],
    choices: Vec<ShownChoice>,
}

impl From<Dial> for ShownDial {
    fn from(dial: Dial) -> Self {
        Self {
            name: dial.name,
            ends: dial.ends,
            choices: dial.choices().into_iter().map(ShownChoice::from).collect(),
        }
    }
}

#[derive(Debug, Serialize, TS)]
#[ts(export, rename = "Sound")]
#[serde(rename_all = "camelCase")]
pub struct ShownSound {
    name: &'static str,
    about: &'static str,
    dials: Vec<ShownDial>,
    /// The switch that hides it and what is made with it. A sample has none.
    switch_id: Option<&'static str>,
}

fn shown_sound(sound: &Sound, number: u8) -> ShownSound {
    ShownSound {
        name: sound.name,
        about: sound.about,
        dials: sound.dials().map(ShownDial::from).collect(),
        switch_id: switch_of(number).map(|switch| switch.id),
    }
}

pub fn sounds() -> Vec<ShownSound> {
    let numbered = SOUNDS.iter().zip(0..);
    numbered
        .map(|(sound, number)| shown_sound(sound, number))
        .collect()
}

/// The sound of every sample.
pub fn sampler() -> Option<ShownSound> {
    sound_at(SAMPLE).map(|sound| shown_sound(sound, SAMPLE))
}

#[derive(Debug, Serialize, TS)]
#[ts(export, rename = "Preset")]
#[serde(rename_all = "camelCase")]
struct ShownPreset {
    name: &'static str,
    sound: u8,
    #[ts(type = "number[]")]
    knobs: [f32; KNOBS],
    shape: Shape,
    /// The sounds of the group that are near to it.
    family: &'static str,
    /// Whether it shows as soon as somebody opens the group.
    is_starter: bool,
}

/// Ready-made sounds that belong together.
#[derive(Debug, Serialize, TS)]
#[ts(export, rename = "Group")]
pub struct ShownGroup {
    name: &'static str,
    presets: Vec<ShownPreset>,
}

pub fn groups() -> Vec<ShownGroup> {
    let shown = |Placed {
                     preset,
                     family,
                     is_starter,
                 }: Placed| ShownPreset {
        name: preset.name,
        sound: preset.sound,
        knobs: preset.knobs,
        shape: preset.shape,
        family,
        is_starter,
    };
    GROUPS
        .iter()
        .map(|group| ShownGroup {
            name: group.name,
            presets: group.placed().map(shown).collect(),
        })
        .collect()
}

/// Synths that somebody turns on or off together.
#[derive(Debug, Serialize, TS)]
#[ts(export, rename = "Switch")]
#[serde(rename_all = "camelCase")]
pub struct ShownSwitch {
    id: &'static str,
    name: &'static str,
    about: &'static str,
    /// Whether it is on for somebody who begins now.
    starts_on: bool,
}

pub fn switches() -> Vec<ShownSwitch> {
    let shown = |switch: &Switch| ShownSwitch {
        id: switch.id,
        name: switch.name,
        about: switch.about,
        starts_on: switch.starts == Starts::On,
    };
    SWITCHES.iter().map(shown).collect()
}

/// The effects that are ready, the kinds of boxes, and how many points all of a song can have.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export, rename = "Rack")]
pub struct ShownRack {
    ready: Vec<ShownReady>,
    boxes: Vec<BoxSpec>,
    /// How far apart echoes can be, in beats.
    beats: Vec<f32>,
    most: u16,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export, rename = "Ready")]
struct ShownReady {
    name: &'static str,
    /// The names of its four main sliders, and where each is at first.
    sliders: Vec<(&'static str, f32)>,
}

pub fn rack() -> ShownRack {
    let ready = |ready: &Ready| ShownReady {
        name: ready.name,
        sliders: ready.sliders.map(|own| (own.name, own.first)).to_vec(),
    };
    ShownRack {
        ready: READY.iter().map(ready).collect(),
        boxes: box_specs(),
        beats: BEATS.to_vec(),
        most: MOST_POINTS,
    }
}
