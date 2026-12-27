//! What the window gets to see.

use crate::recorder::Recorder;
use deck_core::{
    Choice, Dial, Easy, Effects, GROUPS, KNOBS, Layer, Line, Mix, Note, Output, PARTS, Part, Place,
    Preset, SOUNDS, STEPS, SectionName, Shape, Song, name_of,
};
use deck_panel::{Button, Control};
use serde::Serialize;
use std::collections::BTreeSet;
use ts_rs::TS;

const MICROPHONE: &str = "Microphone";
const THEREMIN: &str = "Theremin";

#[derive(Debug, Serialize, TS)]
#[ts(export, rename = "Choice")]
struct ShownChoice {
    name: String,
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
pub struct ShownSound {
    name: &'static str,
    about: &'static str,
    dials: Vec<ShownDial>,
}

#[derive(Debug, Serialize, TS)]
#[ts(export, rename = "Preset")]
struct ShownPreset {
    name: &'static str,
    sound: u8,
    #[ts(type = "number[]")]
    knobs: [f32; KNOBS],
    shape: Shape,
}

/// Ready-made sounds that belong together.
#[derive(Debug, Serialize, TS)]
#[ts(export, rename = "Group")]
pub struct ShownGroup {
    name: &'static str,
    presets: Vec<ShownPreset>,
}

#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct Everything {
    pub sounds: Vec<ShownSound>,
    pub groups: Vec<ShownGroup>,
    #[ts(as = "Vec<Part>")]
    pub parts: [Part; PARTS],
    pub song: ShownSong,
    pub problem: Option<String>,
    /// Why the song or the settings can't be kept now, or the last song could not be opened.
    pub trouble: Option<String>,
    /// How loud everything is, from 0 to 1. It belongs to this computer or deck, and not to the song.
    pub volume: f32,
    /// Whether this is the screen of the deck itself, which has real keys, pads and knobs.
    pub device: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export, rename = "Song")]
#[serde(rename_all = "camelCase")]
pub struct ShownSong {
    tempo: f32,
    bars: u8,
    #[ts(type = "(number | null)[][]")]
    steps: Vec<[Option<u8>; STEPS]>,
    layers: Vec<ShownLayer>,
    /// All parts of the song. The steps and layers are those of the one that is open.
    sections: Vec<ShownSection>,
    open: usize,
    /// How the whole song goes. Empty while it is only one loop.
    order: Vec<Place>,
    effects: Effects,
    easy: Easy,
    mix: Mix,
    can_undo: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export, rename = "Note")]
struct ShownNote {
    /// In ticks, like the length.
    #[ts(type = "number")]
    at: i64,
    #[ts(type = "number")]
    length: i64,
    note: u8,
    loudness: f32,
    /// The name of its sound.
    sound: &'static str,
}

impl From<&Note> for ShownNote {
    fn from(note: &Note) -> Self {
        Self {
            at: note.at,
            length: note.length,
            note: note.note,
            loudness: note.velocity,
            sound: name_of(&note.voice),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export, rename = "Layer")]
struct ShownLayer {
    muted: bool,
    /// The names of the sounds in it.
    sounds: BTreeSet<&'static str>,
    notes: Vec<ShownNote>,
    /// What the theremin plays in it.
    lines: Vec<Line>,
    output: Output,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export, rename = "Section")]
struct ShownSection {
    name: Option<SectionName>,
    /// What it is called on the screen. No two are the same.
    title: String,
    bars: u8,
}

/// A part without a name has its number. The second one with the same name says so.
fn shown_sections(song: &Song) -> Vec<ShownSection> {
    let names: Vec<_> = song.sections().map(|(name, _)| name).collect();
    let title = |at: usize, name: Option<SectionName>| {
        let Some(name) = name else {
            return format!("Part {}", at + 1);
        };
        let same = names
            .iter()
            .take(at)
            .filter(|it| **it == Some(name))
            .count();
        if same == 0 {
            format!("{name:?}")
        } else {
            format!("{name:?} {}", same + 1)
        }
    };
    song.sections()
        .enumerate()
        .map(|(at, (name, bars))| ShownSection {
            name,
            title: title(at, name),
            bars,
        })
        .collect()
}

impl From<&Layer> for ShownLayer {
    fn from(layer: &Layer) -> Self {
        let notes: Vec<_> = layer.notes.iter().map(ShownNote::from).collect();
        Self {
            muted: layer.muted,
            sounds: notes
                .iter()
                .map(|note| note.sound)
                .chain(layer.take.iter().map(|_| MICROPHONE))
                .chain(layer.lines.first().map(|_| THEREMIN))
                .collect(),
            notes,
            lines: layer.lines.clone(),
            output: layer.output,
        }
    }
}

impl From<&Recorder> for ShownSong {
    fn from(recorder: &Recorder) -> Self {
        let song = recorder.song();
        Self {
            tempo: song.tempo,
            bars: song.bars,
            steps: song.steps.clone(),
            layers: song.layers.iter().map(ShownLayer::from).collect(),
            sections: shown_sections(song),
            open: song.open(),
            order: song.order.clone(),
            effects: song.effects,
            easy: song.easy,
            mix: song.mix,
            can_undo: recorder.can_undo(),
        }
    }
}

pub fn groups() -> Vec<ShownGroup> {
    let shown = |preset: &Preset| ShownPreset {
        name: preset.name,
        sound: preset.sound,
        knobs: preset.knobs,
        shape: preset.shape,
    };
    GROUPS
        .iter()
        .map(|group| ShownGroup {
            name: group.name,
            presets: group.presets.iter().map(shown).collect(),
        })
        .collect()
}

pub fn sounds() -> Vec<ShownSound> {
    SOUNDS
        .iter()
        .map(|sound| ShownSound {
            name: sound.name,
            about: sound.about,
            dials: sound.dials().map(ShownDial::from).collect(),
        })
        .collect()
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export, rename = "Control")]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Touched {
    Turn {
        knob: u8,
        by: i8,
    },
    Lowest {
        note: u8,
    },
    Press {
        button: &'static str,
    },
    /// Something on another device that has this as its job.
    Do {
        command: &'static str,
    },
}

fn button_name(button: Button) -> &'static str {
    match button {
        Button::Play => "play",
        Button::Record => "record",
        Button::Click => "click",
        Button::Undo => "undo",
        Button::Sounds => "sounds",
        Button::OctaveDown => "octaveDown",
        Button::OctaveUp => "octaveUp",
        Button::Up => "up",
        Button::Left => "left",
        Button::Ok => "ok",
        Button::Right => "right",
        Button::Down => "down",
    }
}

impl From<Control> for Touched {
    fn from(control: Control) -> Self {
        match control {
            Control::Turn { knob, by } => Self::Turn { knob, by },
            Control::Lowest(note) => Self::Lowest { note },
            Control::Press(button) => Self::Press {
                button: button_name(button),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use deck_core::{Arrange, Change, Event};
    use serde_json::{Value, json, to_value};

    fn recorded(sounds: &[u8]) -> Recorder {
        sounds
            .iter()
            .flat_map(|sound| {
                [
                    Event::Sound {
                        part: 0,
                        sound: *sound,
                    },
                    Event::NoteOn {
                        part: 0,
                        note: 60,
                        velocity: 1.0,
                    },
                    Event::NoteOff { part: 0, note: 60 },
                ]
            })
            .fold(Recorder::default().started(), |recorder, event| {
                recorder.heard(Some(0), event)
            })
    }

    #[test]
    fn a_layer_names_each_of_its_sounds_once() -> Result<(), serde_json::Error> {
        let song = to_value(ShownSong::from(&recorded(&[3, 5, 3])))?;
        let names = BTreeSet::from([SOUNDS[3].name, SOUNDS[5].name]);
        let layer = &song["layers"][0];
        assert_eq!(layer["sounds"], json!(names));
        assert_eq!(
            (&layer["muted"], &layer["lines"], &layer["output"]),
            (
                &json!(false),
                &json!([]),
                &json!({ "group": "two", "speakers": "both" })
            )
        );
        assert_eq!(layer["notes"].as_array().map(Vec::len), Some(3));
        let first = json!({
            "at": 0, "length": 1, "note": 60, "loudness": 1.0, "sound": SOUNDS[3].name,
        });
        assert_eq!(layer["notes"][0], first);
        assert_eq!(song["canUndo"], json!(true));
        Ok(())
    }

    #[test]
    fn every_part_has_a_title_of_its_own() {
        let arrange = |recorder: Recorder, how| recorder.edited(Change::Arrange { how });
        let name = Some(SectionName::Verse);
        let song = [
            Arrange::Name { name },
            Arrange::Copy,
            Arrange::Copy,
            Arrange::Name { name },
        ];
        let recorder = song.into_iter().fold(Recorder::default(), arrange);
        let shown = ShownSong::from(&recorder);
        let titles: Vec<_> = shown.sections.iter().map(|it| it.title.as_str()).collect();
        assert_eq!(titles, ["Verse", "Part 2", "Verse 2"]);
        assert_eq!((shown.open, shown.order.len()), (2, 3));
    }

    #[test]
    fn an_empty_song_has_no_layers_and_nothing_to_undo() -> Result<(), serde_json::Error> {
        let song = to_value(ShownSong::from(&Recorder::default()))?;
        assert_eq!(song["layers"], json!([]));
        assert_eq!(song["canUndo"], json!(false));
        assert_eq!(song["steps"].as_array().map(Vec::len), Some(PARTS));
        Ok(())
    }

    #[test]
    fn the_window_is_told_what_was_touched() -> Result<(), serde_json::Error> {
        let shown = |control| to_value(Touched::from(control));
        let expected: [(Control, Value); 3] = [
            (
                Control::Turn { knob: 2, by: -1 },
                json!({ "kind": "turn", "knob": 2, "by": -1 }),
            ),
            (Control::Lowest(36), json!({ "kind": "lowest", "note": 36 })),
            (
                Control::Press(Button::OctaveUp),
                json!({ "kind": "press", "button": "octaveUp" }),
            ),
        ];
        for (control, wanted) in expected {
            assert_eq!(shown(control)?, wanted);
        }
        Ok(())
    }
}
