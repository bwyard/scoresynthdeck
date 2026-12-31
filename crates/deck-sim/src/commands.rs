//! What the window can ask for.

// Tauri hands the app to every command by value.
#![allow(clippy::needless_pass_by_value)]

mod clicks;
mod editing;
mod gear;
mod live;
mod loops;
mod midi;
mod playing;
mod sampler;
mod songs;

use crate::app::{App, is_device};
use crate::shown;
use crate::shown::{Everything, groups, rack, sounds, switches};
use std::collections::BTreeSet;
use tauri::{Builder, Runtime, State};

type Answer<T> = Result<T, String>;

/// Lets the window ask this app for everything below.
pub fn given_to<R: Runtime>(builder: Builder<R>, app: App) -> Builder<R> {
    builder.manage(app).invoke_handler(tauri::generate_handler![
        everything,
        synths_used,
        midi::keyboards,
        midi::midi,
        midi::learn,
        midi::forget,
        midi::reverse,
        midi::shared_beat,
        midi::share_beat,
        midi::use_output,
        midi::plays_whole,
        gear::gear,
        gear::use_speaker,
        gear::use_microphone,
        gear::try_microphone,
        playing::play,
        midi::keys_play,
        midi::knobs_turn,
        editing::edit,
        playing::solo,
        playing::hear,
        editing::copy,
        editing::paste,
        editing::draw,
        editing::undo,
        playing::run,
        playing::run_from,
        playing::run_around,
        playing::play_only,
        playing::stop,
        playing::click,
        playing::repeat,
        playing::next_words,
        editing::pull_recorded,
        playing::play_once,
        gear::volume,
        editing::record,
        editing::pause,
        editing::microphone,
        songs::save,
        songs::export_sound,
        songs::layers_apart,
        songs::export_apart,
        songs::stop_apart,
        loops::keep_loop,
        loops::kept_loops,
        loops::put_loop,
        loops::hear_loop,
        loops::throw_loop,
        songs::songs,
        songs::open,
        songs::begin,
        songs::check_leaving,
        live::play_live,
        live::end_live,
        live::lock,
        live::next,
        live::show,
        live::arrange_show,
        live::begin_show,
        live::show_next,
        live::next_song,
        live::end_show,
        live::changed_in_show,
        playing::tap,
        playing::push,
        playing::panic,
        midi::buttons_do,
        playing::hold_effect,
        midi::bend,
        clicks::note_clicks,
        clicks::click_notes,
        clicks::throw_click_notes,
        sampler::begins,
        sampler::folder,
        sampler::try_file,
        sampler::use_file,
        sampler::record_sample,
        sampler::finish_sample,
        sampler::own,
        sampler::use_sample,
        sampler::name_sample,
        sampler::hide_sample,
        sampler::keep_settings,
        sampler::outline,
        sampler::chop,
        sampler::dress,
        sampler::hear_as,
        sampler::kits,
        sampler::keep_kit,
        sampler::open_kit,
        sampler::hide_kit,
        sampler::keep_sound,
        sampler::kept_sounds,
        sampler::use_sound,
        sampler::name_sound,
        sampler::throw_sound
    ])
}

fn in_words(problem: impl ToString) -> String {
    problem.to_string()
}

/// The numbers of the synths that somebody already uses. A new version may hide only the others.
#[tauri::command]
pub async fn synths_used(app: State<'_, App>) -> Answer<BTreeSet<u8>> {
    let folder = app.folder()?;
    app.synths_used_in(folder.into()).map_err(in_words)
}

#[tauri::command]
pub fn everything(app: State<App>) -> Everything {
    let stage = app.stage();
    app.look(|recorder| Everything {
        sounds: sounds(),
        sampler: shown::sampler(),
        groups: groups(),
        rack: rack(),
        switches: switches(),
        parts: *recorder.parts(),
        song: recorder.into(),
        problem: app.problem(),
        trouble: app.trouble(),
        volume: app.volume(),
        device: is_device(),
        stage,
    })
}
