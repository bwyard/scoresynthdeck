//! The speakers and microphones there are, and which of them somebody chose.

use crate::beat::ChosenBeat;
use cpal::traits::{DeviceTrait, HostTrait};
use cpal::{Device, DeviceId, Host};
use deck_controls::{Assigned, USUAL_BEND};
use deck_files::disk::Place;
use deck_files::free_file;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::io;
use std::str::FromStr;
use ts_rs::TS;

const FILE: &str = "settings.json";
const NEW_FILE: &str = "settings.new";
/// Far more than a few hundred jobs need.
const MOST: u64 = 1 << 20;
/// How loud it is when nobody knows how loud it was. Full can hurt.
const SOFT: f32 = 0.2;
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
    /// Whether nothing can be taken away or replaced. That stays so after a restart.
    pub is_locked: bool,
    /// Whether the deck leads other devices or follows one.
    pub beat: ChosenBeat,
    /// How many half steps a keyboard bends the pitch.
    pub bend: u8,
}

impl Default for Chosen {
    fn default() -> Self {
        Self {
            speaker: None,
            microphone: None,
            volume: 1.0,
            jobs: Vec::new(),
            is_locked: false,
            beat: ChosenBeat::default(),
            bend: USUAL_BEND,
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

/// What was chosen the last time. Without the file nothing was. With one that can't be read it begins softly,
/// and this says why.
pub fn read_or_soft<'a>(place: impl Into<Place<'a>>) -> (Chosen, Option<String>) {
    let text = match place.into().read_up_to(FILE, MOST) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return (Chosen::default(), None);
        }
        text => text.map_err(|error| error.to_string()),
    };
    // An empty list would also do for serde, with everything as usual and at full volume.
    let named = text.and_then(|text| {
        serde_json::from_slice(&text).map_err(|_| "the file is damaged".to_owned())
    });
    match named {
        Ok(named) => what_is_known(named),
        Err(problem) => {
            let told = format!("The settings are gone, so it begins softly: {problem}");
            (softly(Chosen::default()), Some(told))
        }
    }
}

/// Everything in the file that can be read. What can't, for example from a newer version, costs nothing else.
fn what_is_known(named: Map<String, Value>) -> (Chosen, Option<String>) {
    let all = named.clone();
    let known: Map<_, _> = named
        .into_iter()
        .filter_map(|(name, value)| Some((name.clone(), known_of(&name, value)?)))
        .collect();
    let is_lost = |name| all.contains_key(name) && !known.contains_key(name);
    let (is_whole, is_loud) = (known == all, !is_lost("volume"));
    let chosen: Chosen =
        serde_json::from_value(known.into()).unwrap_or_else(|_| softly(Chosen::default()));
    let chosen = if is_loud && (0.0..=1.0).contains(&chosen.volume) {
        chosen
    } else {
        softly(chosen)
    };
    let told = "Some settings could not be read. Look at Settings before you play";
    (chosen, (!is_whole).then(|| told.to_owned()))
}

/// As much of one setting as can be read. Of a list that is every entry that can be.
fn known_of(name: &str, value: Value) -> Option<Value> {
    let is_known = |value: &Value| {
        let alone = Map::from_iter([(name.to_owned(), value.clone())]);
        serde_json::from_value::<Chosen>(alone.into()).is_ok()
    };
    if is_known(&value) {
        return Some(value);
    }
    let Value::Array(entries) = value else {
        return None;
    };
    let is_good = |entry: &Value| is_known(&Value::Array(vec![entry.clone()]));
    let good: Value = entries.into_iter().filter(is_good).collect();
    is_known(&good).then_some(good)
}

fn softly(chosen: Chosen) -> Chosen {
    Chosen {
        volume: SOFT,
        ..chosen
    }
}

#[cfg(test)]
pub fn read<'a>(place: impl Into<Place<'a>>) -> Chosen {
    read_or_soft(place).0
}

/// Keeps settings that could not be read, or not all of them, beside the next ones.
pub fn set_aside(place: Place) -> Result<(), Box<dyn std::error::Error>> {
    if place.has(FILE)? {
        place.copy(FILE, &free_file(place, "settings-damaged")?)?;
    }
    Ok(())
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
    use crate::beat::BeatWay;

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
            is_locked: true,
            beat: ChosenBeat {
                way: BeatWay::Leads,
                output: Some("Drums".into()),
            },
            bend: 7,
        };
        write(place.path(), &chosen).unwrap();
        assert_eq!(read(place.path()), chosen);
    }

    /// Nobody knows how loud it was, and full can hurt.
    #[test]
    fn settings_that_can_not_be_read_begin_softly_and_say_so() {
        let place = tempfile::tempdir().unwrap();
        let file = place.path().join(FILE);
        assert_eq!(read_or_soft(place.path()), (Chosen::default(), None));
        let large = format!("{{\"speaker\":\"{}\"}}", "a".repeat(2 << 20));
        for text in ["{ half", "", "[]", r#"{"volume":null}"#, &large] {
            std::fs::write(&file, text).unwrap();
            let (chosen, problem) = read_or_soft(place.path());
            assert!(chosen.volume > 0.0 && chosen.volume <= 0.25, "{chosen:?}");
            assert_eq!(chosen.speaker, None);
            assert!(problem.is_some());
        }
    }

    #[test]
    fn one_setting_that_nobody_knows_costs_no_other_one() {
        let place = tempfile::tempdir().unwrap();
        let job = |kind: &str| {
            format!(
                r#"{{"handle":{{"device":"Keys","kind":"{kind}","channel":0,"number":21}},"job":"volume"}}"#
            )
        };
        let text = |volume: &str, kind: &str, way: &str| {
            let jobs = [job("control"), job(kind), job("note")].join(",");
            format!(
                r#"{{"speaker":"a","volume":{volume},"jobs":[{jobs}],"beat":{{"way":"{way}"}}}}"#
            )
        };
        let read = |text: String| {
            std::fs::write(place.path().join(FILE), text).unwrap();
            read_or_soft(place.path())
        };
        let (whole, problem) = read(text("0.5", "note", "leads"));
        assert_eq!((whole.jobs.len(), whole.beat.way), (3, BeatWay::Leads));
        assert_eq!(problem, None);

        let (chosen, problem) = read(text("0.5", "wheel", "leads"));
        assert!(problem.is_some());
        let jobs = vec![whole.jobs[0].clone(), whole.jobs[2].clone()];
        assert_eq!(
            chosen,
            Chosen {
                jobs,
                ..whole.clone()
            }
        );

        let (chosen, problem) = read(text("0.5", "note", "dances"));
        assert!(problem.is_some());
        let beat = ChosenBeat::default();
        assert_eq!(
            chosen,
            Chosen {
                beat,
                ..whole.clone()
            }
        );

        let (chosen, problem) = read(text("\"loud\"", "note", "leads"));
        assert!(problem.is_some());
        assert_eq!(chosen, softly(whole));
    }

    #[test]
    fn settings_from_before_the_volume_have_it_at_full() {
        let place = tempfile::tempdir().unwrap();
        for (text, volume) in [
            (r#"{"speaker":"a","microphone":null}"#, 1.0),
            (r#"{"speaker":"a","microphone":null,"volume":7.0}"#, SOFT),
            (r#"{"speaker":"a","microphone":null,"volume":-1.0}"#, SOFT),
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
