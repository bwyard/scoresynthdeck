use super::Answer;
use crate::app::App;
use crate::shown::{Dressed, ShownSong};
use deck_core::{Change, Order, Point, Pull, Span, Track};
use tauri::{AppHandle, Runtime, State};

#[tauri::command]
pub fn edit(app: State<App>, change: Change) -> Answer<ShownSong> {
    app.edit(change)
}

/// Remembers the notes of a span, and says how many there are.
#[tauri::command]
pub fn copy(app: State<App>, span: Span) -> usize {
    app.step(Order::Song, |recorder| recorder.copied(span));
    app.look(|recorder| recorder.clip().count())
}

/// Puts what was copied into a layer or a beat, from this moment on, in ticks.
#[tauri::command]
pub fn paste(app: State<App>, track: Track, at: i64) -> ShownSong {
    app.step(Order::Song, |recorder| recorder.pasted(track, at))
}

/// Adds a line for the theremin, as it was drawn.
#[tauri::command]
pub fn draw(app: State<App>, stroke: Vec<Point>) -> ShownSong {
    app.step(Order::Song, |recorder| recorder.drawn(&stroke))
}

#[tauri::command]
pub fn undo<R: Runtime>(app: State<App>, window: AppHandle<R>) -> Dressed {
    app.undo(&window)
}

#[tauri::command]
pub fn record(app: State<App>, on: bool) -> Answer<ShownSong> {
    if !on {
        return Ok(app.finish());
    }
    app.check_lock()?;
    // A part or a song that waits would take the recording into another one.
    app.stay_here()?;
    Ok(app.begin_recording())
}

/// Lets somebody play without recording it, or goes on with the recording.
#[tauri::command]
pub fn pause(app: State<App>, on: bool) -> ShownSong {
    let now = app.wires.position();
    app.step(Order::Song, |recorder| {
        if on {
            app.with_ahead(recorder.let_go(now)).paused()
        } else {
            recorder.resumed()
        }
    })
}

/// Pulls every note that is recorded from now on into time, or none.
#[tauri::command]
pub fn pull_recorded(app: State<App>, pull: Option<Pull>) {
    app.step(Order::Song, |recorder| recorder.pulling(pull));
}

/// Opens the microphone for one round of the loop, or ends that early.
#[tauri::command]
pub async fn microphone(app: State<'_, App>, on: bool) -> Answer<()> {
    if on {
        app.check_lock()?;
        app.stay_here()?;
        app.open_microphone()
    } else {
        app.close_microphone();
        Ok(())
    }
}
