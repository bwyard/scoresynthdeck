#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
    clippy::disallowed_types,
    clippy::disallowed_methods,
    clippy::disallowed_macros,
    reason = "only what the sound thread does may not wait. Its files forbid it again"
)]

mod apart;
mod app;
mod audio;
mod browse;
mod commands;
mod disk;
mod files;
mod gear;
mod jobs;
mod keeper;
mod kits;
mod loops;
mod mic;
mod midi;
#[cfg(target_os = "linux")]
mod pen;
#[cfg(test)]
mod pretend_disk;
mod recorder;
mod sampler_commands;
mod samples;
mod second_core;
mod shown;
#[cfg(test)]
mod sound_thread;
mod wav;

use app::{App, is_device};
use tauri::Manager;

/// The window can stay empty on Linux with an Nvidia card unless this is set before the start.
#[cfg(target_os = "linux")]
fn start_again_for_nvidia() {
    use std::os::unix::process::CommandExt;
    const SETTING: &str = "WEBKIT_DISABLE_DMABUF_RENDERER";
    if std::env::var_os(SETTING).is_none()
        && let Ok(this) = std::env::current_exe()
    {
        let error = std::process::Command::new(this).env(SETTING, "1").exec();
        eprintln!("could not start again: {error}");
    }
}

fn main() -> tauri::Result<()> {
    #[cfg(target_os = "linux")]
    start_again_for_nvidia();

    let deck = App::start();
    deck.remember();
    let closing = deck.clone();
    tauri::Builder::default()
        .manage(deck.clone())
        .invoke_handler(tauri::generate_handler![
            commands::everything,
            commands::keyboards,
            commands::midi,
            commands::learn,
            commands::forget,
            commands::reverse,
            commands::gear,
            commands::use_speaker,
            commands::use_microphone,
            commands::try_microphone,
            commands::play,
            commands::keys_play,
            commands::knobs_turn,
            commands::edit,
            commands::hear,
            commands::copy,
            commands::paste,
            commands::draw,
            commands::undo,
            commands::run,
            commands::run_from,
            commands::run_around,
            commands::play_only,
            commands::stop,
            commands::click,
            commands::volume,
            commands::record,
            commands::pause,
            commands::microphone,
            commands::save,
            commands::layers_apart,
            commands::save_apart,
            commands::stop_apart,
            commands::keep_loop,
            commands::kept_loops,
            commands::put_loop,
            commands::songs,
            commands::open,
            commands::begin,
            sampler_commands::begins,
            sampler_commands::folder,
            sampler_commands::try_file,
            sampler_commands::use_file,
            sampler_commands::own,
            sampler_commands::use_sample,
            sampler_commands::name_sample,
            sampler_commands::hide_sample,
            sampler_commands::keep_settings,
            sampler_commands::outline,
            sampler_commands::chop,
            sampler_commands::dress,
            sampler_commands::hear_as,
            sampler_commands::kits,
            sampler_commands::keep_kit,
            sampler_commands::open_kit,
            sampler_commands::hide_kit
        ])
        .setup(move |app| {
            if is_device()
                && let Some(window) = app.get_webview_window("main")
            {
                window.set_fullscreen(true)?;
            }
            #[cfg(target_os = "linux")]
            if let Some(window) = app.get_webview_window("main") {
                pen::follow(&window)?;
            }
            deck.follow(app.handle().clone());
            Ok(())
        })
        .build(tauri::generate_context!())?
        .run(move |_, event| {
            if matches!(event, tauri::RunEvent::Exit) {
                closing.keep();
            }
        });
    Ok(())
}
