use super::{Answer, in_words};
use crate::app::App;
use crate::loops::{self, KeptLoop};
use crate::shown::ShownSong;
use tauri::State;

/// Keeps a layer of the open part for other songs, or its beat when there is no layer.
#[tauri::command]
pub async fn keep_loop(app: State<'_, App>, layer: Option<usize>) -> Answer<KeptLoop> {
    let folder = app.folder()?;
    app.keep_loop_in(folder, layer).map_err(in_words)
}

#[tauri::command]
pub async fn kept_loops(app: State<'_, App>) -> Answer<Vec<KeptLoop>> {
    Ok(app.folder().map_or_default(loops::list))
}

/// Puts a kept loop in the open part, as one more layer.
#[tauri::command]
pub async fn put_loop(app: State<'_, App>, name: String) -> Answer<ShownSong> {
    let folder = app.folder()?;
    app.put_loop_in(folder, &name).map_err(in_words)
}

/// Plays a kept loop round and round, without putting it in the song. Says whether it plays: it does not when
/// something else was done meanwhile.
#[tauri::command]
pub async fn hear_loop(app: State<'_, App>, name: String) -> Answer<bool> {
    let folder = app.folder()?;
    app.hear_loop_in(folder, &name).map_err(in_words)
}

/// Throws a kept loop away. Songs that have it keep it.
#[tauri::command]
pub async fn throw_loop(app: State<'_, App>, name: String) -> Answer<()> {
    app.check_lock()?;
    let folder = app.folder()?;
    app.throw_loop_in(folder, &name).map_err(in_words)
}
