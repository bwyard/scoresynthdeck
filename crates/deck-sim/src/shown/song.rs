use deck_core::{
    Easy, Effects, Hit, Layer, Level, Line, Mix, Mixer, Note, Output, Part, Place, STEPS, Sample,
    SavedRig, SectionName, Song, Special, Strip, Sweep, SweepDial, SweepName, SweepPoint, When,
    Whose, named_in, points,
};
use deck_recorder::Recorder;
use serde::Serialize;
use std::collections::BTreeSet;
use ts_rs::TS;

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export, rename = "Song")]
#[serde(rename_all = "camelCase")]
pub struct ShownSong {
    tempo: f32,
    /// How late every second step is heard, from 0 to 1.
    swing: f32,
    bars: u8,
    /// This is the first recording, and the loop is as long as that gets. Until then `bars` is the most it can be.
    grows: bool,
    #[ts(type = "(number | null)[][]")]
    steps: Vec<[Option<u8>; STEPS]>,
    /// The notes of the beat that are not on one of these steps.
    between: Vec<Hit>,
    /// Which steps of the beat have more than their note.
    special: Vec<Special>,
    layers: Vec<ShownLayer>,
    beat: Level,
    /// Whether the beat is different only here.
    beat_different: bool,
    /// All parts of the song. The steps and layers are those of the one that is open.
    sections: Vec<ShownSection>,
    open: usize,
    /// How the whole song goes. Empty while it is only one loop.
    order: Vec<Place>,
    /// How many bars a slow move of the open part can have.
    longest_move: u8,
    effects: Effects,
    easy: Easy,
    mix: Mix,
    mixer: Mixer,
    /// The effects made of boxes, and how many points they take.
    rigs: Vec<SavedRig>,
    points: u16,
    /// The pad that is the kick, or would be the first guess.
    kick: u8,
    can_undo: bool,
    samples: Vec<ShownSample>,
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
    sound: String,
    /// The pad it is from, or 0 for the piano.
    part: u8,
    /// How often it plays, in percent.
    chance: u8,
}

impl ShownNote {
    fn new(note: &Note, samples: &[Sample]) -> Self {
        Self {
            at: note.at,
            length: note.length,
            note: note.note,
            loudness: note.velocity,
            sound: named_in(samples, &note.voice),
            part: note.part,
            chance: note.extra.chance,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export, rename = "SlowKnob")]
struct ShownKnob {
    knob: u8,
    name: &'static str,
}

fn shown_knobs(whose: &[Whose]) -> Vec<ShownKnob> {
    let knobs = match whose {
        [one] => one.knobs().collect(),
        _ => Vec::new(),
    };
    let shown = |(knob, name)| ShownKnob { knob, name };
    knobs.into_iter().map(shown).collect()
}

/// A slow move.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export, rename = "Sweep")]
struct ShownSweep {
    dial: SweepDial,
    /// The name of the knob, when it is one of the sound itself.
    knob: Option<&'static str>,
    /// What it turns the knob of. Nothing when that is the whole song.
    sound: Option<String>,
    #[ts(type = "number")]
    ticks: i64,
    points: Vec<SweepPoint>,
}

impl ShownSweep {
    fn new(sweep: &Sweep, samples: &[Sample]) -> Self {
        let SweepName { knob, sound } = sweep.name(samples);
        Self {
            dial: sweep.dial,
            knob,
            sound,
            ticks: sweep.ticks,
            points: sweep.points().to_vec(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export, rename = "Layer")]
struct ShownLayer {
    muted: bool,
    /// From 0 to 2. At 1 it is as loud as it was made.
    volume: f32,
    strip: Strip,
    /// The names of the sounds in it.
    sounds: BTreeSet<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    voice: Option<Part>,
    /// The knobs of its sound that can be turned slowly. With more than one sound it has none.
    knobs: Vec<ShownKnob>,
    /// The knob that it turns. Such a layer has nothing else in it.
    sweep: Option<ShownSweep>,
    notes: Vec<ShownNote>,
    /// What the theremin plays in it.
    lines: Vec<Line>,
    /// How long the microphone recorded into it, in ticks.
    #[ts(type = "number | null")]
    sung: Option<i64>,
    output: Output,
    /// After how many bars it begins again, if it does not go round with its part.
    bars: Option<u8>,
    /// In which bars it is heard while it is on.
    when: When,
    /// Whether it is different only here. That can only be in a part that follows another one.
    different: bool,
    /// Whether it has more than one sound that can get a layer of its own.
    splits: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export, rename = "Section")]
struct ShownSection {
    name: Option<SectionName>,
    /// What it is called on the screen. The same part has another title where it is different.
    title: String,
    /// The part that it is everywhere else, if it is only different in one place.
    of: Option<usize>,
    bars: u8,
}

/// The name, or with the first number that no part before it has. Somebody can also type "Verse", or "Verse 2".
fn free_title(name: SectionName, taken: &[String]) -> String {
    std::iter::once(name.to_string())
        .chain((2..=taken.len() + 1).map(|number| format!("{name} {number}")))
        .find(|title| !taken.contains(title))
        .unwrap_or_default()
}

/// Where a part is in the song says its number, so one without a name needs none. The second one with the same name
/// says so.
fn shown_sections(song: &Song) -> Vec<ShownSection> {
    let titles = song
        .sections()
        .enumerate()
        .fold(Vec::new(), |mut titles, (at, (name, _))| {
            titles.push(match name {
                _ if song.of(at).is_some() => String::new(),
                Some(name) => free_title(name, &titles),
                None => "New part".to_owned(),
            });
            titles
        });
    let title_of = |at: usize| titles.get(at).cloned().unwrap_or_default();
    let title = |at: usize| match song.of(at) {
        Some(usual) => format!("{}, only here", title_of(usual)),
        None => title_of(at),
    };
    song.sections()
        .enumerate()
        .map(|(at, (name, bars))| ShownSection {
            name,
            title: title(at),
            of: song.of(at),
            bars,
        })
        .collect()
}

/// A sample of the song. Without its file it is missing, and silent.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export, rename = "Sample")]
#[serde(rename_all = "camelCase")]
struct ShownSample {
    #[ts(type = "number")]
    id: u64,
    name: String,
    seconds: f32,
    is_missing: bool,
    /// Another program changed its file.
    is_changed: bool,
}

impl From<&Sample> for ShownSample {
    fn from(sample: &Sample) -> Self {
        Self {
            id: sample.id,
            name: sample.name.clone(),
            seconds: sample.wave.seconds(),
            is_missing: sample.is_missing(),
            is_changed: sample.is_changed,
        }
    }
}

impl ShownLayer {
    fn new(layer: &Layer, samples: &[Sample]) -> Self {
        Self {
            muted: layer.muted,
            volume: layer.volume,
            strip: layer.strip,
            sounds: (layer.sounds(samples).into_iter())
                .chain(layer.sound.iter().map(|sound| named_in(samples, sound)))
                .collect(),
            notes: (layer.notes.iter())
                .map(|note| ShownNote::new(note, samples))
                .collect(),
            voice: layer.voice().copied(),
            knobs: shown_knobs(&layer.whose()),
            sweep: (layer.sweep.as_ref()).map(|sweep| ShownSweep::new(sweep, samples)),
            lines: layer.lines.clone(),
            sung: layer.take.as_ref().map(|take| take.ticks),
            output: layer.output,
            bars: layer.bars,
            when: layer.when,
            different: false,
            splits: layer.can_split(),
        }
    }
}

#[cfg(test)]
impl ShownSong {
    pub fn is_first_loop(&self) -> bool {
        self.grows
    }
}

impl From<&Recorder> for ShownSong {
    fn from(recorder: &Recorder) -> Self {
        let song = recorder.song();
        Self {
            tempo: song.tempo,
            swing: song.swing.amount(),
            bars: song.bars,
            steps: song.steps.clone(),
            between: song.between.clone(),
            special: song.special.clone(),
            layers: song
                .layers
                .iter()
                .enumerate()
                .map(|(at, layer)| ShownLayer {
                    different: song.is_different(Some(at)),
                    ..ShownLayer::new(layer, &song.samples)
                })
                .collect(),
            beat: song.beat,
            beat_different: song.is_different(None),
            sections: shown_sections(song),
            open: song.open(),
            order: song.order.clone(),
            longest_move: song.longest_sweep(),
            effects: song.effects,
            easy: song.easy,
            mix: song.mix,
            grows: recorder.is_first_loop(),
            mixer: song.mixer,
            rigs: song.rigs.iter().map(|rig| (*rig).into()).collect(),
            points: points(&song.rigs),
            kick: song.kick_among(recorder.parts()),
            can_undo: recorder.can_undo(),
            samples: song.samples.iter().map(ShownSample::from).collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use deck_core::{Arrange, Change, Event, OwnName, PARTS, SOUNDS};
    use serde_json::{json, to_value};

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
            "at": 0, "length": 1, "note": 60, "loudness": 1.0, "sound": SOUNDS[3].name, "part": 0,
            "chance": 100,
        });
        assert_eq!(layer["notes"][0], first);
        assert_eq!(song["canUndo"], json!(true));
        Ok(())
    }

    #[test]
    fn every_name_is_there_once_and_a_part_without_one_is_new() {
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
        assert_eq!(titles, ["Verse", "New part", "Verse 2"]);
        assert_eq!((shown.open, shown.order.len()), (2, 3));
    }

    #[test]
    fn a_typed_name_never_looks_the_same_as_the_name_of_another_part() -> Result<(), &'static str> {
        let own = |text: &str| OwnName::try_from(text.to_owned()).map(SectionName::Own);
        let names = [
            SectionName::Verse,
            own("Verse")?,
            own("Verse 3")?,
            SectionName::Verse,
        ];
        let recorder = names
            .into_iter()
            .fold(Recorder::default(), |recorder, name| {
                let name = Some(name);
                recorder
                    .edited(Change::Arrange {
                        how: Arrange::Name { name },
                    })
                    .edited(Change::Arrange { how: Arrange::Copy })
            });
        let shown = ShownSong::from(&recorder);
        let titles: Vec<_> = shown.sections.iter().map(|it| it.title.as_str()).collect();
        assert_eq!(
            titles,
            ["Verse", "Verse 2", "Verse 3", "Verse 4", "New part"]
        );
        Ok(())
    }

    #[test]
    fn a_part_that_is_different_in_one_place_says_so_and_takes_no_number() {
        let arrange = |recorder: Recorder, how| recorder.edited(Change::Arrange { how });
        let muted = true;
        let song = [
            Arrange::Again { section: 0 },
            Arrange::Here { place: 1 },
            Arrange::Copy,
            Arrange::Open { section: 1 },
        ];
        let recorder = song
            .into_iter()
            .fold(recorded(&[3]).finished(None), arrange);
        let shown = ShownSong::from(&recorder);
        let titles: Vec<_> = shown.sections.iter().map(|it| it.title.as_str()).collect();
        assert_eq!(titles, ["New part", "New part, only here", "New part"]);
        let of: Vec<_> = shown.sections.iter().map(|it| it.of).collect();
        assert_eq!(of, [None, Some(0), None]);
        assert!(!shown.layers[0].different && !shown.beat_different);
        let changed = [Some(0), None]
            .into_iter()
            .fold(recorder, |recorder, layer| {
                recorder.edited(Change::Mute { layer, muted })
            });
        let shown = ShownSong::from(&changed);
        assert!(shown.layers[0].different && shown.beat_different);
    }

    #[test]
    fn an_empty_song_has_no_layers_and_nothing_to_undo() -> Result<(), serde_json::Error> {
        let song = to_value(ShownSong::from(&Recorder::default()))?;
        assert_eq!(song["layers"], json!([]));
        assert_eq!(song["canUndo"], json!(false));
        assert_eq!(song["steps"].as_array().map(Vec::len), Some(PARTS));
        Ok(())
    }
}
