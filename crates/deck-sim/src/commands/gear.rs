use super::Answer;
use crate::app::App;
use crate::gear::Gear;
use tauri::State;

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

/// How loud everything is that is heard, from 0 to 1.
#[tauri::command]
pub fn volume(app: State<App>, value: f32) {
    app.set_volume(value);
}
