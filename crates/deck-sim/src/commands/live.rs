use super::{Answer, everything};
use crate::app::App;
use crate::shown::{Dressed, Everything, Show};
use deck_files::shows::List;
use tauri::{AppHandle, Runtime, State};

/// From now on nothing that is changed is saved.
#[tauri::command]
pub fn play_live(app: State<App>) -> Answer<()> {
    app.begin_live_in(app.folder()?)
}

/// Saves from now on again: what was changed meanwhile, or the song as it was before.
#[tauri::command]
pub fn end_live<R: Runtime>(app: State<App>, window: AppHandle<R>, keeps: bool) -> Answer<Dressed> {
    app.end_live_in(app.folder()?, keeps, &window)
}

/// While it is locked, nothing can be taken away or replaced.
#[tauri::command]
pub fn lock(app: State<App>, on: bool) {
    app.lock(on);
}

/// Lets a place of the song begin at the next bar, or nothing.
#[tauri::command]
pub fn next(app: State<App>, place: Option<usize>) -> Answer<()> {
    app.go_on_at(place)
}

/// The songs of the show, with what is wrong with them.
#[tauri::command]
pub async fn show(app: State<'_, App>) -> Answer<Show> {
    app.show()
}

/// Changes which songs are in the show, and whether each begins by itself.
#[tauri::command]
pub async fn arrange_show(
    app: State<'_, App>,
    songs: Vec<String>,
    by_itself: bool,
) -> Answer<Show> {
    app.arrange_show(List { songs, by_itself })
}

/// Opens this song of the list and plays live from now on. The next one is made ready meanwhile.
#[tauri::command]
pub async fn begin_show(app: State<'_, App>, at: usize) -> Answer<Everything> {
    app.begin_show(at)?;
    Ok(everything(app))
}

/// Lets this song of the list come next.
#[tauri::command]
pub fn show_next(app: State<App>, at: usize) -> Answer<()> {
    app.show_next(at)
}

/// Lets the next song begin at the next bar, or takes that back.
#[tauri::command]
pub fn next_song(app: State<App>, on: bool) -> Answer<()> {
    app.next_song(on)
}

/// How many songs are not as they were saved.
#[tauri::command]
pub fn changed_in_show(app: State<App>) -> usize {
    app.changed_in_show()
}

/// Ends the show, and puts what was changed in the list of songs when somebody wants that.
#[tauri::command]
pub async fn end_show<R: Runtime>(
    app: State<'_, App>,
    window: AppHandle<R>,
    keeps: bool,
) -> Answer<Dressed> {
    app.end_show(keeps, &window)
}
