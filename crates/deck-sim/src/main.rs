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
mod beat;
mod browse;
mod clicks;
mod commands;
#[cfg(test)]
mod contract;
mod disk;
mod files;
mod gear;
mod jobs;
mod keeper;
mod kits;
mod loops;
mod mic;
mod midi;
mod only_one;
#[cfg(target_os = "linux")]
mod pen;
#[cfg(test)]
mod pretend_disk;
mod pulse;
mod recorder;
#[cfg(test)]
mod rubbish;
mod sampler_commands;
mod samples;
mod second_core;
mod shown;
mod shows;
mod sound_file;
#[cfg(test)]
mod sound_thread;
mod sounds;
mod trim;
mod used;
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

    let context = tauri::generate_context!();
    let held = files::folder().map(|folder| only_one::hold(&folder, only_one::PATIENCE));
    // It is held until the app ends.
    let Ok(_held) = held.unwrap_or(Ok(None)) else {
        return only_one::say_so(context);
    };
    let deck = App::start();
    deck.remember();
    let closing = deck.clone();
    commands::given_to(tauri::Builder::default(), deck.clone())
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
        .build(context)?
        .run(move |_, event| {
            if matches!(event, tauri::RunEvent::Exit) {
                closing.keep();
            }
        });
    Ok(())
}
