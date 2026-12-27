//! The speakers and microphones there are, and which of them somebody chose.

use crate::disk::Place;
use crate::jobs::Assigned;
use cpal::traits::{DeviceTrait, HostTrait};
use cpal::{Device, DeviceId, ErrorKind, Host};
use serde::{Deserialize, Serialize};
use std::str::FromStr;
use ts_rs::TS;

const FILE: &str = "settings.json";
const NEW_FILE: &str = "settings.new";
/// Linux has a dozen names for every sound card. These work for everybody.
const USEFUL_ON_LINUX: [&str; 4] = ["default", "pipewire", "pulse", "plughw"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Speaker,
    Microphone,
}

/// What somebody chose for this computer or deck. It is the same with every song.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct Chosen {
    /// The id of the speaker. Without one it is whatever the computer uses itself.
    pub speaker: Option<String>,
    pub microphone: Option<String>,
    /// How loud everything is, from 0 to 1.
    pub volume: f32,
    /// What the knobs and pedals of MIDI devices do.
    pub jobs: Vec<Assigned>,
}

impl Default for Chosen {
    fn default() -> Self {
        Self {
            speaker: None,
            microphone: None,
            volume: 1.0,
            jobs: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export, rename = "Device")]
pub struct ShownDevice {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct Gear {
    pub speakers: Vec<ShownDevice>,
    pub microphones: Vec<ShownDevice>,
    pub speaker: Option<String>,
    pub microphone: Option<String>,
    /// Why there is no sound.
    pub problem: Option<String>,
}

/// What was chosen the last time. Without the file, or with a damaged one, nothing was.
pub fn read<'a>(place: impl Into<Place<'a>>) -> Chosen {
    let chosen: Chosen = place
        .into()
        .read(FILE)
        .ok()
        .and_then(|text| serde_json::from_slice(&text).ok())
        .unwrap_or_default();
    Chosen {
        volume: chosen.volume.clamp(0.0, 1.0),
        ..chosen
    }
}

/// The old ones stay whole until the new ones are. Without them the volume would be at full the next time.
pub fn write<'a>(
    place: impl Into<Place<'a>>,
    chosen: &Chosen,
) -> Result<(), Box<dyn std::error::Error>> {
    let place = place.into();
    place.make()?;
    let text = serde_json::to_string(chosen)?;
    place.write(FILE, NEW_FILE, |file| Ok(file.write_all(text.as_bytes())?))
}

/// Whether a speaker or microphone stopped for good. After a hiccup it goes on.
pub fn is_the_end(kind: ErrorKind) -> bool {
    !matches!(
        kind,
        ErrorKind::Xrun | ErrorKind::DeviceChanged | ErrorKind::RealtimeDenied
    )
}

fn default_of(host: &Host, kind: Kind) -> Result<Device, String> {
    match kind {
        Kind::Speaker => host
            .default_output_device()
            .ok_or("no speakers or headphones found"),
        Kind::Microphone => host.default_input_device().ok_or("no microphone found"),
    }
    .map_err(String::from)
}

/// The device with this id, or the one the computer uses itself.
pub fn find(kind: Kind, id: Option<&str>) -> Result<Device, String> {
    let host = cpal::default_host();
    let Some(id) = id else {
        return default_of(&host, kind);
    };
    DeviceId::from_str(id)
        .ok()
        .and_then(|id| host.device_by_id(&id))
        .ok_or_else(|| "it is not plugged in".into())
}

/// Whether a device belongs in the list, by its id such as `alsa:plughw:CARD=0,DEV=0`.
fn is_useful(id: &str) -> bool {
    let Some(name) = id.strip_prefix("alsa:") else {
        return true;
    };
    let kind = name.split(':').next().unwrap_or(name);
    USEFUL_ON_LINUX.contains(&kind)
}

/// The devices worth showing, each once. Two that have the same name get a number.
fn listed(all: impl IntoIterator<Item = ShownDevice>) -> Vec<ShownDevice> {
    let mut listed: Vec<ShownDevice> = Vec::new();
    for device in all {
        if !is_useful(&device.id) || listed.iter().any(|one| one.id == device.id) {
            continue;
        }
        let is_taken = |name: &str| listed.iter().any(|one| one.name == name);
        let mut name = device.name.clone();
        let mut number = 1;
        while is_taken(&name) {
            number += 1;
            name = format!("{} {number}", device.name);
        }
        listed.push(ShownDevice {
            name,
            id: device.id,
        });
    }
    listed
}

fn shown(device: &Device) -> Option<ShownDevice> {
    Some(ShownDevice {
        id: device.id().ok()?.to_string(),
        name: device.description().ok()?.name().to_owned(),
    })
}

pub fn all(kind: Kind) -> Vec<ShownDevice> {
    let host = cpal::default_host();
    let found: Vec<Device> = match kind {
        Kind::Speaker => host.output_devices().map(Iterator::collect),
        Kind::Microphone => host.input_devices().map(Iterator::collect),
    }
    .unwrap_or_default();
    listed(found.iter().filter_map(shown))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn device(id: &str, name: &str) -> ShownDevice {
        ShownDevice {
            id: id.into(),
            name: name.into(),
        }
    }

    #[test]
    fn what_was_chosen_is_there_the_next_time() {
        let place = tempfile::tempdir().unwrap();
        assert_eq!(read(place.path()), Chosen::default());
        let chosen = Chosen {
            speaker: Some("wasapi:headphones".into()),
            microphone: None,
            volume: 0.4,
            jobs: Vec::new(),
        };
        write(place.path(), &chosen).unwrap();
        assert_eq!(read(place.path()), chosen);
        std::fs::write(place.path().join(FILE), "{ half").unwrap();
        assert_eq!(read(place.path()), Chosen::default());
    }

    #[test]
    fn settings_from_before_the_volume_have_it_at_full() {
        let place = tempfile::tempdir().unwrap();
        for (text, volume) in [
            (r#"{"speaker":"a","microphone":null}"#, 1.0),
            (r#"{"speaker":"a","microphone":null,"volume":7.0}"#, 1.0),
            (r#"{"speaker":"a","microphone":null,"volume":0.0}"#, 0.0),
        ] {
            std::fs::write(place.path().join(FILE), text).unwrap();
            let wanted = Chosen {
                speaker: Some("a".into()),
                volume,
                ..Chosen::default()
            };
            assert_eq!(read(place.path()), wanted);
        }
    }

    #[test]
    fn linux_shows_every_sound_card_once() {
        let all = [
            device("alsa:default", "Default"),
            device("alsa:hw:CARD=0,DEV=0", "USB"),
            device("alsa:plughw:CARD=0,DEV=0", "USB"),
            device("alsa:surround51:CARD=0", "USB"),
            device("alsa:default", "Default"),
        ];
        let ids: Vec<String> = listed(all).into_iter().map(|one| one.id).collect();
        assert_eq!(ids, ["alsa:default", "alsa:plughw:CARD=0,DEV=0"]);
    }

    #[test]
    fn two_of_the_same_kind_can_be_told_apart() {
        let all = [
            device("wasapi:a", "Headset"),
            device("wasapi:b", "Headset"),
            device("wasapi:c", "Headset"),
        ];
        let names: Vec<String> = listed(all).into_iter().map(|one| one.name).collect();
        assert_eq!(names, ["Headset", "Headset 2", "Headset 3"]);
    }
}
