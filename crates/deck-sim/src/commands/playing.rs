use crate::app::App;
use deck_core::{Event, Grid, NoteChange, Order, Solo, Track};
use tauri::State;

#[tauri::command]
pub fn play(app: State<App>, event: Event) {
    app.wires.order(Order::Play(event));
}

/// The same, but it never repeats, however long it is held.
#[tauri::command]
pub fn play_once(app: State<App>, event: Event) {
    app.wires.order(Order::PlayOnce(event));
}

/// Lets every key and pad that is held play again by itself, this often, or not any more.
#[tauri::command]
pub fn repeat(app: State<App>, grid: Option<Grid>) {
    app.wires.order(Order::Repeat(grid));
}

/// Lets a robot voice say the next word of its list with every key, or the same one.
#[tauri::command]
pub fn next_words(app: State<App>, on: bool) {
    app.wires.order(Order::NextWords(on));
}

/// Holds a button of one of the effects of the song, or lets go.
#[tauri::command]
pub fn hold_effect(app: State<App>, rig: u8, throw: bool, freeze: bool) {
    app.wires.order(Order::HoldEffect { rig, throw, freeze });
}

/// Lets only this be heard of the song, or everything again.
#[tauri::command]
pub fn solo(app: State<App>, solo: Option<Solo>) {
    app.solo(solo);
}

/// Lets a note of the song be heard once. It is the one that this change is about.
#[tauri::command]
pub fn hear(app: State<App>, how: NoteChange) {
    app.hear(how);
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

/// One tap of the speed, with its second as the window counts them.
#[tauri::command]
pub fn tap(app: State<App>, at: f64) {
    app.tap(at);
}

/// Goes a little faster or slower, from 1 to -1, until this comes again with 0.
#[tauri::command]
pub fn push(app: State<App>, how: f32) {
    app.push(how);
}

/// Ends all that sounds. The song goes on.
#[tauri::command]
pub fn panic(app: State<App>) {
    app.wires.order(Order::Panic);
}
