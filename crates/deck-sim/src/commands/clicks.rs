use super::{Answer, in_words};
use crate::app::App;
use crate::clicks::{self, ClickFile, ClickNote};
use tauri::State;

/// Writes down which controls somebody used, in a test session. Says whether there was room for it.
#[tauri::command]
pub async fn note_clicks(app: State<'_, App>, notes: Vec<ClickNote>) -> Answer<bool> {
    clicks::note(app.folder()?, &notes).map_err(in_words)
}

#[tauri::command]
pub async fn click_notes(app: State<'_, App>) -> Answer<ClickFile> {
    clicks::look(app.folder()?).map_err(in_words)
}

#[tauri::command]
pub async fn throw_click_notes(app: State<'_, App>) -> Answer<()> {
    app.check_lock()?;
    clicks::throw_away(app.folder()?).map_err(in_words)
}
