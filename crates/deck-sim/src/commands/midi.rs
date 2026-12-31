use super::Answer;
use crate::app::App;
use crate::beat::{BeatWay, SharedBeat};
use deck_controls::{Handle, Midi};
use deck_core::Order;
use tauri::State;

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
pub fn forget(app: State<App>, handle: Option<Handle>) -> Answer<()> {
    app.check_lock()?;
    app.forget(handle.as_ref());
    Ok(())
}

/// For a pedal that is wired the other way round.
#[tauri::command]
pub fn reverse(app: State<App>, handle: Handle) {
    app.reverse(&handle);
}

/// How many half steps a keyboard bends the pitch.
#[tauri::command]
pub fn bend(app: State<App>, notes: u8) {
    app.bend(notes);
}

/// How the deck shares its beat with other MIDI devices, and the ones that it can lead.
#[tauri::command]
pub async fn shared_beat(app: State<'_, App>) -> Answer<SharedBeat> {
    Ok(app.shared_beat())
}

/// Leads other devices from now on, follows one, or does neither.
#[tauri::command]
pub async fn share_beat(app: State<'_, App>, way: BeatWay) -> Answer<()> {
    app.share_beat(way);
    Ok(())
}

/// Sends the beat to this device.
#[tauri::command]
pub async fn use_output(app: State<'_, App>, name: Option<String>) -> Answer<()> {
    app.use_output(name);
    Ok(())
}

/// Says whether Play is for the whole song, because another device can press it too.
#[tauri::command]
pub fn plays_whole(app: State<App>, on: bool) {
    app.plays_whole(on);
}

/// Says which part the piano keys play from now on.
#[tauri::command]
pub fn keys_play(app: State<App>, part: u8) {
    app.wires.order(Order::KeysPlay(part));
}

/// Says which part the knobs of MIDI devices change from now on, or which layer.
#[tauri::command]
pub fn knobs_turn(app: State<App>, part: u8, layer: Option<usize>) {
    app.knobs_turn(part, layer);
}

/// What the buttons of the deck do, by their names.
#[tauri::command]
pub fn buttons_do(app: State<App>, jobs: Vec<(String, String)>) {
    app.buttons_do(jobs);
}
