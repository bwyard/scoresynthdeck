use super::{FORMAT, Sound, needed};
use deck_core::{BAR, BEAT, Song, sound_at};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    Song,
    #[default]
    #[serde(other)]
    Unknown,
}

/// These lines may never change their meaning. An older app shows them of a file that it can't open.
#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize)]
pub struct Summary {
    pub format: u32,
    pub kind: Kind,
    pub name: String,
    pub tempo: f32,
    pub bars: u32,
    pub seconds: f32,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct PartName {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub bars: u8,
}

/// A part, counted from 0, and how often it is played before the next one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Turn {
    pub part: usize,
    pub times: u8,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct Listed {
    #[serde(flatten)]
    pub sound: Sound,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seconds: Option<f32>,
    /// One that is missing has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bytes: Option<u64>,
}

/// What a list shows of a file. When the song says something else, the song is right.
#[must_use = "it says which sounds are missing"]
#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize)]
pub struct FrontPage {
    #[serde(flatten)]
    pub summary: Summary,
    pub parts: Vec<PartName>,
    /// Empty while the song is only one loop.
    pub order: Vec<Turn>,
    pub synths: Vec<String>,
    pub sounds: Vec<Listed>,
    pub missing: Vec<Listed>,
}

fn seconds_of(sound: Sound, song: &Song) -> Option<f32> {
    let seconds = match sound {
        Sound::Recording(id) => {
            let take = song.takes().find(|take| take.id == id)?;
            take.sound.len() as f32 / take.sample_rate.max(1) as f32
        }
        Sound::Sample(id) => {
            let sample = song.samples.iter().find(|sample| sample.id == id)?;
            sample.wave.seconds()
        }
    };
    (seconds > 0.0).then_some(seconds)
}

impl FrontPage {
    /// `inside` has the sounds that are in the file, and how large they are.
    pub(super) fn of(name: &str, song: &Song, inside: &BTreeMap<Sound, u64>) -> Self {
        let minutes = song.minutes(1);
        let beats_in_a_bar = BAR as f64 / BEAT as f64;
        let listed = needed(song).into_iter().map(|sound| Listed {
            sound,
            name: sound.name_in(song),
            seconds: seconds_of(sound, song),
            bytes: inside.get(&sound).copied(),
        });
        let (sounds, missing) = listed.partition(|it| it.bytes.is_some());
        let parts = song.sections().map(|(name, bars)| PartName {
            name: name.map(|name| name.to_string()),
            bars,
        });
        let order = song.order.iter().map(|place| Turn {
            part: place.section,
            times: place.times,
        });
        let synths = song.synths_used().into_iter().filter_map(sound_at);
        Self {
            summary: Summary {
                format: FORMAT,
                kind: Kind::Song,
                name: name.to_owned(),
                tempo: song.tempo,
                bars: (minutes * f64::from(song.tempo) / beats_in_a_bar).round() as u32,
                seconds: (minutes * 60.0) as f32,
            },
            parts: parts.collect(),
            order: order.collect(),
            synths: synths.map(|synth| synth.name.to_owned()).collect(),
            sounds,
            missing,
        }
    }

    /// Of a file from a newer app there is only the summary.
    pub(super) fn read(text: &[u8]) -> Option<Self> {
        let summary: Summary = serde_json::from_slice(text).ok()?;
        if summary.format > FORMAT {
            return Some(Self {
                summary,
                ..Self::default()
            });
        }
        serde_json::from_slice(text).ok()
    }

    pub fn is_too_new(&self) -> bool {
        self.summary.format > FORMAT
    }
}
