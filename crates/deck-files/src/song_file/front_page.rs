use super::{FORMAT, Sound};
use crate::recordings::by_number;
use deck_core::{BAR, BEAT, Sample, Song, sound_at};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const LONGEST_NAME: usize = 100;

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
    #[serde(rename = "fileFormat")]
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
    /// It was so in the file from before, and is kept as it is.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_damaged: bool,
}

/// What is known of a sound that is in the file.
#[derive(Clone, Copy)]
pub(super) struct Inside {
    pub bytes: u64,
    pub is_damaged: bool,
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

/// Names can be of a stranger. Some letters move a line, or turn around what is behind them.
pub(super) fn readable(name: &str) -> String {
    let turns = |letter: char| matches!(letter, '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
    let letters = name.chars().filter(|it| !it.is_control() && !turns(*it));
    letters.take(LONGEST_NAME).collect()
}

pub(super) fn sample_names(song: &Song) -> BTreeMap<u64, String> {
    let samples = song.samples.iter();
    samples.map(|it| (it.id, readable(&it.name))).collect()
}

impl FrontPage {
    /// `inside` has every sound that the song needs, with nothing for those that are not in the file.
    pub(super) fn of(name: &str, song: &Song, inside: &BTreeMap<Sound, Option<Inside>>) -> Self {
        let minutes = song.minutes(1);
        let beats_in_a_bar = BAR as f64 / BEAT as f64;
        let takes = by_number(song.takes());
        let samples: BTreeMap<u64, &Sample> = song.samples.iter().map(|it| (it.id, it)).collect();
        let listed = inside.iter().map(|(sound, inside)| {
            let (name, seconds) = match sound {
                Sound::Recording(id) => {
                    let seconds = |hertz, frames| frames as f32 / hertz as f32;
                    let take = takes.get(id);
                    (None, take.map(|it| seconds(it.sample_rate, it.sound.len())))
                }
                Sound::Sample(id) => {
                    let sample = samples.get(id);
                    let name = sample.map(|it| readable(&it.name));
                    (name, sample.map(|it| it.wave.seconds()))
                }
            };
            Listed {
                sound: *sound,
                name,
                seconds: seconds.filter(|seconds| *seconds > 0.0),
                bytes: inside.map(|it| it.bytes),
                is_damaged: inside.is_some_and(|it| it.is_damaged),
            }
        });
        let (sounds, missing) = listed.partition(|it| it.bytes.is_some());
        let parts = song.sections().map(|(name, bars)| PartName {
            name: name.map(|name| readable(&name.to_string())),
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
                name: readable(name),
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

    /// Of a file from a newer app there is only the summary. A page with something impossible on it is none.
    pub(super) fn read(text: &[u8]) -> Option<Self> {
        let mut summary: Summary = serde_json::from_slice(text).ok()?;
        summary.name = readable(&summary.name);
        let is_possible = (1.0..=1_000.0).contains(&summary.tempo)
            && (0.0..=1e6).contains(&summary.seconds)
            && summary.bars < 1_000_000;
        if !is_possible {
            return None;
        }
        if summary.format > FORMAT {
            return Some(Self {
                summary,
                ..Self::default()
            });
        }
        let page: Self = serde_json::from_slice(text).ok()?;
        let named = |it: Listed| Listed {
            name: it.name.as_deref().map(readable),
            ..it
        };
        let parts = page.parts.into_iter().map(|part| PartName {
            name: part.name.as_deref().map(readable),
            ..part
        });
        let page = Self {
            summary,
            parts: parts.collect(),
            order: page.order,
            synths: page.synths.iter().map(|name| readable(name)).collect(),
            sounds: page.sounds.into_iter().map(named).collect(),
            missing: page.missing.into_iter().map(named).collect(),
        };
        let is_there = |turn: &Turn| turn.part < page.parts.len();
        page.order.iter().all(is_there).then_some(page)
    }

    pub fn is_too_new(&self) -> bool {
        self.summary.format > FORMAT
    }
}
