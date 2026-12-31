//! What the window can ask, sent the way a window sends it, to the real commands with the real deck behind them.
//! The answers are kept in a file, and the pretend deck of the window tests has to give the same ones. So it
//! can't become different from the real one without a test that fails.
//!
//! When the deck has to answer differently from now on: `CONTRACT_ANSWERS=write cargo test --release -p deck-sim
//! contract`, and look at what changed. Without that the file stays as it is.

use crate::app::{App, Window, locked};
use crate::commands;
use crate::shown::{groups, sounds, switches};
use deck_core::Alone;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{
    INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder, mock_context, noop_assets,
};
use tauri::webview::InvokeRequest;
use tauri::{WebviewWindow, WebviewWindowBuilder};

/// A command with its details.
type Asked = (String, Value);

#[derive(Deserialize)]
struct Case {
    name: String,
    does: Vec<Asked>,
}

#[derive(Deserialize)]
struct Cases {
    /// The pretend deck answers these the same.
    same: Vec<Case>,
    /// These need a sound card, a microphone or a disk, so only that they are understood is tested.
    understood: Vec<Asked>,
}

#[derive(Serialize)]
struct Answered {
    answer: Value,
    #[serde(skip_serializing_if = "Value::is_null")]
    problem: Value,
    told: Vec<(String, Value)>,
}

/// The name that every saved song has in the files, whenever it was made.
const SAVED: &str = "song-1766000000";
/// The pretend deck has a few sounds and jobs of its own.
const OWN: [&str; 9] = [
    "sounds", "sound", "knobs", "groups", "switches", "rack", "parts", "jobs", "device",
];
/// What the song does by itself while it plays.
const BY_ITSELF: [&str; 4] = ["step", "loop", "place", "end"];

fn file(name: &str) -> PathBuf {
    let ui = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../ui/src/test");
    ui.join(name)
}

fn cases() -> Cases {
    let text = std::fs::read_to_string(file("contract-cases.json")).unwrap();
    serde_json::from_str(&text).unwrap()
}

/// Only the steps with a note in them, because there are 272.
fn steps_in(steps: &Value) -> Value {
    let rows = steps.as_array().into_iter().flatten().enumerate();
    rows.flat_map(|(part, notes)| {
        let notes = notes.as_array().into_iter().flatten().enumerate();
        notes
            .filter(|(_, note)| !note.is_null())
            .map(move |(step, note)| format!("part {part} step {step}: {note}"))
    })
    .collect()
}

/// The window counts with more digits than the deck.
fn rounded(number: f64) -> f64 {
    (number * 1e5).round() / 1e5
}

/// Leaves out what is not compared, and writes the rest as the window test does.
fn told_the_same(value: Value) -> Value {
    match value {
        Value::Number(number) if number.is_f64() => {
            json!(rounded(number.as_f64().unwrap_or_default()))
        }
        Value::String(text) if text.starts_with("song-") => json!(SAVED),
        Value::Array(all) => all.into_iter().map(told_the_same).collect(),
        Value::Object(all) => all
            .into_iter()
            .filter(|(name, _)| !OWN.contains(&name.as_str()))
            .map(|(name, value)| match name.as_str() {
                "steps" => (name, steps_in(&value)),
                // The pretend deck has sounds of its own, but one has to be there when it is here.
                "voice" => (name, json!(true)),
                _ => (name, told_the_same(value)),
            })
            .collect::<Map<_, _>>()
            .into(),
        other => other,
    }
}

#[derive(Clone, Default)]
struct Notebook(Arc<Mutex<Vec<(String, Value)>>>);

impl Window for Notebook {
    fn tell(&self, what: &str, details: impl Serialize + Clone) {
        // As text first, because that is how it goes to the window.
        let text = serde_json::to_string(&details).unwrap();
        let details = serde_json::from_str(&text).unwrap();
        locked(&self.0).push((what.to_owned(), details));
    }
}

pub fn ask(
    window: &WebviewWindow<MockRuntime>,
    command: &str,
    details: &Value,
) -> Result<Value, Value> {
    let from = if cfg!(windows) {
        "http://tauri.localhost"
    } else {
        "tauri://localhost"
    };
    let request = InvokeRequest {
        cmd: command.to_owned(),
        callback: CallbackFn(0),
        error: CallbackFn(1),
        url: from.parse().unwrap(),
        body: InvokeBody::Json(details.clone()),
        headers: tauri::http::HeaderMap::default(),
        invoke_key: INVOKE_KEY.to_owned(),
    };
    get_ipc_response(window, request).map(|answer| answer.deserialize().unwrap())
}

/// The window of an app with an empty folder.
pub fn window(app: &App) -> (tauri::App<MockRuntime>, WebviewWindow<MockRuntime>) {
    let built = commands::given_to(mock_builder(), app.clone());
    let built = built.build(mock_context(noop_assets())).unwrap();
    let window = WebviewWindowBuilder::new(&built, "main", tauri::WebviewUrl::default());
    let window = window.build().unwrap();
    (built, window)
}

fn answers(case: &Case) -> Vec<Answered> {
    let place = tempfile::tempdir().unwrap();
    let app = App::quiet_in(place.path());
    let (_built, window) = window(&app);
    let mut speakers = app.speakers((48_000, 2), Alone::default());
    let last_saved = || {
        deck_files::names(place.path(), deck_files::Saved::Song)
            .into_iter()
            .next_back()
    };
    let answer = |(command, details): &Asked| {
        let details = match details.get("name").and_then(Value::as_str) {
            Some(SAVED) => json!({ "name": last_saved().unwrap_or_default() }),
            _ => details.clone(),
        };
        let answer = ask(&window, command, &details);
        for _ in 0..2 {
            let now = (Instant::now(), Duration::ZERO);
            speakers.fill(&mut [0.0_f32; 960], &app.wires, now);
        }
        let notebook = Notebook::default();
        app.pass_on(&notebook);
        let told = locked(&notebook.0).drain(..).collect::<Vec<_>>();
        let (answer, problem) = match answer {
            Ok(answer) => (answer, Value::Null),
            Err(problem) => (Value::Null, problem),
        };
        Answered {
            answer: told_the_same(answer),
            problem,
            told: told
                .into_iter()
                .filter(|(what, _)| !BY_ITSELF.contains(&what.as_str()))
                .map(|(what, how)| (what, told_the_same(how)))
                .collect(),
        }
    };
    case.does.iter().map(answer).collect()
}

/// What is in a file, after it was written again if somebody asked for that.
fn kept(name: &str, now: &str) -> String {
    if std::env::var_os("CONTRACT_ANSWERS").is_some_and(|how| how == "write") {
        std::fs::write(file(name), now).unwrap();
    }
    std::fs::read_to_string(file(name)).unwrap()
}

/// The window tests go through all the real sounds. A new one can come without a change to the file.
#[test]
fn the_sounds_that_the_window_tests_have_are_real() {
    // One sound in a line, so that a change can be read.
    let lines = |all: &Value| {
        let all = all.as_array().unwrap().iter();
        all.map(Value::to_string).collect::<Vec<_>>().join(",@")
    };
    let group = |group: &Value| {
        let name = &group["name"];
        format!(
            r#"{{"name":{name},"presets":[@{}@]}}"#,
            lines(&group["presets"])
        )
    };
    let groups = json!(groups());
    let groups: Vec<_> = groups.as_array().unwrap().iter().map(group).collect();
    let text = [
        format!(r#"{{"switches":[@{}@],"#, lines(&json!(switches()))),
        format!(r#""sounds":[@{}@],"#, lines(&json!(sounds()))),
        format!(r#""groups":[@{}@]}}@"#, groups.join(",@")),
    ];
    let text = text.join("@").replace('@', "\n");
    let kept = kept("real-sounds.json", &text);
    let plain = |line: &str| line.trim_end_matches(',').to_owned();
    let now: BTreeSet<_> = text.lines().map(plain).collect();
    let gone: Vec<_> = kept
        .lines()
        .filter(|line| !now.contains(&plain(line)))
        .collect();
    assert!(gone.is_empty(), "{gone:#?}");
}

#[test]
fn the_real_deck_gives_the_answers_that_the_pretend_one_is_held_to() {
    // One answer in a line, so that a change can be read.
    let of = |case: &Case| {
        let answers = answers(case).into_iter();
        let lines: Vec<_> = answers.map(|one| json!(one).to_string()).collect();
        format!("{}: [\n{}\n]", json!(case.name), lines.join(",\n"))
    };
    let all: Vec<_> = cases().same.iter().map(of).collect();
    let text = format!("{{\n{}\n}}\n", all.join(",\n"));
    let kept = kept("contract-answers.json", &text);
    let kept: Vec<_> = kept.lines().collect();
    let now: Vec<_> = text.lines().collect();
    let first = (0..kept.len().max(now.len())).find(|at| kept.get(*at) != now.get(*at));
    assert!(
        first.is_none(),
        "the deck answers differently in line {}\n kept: {:?}\n  now: {:?}",
        first.unwrap_or_default() + 1,
        first.and_then(|at| kept.get(at)),
        first.and_then(|at| now.get(at)),
    );
}

#[test]
fn saving_keeps_the_song_and_only_exporting_makes_a_sound_file() {
    let place = tempfile::tempdir().unwrap();
    let app = App::quiet_in(place.path());
    let (_built, window) = window(&app);
    let ask = |command: &str, details: Value| ask(&window, command, &details).unwrap();
    let step = json!({ "change": { "kind": "step", "part": 1, "step": 0, "note": 33 } });
    let songs = || deck_files::names(place.path(), deck_files::Saved::Song);
    let has_sound = |name: &Value| {
        let file = format!("{}.wav", name.as_str().unwrap());
        place.path().join(file).exists()
    };

    ask("edit", step.clone());
    let saved = ask("save", json!({}));
    assert_eq!(saved["missing"], Value::Null);
    let saved = saved["name"].clone();
    assert_eq!(json!(songs()), json!([saved]));
    assert!(!has_sound(&saved));
    assert_eq!(ask("export_sound", json!({})), saved);
    assert!(has_sound(&saved));

    ask("begin", json!({}));
    ask("edit", step);
    let exported = ask("export_sound", json!({}));
    assert!(has_sound(&exported));
    assert_eq!(songs().len(), 2);
    assert!(songs().contains(&exported.as_str().unwrap().to_owned()));
}

#[test]
fn everything_else_that_the_window_sends_is_understood() {
    let place = tempfile::tempdir().unwrap();
    let app = App::quiet_in(place.path());
    let (_built, window) = window(&app);
    for (command, details) in cases().understood {
        let answer = ask(&window, &command, &details);
        let problem = answer.err().map(|problem| problem.to_string());
        let is_understood = problem
            .as_ref()
            .is_none_or(|text| !text.contains("invalid args") && !text.contains("not found"));
        assert!(is_understood, "{command}: {problem:?}");
    }
    let nonsense = ask(&window, "volume", &json!({ "loud": 1 }));
    assert!(nonsense.unwrap_err().to_string().contains("invalid args"));
    let unknown = ask(&window, "no_such_command", &json!({}));
    assert!(unknown.unwrap_err().to_string().contains("not found"));
}
