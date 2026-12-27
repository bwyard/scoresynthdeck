//! What the window can ask for.

// Tauri hands the app to every command by value.
#![allow(clippy::needless_pass_by_value)]

use crate::apart::{self, LayerApart, SavedApart};
use crate::app::{App, is_device};
use crate::files::{self, Saved};
use crate::gear::Gear;
use crate::jobs::{Handle, Midi};
use crate::loops::{self, KeptLoop};
use crate::recorder::Recorder;
use crate::shown::{Everything, ShownSong, groups, sounds};
use deck_core::{Change, Event, NoteChange, Order, Point, Span, Track};
use tauri::State;

type Answer<T> = Result<T, String>;

fn in_words(problem: impl ToString) -> String {
    problem.to_string()
}

#[tauri::command]
pub fn everything(app: State<App>) -> Everything {
    app.look(|recorder| Everything {
        sounds: sounds(),
        groups: groups(),
        parts: *recorder.parts(),
        song: recorder.into(),
        problem: app.problem(),
        volume: app.volume(),
        device: is_device(),
    })
}

#[tauri::command]
pub fn keyboards(app: State<App>) -> Vec<String> {
    app.keyboards()
}

/// What the knobs, buttons and pedals of MIDI devices do.
#[tauri::command]
pub fn midi(app: State<App>) -> Midi {
    app.midi()
}

/// Gives a job to whatever is touched next, or stops waiting for that.
#[tauri::command]
pub fn learn(app: State<App>, job: Option<String>) {
    app.learn(job.as_deref());
}

/// Takes one job away, or all of them.
#[tauri::command]
pub fn forget(app: State<App>, handle: Option<Handle>) {
    app.forget(handle.as_ref());
}

/// For a pedal that is wired the other way round.
#[tauri::command]
pub fn reverse(app: State<App>, handle: Handle) {
    app.reverse(&handle);
}

/// The speakers and microphones there are, and which of them are used.
#[tauri::command]
pub async fn gear(app: State<'_, App>) -> Answer<Gear> {
    Ok(app.gear())
}

/// Goes on with another speaker, or the one the computer uses itself.
#[tauri::command]
pub async fn use_speaker(app: State<'_, App>, id: Option<String>) -> Answer<()> {
    app.use_speaker(id)
}

#[tauri::command]
pub async fn use_microphone(app: State<'_, App>, id: Option<String>) -> Answer<()> {
    app.use_microphone(id)
}

/// Opens the microphone to see how loud it is, or closes it again.
#[tauri::command]
pub async fn try_microphone(app: State<'_, App>, on: bool) -> Answer<()> {
    app.try_microphone(on)
}

#[tauri::command]
pub fn play(app: State<App>, event: Event) {
    app.wires.order(Order::Play(event));
}

/// Says which part the piano keys play from now on.
#[tauri::command]
pub fn keys_play(app: State<App>, part: u8) {
    app.wires.order(Order::KeysPlay(part));
}

/// Says which part the knobs of MIDI devices change from now on.
#[tauri::command]
pub fn knobs_turn(app: State<App>, part: u8) {
    app.knobs_turn(part);
}

#[tauri::command]
pub fn edit(app: State<App>, change: Change) -> ShownSong {
    app.edit(change)
}

/// Lets a note of the song be heard once. It is the one that this change is about.
#[tauri::command]
pub fn hear(app: State<App>, how: NoteChange) {
    app.hear(how);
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
pub fn undo(app: State<App>) -> ShownSong {
    app.step(Order::Song, Recorder::undone)
}

#[tauri::command]
pub fn record(app: State<App>, on: bool) -> ShownSong {
    let now = app.wires.position();
    app.step(Order::Song, |recorder| {
        if on {
            recorder.started()
        } else {
            recorder.finished(now)
        }
    })
}

/// Lets somebody play without recording it, or goes on with the recording.
#[tauri::command]
pub fn pause(app: State<App>, on: bool) -> ShownSong {
    let now = app.wires.position();
    app.step(Order::Song, |recorder| {
        if on {
            recorder.let_go(now).paused()
        } else {
            recorder.resumed()
        }
    })
}

/// Opens the microphone for one round of the loop, or ends that early.
#[tauri::command]
pub async fn microphone(app: State<'_, App>, on: bool) -> Answer<()> {
    if on {
        app.open_microphone()
    } else {
        app.close_microphone();
        Ok(())
    }
}

#[tauri::command]
pub fn run(app: State<App>, count_in: bool, whole: bool) {
    app.conduct(Order::Run { count_in, whole });
}

/// Plays from a moment of the open part, or of a place in the whole song, in ticks.
#[tauri::command]
pub fn run_from(app: State<App>, from: i64, place: Option<usize>) {
    app.conduct(Order::RunFrom { from, place });
}

/// Plays the end of a place in the whole song and the begin of the next one, round and round.
#[tauri::command]
pub fn run_around(app: State<App>, place: usize) {
    app.conduct(Order::Around { place });
}

/// Lets only one layer or beat of the open part be heard, or everything again.
#[tauri::command]
pub fn play_only(app: State<App>, track: Option<Track>) {
    app.wires.order(Order::Only(track));
}

#[tauri::command]
pub fn stop(app: State<App>) {
    app.conduct(Order::Stop);
}

#[tauri::command]
pub fn click(app: State<App>, on: bool) {
    app.wires.order(Order::Click(on));
}

/// How loud everything is that is heard, from 0 to 1.
#[tauri::command]
pub fn volume(app: State<App>, value: f32) {
    app.set_volume(value);
}

#[tauri::command]
pub async fn save(app: State<'_, App>) -> Answer<String> {
    let folder = files::folder().map_err(in_words)?;
    let (name, song) = app.save_in(&folder)?;
    files::save_sound(&folder, &name, song).map_err(in_words)?;
    Ok(name)
}

/// Every layer that would get a sound file, and those that are off.
#[tauri::command]
pub fn layers_apart(app: State<App>, whole: bool) -> Vec<LayerApart> {
    apart::layers_of(&app.song_apart(whole))
}

/// Makes a sound file of every layer, in a folder of their own. It tells which one it is at.
#[tauri::command]
pub async fn save_apart(
    app: State<'_, App>,
    window: tauri::AppHandle,
    whole: bool,
) -> Answer<SavedApart> {
    let folder = files::folder().map_err(in_words)?;
    app.save_apart_in(&folder, whole, &window)
}

/// Makes no more files after this one, and keeps none of them.
#[tauri::command]
pub fn stop_apart(app: State<App>) {
    app.stop_apart();
}

/// Keeps a layer of the open part for other songs, or its beat when there is no layer.
#[tauri::command]
pub async fn keep_loop(app: State<'_, App>, layer: Option<usize>) -> Answer<KeptLoop> {
    let folder = files::folder().map_err(in_words)?;
    app.keep_loop_in(&folder, layer).map_err(in_words)
}

#[tauri::command]
pub fn kept_loops() -> Vec<KeptLoop> {
    files::folder().map_or_default(|folder| loops::list(&folder))
}

/// Puts a kept loop in the open part, as one more layer.
#[tauri::command]
pub async fn put_loop(app: State<'_, App>, name: String) -> Answer<ShownSong> {
    let folder = files::folder().map_err(in_words)?;
    app.put_loop_in(&folder, &name).map_err(in_words)
}

/// Plays a kept loop round and round, without putting it in the song. Says whether it plays: it does not when
/// something else was done meanwhile.
#[tauri::command]
pub async fn hear_loop(app: State<'_, App>, name: String) -> Answer<bool> {
    let folder = files::folder().map_err(in_words)?;
    app.hear_loop_in(&folder, &name).map_err(in_words)
}

/// Throws a kept loop away. Songs that have it keep it.
#[tauri::command]
pub async fn throw_loop(app: State<'_, App>, name: String) -> Answer<()> {
    let folder = files::folder().map_err(in_words)?;
    app.throw_loop_in(&folder, &name).map_err(in_words)
}

#[tauri::command]
pub fn songs() -> Vec<String> {
    files::folder().map_or_default(|folder| files::names(&folder, Saved::Song))
}

#[tauri::command]
pub fn open(app: State<App>, name: String) -> Answer<Everything> {
    let folder = files::folder().map_err(in_words)?;
    app.open_in(&folder, &name)?;
    Ok(everything(app))
}

/// Begins another song, and gives the name of the old one if there was anything in it.
#[tauri::command]
pub fn begin(app: State<App>) -> Answer<Option<String>> {
    let folder = files::folder().map_err(in_words)?;
    app.begin_in(&folder)
}
