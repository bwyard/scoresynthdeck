//! What the window can ask for about samples, drum kits and kept sounds.

// Tauri hands the app to every command by value.
#![allow(clippy::needless_pass_by_value)]

use crate::app::App;
use crate::app::sampler::own_samples;
use crate::browse::{self, Begin, Folder};
use crate::shown::{Dressed, OwnSample, Recorded, Tried};
use crate::sounds::{self, KeptSound};
use deck_core::Part;
use deck_files::kits;
use deck_files::samples;
use std::path::Path;
use tauri::{AppHandle, Runtime, State};

type Answer<T> = Result<T, String>;

fn in_words(problem: impl ToString) -> String {
    problem.to_string()
}

/// Where somebody can begin to look for a file.
#[tauri::command]
pub async fn begins(app: State<'_, App>) -> Answer<Vec<Begin>> {
    Ok(browse::begins(app.folder()?))
}

#[tauri::command]
pub async fn folder(path: String) -> Answer<Folder> {
    browse::look(Path::new(&path))
}

/// Plays a file, and says how long it is. Nothing of it is kept.
#[tauri::command]
pub async fn try_file(app: State<'_, App>, path: String) -> Answer<Tried> {
    app.try_file(Path::new(&path))
}

/// Keeps a copy of a file, and gives it to the keys or a pad.
#[tauri::command]
pub async fn use_file<R: Runtime>(
    app: State<'_, App>,
    window: AppHandle<R>,
    path: String,
    name: String,
    part: u8,
) -> Answer<Dressed> {
    let place = app.folder()?.into();
    app.use_file((place, Path::new(&path)), &name, part, &window)
}

/// Records from the microphone for the keys or a pad.
#[tauri::command]
pub async fn record_sample(app: State<'_, App>, part: u8) -> Answer<()> {
    app.check_lock()?;
    app.record_sample(app.folder()?.into(), part)
}

/// Keeps what was recorded, and plays it from now on.
#[tauri::command]
pub async fn finish_sample<R: Runtime>(
    app: State<'_, App>,
    window: AppHandle<R>,
) -> Answer<Option<Recorded>> {
    app.finish_sample(app.folder()?.into(), &window)
}

#[tauri::command]
pub async fn own(app: State<'_, App>) -> Answer<Vec<OwnSample>> {
    Ok(own_samples(app.folder()?.into()))
}

/// Gives a sample of the list to the keys or a pad.
#[tauri::command]
pub async fn use_sample<R: Runtime>(
    app: State<'_, App>,
    window: AppHandle<R>,
    id: u64,
    part: u8,
) -> Answer<Dressed> {
    app.use_sample(app.folder()?.into(), id, part, &window)
}

#[tauri::command]
pub async fn name_sample(app: State<'_, App>, id: u64, name: String) -> Answer<Dressed> {
    app.name_sample(app.folder()?.into(), id, &name)
}

/// Takes a sample off the list. Its file stays, and songs still use it.
#[tauri::command]
pub async fn hide_sample(app: State<'_, App>, id: u64) -> Answer<()> {
    app.check_lock()?;
    let hide = |kept| samples::Kept {
        hidden: true,
        ..kept
    };
    samples::change(app.folder()?.into(), id, hide).map_err(in_words)?;
    Ok(())
}

/// From now on this sample begins as the keys or this pad play it.
#[tauri::command]
pub async fn keep_settings(app: State<'_, App>, part: u8) -> Answer<()> {
    app.keep_settings(app.folder()?.into(), part)
}

/// The lowest and the highest of a sample, in so many equal parts of what is between two places.
#[tauri::command]
pub async fn outline(
    app: State<'_, App>,
    id: u64,
    from: f32,
    to: f32,
    parts: usize,
) -> Answer<Vec<(f32, f32)>> {
    Ok(app.outline(id, (from, to), parts))
}

/// Where the pieces of a sample begin, when what is between two places is cut at its hits.
#[tauri::command]
pub async fn chop(
    app: State<'_, App>,
    id: u64,
    from: f32,
    to: f32,
    sensitivity: f32,
) -> Answer<Vec<f32>> {
    Ok(app.chop(id, (from, to), sensitivity))
}

/// Gives the keys and pads other sounds, or the ones back that they had, in one step that undo takes back.
#[tauri::command]
pub async fn dress<R: Runtime>(
    app: State<'_, App>,
    window: AppHandle<R>,
    parts: Vec<(u8, Part)>,
    back: Option<bool>,
) -> Answer<Dressed> {
    if back == Some(true) {
        return Ok(app.dress_back(&parts, &window));
    }
    app.dress(&parts, &window)
}

/// Lets a part be heard once as it would be.
#[tauri::command]
pub fn hear_as(app: State<App>, part: u8, voice: Part) {
    app.hear_as(part, voice);
}

#[tauri::command]
pub async fn kits(app: State<'_, App>) -> Answer<Vec<String>> {
    Ok(kits::names(app.folder()?.into()))
}

#[tauri::command]
pub async fn keep_kit(app: State<'_, App>, name: String, replaces: bool) -> Answer<String> {
    if replaces {
        app.check_lock()?;
    }
    app.keep_kit(app.folder()?.into(), &name, replaces)
}

#[tauri::command]
pub async fn open_kit<R: Runtime>(
    app: State<'_, App>,
    window: AppHandle<R>,
    name: String,
) -> Answer<(Dressed, Option<String>)> {
    app.open_kit(app.folder()?.into(), &name, &window)
}

#[tauri::command]
pub async fn hide_kit(app: State<'_, App>, name: String) -> Answer<()> {
    app.check_lock()?;
    kits::hide(app.folder()?.into(), &name).map_err(in_words)
}

/// Keeps what the keys or a pad play now, for every song.
#[tauri::command]
pub async fn keep_sound(app: State<'_, App>, part: u8, name: String) -> Answer<KeptSound> {
    app.keep_sound_in(app.folder()?.into(), part, &name)
        .map_err(in_words)
}

#[tauri::command]
pub async fn kept_sounds(app: State<'_, App>) -> Answer<Vec<KeptSound>> {
    Ok(sounds::list(app.folder()?.into()))
}

/// Gives a kept sound to the keys or a pad.
#[tauri::command]
pub async fn use_sound<R: Runtime>(
    app: State<'_, App>,
    window: AppHandle<R>,
    id: u64,
    part: u8,
) -> Answer<Dressed> {
    app.use_sound_in(app.folder()?.into(), id, part, &window)
        .map_err(in_words)
}

#[tauri::command]
pub async fn name_sound(app: State<'_, App>, id: u64, name: String) -> Answer<KeptSound> {
    sounds::rename(app.folder()?.into(), id, &name).map_err(in_words)
}

/// Throws a kept sound away. Songs that have it keep it.
#[tauri::command]
pub async fn throw_sound(app: State<'_, App>, id: u64) -> Answer<()> {
    app.check_lock()?;
    sounds::throw(app.folder()?.into(), id).map_err(in_words)
}
