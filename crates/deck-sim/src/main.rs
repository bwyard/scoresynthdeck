#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
// Tauri hands the app to every command by value.
#![allow(clippy::needless_pass_by_value)]

mod audio;
mod files;
mod midi;
mod recorder;

use audio::Wires;
use deck_core::{Change, Event, Heard, Order, Part, SOUNDS, Song};
use deck_panel::{Button, Control};
use recorder::Recorder;
use serde::Serialize;
use std::error::Error;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{park, sleep, spawn};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, State};

const LISTEN_EVERY: Duration = Duration::from_millis(5);
/// Every how many of those the picture of the sound is sent.
const DRAW_EVERY: u32 = 6;

struct App {
    wires: Arc<Wires>,
    recorder: Arc<Mutex<Recorder>>,
    keyboards: Arc<Mutex<Vec<String>>>,
    /// Why there is no sound.
    problem: Option<String>,
}

#[derive(Serialize)]
struct Shown {
    name: &'static str,
    labels: [&'static str; 4],
    knobs: [f32; 4],
}

#[derive(Serialize)]
struct Everything {
    sounds: Vec<Shown>,
    parts: Vec<Part>,
    song: Arc<Shared>,
    problem: Option<String>,
    /// Whether this is the screen of the deck itself, which has real keys, pads and knobs.
    device: bool,
}

/// A song as the window sees it.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Shared {
    tempo: f32,
    bars: u8,
    steps: Vec<[Option<u8>; deck_core::STEPS]>,
    layers: Vec<ShownLayer>,
    can_undo: bool,
}

#[derive(Clone, Serialize)]
struct ShownLayer {
    muted: bool,
    /// The names of the sounds in it.
    sounds: Vec<&'static str>,
}

fn shared(recorder: &Recorder) -> Shared {
    let song = recorder.song();
    let layers = song.layers.iter().map(|layer| {
        let mut sounds: Vec<_> = layer
            .notes
            .iter()
            .filter_map(|note| SOUNDS.get(usize::from(note.voice.sound)))
            .map(|sound| sound.name)
            .collect();
        sounds.sort_unstable();
        sounds.dedup();
        ShownLayer {
            muted: layer.muted,
            sounds,
        }
    });
    Shared {
        tempo: song.tempo,
        bars: song.bars,
        steps: song.steps.clone(),
        layers: layers.collect(),
        can_undo: recorder.can_undo(),
    }
}

#[derive(Clone, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum Touched {
    Turn { knob: u8, by: i8 },
    Lowest { note: u8 },
    Press { button: &'static str },
}

impl From<Control> for Touched {
    fn from(control: Control) -> Self {
        match control {
            Control::Turn { knob, by } => Self::Turn { knob, by },
            Control::Lowest(note) => Self::Lowest { note },
            Control::Press(button) => Self::Press {
                button: match button {
                    Button::Play => "play",
                    Button::Record => "record",
                    Button::Click => "click",
                    Button::Undo => "undo",
                    Button::Sounds => "sounds",
                    Button::OctaveDown => "octaveDown",
                    Button::OctaveUp => "octaveUp",
                },
            },
        }
    }
}

fn is_device() -> bool {
    std::env::var_os("SYNTH_DECK_DEVICE").is_some()
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl App {
    fn order(&self, order: Order) {
        let _ = self.wires.orders.push(order);
    }
}

#[tauri::command]
fn everything(app: State<App>) -> Everything {
    let recorder = locked(&app.recorder);
    Everything {
        sounds: SOUNDS
            .iter()
            .map(|sound| Shown {
                name: sound.name,
                labels: sound.labels,
                knobs: sound.knobs,
            })
            .collect(),
        parts: recorder.parts.to_vec(),
        song: Arc::new(shared(&recorder)),
        problem: app.problem.clone(),
        device: is_device(),
    }
}

#[tauri::command]
fn keyboards(app: State<App>) -> Vec<String> {
    locked(&app.keyboards).clone()
}

#[tauri::command]
fn play(app: State<App>, event: Event) {
    app.order(Order::Play(event));
}

#[tauri::command]
fn edit(app: State<App>, change: Change) -> Shared {
    let mut recorder = locked(&app.recorder);
    app.order(Order::Song(recorder.edit(change)));
    shared(&recorder)
}

#[tauri::command]
fn undo(app: State<App>) -> Shared {
    let mut recorder = locked(&app.recorder);
    app.order(Order::Song(recorder.undo()));
    shared(&recorder)
}

#[tauri::command]
fn run(app: State<App>, count_in: bool) {
    app.order(Order::Run { count_in });
}

#[tauri::command]
fn stop(app: State<App>) {
    app.order(Order::Stop);
}

#[tauri::command]
fn click(app: State<App>, on: bool) {
    app.order(Order::Click(on));
}

#[tauri::command]
fn record(app: State<App>, on: bool) -> Shared {
    let mut recorder = locked(&app.recorder);
    if on {
        recorder.start();
    } else if let Some(song) = recorder.finish(app.wires.position()) {
        app.order(Order::Song(song));
    }
    shared(&recorder)
}

#[tauri::command]
async fn save(app: State<'_, App>) -> Result<String, String> {
    let song: Song = locked(&app.recorder).to_save();
    if song.is_empty() {
        return Err("there is nothing in the song yet".into());
    }
    files::save(song).map_err(|error| error.to_string())
}

#[tauri::command]
fn songs() -> Vec<String> {
    files::names()
}

#[tauri::command]
fn open(app: State<App>, name: String) -> Result<Everything, String> {
    let song = files::open(&name).map_err(|error| error.to_string())?;
    let opened = locked(&app.recorder).open(song);
    app.order(Order::Open(opened));
    Ok(everything(app))
}

/// Starts the sound on a thread that keeps it, because not every system lets it move.
fn start_sound(wires: &Arc<Wires>, song: Arc<Song>) -> Result<(), String> {
    let (tell, told) = channel();
    let wires = Arc::clone(wires);
    spawn(move || match audio::start(&wires, song) {
        Ok(stream) => {
            let _ = tell.send(Ok(()));
            let _kept = stream;
            loop {
                park();
            }
        }
        Err(error) => {
            let _ = tell.send(Err(error.to_string()));
        }
    });
    told.recv().unwrap_or_else(|error| Err(error.to_string()))
}

/// Passes on what the deck did to the recorder and the window.
fn follow(handle: AppHandle, wires: Arc<Wires>, recorder: Arc<Mutex<Recorder>>) {
    spawn(move || {
        let mut turn = 0_u32;
        loop {
            while let Some(what) = wires.heard.pop() {
                let _ = match what {
                    Heard::Live { at, event } => {
                        let mut recorder = locked(&recorder);
                        if let Some(song) = recorder.hear(at, event) {
                            let _ = wires.orders.push(Order::Song(song));
                            let _ = handle.emit("song", shared(&recorder));
                        }
                        handle.emit("live", event)
                    }
                    Heard::Loop { part, note } => handle.emit("loop", (part, note)),
                    Heard::Step { step } => handle.emit("step", step),
                };
            }
            while let Some(control) = wires.controls.pop() {
                let _ = handle.emit("control", Touched::from(control));
            }
            if turn.is_multiple_of(DRAW_EVERY) {
                let drawing: Vec<f32> = std::iter::from_fn(|| wires.drawing.pop()).collect();
                let _ = handle.emit("drawing", drawing);
            }
            turn = turn.wrapping_add(1);
            sleep(LISTEN_EVERY);
        }
    });
}

/// The window can stay empty on Linux with an Nvidia card unless this is set before the start.
#[cfg(target_os = "linux")]
fn start_again_for_nvidia() {
    use std::os::unix::process::CommandExt;
    const SETTING: &str = "WEBKIT_DISABLE_DMABUF_RENDERER";
    if std::env::var_os(SETTING).is_none()
        && let Ok(this) = std::env::current_exe()
    {
        let error = std::process::Command::new(this).env(SETTING, "1").exec();
        eprintln!("could not start again: {error}");
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    #[cfg(target_os = "linux")]
    start_again_for_nvidia();

    let wires = Arc::new(Wires::new());
    let recorder = Recorder::new();
    let problem = start_sound(&wires, recorder.song()).err();
    let recorder = Arc::new(Mutex::new(recorder));
    let keyboards_found = Arc::new(Mutex::new(Vec::new()));
    midi::listen(Arc::clone(&wires), Arc::clone(&keyboards_found));
    let app = App {
        wires: Arc::clone(&wires),
        recorder: Arc::clone(&recorder),
        keyboards: keyboards_found,
        problem,
    };
    tauri::Builder::default()
        .manage(app)
        .invoke_handler(tauri::generate_handler![
            everything, keyboards, play, edit, undo, run, stop, click, record, save, songs, open
        ])
        .setup(move |app| {
            if is_device()
                && let Some(window) = app.get_webview_window("main")
            {
                window.set_fullscreen(true)?;
            }
            follow(app.handle().clone(), wires, recorder);
            Ok(())
        })
        .run(tauri::generate_context!())?;
    Ok(())
}
