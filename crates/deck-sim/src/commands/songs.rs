use super::{Answer, everything};
use crate::apart::{self, ExportedApart, LayerApart};
use crate::app::App;
use crate::shown::{Everything, SavedNow};
use deck_files::Saved;
use tauri::{AppHandle, Runtime, State};

#[tauri::command]
pub fn songs(app: State<App>) -> Vec<String> {
    app.folder()
        .map_or_default(|folder| deck_files::names(folder, Saved::Song))
}

#[tauri::command]
pub async fn open(app: State<'_, App>, name: String) -> Answer<Everything> {
    app.open_in(app.folder()?, &name)?;
    Ok(everything(app))
}

/// Begins another song, and gives the name of the old one if there was anything in it.
#[tauri::command]
pub async fn begin(app: State<'_, App>) -> Answer<Option<String>> {
    app.begin_in(app.folder()?)
}

/// Whether New and Open can do something now, before the song is stopped for them.
#[tauri::command]
pub fn check_leaving(app: State<App>) -> Answer<()> {
    app.check_leaving()
}

#[tauri::command]
pub async fn save(app: State<'_, App>) -> Answer<SavedNow> {
    let folder = app.folder()?;
    let (name, _) = app.save_in(folder)?;
    let missing = app.missing_in_file();
    Ok(SavedNow { name, missing })
}

#[tauri::command]
pub async fn export_sound(app: State<'_, App>) -> Answer<String> {
    let folder = app.folder()?;
    app.export_in(folder)
}

/// Every layer that would get a sound file, and those that are off.
#[tauri::command]
pub fn layers_apart(app: State<App>, whole: bool) -> Vec<LayerApart> {
    apart::layers_of(&app.song_apart(whole))
}

/// Makes a sound file of every layer, in a folder of their own. It tells which one it is at.
#[tauri::command]
pub async fn export_apart<R: Runtime>(
    app: State<'_, App>,
    window: AppHandle<R>,
    whole: bool,
) -> Answer<ExportedApart> {
    let folder = app.folder()?;
    app.export_apart_in(folder, whole, &window)
}

/// Makes no more files after this one, and keeps none of them.
#[tauri::command]
pub fn stop_apart(app: State<App>) {
    app.stop_apart();
}
