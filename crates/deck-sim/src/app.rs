mod beat;
mod editing;
mod export;
mod knobs;
mod microphone;
mod news;
mod opening;
mod playing;
#[cfg(test)]
pub mod pretend;
#[cfg(test)]
mod pulls;
mod record;
mod restoring;
pub mod sampler;
mod saving;
mod settings;
mod show;
mod speaker;
mod speed;
mod stage;
mod trouble;

pub use news::Window;

use crate::audio::{self, Watch, Wires};
use crate::beat::{Beat, cables};
use crate::gear::{self, Chosen};
use crate::midi;
use crate::pulse::Nurse;
use crate::shown::ShownSong;
use deck_controls::Jobs;
use deck_core::Taps;
use deck_recorder::{Keeper, Recorder};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU8};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::thread::{Thread, sleep, spawn};
use std::time::{Duration, Instant};

/// How often it looks for a speaker while there is no sound.
const LOOK_EVERY: Duration = Duration::from_secs(2);

pub fn is_device() -> bool {
    std::env::var_os("SYNTH_DECK_DEVICE").is_some()
}

pub fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The sound, the keyboards and the song that is being made.
#[derive(Clone)]
pub struct App {
    pub wires: Arc<Wires>,
    keeper: Arc<Mutex<Keeper>>,
    keyboards: Arc<Mutex<Vec<String>>>,
    kept: Arc<Mutex<saving::Kept>>,
    /// Writes the song down every now and then.
    saver: Arc<OnceLock<Thread>>,
    listening: Arc<Mutex<Option<microphone::Listening>>>,
    trying: Arc<Mutex<microphone::Trying>>,
    /// A sound that is recorded for the keys or a pad.
    sampling: Arc<Mutex<Option<record::Sampling>>>,
    chosen: Arc<Mutex<Chosen>>,
    /// Whoever writes the settings holds this. It says whether those of the last time could not all be read, and are
    /// still where the next ones go.
    settings: Arc<Mutex<bool>>,
    /// Whether the volume or the jobs still have to be written down.
    gear_changed: Arc<AtomicBool>,
    jobs: Arc<Mutex<Jobs>>,
    /// What the deck shares with other MIDI devices.
    beat: Arc<Beat>,
    /// Whether nothing can be taken away or replaced now.
    is_locked: Arc<AtomicBool>,
    show: Arc<Mutex<show::Showing>>,
    taps: Arc<Mutex<Taps>>,
    /// Taps on the screen that are not counted yet.
    tapped: Arc<Mutex<Vec<f64>>>,
    /// When the window said last that it pushes the speed.
    pushed: Arc<Mutex<Option<Instant>>>,
    /// The part that the knobs of MIDI devices change, or the layer.
    knobs_for: Arc<Mutex<(u8, Option<usize>)>>,
    sound: Sender<speaker::Wanted>,
    /// The speaker that worked last. Whoever asks for another one holds this until it plays.
    speaker: Arc<Mutex<Option<String>>>,
    /// Why there is no sound.
    problem: Arc<Mutex<Option<String>>>,
    /// `IDLE`, or whether the files of the layers are being made.
    apart: Arc<AtomicU8>,
    /// Held while the sound file of the song is made, because two at once would write the same file.
    exporting: Arc<Mutex<()>>,
    /// The sound came back by itself, and the window does not know yet.
    is_back: Arc<AtomicBool>,
    /// Looks after the speaker, and after what should play on it.
    nurse: Arc<Mutex<(Nurse, Watch)>>,
    trouble: Arc<Mutex<trouble::Trouble>>,
    /// What the window was told of that last.
    told_trouble: Arc<Mutex<Option<String>>>,
    /// Where songs and settings are kept. Without a home there is none.
    folder: Option<Arc<Path>>,
}

impl App {
    pub fn start() -> Self {
        let wires = Arc::new(Wires::new());
        let (sound, wanted) = channel();
        speaker::keep_sound(Arc::clone(&wires), wanted, |wires, with| {
            audio::start(wires, with).map_err(|error| error.to_string())
        });
        let keyboards = Arc::default();
        let folder: Option<Arc<Path>> = deck_files::folder().ok().map(Arc::from);
        let (chosen, settings) = folder.as_deref().map_or_default(gear::read_or_soft);
        let is_in_the_way = settings.is_some();
        let trouble = trouble::Trouble {
            settings,
            ..trouble::Trouble::default()
        };
        let jobs = Arc::new(Mutex::new(Jobs::new(chosen.jobs.clone(), chosen.bend)));
        let is_locked = Arc::new(AtomicBool::new(chosen.is_locked));
        let beat = Beat::new(chosen.beat.clone(), Box::new(cables::Real));
        let app = Self {
            wires,
            keeper: Arc::default(),
            keyboards,
            kept: Arc::default(),
            saver: Arc::default(),
            listening: Arc::default(),
            trying: Arc::default(),
            sampling: Arc::default(),
            chosen: Arc::new(Mutex::new(chosen)),
            settings: Arc::new(Mutex::new(is_in_the_way)),
            gear_changed: Arc::default(),
            jobs,
            beat: Arc::new(beat),
            is_locked,
            show: Arc::default(),
            taps: Arc::default(),
            tapped: Arc::default(),
            pushed: Arc::default(),
            knobs_for: Arc::default(),
            sound,
            speaker: Arc::default(),
            problem: Arc::default(),
            apart: Arc::default(),
            exporting: Arc::default(),
            is_back: Arc::default(),
            nurse: Arc::default(),
            trouble: Arc::new(Mutex::new(trouble)),
            told_trouble: Arc::default(),
            folder,
        };
        app.share_beats();
        midi::listen(app.reach(), Arc::clone(&app.keyboards));
        if let Some(path) = std::env::var_os("SYNTH_DECK_PANEL") {
            midi::listen_to(path.into(), app.reach());
        }
        app.first_sound();
        let looking = app.clone();
        spawn(move || {
            loop {
                sleep(LOOK_EVERY);
                looking.look_for_sound();
            }
        });
        app
    }

    pub fn folder(&self) -> Result<&Path, String> {
        self.folder
            .as_deref()
            .ok_or_else(|| "no home folder".into())
    }

    pub fn look<T>(&self, at: impl FnOnce(&Recorder) -> T) -> T {
        at(locked(&self.keeper).recorder())
    }

    fn shown_song(&self) -> ShownSong {
        self.look(|recorder| recorder.into())
    }
}

#[cfg(test)]
mod faults;
#[cfg(test)]
mod in_time;
#[cfg(test)]
mod loop_length;
#[cfg(test)]
mod one_file;
#[cfg(test)]
mod rolls;
#[cfg(test)]
mod together;
