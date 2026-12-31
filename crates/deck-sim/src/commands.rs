//! What the window can ask for.

// Tauri hands the app to every command by value.
#![allow(clippy::needless_pass_by_value)]

use crate::apart::{self, ExportedApart, LayerApart};
use crate::app::{App, is_device};
use crate::beat::{BeatWay, SharedBeat};
use crate::clicks::{self, ClickFile, ClickNote};
use crate::gear::Gear;
use crate::loops::{self, KeptLoop};
use crate::sampler_commands;
use crate::shown::{
    Dressed, Everything, SavedNow, Show, ShownSong, groups, rack, sampler, sounds, switches,
};
use deck_controls::{Handle, Midi};
use deck_core::{Change, Event, Grid, NoteChange, Order, Point, Pull, Solo, Span, Track};
use deck_files::Saved;
use deck_files::shows::List;
use std::collections::BTreeSet;
use tauri::{AppHandle, Builder, Runtime, State};

type Answer<T> = Result<T, String>;

/// Lets the window ask this app for everything below.
pub fn given_to<R: Runtime>(builder: Builder<R>, app: App) -> Builder<R> {
    builder.manage(app).invoke_handler(tauri::generate_handler![
        everything,
        synths_used,
        keyboards,
        midi,
        learn,
        forget,
        reverse,
        shared_beat,
        share_beat,
        use_output,
        plays_whole,
        gear,
        use_speaker,
        use_microphone,
        try_microphone,
        play,
        keys_play,
        knobs_turn,
        edit,
        solo,
        hear,
        copy,
        paste,
        draw,
        undo,
        run,
        run_from,
        run_around,
        play_only,
        stop,
        click,
        repeat,
        next_words,
        pull_recorded,
        play_once,
        volume,
        record,
        pause,
        microphone,
        save,
        export_sound,
        layers_apart,
        export_apart,
        stop_apart,
        keep_loop,
        kept_loops,
        put_loop,
        hear_loop,
        throw_loop,
        songs,
        open,
        begin,
        check_leaving,
        play_live,
        end_live,
        lock,
        next,
        show,
        arrange_show,
        begin_show,
        show_next,
        next_song,
        end_show,
        changed_in_show,
        tap,
        push,
        panic,
        buttons_do,
        hold_effect,
        bend,
        note_clicks,
        click_notes,
        throw_click_notes,
        sampler_commands::begins,
        sampler_commands::folder,
        sampler_commands::try_file,
        sampler_commands::use_file,
        sampler_commands::record_sample,
        sampler_commands::finish_sample,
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
        sampler_commands::hide_kit,
        sampler_commands::keep_sound,
        sampler_commands::kept_sounds,
        sampler_commands::use_sound,
        sampler_commands::name_sound,
        sampler_commands::throw_sound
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
        sampler: sampler(),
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

#[tauri::command]
pub fn play(app: State<App>, event: Event) {
    app.wires.order(Order::Play(event));
}

/// The same, but it never repeats, however long it is held.
#[tauri::command]
pub fn play_once(app: State<App>, event: Event) {
    app.wires.order(Order::PlayOnce(event));
}

/// Lets every key and pad that is held play again by itself, this often, or not any more.
#[tauri::command]
pub fn repeat(app: State<App>, grid: Option<Grid>) {
    app.wires.order(Order::Repeat(grid));
}

/// Lets a robot voice say the next word of its list with every key, or the same one.
#[tauri::command]
pub fn next_words(app: State<App>, on: bool) {
    app.wires.order(Order::NextWords(on));
}

/// Pulls every note that is recorded from now on into time, or none.
#[tauri::command]
pub fn pull_recorded(app: State<App>, pull: Option<Pull>) {
    app.step(Order::Song, |recorder| recorder.pulling(pull));
}

/// Says which part the piano keys play from now on.
#[tauri::command]
pub fn keys_play(app: State<App>, part: u8) {
    app.wires.order(Order::KeysPlay(part));
}

/// Holds a button of one of the effects of the song, or lets go.
#[tauri::command]
pub fn hold_effect(app: State<App>, rig: u8, throw: bool, freeze: bool) {
    app.wires.order(Order::HoldEffect { rig, throw, freeze });
}

/// Says which part the knobs of MIDI devices change from now on, or which layer.
#[tauri::command]
pub fn knobs_turn(app: State<App>, part: u8, layer: Option<usize>) {
    app.knobs_turn(part, layer);
}

#[tauri::command]
pub fn edit(app: State<App>, change: Change) -> Answer<ShownSong> {
    app.edit(change)
}

/// Lets only this be heard of the song, or everything again.
#[tauri::command]
pub fn solo(app: State<App>, solo: Option<Solo>) {
    app.solo(solo);
}

/// Lets a note of the song be heard once. It is the one that this change is about.
#[tauri::command]
pub fn hear(app: State<App>, how: NoteChange) {
    app.hear(how);
}

/// Remembers the notes of a span, and says how many there are.
#[tauri::command]
pub fn copy(app: State<App>, span: Span) -> usize {
    app.step(Order::Song, |recorder| recorder.copied(span));
    app.look(|recorder| recorder.clip().count())
}

/// Puts what was copied into a layer or a beat, from this moment on, in ticks.
#[tauri::command]
pub fn paste(app: State<App>, track: Track, at: i64) -> ShownSong {
    app.step(Order::Song, |recorder| recorder.pasted(track, at))
}

/// Adds a line for the theremin, as it was drawn.
#[tauri::command]
pub fn draw(app: State<App>, stroke: Vec<Point>) -> ShownSong {
    app.step(Order::Song, |recorder| recorder.drawn(&stroke))
}

#[tauri::command]
pub fn undo<R: Runtime>(app: State<App>, window: AppHandle<R>) -> Dressed {
    app.undo(&window)
}

#[tauri::command]
pub fn record(app: State<App>, on: bool) -> Answer<ShownSong> {
    if !on {
        return Ok(app.finish());
    }
    app.check_lock()?;
    // A part or a song that waits would take the recording into another one.
    app.stay_here()?;
    Ok(app.begin_recording())
}

/// Lets somebody play without recording it, or goes on with the recording.
#[tauri::command]
pub fn pause(app: State<App>, on: bool) -> ShownSong {
    let now = app.wires.position();
    app.step(Order::Song, |recorder| {
        if on {
            app.with_ahead(recorder.let_go(now)).paused()
        } else {
            recorder.resumed()
        }
    })
}

/// Opens the microphone for one round of the loop, or ends that early.
#[tauri::command]
pub async fn microphone(app: State<'_, App>, on: bool) -> Answer<()> {
    if on {
        app.check_lock()?;
        app.stay_here()?;
        app.open_microphone()
    } else {
        app.close_microphone();
        Ok(())
    }
}

#[tauri::command]
pub fn run(app: State<App>, count_in: bool, whole: bool) {
    app.conduct(Order::Run { count_in, whole });
}

/// Plays from a moment of the open part, or of a place in the whole song, in ticks.
#[tauri::command]
pub fn run_from(app: State<App>, from: i64, place: Option<usize>) {
    app.conduct(Order::RunFrom { from, place });
}

/// Plays the end of a place in the whole song and the begin of the next one, round and round.
#[tauri::command]
pub fn run_around(app: State<App>, place: usize) {
    app.conduct(Order::Around { place });
}

/// Lets only one layer or beat of the open part be heard, or everything again.
#[tauri::command]
pub fn play_only(app: State<App>, track: Option<Track>) {
    app.wires.order(Order::Only(track));
}

#[tauri::command]
pub fn stop(app: State<App>) {
    app.conduct(Order::Stop);
}

#[tauri::command]
pub fn click(app: State<App>, on: bool) {
    app.wires.order(Order::Click(on));
}

/// How loud everything is that is heard, from 0 to 1.
#[tauri::command]
pub fn volume(app: State<App>, value: f32) {
    app.set_volume(value);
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

/// One tap of the speed, with its second as the window counts them.
#[tauri::command]
pub fn tap(app: State<App>, at: f64) {
    app.tap(at);
}

/// Goes a little faster or slower, from 1 to -1, until this comes again with 0.
#[tauri::command]
pub fn push(app: State<App>, how: f32) {
    app.push(how);
}

/// Ends all that sounds. The song goes on.
#[tauri::command]
pub fn panic(app: State<App>) {
    app.wires.order(Order::Panic);
}

/// What the buttons of the deck do, by their names.
#[tauri::command]
pub fn buttons_do(app: State<App>, jobs: Vec<(String, String)>) {
    app.buttons_do(jobs);
}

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
