#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
// Tauri hands the app to every command by value.
#![allow(clippy::needless_pass_by_value)]

mod audio;
mod midi;
mod recorder;

use audio::Wires;
use deck_core::{Event, Heard, Order, Part, SOUNDS, Take, render};
use recorder::Recorder;
use serde::Serialize;
use std::error::Error;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{park, sleep, spawn};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, State};

const LISTEN_EVERY: Duration = Duration::from_millis(5);
/// Every how many of those the picture of the sound is sent.
const DRAW_EVERY: u32 = 6;

struct App {
    wires: Arc<Wires>,
    recorder: Arc<Mutex<Recorder>>,
    keyboards: Arc<Mutex<Vec<String>>>,
    /// The sample rate, or why there is no sound.
    sound: Result<u32, String>,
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
    problem: Option<String>,
}

#[derive(Serialize)]
struct Status {
    keyboards: Vec<String>,
    /// Milliseconds of sound the sound card asks for at once.
    buffer: f32,
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[tauri::command]
fn everything(app: State<App>) -> Everything {
    Everything {
        sounds: SOUNDS
            .iter()
            .map(|sound| Shown {
                name: sound.name,
                labels: sound.labels,
                knobs: sound.knobs,
            })
            .collect(),
        parts: locked(&app.recorder).parts.to_vec(),
        problem: app.sound.as_ref().err().cloned(),
    }
}

#[tauri::command]
fn status(app: State<App>) -> Status {
    let rate = app.sound.as_ref().map_or(48_000, |rate| *rate);
    Status {
        keyboards: locked(&app.keyboards).clone(),
        buffer: app.wires.asked.load(Ordering::Relaxed) as f32 * 1_000.0 / rate as f32,
    }
}

#[tauri::command]
fn play(app: State<App>, event: Event) {
    let _ = app.wires.orders.push(Order::Play(event));
}

/// Starts or ends a recording, and says whether there is one to play.
#[tauri::command]
fn record(app: State<App>, on: bool) -> bool {
    let mut recorder = locked(&app.recorder);
    if on {
        recorder.arm();
    } else if let Ok(rate) = app.sound {
        recorder.finish(app.wires.now.load(Ordering::Relaxed), rate);
    }
    recorder.last().is_some()
}

/// Plays or stops the last recording, and says whether it plays.
#[tauri::command]
fn tape(app: State<App>, on: bool) -> bool {
    let order = if on {
        locked(&app.recorder).last().map(Order::Start)
    } else {
        Some(Order::Stop)
    };
    order.is_some_and(|order| app.wires.orders.push(order).is_ok()) && on
}

/// Saves the last recording as sound and as notes, and says where.
#[tauri::command]
async fn save(app: State<'_, App>) -> Result<String, String> {
    let take = locked(&app.recorder)
        .last()
        .ok_or("nothing is recorded yet")?;
    write(&take).map_err(|error| error.to_string())
}

/// `SYNTH_DECK_FOLDER`, or a folder in Music.
fn folder() -> Result<PathBuf, Box<dyn Error>> {
    if let Some(chosen) = std::env::var_os("SYNTH_DECK_FOLDER") {
        return Ok(PathBuf::from(chosen));
    }
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .ok_or("no home folder")?;
    Ok(PathBuf::from(home).join("Music").join("Synth Deck"))
}

fn write(take: &Take) -> Result<String, Box<dyn Error>> {
    let folder = folder()?;
    std::fs::create_dir_all(&folder)?;
    let name = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let sound = folder.join(format!("take-{name}.wav"));
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: take.sample_rate,
        bits_per_sample: 24,
        sample_format: hound::SampleFormat::Int,
    };
    let mut wav = hound::WavWriter::create(&sound, spec)?;
    for x in render(take) {
        wav.write_sample((x * 8_388_607.0) as i32)?;
    }
    wav.finalize()?;
    std::fs::write(
        folder.join(format!("take-{name}.json")),
        serde_json::to_string(take)?,
    )?;
    Ok(sound.display().to_string())
}

/// Starts the sound on a thread that keeps it, because not every system lets it move.
fn start_sound(wires: &Arc<Wires>) -> Result<u32, String> {
    let (tell, told) = channel();
    let wires = Arc::clone(wires);
    spawn(move || match audio::start(&wires) {
        Ok((stream, rate)) => {
            let _ = tell.send(Ok(rate));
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
                        locked(&recorder).hear(at, event);
                        handle.emit("live", event)
                    }
                    Heard::Tape { event } => handle.emit("tape", event),
                    Heard::TapeEnded => handle.emit("tape-ended", ()),
                };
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

fn main() -> Result<(), Box<dyn Error>> {
    let wires = Arc::new(Wires::new());
    let recorder = Arc::new(Mutex::new(Recorder::new()));
    let keyboards = Arc::new(Mutex::new(Vec::new()));
    let sound = start_sound(&wires);
    midi::listen(Arc::clone(&wires), Arc::clone(&keyboards));
    let app = App {
        wires: Arc::clone(&wires),
        recorder: Arc::clone(&recorder),
        keyboards,
        sound,
    };
    tauri::Builder::default()
        .manage(app)
        .invoke_handler(tauri::generate_handler![
            everything, status, play, record, tape, save
        ])
        .setup(move |app| {
            follow(app.handle().clone(), wires, recorder);
            Ok(())
        })
        .run(tauri::generate_context!())?;
    Ok(())
}
