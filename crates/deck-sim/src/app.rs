mod beat;
#[cfg(test)]
mod pulls;
mod record;
pub mod sampler;
mod show;
mod speed;
mod stage;

use crate::apart::{self, ExportedApart};
use crate::audio::{self, Begin, Watch, Wires};
use crate::beat::{Beat, cables};
use crate::gear::{self, Chosen, Gear, Kind};
use crate::mic::{self, Catch, Microphone};
use crate::midi::{self, Reach};
use crate::pulse::Nurse;
use crate::shown::{ShownSong, Touch, Touched};
use deck_controls::{Does, Handle, Jobs, Midi};
use deck_core::{
    BEAT, Change, Event, Heard, LOUDEST, Layer, MixDial, NoteChange, Order, Sample, Solo, Song,
    Take, Taps, loudest,
};
use deck_files::disk::Place;
use deck_files::{CameOver, OLDER_SONGS, Older, OpenedSong, ROOM, SavedSong};
use deck_recorder::Keeper;
use deck_recorder::Recorder;
use serde::Serialize;
use std::hash::{BuildHasher, RandomState};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::thread::{Thread, park_timeout, sleep, spawn};
use std::time::{Duration, Instant, SystemTime};

const KEEP_EVERY: Duration = Duration::from_secs(2);
/// How often it looks for a speaker while there is no sound.
const LOOK_EVERY: Duration = Duration::from_secs(2);
const LISTEN_EVERY: Duration = Duration::from_millis(5);
/// The song plays while the microphone records. When it is quiet for so long, it won't play any more.
const LONGEST_WAIT: Duration = Duration::from_secs(10);
/// Every how many of those the picture of the sound is sent.
const DRAW_EVERY: u32 = 6;
/// Every how many of those the knobs of MIDI devices do their jobs. Each time is a step for the whole song.
const TURN_EVERY: u32 = 3;
/// The slowest and the fastest that a knob makes the song, as in the window.
const TEMPOS: (f32, f32) = (60.0, 180.0);

/// What goes on with the sound files of the layers. The last one still has to end before new ones begin.
const IDLE: u8 = 0;
const MAKING: u8 = 1;
const UNWANTED: u8 = 2;

/// What is said when the sound stops by itself.
const LOST: &str = "the sound stopped. Choose a speaker in Settings";

/// Why the microphone can't do something else.
const FOR_A_PAD: &str = "it records a sample now. End that first";

pub fn is_device() -> bool {
    std::env::var_os("SYNTH_DECK_DEVICE").is_some()
}

pub fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A microphone that is only tried, to see how loud it is.
#[derive(Default)]
struct Trying {
    microphone: Option<Microphone>,
    /// Somebody wants to try it, also while it still opens.
    is_wanted: bool,
    /// Goes up whenever that changes. One that was opened for an older turn is closed again.
    turn: u64,
}

impl Trying {
    fn begin(&mut self) -> u64 {
        self.end();
        self.is_wanted = true;
        self.turn
    }

    fn end(&mut self) {
        *self = Self {
            turn: self.turn + 1,
            ..Self::default()
        };
    }
}

/// A round of the loop that is being recorded from the microphone.
struct Listening {
    microphone: Microphone,
    catch: Catch,
    /// Somebody ended it early.
    ending: bool,
    /// When the song was last heard to play.
    playing: Instant,
}

/// How a round from the microphone ended.
enum Caught {
    Sound(Take),
    Silence,
}

/// Asks the sound thread to go on with another speaker.
struct Wanted {
    begin: Begin,
    tell: Sender<Result<(), String>>,
}

/// The song as it was last written down.
#[derive(Default)]
struct Kept {
    /// Nothing when it has to be written again.
    song: Option<Song>,
    /// Its name in the list of saved songs. From then on it saves itself.
    name: Option<String>,
    in_file: Option<InFile>,
    /// Why it has a new file, until somebody was told.
    beside: Option<String>,
    /// The song of the last time can't be read, and is still where the next one goes.
    is_in_the_way: bool,
}

/// The song as it is in its file in the list. While somebody plays, that is behind.
struct InFile {
    song: Song,
    /// Which sounds the file lacks.
    missing: Option<String>,
}

/// Two songs are also equal when a sound is only there in one of them.
fn is_same(one: &Song, other: &Song) -> bool {
    let samples = |song: &Song| -> Vec<_> {
        let samples = song.samples.iter();
        samples.map(|it| (it.is_missing(), it.is_changed)).collect()
    };
    let takes = |song: &Song| -> Vec<_> { song.takes().map(|it| it.sound.is_empty()).collect() };
    one == other && samples(one) == samples(other) && takes(one) == takes(other)
}

/// Why something can't be kept now, or could not be opened.
#[derive(Clone, Debug, Default, PartialEq)]
struct Trouble {
    /// How far the songs of an older version are.
    older: Option<String>,
    opening: Option<String>,
    song: Option<String>,
    /// Which recordings and samples of the open song can't be heard, or are not as they were.
    recording: Option<String>,
    settings: Option<String>,
}

impl Trouble {
    fn shown(&self) -> Option<String> {
        let Self {
            older,
            opening,
            song,
            recording,
            settings,
        } = self;
        [song, opening, recording, settings, older]
            .into_iter()
            .flatten()
            .next()
            .cloned()
    }
}

/// What somebody hears while the songs of an older version become one file each.
fn coming_over(count: usize) -> String {
    if count == 1 {
        return format!("Your song becomes one file. The old one goes in the folder {OLDER_SONGS}");
    }
    format!("Your {count} songs become one file each. The old ones go in the folder {OLDER_SONGS}")
}

/// What somebody has to know after that. What is wrong comes first.
fn came_over(over: &CameOver) -> Option<String> {
    let CameOver {
        count,
        missing,
        stays,
        without_room,
    } = over;
    let stays = stays.iter();
    let stays = stays.map(|(name, why)| format!("{name}.json stays as it is: {why}"));
    let room = match without_room {
        0 => None,
        1 => Some("A song stays as it is".to_owned()),
        count => Some(format!("{count} songs stay as they are")),
    };
    let room = room.map(|stays| {
        let most = ROOM >> 20;
        format!("{stays}, because the disk is nearly full. It needs {most} MB more than the songs")
    });
    let missing = missing.iter().map(|(name, what)| format!("{name}: {what}"));
    let done = match count {
        0 => None,
        1 => Some(format!(
            "Your song is one file now. The old one is in the folder {OLDER_SONGS}"
        )),
        count => Some(format!(
            "Your {count} songs are one file each now. The old ones are in the folder {OLDER_SONGS}"
        )),
    };
    let all = stays.chain(room).chain(missing).chain(done);
    deck_files::joined(all.map(Some))
}

/// The sound, the keyboards and the song that is being made.
#[derive(Clone)]
pub struct App {
    pub wires: Arc<Wires>,
    keeper: Arc<Mutex<Keeper>>,
    keyboards: Arc<Mutex<Vec<String>>>,
    kept: Arc<Mutex<Kept>>,
    /// Writes the song down every now and then.
    saver: Arc<OnceLock<Thread>>,
    listening: Arc<Mutex<Option<Listening>>>,
    trying: Arc<Mutex<Trying>>,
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
    sound: Sender<Wanted>,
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
    trouble: Arc<Mutex<Trouble>>,
    /// What the window was told of that last.
    told_trouble: Arc<Mutex<Option<String>>>,
    /// Where songs and settings are kept. Without a home there is none.
    folder: Option<Arc<Path>>,
}

impl App {
    pub fn start() -> Self {
        let wires = Arc::new(Wires::new());
        let (sound, wanted) = channel();
        keep_sound(Arc::clone(&wires), wanted, |wires, with| {
            audio::start(wires, with).map_err(|error| error.to_string())
        });
        let keyboards = Arc::default();
        let folder: Option<Arc<Path>> = deck_files::folder().ok().map(Arc::from);
        let (chosen, settings) = folder.as_deref().map_or_default(gear::read_or_soft);
        let is_in_the_way = settings.is_some();
        let trouble = Trouble {
            settings,
            ..Trouble::default()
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

    /// Without the speaker of the last time, there is still sound from the usual one.
    fn first_sound(&self) {
        *locked(&self.problem) = self.find_sound(&mut locked(&self.speaker)).err();
    }

    /// Goes on by itself when a speaker is there again, or for the first time.
    fn look_for_sound(&self) {
        let mut speaker = locked(&self.speaker);
        if self.problem().is_some() && self.find_sound(&mut speaker).is_ok() {
            *locked(&self.problem) = None;
            self.is_back.store(true, Ordering::Relaxed);
        }
    }

    /// Takes the speaker that somebody chose, or the one that worked last. It never goes to one that nobody
    /// heard before: not everybody wants to be heard when the headphones are pulled out.
    fn find_sound(&self, last: &mut Option<String>) -> Result<(), String> {
        let chosen = locked(&self.chosen).speaker.clone();
        let sound = self.sound_from(chosen.clone());
        if sound.is_err() && *last != chosen {
            return self.sound_from(last.clone());
        }
        sound.map(|()| *last = chosen)
    }

    fn sound_from(&self, speaker: Option<String>) -> Result<(), String> {
        let (tell, told) = channel();
        let song = {
            // No other song can come in between. A speaker that begins has the song, and nothing that was tried.
            let mut keeper = locked(&self.keeper);
            self.wires.forget_orders();
            keeper.end_trying();
            keeper.lend_as_now()
        };
        let volume = self.volume();
        let begin = Begin {
            speaker,
            song,
            volume,
        };
        let wanted = Wanted { begin, tell };
        self.sound.send(wanted).map_err(|error| error.to_string())?;
        told.recv().unwrap_or_else(|error| Err(error.to_string()))?;
        self.show_again();
        Ok(())
    }

    pub fn problem(&self) -> Option<String> {
        locked(&self.problem).clone()
    }

    /// What somebody has to know until it is over.
    pub fn trouble(&self) -> Option<String> {
        locked(&self.trouble).shown()
    }

    pub fn folder(&self) -> Result<&Path, String> {
        self.folder
            .as_deref()
            .ok_or_else(|| "no home folder".into())
    }

    pub fn gear(&self) -> Gear {
        let Chosen {
            speaker,
            microphone,
            ..
        } = locked(&self.chosen).clone();
        Gear {
            speakers: gear::all(Kind::Speaker),
            microphones: gear::all(Kind::Microphone),
            speaker,
            microphone,
            problem: self.problem(),
        }
    }

    /// Remembers what was chosen. It works until the app closes, also when it can't be written.
    fn remember_gear(&self, change: impl FnOnce(&mut Chosen)) {
        change(&mut locked(&self.chosen));
        self.gear_changed.store(true, Ordering::Relaxed);
        if let Ok(folder) = self.folder() {
            self.keep_gear_in(folder);
        }
    }

    pub fn volume(&self) -> f32 {
        locked(&self.chosen).volume
    }

    /// How loud everything is. A slider says this many times a second, so it is written down later.
    pub fn set_volume(&self, volume: f32) {
        if !volume.is_finite() {
            return;
        }
        let volume = volume.clamp(0.0, 1.0);
        locked(&self.chosen).volume = volume;
        self.wires.order(Order::Volume(volume));
        self.gear_changed.store(true, Ordering::Relaxed);
    }

    pub fn reach(&self) -> Reach {
        Reach {
            wires: Arc::clone(&self.wires),
            jobs: Arc::clone(&self.jobs),
            beat: Arc::clone(&self.beat),
        }
    }

    pub fn midi(&self) -> Midi {
        locked(&self.jobs).shown()
    }

    /// Gives this job to whatever is touched next on a MIDI device.
    pub fn learn(&self, job: Option<&str>) {
        self.reach().with_jobs(|jobs| jobs.learn(job));
    }

    pub fn forget(&self, handle: Option<&Handle>) {
        self.reach().with_jobs(|jobs| jobs.forget(handle));
    }

    /// Says what the buttons of the deck do. Some of that also works while the window hangs.
    pub fn buttons_do(&self, jobs: Vec<(String, String)>) {
        self.reach().with_jobs(|all| all.set_buttons(jobs));
    }

    pub fn reverse(&self, handle: &Handle) {
        self.reach().with_jobs(|jobs| jobs.reverse(handle));
    }

    /// How many half steps a keyboard bends the pitch from now on.
    pub fn bend(&self, notes: u8) {
        self.reach().with_jobs(|jobs| jobs.set_bend(notes));
    }

    /// Says which part the knobs of MIDI devices change from now on, or which layer.
    pub fn knobs_turn(&self, part: u8, layer: Option<usize>) {
        *locked(&self.knobs_for) = (part, layer);
    }

    /// Where the thing is now that a knob has as its job, from 0 to 1.
    fn place_of(&self, does: Does) -> f32 {
        let (part, layer) = *locked(&self.knobs_for);
        self.look(|recorder| {
            let song = recorder.song();
            let layer = layer.and_then(|at| song.layers.get(at));
            let own = layer.filter(|layer| !layer.waits_for_piano());
            let part = own.map_or_else(|| recorder.parts().get(usize::from(part)), Layer::voice);
            let levels = song.mix.levels;
            match does {
                Does::Volume => Some(self.volume()),
                Does::Level(MixDial::Fade) => Some(levels.fade),
                Does::Level(MixDial::One) => Some(levels.one),
                Does::Level(MixDial::Two) => Some(levels.two),
                Does::ThisSound => layer
                    .map(|layer| layer.volume / LOUDEST)
                    .or(part.map(|part| part.volume)),
                Does::Knob(knob) => part.and_then(|part| part.knobs.get(knob).copied()),
                Does::Shape(dial) => part.map(|part| part.shape.of(dial)),
                Does::Effect(dial) => Some(song.effects.of(dial)),
                Does::Speed => Some((song.tempo - TEMPOS.0) / (TEMPOS.1 - TEMPOS.0)),
                Does::Hold | Does::Tap | Does::Push(_) | Does::Command(_) => None,
            }
        })
        .unwrap_or_default()
        .clamp(0.0, 1.0)
    }

    fn waits_for_piano(&self, layer: usize) -> bool {
        self.look(|recorder| {
            let layer = recorder.song().layers.get(layer);
            layer.is_some_and(Layer::waits_for_piano)
        })
    }

    fn voice_with(&self, layer: usize, knob: u8, value: f32) -> Option<Change> {
        let voice = |recorder: &Recorder| recorder.song().layers.get(layer)?.voice().copied();
        let mut voice = self.look(voice)?;
        *voice.knobs.get_mut(usize::from(knob))? = value;
        let knob = Some(knob);
        Some(Change::Voice { layer, voice, knob })
    }

    /// Turns the thing that a knob has as its job.
    fn turn_to(&self, does: Does, value: f32, window: &impl Window) {
        let (part, layer) = *locked(&self.knobs_for);
        let with_sound = layer.filter(|at| !self.waits_for_piano(*at));
        let edit = |change| {
            if self.change(Order::Song, |recorder| recorder.edited(change)) {
                window.tell("song", self.shown_song());
            }
        };
        match does {
            Does::Volume => {
                self.set_volume(value);
                window.tell("volume", self.volume());
            }
            Does::Level(dial) => edit(Change::Mix { dial, value }),
            Does::Shape(_) if with_sound.is_some() => {}
            Does::ThisSound if layer.is_some() => edit(Change::Loudness {
                layer,
                volume: value * LOUDEST,
            }),
            Does::ThisSound => self.wires.order(Order::Play(Event::Volume { part, value })),
            Does::Knob(knob) => {
                let knob = knob as u8;
                if let Some(layer) = with_sound {
                    self.voice_with(layer, knob, value)
                        .into_iter()
                        .for_each(edit);
                } else {
                    self.wires
                        .order(Order::Play(Event::Knob { part, knob, value }));
                }
            }
            Does::Shape(dial) => self
                .wires
                .order(Order::Play(Event::Shape { part, dial, value })),
            Does::Effect(dial) => {
                edit(Change::Effect { dial, value });
                self.wires.order(Order::Play(Event::Effect { dial, value }));
            }
            Does::Speed => {
                let tempo = (TEMPOS.0 + value * (TEMPOS.1 - TEMPOS.0)).round();
                edit(Change::Tempo { tempo });
            }
            Does::Hold | Does::Tap | Does::Push(_) | Does::Command(_) => {}
        }
    }

    /// Does what the knobs of MIDI devices were turned for since the last time.
    fn turn_all(&self, window: &impl Window) {
        let turns = locked(&self.jobs).turns(|does| self.place_of(does));
        for (does, value) in turns {
            self.turn_to(does, value, window);
        }
    }

    /// Passes on which buttons were pressed, and who has which job when that changed.
    fn tell_jobs(&self, window: &impl Window) {
        let (presses, news) = {
            let mut jobs = locked(&self.jobs);
            let news = jobs
                .is_new()
                .then(|| (jobs.assigned(), jobs.bend(), jobs.shown()));
            (jobs.presses(), news)
        };
        for command in presses {
            window.tell(
                "control",
                Touch::now(Touched::Do {
                    command: command.id(),
                }),
            );
        }
        if let Some((assigned, bend, shown)) = news {
            let mut chosen = locked(&self.chosen);
            chosen.jobs = assigned;
            chosen.bend = bend;
            drop(chosen);
            self.gear_changed.store(true, Ordering::Relaxed);
            window.tell("midi", shown);
        }
    }

    /// When they can't be written now, the next time tries again.
    fn keep_gear_in<'a>(&self, place: impl Into<Place<'a>>) {
        let mut is_in_the_way = locked(&self.settings);
        if !self.gear_changed.swap(false, Ordering::Relaxed) {
            return;
        }
        // A copy, because every note that is played may ask for the volume meanwhile.
        let chosen = locked(&self.chosen).clone();
        let problem = write_gear(&mut is_in_the_way, place.into(), &chosen).err();
        self.gear_changed
            .fetch_or(problem.is_some(), Ordering::Relaxed);
        locked(&self.trouble).settings = problem.map(|error| format!("Settings not kept: {error}"));
    }

    /// Goes on with another speaker. The song stops. When it doesn't work, the old one is used again.
    pub fn use_speaker(&self, speaker: Option<String>) -> Result<(), String> {
        let mut last = locked(&self.speaker);
        if let Err(problem) = self.sound_from(speaker.clone()) {
            *locked(&self.problem) = self.find_sound(&mut last).err();
            return Err(problem);
        }
        last.clone_from(&speaker);
        *locked(&self.problem) = None;
        self.remember_gear(|chosen| chosen.speaker = speaker);
        Ok(())
    }

    /// The next recording is from this microphone. One that is being tried makes room for it.
    pub fn use_microphone(&self, microphone: Option<String>) -> Result<(), String> {
        self.remember_gear(|chosen| chosen.microphone = microphone);
        let is_trying = locked(&self.trying).is_wanted;
        if is_trying {
            self.try_microphone(true)?;
        }
        Ok(())
    }

    fn microphone(&self) -> Result<Microphone, String> {
        if cfg!(test) {
            return Err("a test never listens to a real microphone".into());
        }
        mic::open(locked(&self.chosen).microphone.clone())
    }

    /// Opens the microphone only to show how loud it is. Nothing of it is kept.
    pub fn try_microphone(&self, on: bool) -> Result<(), String> {
        if on {
            return self.try_with(|| self.microphone());
        }
        locked(&self.trying).end();
        Ok(())
    }

    /// Opening can take a second. When somebody wants something else meanwhile, it is closed again.
    fn try_with(&self, open: impl FnOnce() -> Result<Microphone, String>) -> Result<(), String> {
        if locked(&self.listening).is_some() {
            return Err("it is recording now".into());
        }
        if self.is_sampling() {
            return Err(FOR_A_PAD.into());
        }
        let turn = locked(&self.trying).begin();
        let opened = open();
        let mut trying = locked(&self.trying);
        if trying.turn != turn {
            return Ok(());
        }
        match opened {
            Ok(microphone) => {
                trying.microphone = Some(microphone);
                Ok(())
            }
            Err(problem) => {
                trying.end();
                Err(problem)
            }
        }
    }

    /// Says how loud the microphone was since the last time, or that it is gone.
    fn tell_loudness(&self, window: &impl Window) {
        let mut trying = locked(&self.trying);
        let Some(microphone) = trying.microphone.as_mut() else {
            return;
        };
        let is_lost = microphone.is_lost();
        let ear = &microphone.ear;
        let sound: Vec<f32> = std::iter::from_fn(|| ear.sound.pop()).collect();
        let loudest = loudest(&sound);
        window.tell("loudness", (!is_lost).then_some(loudest));
        if is_lost {
            trying.end();
        }
    }

    /// Brings back the song of the last time, and keeps it safe from now on.
    pub fn remember(&self) {
        let Some(folder) = self.folder.clone() else {
            return;
        };
        self.bring_back(&*folder);
        let (app, place) = (self.clone(), Arc::clone(&folder));
        spawn(move || app.bring_over(&*place));
        let app = self.clone();
        let saver = spawn(move || {
            app.catch_up(&*folder);
            loop {
                park_timeout(KEEP_EVERY);
                app.keep_in(&*folder);
                app.keep_gear_in(&*folder);
            }
        });
        self.saver.get_or_init(|| saver.thread().clone());
    }

    /// Has the song written down now, and not only when it is time again. Nobody waits for it.
    fn keep_soon(&self) {
        self.saver.get().into_iter().for_each(Thread::unpark);
    }

    /// Ends the recording. Nobody can play it a second time in the same way, so it is written down at once.
    pub fn finish(&self) -> ShownSong {
        let now = self.wires.position();
        let order = if self.look(Recorder::is_first_loop) {
            Order::Closed
        } else {
            Order::Song
        };
        let song = self.step(order, |recorder| self.with_ahead(recorder.finished(now)));
        self.keep_soon();
        song
    }

    /// Writes the song, the volume and the jobs down before the app closes.
    pub fn keep(&self) {
        self.beat.end();
        if let Ok(folder) = self.folder() {
            if let Err(problem) = self.keep_recording(folder.into()) {
                eprintln!("{problem}");
            }
            if let Err(problem) = self.close_in(folder) {
                eprintln!("{problem}");
            }
            if let Err(problem) = self.keep_live_changes(folder.into()) {
                eprintln!("{problem}");
            }
            if let Err(problem) = self.keep_show_changes(folder.into()) {
                eprintln!("{problem}");
            }
            self.keep_gear_in(folder);
        }
    }

    fn bring_back<'a>(&self, place: impl Into<Place<'a>>) {
        let place = place.into();
        let mut kept = locked(&self.kept);
        match deck_files::kept(place) {
            Ok(last) => {
                locked(&self.trouble)
                    .recording
                    .clone_from(&last.opened.news);
                let in_file = self.in_file(&last.opened);
                self.step(Order::Open, |recorder| recorder.opened(last.opened.song));
                *kept = Kept {
                    // From the file, it may not be what was written down the last time.
                    song: (in_file.is_none()).then(|| self.look(Recorder::to_save)),
                    in_file,
                    name: last.saved_as,
                    ..Kept::default()
                };
                self.take_over_current(&mut kept, place);
                return;
            }
            // It also fails when there is no song yet.
            Err(problem) if deck_files::has_kept(place) => {
                let aside = deck_files::set_aside(place);
                kept.is_in_the_way = aside.is_err();
                let whereabouts = aside.map_or_default(|name| format!(". It is now {name}"));
                locked(&self.trouble).opening = Some(format!(
                    "The last song could not be opened: {problem}{whereabouts}"
                ));
            }
            Err(_) => {}
        }
        kept.song = Some(self.look(Recorder::to_save));
    }

    /// The song of an older version is written down as this one does it. Only then the old file moves.
    fn take_over_current(&self, kept: &mut Kept, place: Place) {
        if !deck_files::has_only_current(place) {
            return;
        }
        let song = kept.song.take();
        if self.write(kept, place).is_ok() {
            // It stays where it is when this fails, and comes over later.
            let _ = deck_files::put_current_away(place);
        } else {
            kept.song = song;
        }
    }

    /// The app may have stopped before the file of a song in the list had everything.
    fn catch_up<'a>(&self, place: impl Into<Place<'a>>) {
        let mut kept = locked(&self.kept);
        if kept.name.is_none() {
            return;
        }
        if let Err(problem) = self.put_away(&mut kept, place.into()) {
            self.say_after_the_start(format!("Not saved: {problem}"));
        }
        self.say(kept.beside.take());
    }

    fn say_after_the_start(&self, text: String) {
        let mut trouble = locked(&self.trouble);
        trouble.opening = deck_files::joined([trouble.opening.take(), Some(text)]);
    }

    /// Something about the song that is open. It stays until somebody changes it.
    fn say(&self, text: Option<String>) {
        let mut trouble = locked(&self.trouble);
        trouble.recording = deck_files::joined([text, trouble.recording.take()]);
    }

    /// Makes one file of every song of an older version, one after the other. Somebody can go on meanwhile.
    fn bring_over<'a>(&self, place: impl Into<Place<'a>>) {
        let place = place.into();
        deck_files::tidy(place);
        let Older { ready, unreadable } = deck_files::older_songs(place);
        let mut over = CameOver::default();
        if !ready.is_empty() {
            locked(&self.trouble).older = Some(coming_over(ready.len()));
            over = deck_files::bring_all_over(place, &ready);
        }
        over.stays.extend(unreadable);
        locked(&self.trouble).older = None;
        if let Some(text) = came_over(&over) {
            self.say_after_the_start(text);
        }
    }

    /// The song is written down, and its file has everything too if it is in the list.
    fn close_in<'a>(&self, place: impl Into<Place<'a>>) -> Result<(), String> {
        let (mut kept, place) = (locked(&self.kept), place.into());
        if kept.name.is_some() {
            return self.put_away(&mut kept, place).map(drop);
        }
        self.write(&mut kept, place)
    }

    fn keep_in<'a>(&self, place: impl Into<Place<'a>>) {
        // When it can't be written now, the next time tries again.
        let _ = self.write(&mut locked(&self.kept), place.into());
    }

    /// Writes the song down when it changed, and lets everybody know when that did not work.
    fn write(&self, kept: &mut Kept, place: Place) -> Result<(), String> {
        let song = locked(&self.keeper).to_keep(self.wires.position());
        if kept.song.as_ref() == Some(&song) {
            // It is again as it was written.
            locked(&self.trouble).song = None;
            return Ok(());
        }
        let is_saved = (kept.in_file.as_ref()).is_some_and(|file| is_same(&file.song, &song));
        let written = make_way(kept, place)
            .and_then(|()| deck_files::keep(place, &song, kept.name.as_deref(), is_saved))
            .map_err(|error| error.to_string());
        let problem = written.as_ref().err();
        locked(&self.trouble).song = problem.map(|error| format!("Not saved: {error}"));
        written?;
        let mut trouble = locked(&self.trouble);
        trouble.opening = None;
        if kept.song.is_some() {
            // Somebody changed the song, so they have seen this.
            trouble.recording = None;
        }
        kept.song = Some(song);
        Ok(())
    }

    /// Puts the song that is being made in the list of saved ones, where it keeps itself from now on.
    /// Gives its name, or nothing when there is no song yet.
    fn put_away(&self, kept: &mut Kept, place: Place) -> Result<Option<String>, String> {
        if kept.name.is_none() && locked(&self.keeper).to_keep(None).is_empty() {
            return Ok(None);
        }
        // Without room for the file, the song is at least written down.
        self.write(kept, place)?;
        let song = kept.song.clone().unwrap_or_default();
        if (kept.in_file.as_ref()).is_some_and(|file| is_same(&file.song, &song)) {
            return Ok(kept.name.clone());
        }
        let saved = match &kept.name {
            Some(name) => deck_files::save(place, name, &song),
            None => deck_files::save_beside(place, None, &song),
        };
        let SavedSong {
            name,
            beside,
            missing,
        } = saved.map_err(|error| error.to_string())?;
        // From now on that is its file, also when the rest goes wrong.
        kept.name = Some(name.clone());
        kept.beside = beside.or(kept.beside.take());
        deck_files::keep(place, &song, Some(&name), true).map_err(|error| error.to_string())?;
        kept.in_file = Some(InFile { song, missing });
        Ok(kept.name.clone())
    }

    /// What the file of the song lacks since it was saved.
    pub fn missing_in_file(&self) -> Option<String> {
        locked(&self.kept).in_file.as_ref()?.missing.clone()
    }

    /// Saves the song, and gives its name and the song for its sound file.
    pub fn save_in<'a>(&self, place: impl Into<Place<'a>>) -> Result<(String, Song), String> {
        self.check_not_live()?;
        let mut kept = locked(&self.kept);
        let song = self.look(|recorder| recorder.to_save_at(self.wires.position()));
        if song.is_empty() {
            return Err("there is nothing in the song yet".into());
        }
        let name = self.put_away(&mut kept, place.into())?;
        self.say(kept.beside.take());
        name.map(|name| (name, song))
            .ok_or_else(|| "there is nothing in the song yet".into())
    }

    pub fn export_in(&self, folder: &Path) -> Result<String, String> {
        let _alone = locked(&self.exporting);
        let (name, song) = self.save_in(folder)?;
        deck_files::save_sound(folder, &name, song).map_err(|error| error.to_string())?;
        Ok(name)
    }

    /// The song whose layers are exported apart: all of it, or only the part that is open.
    pub fn song_apart(&self, whole: bool) -> Song {
        let song = self.look(|recorder| recorder.to_save_at(self.wires.position()));
        if whole { song } else { song.only_open() }
    }

    /// Saves the song, and then a sound file for each of its layers.
    pub fn export_apart_in(
        &self,
        folder: &Path,
        whole: bool,
        window: &impl Window,
    ) -> Result<ExportedApart, String> {
        self.check_not_live()?;
        if !self.go_apart(IDLE, MAKING) {
            return Err("the last ones are not ready yet".into());
        }
        let song = self.song_apart(whole);
        let saved = self.save_in(folder).and_then(|(name, _)| {
            apart::export(folder, &name, &song, |at, of| {
                window.tell("apart", (at, of));
                self.apart.load(Ordering::Relaxed) == MAKING
            })
            .map_err(|error| error.to_string())
        });
        self.apart.store(IDLE, Ordering::Relaxed);
        saved
    }

    pub fn stop_apart(&self) {
        self.go_apart(MAKING, UNWANTED);
    }

    fn go_apart(&self, from: u8, to: u8) -> bool {
        let order = Ordering::Relaxed;
        self.apart.compare_exchange(from, to, order, order).is_ok()
    }

    pub fn keyboards(&self) -> Vec<String> {
        locked(&self.keyboards).clone()
    }

    pub fn look<T>(&self, at: impl FnOnce(&Recorder) -> T) -> T {
        at(locked(&self.keeper).recorder())
    }

    fn shown_song(&self) -> ShownSong {
        self.look(|recorder| recorder.into())
    }

    /// Takes the next step with the song, and says whether it changed. The sound thread gets it before
    /// the lock is let go, so songs arrive in the order they were made.
    fn change(
        &self,
        order: fn(Arc<Song>) -> Order,
        step: impl FnOnce(Recorder) -> Recorder,
    ) -> bool {
        let mut keeper = locked(&self.keeper);
        let song = keeper.update(step);
        let is_new = song.is_some();
        if is_new && keeper.end_trying().is_some() {
            self.wires.order(Order::Stop);
        }
        song.into_iter()
            .map(order)
            .for_each(|order| self.wires.order(order));
        is_new
    }

    /// What was written ahead of the song is played by nobody twice. The sound thread has to know that first.
    pub fn with_ahead(&self, recorder: Recorder) -> Recorder {
        let ahead = recorder.ahead().iter().copied();
        ahead.for_each(|ahead| self.wires.order(Order::Ahead(ahead)));
        recorder
    }

    /// Takes the next step with the song, and gives what the window shows of it.
    pub fn step(
        &self,
        order: fn(Arc<Song>) -> Order,
        step: impl FnOnce(Recorder) -> Recorder,
    ) -> ShownSong {
        self.end_trying();
        self.change(order, step);
        self.shown_song()
    }

    /// Records what is played from now on. A robot begins again with the word that is chosen.
    pub fn begin_recording(&self) -> ShownSong {
        self.wires.order(Order::ChosenWords);
        self.step(Order::Song, Recorder::started)
    }

    /// Whoever wants to try something asks for this first, and then takes as long as it needs.
    pub fn ticket(&self) -> u64 {
        locked(&self.keeper).ticket()
    }

    /// Plays something else round and round, and leaves the song as it is. Says whether it plays, because
    /// something else may have been done since the ticket.
    pub fn try_out(&self, ticket: u64, other: Song) -> bool {
        let mut keeper = locked(&self.keeper);
        let Some(other) = keeper.try_out(ticket, other) else {
            return false;
        };
        self.wires.order(Order::Song(other));
        self.wires.order(Order::Run {
            count_in: false,
            whole: false,
        });
        true
    }

    /// Goes back to the song when something else was tried. It stands still then.
    pub fn end_trying(&self) {
        let mut keeper = locked(&self.keeper);
        if let Some(song) = keeper.end_trying() {
            self.wires.order(Order::Stop);
            self.wires.order(Order::Song(song));
        }
    }

    /// Begins or ends the song, and not what was only tried.
    ///
    /// While the deck follows another device that plays, it begins with the next bar of that.
    pub fn conduct(&self, order: Order) {
        self.conduct_at(order, Instant::now());
    }

    fn conduct_at(&self, order: Order, now: Instant) {
        self.end_trying();
        if let Some(order) = self.wait_for_the_beat(order, now) {
            self.wires.order(order);
        }
    }

    pub fn is_listening(&self) -> bool {
        locked(&self.listening).is_some()
    }

    /// Lets only this be heard of the song, or everything again. It changes nothing that is saved.
    pub fn solo(&self, solo: Option<Solo>) {
        self.end_trying();
        let mut keeper = locked(&self.keeper);
        if let Some(song) = keeper.solo(solo) {
            self.wires.order(Order::Song(song));
        }
    }

    /// Changes the song. One note that was added or changed is heard once.
    pub fn edit(&self, change: Change) -> Result<ShownSong, String> {
        self.check_change(change)?;
        self.end_trying();
        let before = self.look(|recorder| *recorder.parts());
        let back = self.look(|recorder| recorder.song().placed_anew(recorder.parts(), change));
        // The song may go on from another moment then, so what is held ends here.
        let now = matches!(change, Change::Bars { .. }).then(|| self.wires.position());
        let is_new = self.change(Order::Song, |recorder| match now {
            Some(now) => self.with_ahead(recorder.let_go(now)).edited(change),
            None => recorder.edited(change),
        });
        // It comes back with the moment of the song it was turned at.
        let turned = match change {
            Change::Effect { dial, value } => Some(Event::Effect { dial, value }),
            _ => None,
        };
        for event in back.into_iter().chain(turned) {
            self.wires.order(Order::Play(event));
        }
        // The deck plays the keys and pads with sounds of its own.
        for (part, (old, to)) in (0..).zip(before.into_iter().zip(self.look(|it| *it.parts()))) {
            if old != to {
                self.wires.order(Order::Play(Event::Part { part, to }));
            }
        }
        if is_new && let Change::Note { how } = change {
            self.hear(how);
        }
        Ok(self.shown_song())
    }

    /// Lets the note that this change is about be heard once, as it is now. It changes nothing.
    pub fn hear(&self, how: NoteChange) {
        let heard = self.look(|recorder| {
            let song = recorder.as_it_plays();
            let note = song.changed_note(how)?;
            Some((note, song.route_of_note(how)))
        });
        if let Some((note, route)) = heard {
            self.wires.order(Order::Hear(note, route));
        }
    }

    fn heard(&self, at: Option<i64>, event: Event, window: &impl Window) {
        self.heard_as(event, window, |recorder| recorder.heard(at, event));
    }

    fn heard_as(
        &self,
        event: Event,
        window: &impl Window,
        heard: impl FnOnce(Recorder) -> Recorder,
    ) {
        if self.change(Order::Song, |recorder| self.with_ahead(heard(recorder))) {
            window.tell("song", self.shown_song());
        }
        if matches!(event, Event::Effect { .. }) {
            return;
        }
        window.tell("live", event);
        if event.is_setting() {
            window.tell("parts", self.look(|recorder| *recorder.parts()));
        }
    }

    /// Follows what a held key or pad plays by itself. For the window it stays down, and only blinks.
    fn heard_again(&self, at: Option<i64>, event: Event, window: &impl Window) {
        let step = |recorder: Recorder| self.with_ahead(recorder.heard_again(at, event));
        if self.change(Order::Song, step) {
            window.tell("song", self.shown_song());
        }
        if let Event::NoteOn { part, note, .. } = event {
            window.tell("loop", (part, note));
        }
    }

    /// Records the next round of the loop.
    pub fn open_microphone(&self) -> Result<(), String> {
        self.check_lock()?;
        if self.problem().is_some() {
            return Err("the deck has no sound to sing along with".into());
        }
        if self.is_sampling() {
            return Err(FOR_A_PAD.into());
        }
        self.end_trying();
        locked(&self.trying).end();
        let microphone = self.microphone()?;
        self.listen_to(microphone);
        Ok(())
    }

    fn listen_to(&self, microphone: Microphone) {
        let ticks = self.look(|recorder| recorder.song().length());
        let catch = Catch::new(microphone.ear.sample_rate, ticks);
        let mut listening = locked(&self.listening);
        while self.wires.moments.pop().is_some() {}
        *listening = Some(Listening {
            microphone,
            catch,
            ending: false,
            playing: Instant::now(),
        });
    }

    /// Goes on with a saved song. The one that was being made is saved first, and stays when that fails.
    pub fn open_in<'a>(&self, place: impl Into<Place<'a>>, name: &str) -> Result<(), String> {
        let place = place.into();
        self.open_with(place, name, |known| {
            deck_files::open_beside(place, name, known)
        })
    }

    /// With what reads the song. It gets the samples that need not be read again.
    fn open_with(
        &self,
        place: Place,
        name: &str,
        read: impl Fn(&[Sample]) -> deck_files::Result<OpenedSong>,
    ) -> Result<(), String> {
        let read = |known: &[Sample]| read(known).map_err(|error| error.to_string());
        self.check_leaving()?;
        let mut kept = locked(&self.kept);
        self.put_away(&mut kept, place)?;
        let mut opened = read(&[])?;
        // Reading can take seconds, and what was changed meanwhile belongs to the old song.
        let before = kept.song.clone();
        self.put_away(&mut kept, place)?;
        if kept.name.as_deref() == Some(name) && kept.song != before {
            opened = read(&opened.song.samples)?;
        }
        let in_file = self.in_file(&opened);
        self.go_on_with(opened.song);
        locked(&self.trouble).recording = opened.news;
        self.say(kept.beside.take());
        *kept = Kept {
            name: Some(name.to_owned()),
            in_file,
            is_in_the_way: kept.is_in_the_way,
            ..Kept::default()
        };
        Ok(())
    }

    /// Begins another song with the same sounds and speed. The old one is saved first, and stays when
    /// that fails. Gives the name of the old one, if there was anything in it.
    pub fn begin_in<'a>(&self, place: impl Into<Place<'a>>) -> Result<Option<String>, String> {
        self.check_leaving()?;
        let mut kept = locked(&self.kept);
        let old = self.put_away(&mut kept, place.into())?;
        self.go_on_by(Recorder::begun);
        self.say(kept.beside.take());
        *kept = Kept {
            is_in_the_way: kept.is_in_the_way,
            ..Kept::default()
        };
        Ok(old)
    }

    /// What the song will be when it is opened, as it is compared later.
    fn in_file(&self, opened: &OpenedSong) -> Option<InFile> {
        let to_save = |now: &Recorder| now.clone().opened(opened.song.clone()).to_save();
        opened.is_saved.then(|| InFile {
            song: self.look(to_save),
            missing: opened.missing.clone(),
        })
    }

    fn go_on_with(&self, song: Song) {
        self.go_on_by(|recorder| recorder.opened(song));
    }

    /// What the microphone was recording belonged to the old song.
    fn go_on_by(&self, step: impl FnOnce(Recorder) -> Recorder) {
        let mut listening = locked(&self.listening);
        *listening = None;
        locked(&self.trouble).recording = None;
        self.solo(None);
        self.step(Order::Open, step);
        let mut keeper = locked(&self.keeper);
        if keeper.is_live() {
            // The show goes on with this one.
            keeper.begin_live();
        }
    }

    /// Ends the round early, with what was heard until now.
    pub fn close_microphone(&self) {
        if let Some(listening) = locked(&self.listening).as_mut() {
            listening.ending = true;
        }
    }

    /// Follows the microphone, and gives what it recorded when the round is over.
    fn listen(&self, place: &mut Option<Listening>) -> Option<Caught> {
        let Listening {
            microphone,
            catch,
            ending,
            playing,
        } = place.as_mut()?;
        let is_lost = microphone.is_lost();
        let ear = &microphone.ear;
        catch.fit(self.look(|recorder| recorder.song().length()));
        let seconds_per_tick = 60.0 / (f64::from(self.tempo()) * BEAT as f64);
        while let Some(seen) = self.wires.moments.pop() {
            catch.follow(seen, seconds_per_tick);
            *playing = Instant::now();
        }
        let sound: Vec<f32> = std::iter::from_fn(|| ear.sound.pop()).collect();
        catch.hear(ear.began.get().copied(), sound);
        let is_cut_off = is_lost || playing.elapsed() > LONGEST_WAIT;
        if !*ending && !is_cut_off && !catch.is_done() {
            return None;
        }
        let take = catch.take(new_number(SystemTime::now()));
        let caught = take.map_or(Caught::Silence, Caught::Sound);
        *place = None;
        Some(caught)
    }

    /// Adds a finished round to the song. No other song can be opened in between.
    fn catch_round(&self, window: &impl Window) {
        let mut listening = locked(&self.listening);
        match self.listen(&mut listening) {
            Some(Caught::Sound(take)) => {
                let song = self.step(Order::Song, |recorder| recorder.with_take(take));
                self.keep_soon();
                window.tell("song", song);
                window.tell("microphone", true);
            }
            Some(Caught::Silence) => window.tell("microphone", false),
            None => {}
        }
    }

    /// Says that there is no sound any more, or that it is back. Each once.
    fn tell_lost(&self, window: &impl Window) {
        if self.is_back.swap(false, Ordering::Relaxed) {
            window.tell("lost", None::<&str>);
        }
        let pulse = &self.wires.pulse;
        let (complaint, is_lost) = {
            let (nurse, _) = &mut *locked(&self.nurse);
            let now = Instant::now();
            (nurse.complaint(pulse, now), nurse.is_lost(pulse, now))
        };
        if let Some(complaint) = complaint {
            eprintln!("sound: {complaint}");
        }
        if is_lost {
            self.wires.stopped();
            // That is part of the news.
            self.wires.want(false);
            *locked(&self.problem) = Some(LOST.to_owned());
            window.tell("lost", LOST);
        }
    }

    /// Says that nothing plays, though the window began something. It only remembers what was pressed.
    fn tell_stopped(&self, window: &impl Window) {
        let problem = self.problem();
        let has_stopped = {
            let (_, watch) = &mut *locked(&self.nurse);
            watch.has_stopped(&self.wires, problem.is_some())
        };
        if has_stopped {
            window.tell("stopped", problem);
        }
    }

    fn tell_trouble(&self, window: &impl Window) {
        let trouble = self.trouble();
        let mut told = locked(&self.told_trouble);
        if *told != trouble {
            window.tell("trouble", trouble.clone());
            *told = trouble;
        }
    }

    /// Passes on everything that happened since the last time.
    pub fn pass_on(&self, window: &impl Window) {
        self.tell_lost(window);
        self.tell_trouble(window);
        self.catch_round(window);
        while let Some(led) = self.beat.news.pop() {
            window.tell("led", led);
        }
        if let Some(beat) = self.beat.told() {
            window.tell("beat", beat);
        }
        while let Some(what) = self.wires.heard.pop() {
            match what {
                Heard::Live { at, event } => self.heard(at, event, window),
                Heard::Turned { at, event, chosen } => self.heard_as(event, window, |recorder| {
                    recorder.turned_from(chosen, at, event)
                }),
                Heard::Again { at, event } => self.heard_again(at, event, window),
                Heard::Key { note } => window.tell("key", note),
                Heard::Loop { part, note } => window.tell("loop", (part, note)),
                Heard::Step { step } => window.tell("step", step),
                Heard::Place { place } => window.tell("place", place),
                Heard::Waiting { place } => window.tell("waiting", place),
                Heard::Arrived { place } => self.arrived(place, window),
                Heard::Stopped { at } => {
                    if self.change(Order::Song, |recorder| recorder.let_go(Some(at))) {
                        window.tell("song", self.shown_song());
                    }
                }
                Heard::End => {
                    self.wires.want(false);
                    window.tell("end", ());
                    self.song_ended();
                }
                Heard::Ready { number } => self.next_is(number),
                Heard::SongWaits { on } => self.song_waits(on),
                Heard::Changed { number } => self.changed_to(number, window),
            }
        }
        self.tell_stopped(window);
        while let Some(control) = self.wires.controls.pop() {
            window.tell("control", Touch::now(control));
        }
        self.tell_jobs(window);
        self.tap_all(window);
        self.let_go_of_push(Instant::now());
        self.tell_show(window);
    }

    /// Keeps the window up to date from now on.
    pub fn follow(self, window: impl Window) {
        spawn(move || {
            for turn in (0..DRAW_EVERY).cycle() {
                self.pass_on(&window);
                if turn % TURN_EVERY == 0 {
                    self.turn_all(&window);
                }
                if turn == 0 {
                    self.tell_loudness(&window);
                    self.tell_sampling(&window);
                    let drawing: Vec<f32> =
                        std::iter::from_fn(|| self.wires.drawing.pop()).collect();
                    window.tell("drawing", drawing);
                }
                sleep(LISTEN_EVERY);
            }
        });
    }
}

/// For a new recording. It is by chance, from the system: a deck without a battery begins with the same time
/// after every power cut, and a number that is used again would bring back another recording.
fn new_number(now: SystemTime) -> u64 {
    RandomState::new().hash_one(now)
}

/// Moves a song that can't be read out of the way before another one takes its place.
fn make_way(kept: &mut Kept, place: Place) -> Result<(), Box<dyn std::error::Error>> {
    if kept.is_in_the_way && deck_files::has_kept(place) {
        deck_files::set_aside(place)?;
    }
    kept.is_in_the_way = false;
    Ok(())
}

/// The same for the settings.
fn write_gear(
    is_in_the_way: &mut bool,
    place: Place,
    chosen: &Chosen,
) -> Result<(), Box<dyn std::error::Error>> {
    if *is_in_the_way {
        gear::set_aside(place)?;
    }
    *is_in_the_way = false;
    gear::write(place, chosen)
}

#[cfg(test)]
impl App {
    /// An app without a sound card, keyboards or a folder.
    pub fn quiet() -> Self {
        Self {
            wires: Arc::new(Wires::new()),
            keeper: Arc::default(),
            keyboards: Arc::default(),
            kept: Arc::default(),
            saver: Arc::default(),
            listening: Arc::default(),
            trying: Arc::default(),
            sampling: Arc::default(),
            chosen: Arc::default(),
            settings: Arc::default(),
            gear_changed: Arc::default(),
            jobs: Arc::default(),
            beat: Arc::new(Beat::new(
                crate::beat::ChosenBeat::default(),
                Box::new(cables::pretend::NoSockets),
            )),
            is_locked: Arc::default(),
            show: Arc::default(),
            taps: Arc::default(),
            tapped: Arc::default(),
            pushed: Arc::default(),
            knobs_for: Arc::default(),
            sound: channel().0,
            speaker: Arc::default(),
            problem: Arc::default(),
            is_back: Arc::default(),
            nurse: Arc::default(),
            trouble: Arc::default(),
            apart: Arc::default(),
            exporting: Arc::default(),
            told_trouble: Arc::default(),
            folder: None,
        }
    }

    /// With pretend devices to send the beat to.
    pub fn quiet_with(sockets: impl cables::Sockets + 'static) -> Self {
        let chosen = crate::beat::ChosenBeat::default();
        Self {
            beat: Arc::new(Beat::new(chosen, Box::new(sockets))),
            ..Self::quiet()
        }
    }

    pub fn quiet_in(folder: &Path) -> Self {
        Self {
            folder: Some(folder.into()),
            ..Self::quiet()
        }
    }

    /// The deck of this app, for a pretend sound card.
    pub fn speakers<H: deck_core::Helper>(
        &self,
        (rate, channels): (u32, u16),
        helper: H,
    ) -> audio::Speakers<H> {
        let song = locked(&self.keeper).lend_as_now();
        audio::Speakers::new(deck_core::Deck::new(rate, song, helper), rate, channels)
    }

    /// Does something while somebody else holds every lock there is.
    pub fn while_locked<T>(&self, then: impl FnOnce() -> T) -> T {
        let Self {
            wires: _,
            saver: _,
            keeper,
            keyboards,
            kept,
            listening,
            trying,
            sampling,
            chosen,
            settings,
            gear_changed: _,
            jobs,
            beat,
            is_locked: _,
            show,
            taps,
            tapped,
            pushed,
            knobs_for,
            sound: _,
            speaker,
            problem,
            is_back: _,
            nurse,
            trouble,
            told_trouble,
            apart: _,
            exporting,
            folder: _,
        } = self;
        let _all = (
            (locked(keeper), locked(keyboards), locked(kept)),
            (locked(listening), locked(trying), locked(chosen)),
            (locked(jobs), locked(problem), locked(trouble)),
            (locked(told_trouble), locked(speaker), locked(sampling)),
            (
                locked(nurse),
                locked(show),
                locked(taps),
                locked(tapped),
                locked(pushed),
                locked(knobs_for),
                locked(settings),
                locked(exporting),
            ),
        );
        beat.while_locked(then)
    }
}

/// Whoever is told what the deck does.
pub trait Window: Send + 'static {
    fn tell(&self, what: &str, details: impl Serialize + Clone);
}

impl<R: tauri::Runtime> Window for tauri::AppHandle<R> {
    fn tell(&self, what: &str, details: impl Serialize + Clone) {
        // It only fails while the window is closing.
        let _ = tauri::Emitter::emit(self, what, details);
    }
}

/// Keeps the sound on a thread of its own, because not every system lets it move.
fn keep_sound<S>(
    wires: Arc<Wires>,
    asked: Receiver<Wanted>,
    start: impl Fn(&Arc<Wires>, Begin) -> Result<S, String> + Send + 'static,
) {
    spawn(move || {
        let mut playing: Option<S> = None;
        for Wanted { begin, tell } in asked {
            // Two at once would both take what is played.
            drop(playing.take());
            wires.stopped();
            wires.pulse.begin();
            let _ = tell.send(start(&wires, begin).map(|stream| {
                playing = Some(stream);
            }));
        }
    });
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

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::audio::Moment;
    use crate::mic::Ear;
    use deck_core::{Output, Source, Speakers, StripDial};
    use deck_files::Saved;
    use deck_panel::{Button, Control};
    use serde_json::{Value, json};
    use std::path::PathBuf;
    use std::sync::Barrier;
    use std::thread;
    use std::time::Instant;
    use std::time::UNIX_EPOCH;

    pub(crate) fn quiet() -> App {
        App::quiet()
    }

    #[derive(Clone, Default)]
    struct Notebook(Arc<Mutex<Vec<(String, Value)>>>);

    impl Window for Notebook {
        fn tell(&self, what: &str, details: impl Serialize + Clone) {
            let details = serde_json::to_value(details).unwrap();
            locked(&self.0).push((what.to_owned(), details));
        }
    }

    fn told(app: &App, happened: impl IntoIterator<Item = Heard>) -> Vec<(String, Value)> {
        for what in happened {
            app.wires.heard.force_push(what);
        }
        let window = Notebook::default();
        app.pass_on(&window);
        // The time is another one at every start.
        let mut told = locked(&window.0).clone();
        for (what, how) in &mut told {
            if what == "control" {
                let at = how.as_object_mut().unwrap().remove("at");
                assert!(at.is_some_and(|at| at.as_u64() > Some(1_700_000_000_000)));
            }
        }
        told
    }

    fn names(told: &[(String, Value)]) -> Vec<&str> {
        told.iter().map(|(what, _)| what.as_str()).collect()
    }

    /// Says something else to the app while the files are made.
    #[derive(Clone)]
    struct Impatient(App, PathBuf, fn(&App, &Path));

    impl Window for Impatient {
        fn tell(&self, _: &str, _: impl Serialize + Clone) {
            (self.2)(&self.0, &self.1);
        }
    }

    #[test]
    fn the_files_of_the_layers_can_be_stopped_and_are_never_made_twice_at_once() {
        let place = tempfile::tempdir().unwrap();
        let app = quiet();
        let step = Change::Step {
            part: 1,
            step: 0,
            note: Some(33),
        };
        assert!(
            app.export_apart_in(place.path(), true, &Notebook::default())
                .is_err()
        );
        app.edit(step).unwrap();
        let ask = |then| Impatient(app.clone(), place.path().to_owned(), then);
        let again = ask(|app, place| {
            let other = app.export_apart_in(place, true, &Notebook::default());
            assert_eq!(other.unwrap_err(), "the last ones are not ready yet");
        });
        assert!(app.export_apart_in(place.path(), true, &again).is_ok());
        let stopped = ask(|app, place| {
            app.stop_apart();
            // Also when it is asked for again right away.
            assert!(
                app.export_apart_in(place, true, &Notebook::default())
                    .is_err()
            );
        });
        assert!(app.export_apart_in(place.path(), true, &stopped).is_err());
        // To stop what is over does nothing to the next one.
        app.stop_apart();
        let window = Notebook::default();
        assert!(app.export_apart_in(place.path(), false, &window).is_ok());
        assert_eq!(*locked(&window.0), [("apart".to_owned(), json!([1, 1]))]);
    }

    #[test]
    fn a_changed_song_goes_to_the_sound_and_the_window() {
        let app = quiet();
        let shown = app.step(Order::Song, |recorder| {
            recorder.edited(Change::Bars { bars: 4 })
        });
        assert_eq!(shown, app.shown_song());
        assert!(matches!(app.wires.orders.pop(), Some(Order::Song(song)) if song.bars == 4));
    }

    #[test]
    fn a_note_is_heard_when_it_is_added_or_changed_and_not_while_recording() {
        let app = quiet();
        let edit = |note| {
            let (part, step) = (1, 0);
            let how = NoteChange::Step { part, step, note };
            app.edit(Change::Note { how }).unwrap();
            std::iter::from_fn(|| app.wires.orders.pop())
                .filter_map(|order| match order {
                    Order::Hear(note, _) => Some(note.note),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(edit(33), [33]);
        assert_eq!(edit(34), [34]);
        assert_eq!(edit(34), [] as [u8; 0]);
        app.step(Order::Song, Recorder::started);
        assert_eq!(edit(35), [] as [u8; 0]);
    }

    #[test]
    fn a_note_that_was_played_by_hand_is_added_without_a_second_sound() {
        let app = quiet();
        app.edit(Change::NewLayer).unwrap();
        let how = NoteChange::Write {
            layer: 0,
            at: 0,
            length: 240,
            part: 0,
            note: 60,
            loudness: 0.4,
        };
        let shown = app.edit(Change::Note { how }).unwrap();
        assert_ne!(shown, quiet().shown_song());
        let mut orders = std::iter::from_fn(|| app.wires.orders.pop());
        assert!(orders.all(|order| matches!(order, Order::Song(_))));
    }

    #[test]
    fn a_note_that_is_only_heard_stays_as_it_is() {
        let app = quiet();
        let (part, step) = (1, 15);
        let how = |note| NoteChange::Step { part, step, note };
        let shown = app.edit(Change::Note { how: how(33) }).unwrap();
        std::iter::from_fn(|| app.wires.orders.pop()).for_each(drop);
        app.hear(how(90));
        assert!(matches!(app.wires.orders.pop(), Some(Order::Hear(note, _)) if note.note == 33));
        app.hear(NoteChange::Step {
            part,
            step: 16,
            note: 33,
        });
        assert!(app.wires.orders.pop().is_none());
        assert_eq!(app.shown_song(), shown);
    }

    #[test]
    fn the_song_and_its_sounds_are_there_again_after_a_restart() {
        let place = tempfile::tempdir().unwrap();
        let app = quiet();
        app.bring_back(place.path());
        app.keep_in(place.path());
        assert!(deck_files::kept(place.path()).is_err());
        app.step(Order::Song, |recorder| {
            recorder
                .edited(Change::Bars { bars: 4 })
                .heard(None, Event::Sound { part: 0, sound: 7 })
        });
        app.keep_in(place.path());

        let later = quiet();
        later.bring_back(place.path());
        let song = later.look(Recorder::to_save);
        assert_eq!((song.bars, song.parts[0].sound), (4, 7));
        assert!(matches!(later.wires.orders.pop(), Some(Order::Open(_))));
    }

    #[test]
    fn a_damaged_song_is_not_written_over_by_the_next_one() {
        let place = tempfile::tempdir().unwrap();
        let damaged = "{\"tempo\":100.0, half a song";
        std::fs::write(place.path().join("current.json"), damaged).unwrap();
        let app = quiet();
        app.bring_back(place.path());
        app.step(Order::Song, |recorder| {
            recorder.edited(Change::Bars { bars: 4 })
        });
        app.keep_in(place.path());
        assert_eq!(deck_files::kept(place.path()).unwrap().opened.song.bars, 4);
        let texts: Vec<String> = std::fs::read_dir(place.path())
            .unwrap()
            .map(|file| std::fs::read_to_string(file.unwrap().path()).unwrap())
            .collect();
        assert_eq!(texts.len(), 2);
        assert!(texts.iter().any(|text| text == damaged));
    }

    #[test]
    fn a_song_that_could_not_be_written_is_tried_again() {
        let place = tempfile::tempdir().unwrap();
        let folder = place.path().join("songs");
        std::fs::write(&folder, "in the way").unwrap();
        let app = quiet();
        app.step(Order::Song, |recorder| {
            recorder.edited(Change::Bars { bars: 4 })
        });
        app.keep_in(&folder);
        assert!(deck_files::kept(&folder).is_err());
        std::fs::remove_file(&folder).unwrap();
        app.keep_in(&folder);
        assert_eq!(deck_files::kept(&folder).unwrap().opened.song.bars, 4);
    }

    fn with_bars(app: &App, bars: u8) {
        app.step(Order::Song, |recorder| {
            recorder.edited(Change::Bars { bars })
        });
    }

    fn with_beat(app: &App) {
        let (part, step, note) = (1, 0, Some(33));
        app.step(Order::Song, |recorder| {
            recorder.edited(Change::Step { part, step, note })
        });
    }

    #[test]
    fn a_saved_song_keeps_later_changes_by_itself_also_after_a_restart() {
        let place = tempfile::tempdir().unwrap();
        let app = quiet();
        with_beat(&app);
        let (name, _) = app.save_in(place.path()).unwrap();
        with_bars(&app, 4);
        app.keep_in(place.path());
        // Only the small file is written while somebody plays.
        assert_eq!(deck_files::open(place.path(), &name).unwrap().bars, 2);

        let later = quiet();
        later.bring_back(place.path());
        later.catch_up(place.path());
        assert_eq!(deck_files::open(place.path(), &name).unwrap().bars, 4);
        with_bars(&later, 8);
        later.close_in(place.path()).unwrap();
        assert_eq!(deck_files::open(place.path(), &name).unwrap().bars, 8);
        assert_eq!(later.save_in(place.path()).unwrap().0, name);
        assert_eq!(deck_files::names(place.path(), Saved::Song), [name]);
    }

    #[test]
    fn exports_at_the_same_moment_all_end_in_a_whole_sound_file() {
        let place = tempfile::tempdir().unwrap();
        let app = quiet();
        with_beat(&app);
        let name = app.export_in(place.path()).unwrap();
        let file = place.path().join(format!("{name}.wav"));
        let whole = std::fs::read(&file).unwrap();
        for _ in 0..10 {
            let start = Barrier::new(4);
            let export = || {
                start.wait();
                app.export_in(place.path())
            };
            let made: Vec<_> = thread::scope(|scope| {
                let all: Vec<_> = (0..4).map(|_| scope.spawn(export)).collect();
                all.into_iter().map(|one| one.join().unwrap()).collect()
            });
            assert!(made.iter().all(|one| *one == Ok(name.clone())), "{made:?}");
            assert!(std::fs::read(&file).unwrap() == whole);
        }
    }

    #[test]
    fn another_song_never_replaces_one_that_was_not_saved() {
        let place = tempfile::tempdir().unwrap();
        let app = quiet();
        with_beat(&app);
        with_bars(&app, 4);
        let first = app.begin_in(place.path()).unwrap().unwrap();
        assert!(app.look(|recorder| recorder.song().is_empty() && !recorder.can_undo()));
        with_beat(&app);
        with_bars(&app, 8);
        app.open_in(place.path(), &first).unwrap();
        assert_eq!(app.look(|recorder| recorder.song().bars), 4);
        let songs = deck_files::names(place.path(), Saved::Song);
        let bars = songs
            .iter()
            .map(|name| deck_files::open(place.path(), name).unwrap().bars);
        assert_eq!(bars.collect::<Vec<_>>(), [8, 4]);
    }

    #[test]
    fn what_is_changed_while_a_song_opens_is_not_lost() {
        let place = tempfile::tempdir().unwrap();
        let app = quiet();
        let open = |name: &str| {
            let is_first = AtomicBool::new(true);
            let read = |known: &[Sample]| {
                let song = deck_files::open_beside(place.path().into(), name, known);
                if is_first.swap(false, Ordering::Relaxed) {
                    with_bars(&app, 8);
                }
                song
            };
            app.open_with(place.path().into(), name, read).unwrap();
        };
        let bars = |name: &str| deck_files::open(place.path(), name).unwrap().bars;
        with_beat(&app);
        with_bars(&app, 4);
        let first = app.begin_in(place.path()).unwrap().unwrap();
        with_beat(&app);
        let (second, _) = app.save_in(place.path()).unwrap();
        open(&first);
        assert_eq!((bars(&first), bars(&second)), (4, 8));
        assert_eq!(app.look(|recorder| recorder.song().bars), 4);
        // The same song again, as it is by then.
        open(&first);
        assert_eq!(bars(&first), 8);
        assert_eq!(app.look(|recorder| recorder.song().bars), 8);
    }

    #[test]
    fn a_new_song_does_not_empty_the_saved_one_and_an_empty_one_is_not_kept() {
        let place = tempfile::tempdir().unwrap();
        let app = quiet();
        assert_eq!(app.begin_in(place.path()).unwrap(), None);
        assert!(app.save_in(place.path()).is_err());
        assert_eq!(
            deck_files::names(place.path(), Saved::Song),
            Vec::<String>::new()
        );
        with_beat(&app);
        let (name, song) = app.save_in(place.path()).unwrap();
        app.begin_in(place.path()).unwrap();
        app.keep_in(place.path());
        assert_eq!(deck_files::open(place.path(), &name).unwrap(), song);
        assert_eq!(deck_files::names(place.path(), Saved::Song), [name]);
    }

    #[test]
    fn a_song_that_can_not_be_put_away_or_opened_leaves_everything_as_it_is() {
        let place = tempfile::tempdir().unwrap();
        let folder = place.path().join("songs");
        let app = quiet();
        with_beat(&app);
        let song = app.look(Recorder::to_save);
        std::fs::write(&folder, "in the way").unwrap();
        assert!(app.begin_in(&folder).is_err());
        assert!(app.open_in(&folder, "song-1").is_err());
        assert_eq!(app.look(Recorder::to_save), song);
        std::fs::remove_file(&folder).unwrap();
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(folder.join("song-1.json"), "{ half").unwrap();
        assert!(app.open_in(&folder, "song-1").is_err());
        assert_eq!(app.look(Recorder::to_save), song);
        with_bars(&app, 8);
        app.keep_in(&folder);
        let text = std::fs::read_to_string(folder.join("song-1.json")).unwrap();
        assert_eq!(text, "{ half");
        assert_eq!(deck_files::names(&folder, Saved::Song).len(), 2);
    }

    /// An open microphone that hears this from now on, for one round.
    fn heard_by(app: &App, level: f32) -> Vec<(String, Value)> {
        let ear = Arc::new(Ear::new(8_000));
        app.listen_to(Microphone::pretend(Arc::clone(&ear)));
        assert_eq!(names(&told(app, [])), Vec::<&str>::new());
        let now = Instant::now();
        ear.began.set(now).unwrap();
        app.wires.moments.force_push(Moment {
            heard: now,
            tick: 0,
        });
        // Two bars at 100 beats per minute are 4.8 seconds.
        (0..5)
            .flat_map(|_| {
                for _ in 0..8_000 {
                    ear.sound.push(level).unwrap();
                }
                told(app, [])
            })
            .collect()
    }

    fn record_note(app: &App) {
        let note = Event::NoteOn {
            part: 0,
            note: 60,
            velocity: 0.8,
        };
        let end = Event::NoteOff { part: 0, note: 60 };
        app.step(Order::Song, Recorder::started);
        app.step(Order::Song, |recorder| {
            recorder.heard(Some(0), note).heard(Some(40), end)
        });
    }

    fn wait_until_written(place: &Path, song: &Song) {
        let begin = Instant::now();
        while deck_files::kept(place).map_or(true, |kept| kept.opened.song != *song) {
            assert!(begin.elapsed() < 3 * KEEP_EVERY, "it is never written");
            sleep(Duration::from_millis(5));
        }
    }

    impl App {
        /// What is in the file after the song was written down.
        fn keep_and_look(&self, place: &Path) -> Song {
            self.keep_in(place);
            deck_files::kept(place).unwrap().opened.song
        }
    }

    /// How long it takes until the song is written down that this makes. The first time that it is written by
    /// itself is after `KEEP_EVERY`.
    fn written_after(make: impl FnOnce(&App)) -> Duration {
        let place = tempfile::tempdir().unwrap();
        let app = App::quiet_in(place.path());
        let begin = Instant::now();
        app.remember();
        make(&app);
        let song = app.look(Recorder::to_save);
        assert!(!song.is_empty());
        wait_until_written(place.path(), &song);
        begin.elapsed()
    }

    #[test]
    fn what_was_recorded_is_written_down_as_soon_as_it_ends() {
        let time = written_after(|app| {
            record_note(app);
            app.finish();
        });
        assert!(time < KEEP_EVERY, "it took {time:?}");
    }

    /// It is written every two seconds, and what was only begun is not worth more.
    #[test]
    fn a_song_that_is_not_in_the_list_has_nothing_to_catch_up_with() {
        let place = tempfile::tempdir().unwrap();
        let app = App::quiet_in(place.path());
        app.bring_back(place.path());
        record_note(&app);
        app.catch_up(place.path());
        assert!(deck_files::kept(place.path()).is_err());
    }

    /// A slow disk holds the writing up for as long as it takes.
    #[test]
    fn a_recording_ends_without_waiting_for_the_disk() {
        let place = tempfile::tempdir().unwrap();
        let app = App::quiet_in(place.path());
        app.remember();
        record_note(&app);
        let writing = locked(&app.kept);
        let (done, is_done) = channel();
        let ending = app.clone();
        spawn(move || {
            ending.finish();
            done.send(()).unwrap();
        });
        let ended = is_done.recv_timeout(Duration::from_secs(10));
        assert!(ended.is_ok(), "it waits for the disk");
        // The one that writes comes to it now, and has to wait. After that it writes all of it.
        sleep(Duration::from_millis(50));
        assert!(deck_files::kept(place.path()).is_err());
        drop(writing);
        wait_until_written(place.path(), &app.look(Recorder::to_save));
    }

    #[test]
    fn what_was_recorded_while_somebody_plays_live_is_not_written_down() {
        let place = tempfile::tempdir().unwrap();
        let app = App::quiet_in(place.path());
        app.step(Order::Song, |recorder| {
            recorder.edited(Change::Step {
                part: 1,
                step: 0,
                note: Some(33),
            })
        });
        app.begin_live_in(place.path()).unwrap();
        let before = app.keep_and_look(place.path());
        record_note(&app);
        app.finish();
        assert_ne!(app.look(Recorder::to_save).layers, []);
        assert_eq!(app.keep_and_look(place.path()), before);
    }

    #[test]
    fn a_round_from_the_microphone_is_written_down_as_soon_as_it_ends() {
        let time = written_after(|app| {
            heard_by(app, 0.5);
        });
        assert!(time < KEEP_EVERY, "it took {time:?}");
    }

    #[test]
    fn a_round_from_the_microphone_becomes_a_layer_and_can_be_undone() {
        let app = quiet();
        let told = heard_by(&app, 0.5);
        assert_eq!(names(&told), ["song", "microphone"]);
        assert_eq!(told[0].1["layers"][0]["sounds"], json!(["Microphone"]));
        assert_eq!(told[1].1, json!(true));
        assert!(locked(&app.listening).is_none());
        app.step(Order::Song, Recorder::undone);
        assert!(app.look(|recorder| recorder.song().is_empty()));
    }

    /// A deck without a battery begins with the same time after every power cut.
    #[test]
    fn recordings_made_at_the_same_time_of_a_wrong_clock_keep_their_own_sound() {
        let place = tempfile::tempdir().unwrap();
        let clock = UNIX_EPOCH + Duration::from_secs(5);
        let heard = [0.25_f32, 0.5].map(|x| {
            let take = Take {
                id: new_number(clock),
                ticks: 100,
                sample_rate: 8_000,
                sound: vec![x; 10].into(),
            };
            let app = quiet();
            app.step(Order::Song, |recorder| recorder.with_take(take));
            let (name, _) = app.save_in(place.path()).unwrap();
            let song = deck_files::open(place.path(), &name).unwrap();
            song.takes().flat_map(|take| take.sound.to_vec()).next()
        });
        assert_eq!(heard, [Some(0.25), Some(0.5)]);
    }

    #[test]
    fn silence_or_a_lost_microphone_adds_nothing() {
        let app = quiet();
        let told_of_silence = heard_by(&app, 0.0);
        assert_eq!(told_of_silence, [("microphone".to_owned(), json!(false))]);

        let ear = Arc::new(Ear::new(8_000));
        app.listen_to(Microphone::pretend(Arc::clone(&ear)));
        ear.pulse.lose();
        assert_eq!(names(&told(&app, [])), ["microphone"]);
    }

    #[test]
    fn a_round_never_ends_up_in_a_song_that_was_opened_meanwhile() {
        let app = quiet();
        let ear = Arc::new(Ear::new(8_000));
        app.listen_to(Microphone::pretend(Arc::clone(&ear)));
        let now = Instant::now();
        ear.began.set(now).unwrap();
        app.wires.moments.force_push(Moment {
            heard: now,
            tick: 0,
        });
        (0..8_000).for_each(|_| ear.sound.push(0.5).unwrap());
        assert_eq!(names(&told(&app, [])), Vec::<&str>::new());
        app.close_microphone();
        app.go_on_with(Song::default());
        assert_eq!(names(&told(&app, [])), Vec::<&str>::new());
        assert!(app.look(|recorder| recorder.song().is_empty()));
    }

    #[test]
    fn the_microphone_closes_when_the_song_does_not_play() {
        let app = quiet();
        app.listen_to(Microphone::pretend(Arc::new(Ear::new(8_000))));
        let long_ago = Instant::now().checked_sub(LONGEST_WAIT + LISTEN_EVERY);
        locked(&app.listening).as_mut().unwrap().playing = long_ago.unwrap();
        assert_eq!(names(&told(&app, [])), ["microphone"]);
        assert!(locked(&app.listening).is_none());
    }

    #[test]
    fn without_sound_the_microphone_stays_closed() {
        let app = App {
            problem: Arc::new(Mutex::new(Some("no speakers".into()))),
            ..quiet()
        };
        assert!(app.open_microphone().is_err());
    }

    #[test]
    fn a_microphone_that_is_tried_says_how_loud_it_is_and_records_nothing() {
        let app = quiet();
        let loudness = |app: &App| {
            let window = Notebook::default();
            app.tell_loudness(&window);
            locked(&window.0).clone()
        };
        assert_eq!(loudness(&app), []);
        let ear = Arc::new(Ear::new(8_000));
        app.try_with(|| Ok(Microphone::pretend(Arc::clone(&ear))))
            .unwrap();
        for x in [0.25, -0.5, 0.125] {
            ear.sound.push(x).unwrap();
        }
        assert_eq!(loudness(&app), [("loudness".to_owned(), json!(0.5))]);
        assert_eq!(loudness(&app), [("loudness".to_owned(), json!(0.0))]);
        ear.pulse.lose();
        assert_eq!(loudness(&app), [("loudness".to_owned(), json!(null))]);
        assert_eq!(loudness(&app), []);
        assert!(app.look(|recorder| recorder.song().is_empty()));
    }

    #[test]
    fn a_microphone_that_nobody_wants_any_more_is_closed_as_soon_as_it_is_open() {
        let changes: [fn(&App); 3] = [
            |app| app.try_microphone(false).unwrap(),
            // No test opens a real microphone, so these two fail after they ended the try.
            |app| assert!(app.use_microphone(Some("another".into())).is_err()),
            |app| assert!(app.open_microphone().is_err()),
        ];
        for (at, change) in changes.into_iter().enumerate() {
            let app = quiet();
            let ear = Arc::new(Ear::new(8_000));
            let opened = app.try_with(|| {
                change(&app);
                Ok(Microphone::pretend(Arc::clone(&ear)))
            });
            assert_eq!(opened, Ok(()), "{at}");
            assert!(locked(&app.trying).microphone.is_none(), "{at}");
            assert_eq!(Arc::strong_count(&ear), 1, "{at}");
        }
    }

    #[test]
    fn a_microphone_that_does_not_open_is_only_told_to_who_still_wants_it() {
        let app = quiet();
        let broken = || Err("broken".to_owned());
        assert_eq!(app.try_with(broken), broken().map(|_: Microphone| ()));
        assert!(!locked(&app.trying).is_wanted);
        let unwanted = app.try_with(|| {
            app.try_microphone(false)?;
            broken()
        });
        assert_eq!(unwanted, Ok(()));
    }

    #[test]
    fn a_knob_stays_where_it_was_when_another_pad_is_hit() {
        let app = quiet();
        let live = |event| Heard::Live { at: None, event };
        let (part, knob, value) = (1, 0, 0.9);
        let kick = live(Event::Knob { part, knob, value });
        let bell = live(Event::NoteOn {
            part: 7,
            note: 72,
            velocity: 1.0,
        });
        told(&app, [kick, bell]);
        let kept = app.look(Recorder::to_save).parts;
        assert_eq!(kept[1].knobs[0].to_bits(), value.to_bits());
        assert_eq!(kept[7], deck_core::first_parts()[7]);
    }

    #[test]
    fn the_volume_is_for_every_song_and_never_in_undo() {
        let place = tempfile::tempdir().unwrap();
        let app = quiet();
        with_beat(&app);
        let song = app.look(Recorder::to_save);
        while app.wires.orders.pop().is_some() {}
        for (asked, volume) in [(0.25, 0.25), (7.0, 1.0), (-1.0, 0.0), (0.5, 0.5)] {
            app.set_volume(asked);
            assert_eq!(app.volume(), volume);
            let order = app.wires.orders.pop();
            assert!(
                matches!(order, Some(Order::Volume(told)) if told.to_bits() == volume.to_bits())
            );
        }
        app.set_volume(f32::NAN);
        assert_eq!(app.volume(), 0.5);
        assert!(app.wires.orders.is_empty());
        assert_eq!(app.look(Recorder::to_save), song);

        app.step(Order::Song, Recorder::undone);
        assert!(app.look(|recorder| recorder.song().is_empty()));
        app.begin_in(place.path()).unwrap();
        assert_eq!(app.volume(), 0.5);
    }

    #[test]
    fn the_volume_is_written_down_once_after_it_moved() {
        let place = tempfile::tempdir().unwrap();
        let app = quiet();
        app.keep_gear_in(place.path());
        assert!(std::fs::read_dir(place.path()).unwrap().next().is_none());
        app.set_volume(0.3);
        app.keep_gear_in(place.path());
        assert_eq!(gear::read(place.path()).volume, 0.3);
        gear::write(place.path(), &Chosen::default()).unwrap();
        app.keep_gear_in(place.path());
        assert_eq!(gear::read(place.path()).volume, 1.0);
    }

    #[test]
    fn settings_that_can_not_be_read_are_kept_beside_the_next_ones() {
        let place = tempfile::tempdir().unwrap();
        let damaged = r#"{"volume":0.4,"beat":{"way":"dances"}}"#;
        std::fs::write(place.path().join("settings.json"), damaged).unwrap();
        let (chosen, problem) = gear::read_or_soft(place.path());
        let app = App {
            chosen: Arc::new(Mutex::new(chosen)),
            settings: Arc::new(Mutex::new(problem.is_some())),
            ..quiet()
        };
        for volume in [0.3, 0.2] {
            app.set_volume(volume);
            app.keep_gear_in(place.path());
            assert_eq!(gear::read(place.path()).volume, volume);
        }
        let aside = std::fs::read_to_string(place.path().join("settings-damaged-1.json"));
        assert_eq!(aside.unwrap(), damaged);
        assert_eq!(std::fs::read_dir(place.path()).unwrap().count(), 2);
    }

    /// Gives this job to number 21, and turns that through these places.
    fn turned(app: &App, job: &str, places: &[u8]) -> Vec<(String, Value)> {
        let window = Notebook::default();
        let turn = |value: u8| {
            app.reach()
                .with_jobs(|jobs| assert!(midi::follow(jobs, "Keys", &[0xB0, 21, value])));
            app.turn_all(&window);
        };
        app.learn(Some(job));
        turn(0);
        places.iter().copied().for_each(turn);
        locked(&window.0).clone()
    }

    #[test]
    fn a_knob_with_a_job_turns_it_in_the_song_and_in_the_window() {
        for (job, dial) in [("one", "one"), ("two", "two"), ("fade", "fade")] {
            let app = quiet();
            let told = turned(&app, job, &[127, 32]);
            assert_eq!(names(&told).last(), Some(&"song"));
            let song = &told.last().unwrap().1;
            assert_eq!(song["mix"]["levels"][dial], json!(0.25));
            assert_eq!(song["canUndo"], json!(false));
        }
        let app = quiet();
        let told = turned(&app, "speed", &[127, 64]);
        assert_eq!(told.last().unwrap().1["tempo"], json!(120.0));
        assert_eq!(app.look(|recorder| recorder.song().tempo), 120.0);
        // A saved song can be faster than any knob goes, and the knob still has to find it.
        app.step(Order::Song, |it| it.edited(Change::Tempo { tempo: 240.0 }));
        assert_eq!(app.place_of(Does::Speed), 1.0);
    }

    #[test]
    fn a_knob_for_the_volume_waits_until_it_gets_there() {
        let app = quiet();
        app.set_volume(0.5);
        assert_eq!(turned(&app, "volume", &[20, 50]), []);
        assert_eq!(app.volume(), 0.5);
        let told = turned(&app, "volume", &[96, 32]);
        assert_eq!(told.last(), Some(&("volume".to_owned(), json!(0.25))));
        assert_eq!(app.volume(), 0.25);
    }

    #[test]
    fn a_knob_changes_the_sound_that_is_chosen() {
        let app = quiet();
        app.knobs_turn(3, None);
        turned(&app, "knob2", &[127, 32]);
        turned(&app, "thisSound", &[127, 32]);
        let orders: Vec<Event> = std::iter::from_fn(|| app.wires.orders.pop())
            .filter_map(|order| match order {
                Order::Play(event) => Some(event),
                _ => None,
            })
            .collect();
        let (part, value) = (3, 0.25);
        let knob = 1;
        assert!(orders.contains(&Event::Knob { part, knob, value }));
        assert_eq!(orders.last(), Some(&Event::Volume { part, value }));
        app.knobs_turn(200, None);
        assert_eq!(app.place_of(Does::ThisSound), 0.0);
    }

    #[test]
    fn a_knob_changes_the_layer_that_is_chosen_and_never_the_piano() {
        let app = quiet();
        let voice = deck_core::first_parts()[4];
        app.edit(Change::NewSound { voice }).unwrap();
        app.knobs_turn(0, Some(0));
        let told = turned(&app, "knob2", &[127, 32]);
        assert_eq!(names(&told).last(), Some(&"song"));
        turned(&app, "thisSound", &[127, 32]);
        turned(&app, "filter", &[127, 32]);
        let layer = app.look(|recorder| recorder.song().layers[0].clone());
        let mut knobs = voice.knobs;
        knobs[1] = 0.25;
        assert_eq!(layer.voice().unwrap().knobs, knobs);
        assert_eq!(layer.volume, 0.5);
        let is_for_piano = |order| {
            matches!(
                order,
                Order::Play(Event::Knob { .. } | Event::Volume { .. })
            )
        };
        assert!(!std::iter::from_fn(|| app.wires.orders.pop()).any(is_for_piano));
        app.knobs_turn(0, Some(9));
        turned(&app, "knob2", &[127, 32]);
        assert_eq!(app.look(|recorder| recorder.song().layers.len()), 1);
    }

    #[test]
    fn a_knob_turns_how_loud_a_new_layer_is_and_the_sound_of_the_piano_in_it() {
        let app = quiet();
        app.edit(Change::NewLayer).unwrap();
        app.knobs_turn(0, Some(0));
        turned(&app, "thisSound", &[127, 32]);
        turned(&app, "knob2", &[127, 32]);
        assert_eq!(app.look(|recorder| recorder.song().layers[0].volume), 0.5);
        let orders: Vec<_> = std::iter::from_fn(|| app.wires.orders.pop()).collect();
        let is_volume = |order: &Order| matches!(order, Order::Play(Event::Volume { .. }));
        assert!(!orders.iter().any(is_volume));
        let (part, knob, value) = (0, 1, 0.25);
        let is_turned = |order: &Order| matches!(order, Order::Play(it) if *it == Event::Knob { part, knob, value });
        assert!(orders.iter().any(is_turned));
    }

    #[test]
    fn a_pressed_button_and_a_new_job_reach_the_window() {
        let app = quiet();
        app.learn(Some("undo"));
        let press = |value| {
            app.reach()
                .with_jobs(|jobs| midi::follow(jobs, "Keys", &[0xB0, 64, value]));
        };
        press(127);
        press(0);
        let told_first = told(&app, []);
        assert_eq!(names(&told_first), ["midi"]);
        assert_eq!(told_first[0].1["assigned"][0]["job"], json!("undo"));
        press(127);
        let wanted = json!({ "kind": "do", "command": "undo" });
        assert_eq!(told(&app, []), [("control".to_owned(), wanted)]);
    }

    #[test]
    fn how_far_the_pitch_bends_is_told_and_there_again_after_a_restart() {
        let place = tempfile::tempdir().unwrap();
        let app = quiet();
        let song = app.look(Recorder::to_save);
        app.bend(5);
        let news = told(&app, []);
        assert_eq!(names(&news), ["midi"]);
        assert_eq!(news[0].1["bend"], json!(5));
        app.keep_gear_in(place.path());
        assert_eq!(gear::read(place.path()).bend, 5);
        assert_eq!(app.look(Recorder::to_save), song);
        // Settings from before have what every keyboard does.
        std::fs::write(place.path().join("settings.json"), r#"{"volume":0.5}"#).unwrap();
        assert_eq!(gear::read(place.path()).bend, 2);
    }

    #[test]
    fn the_jobs_are_there_again_after_a_restart_with_every_song() {
        let place = tempfile::tempdir().unwrap();
        let app = quiet();
        turned(&app, "volume", &[]);
        let song = app.look(Recorder::to_save);
        told(&app, []);
        app.keep_gear_in(place.path());
        assert_eq!(app.look(Recorder::to_save), song);
        let read = gear::read(place.path());
        let again = Jobs::new(read.jobs, read.bend);
        assert_eq!(again.assigned(), locked(&app.jobs).assigned());
        assert_eq!(again.assigned().len(), 1);
        app.forget(None);
        told(&app, []);
        app.keep_gear_in(place.path());
        assert_eq!(gear::read(place.path()).jobs, []);
    }

    /// Goes over the whole list, each from the settings that the version before wrote.
    #[test]
    fn every_job_there_is_reaches_the_deck_or_the_window() {
        let jobs = json!(quiet().midi())["jobs"].clone();
        for job in jobs.as_array().unwrap() {
            let id = job["id"].as_str().unwrap();
            let place = tempfile::tempdir().unwrap();
            let handle = r#"{"device":"Keys","kind":"control","channel":0,"number":21}"#;
            let settings =
                format!(r#"{{"volume":0.5,"jobs":[{{"handle":{handle},"job":"{id}"}}]}}"#);
            std::fs::write(place.path().join("settings.json"), settings).unwrap();
            let read = gear::read(place.path());
            let app = App {
                jobs: Arc::new(Mutex::new(Jobs::new(read.jobs, read.bend))),
                ..quiet()
            };
            let (device, window) = (midi::Device::new("Keys".into(), false), Notebook::default());
            for value in [0, 127, 32] {
                device.hear(&app.reach(), &[0xB0, 21, value]);
                app.turn_all(&window);
            }
            let has_told = !locked(&window.0).is_empty() || !told(&app, []).is_empty();
            assert!(has_told || !app.wires.orders.is_empty(), "{id}");
        }
    }

    #[test]
    fn undo_without_a_change_sends_nothing() {
        let app = quiet();
        app.step(Order::Song, Recorder::undone);
        assert!(app.wires.orders.is_empty());
    }

    #[test]
    fn another_side_in_groups_puts_a_pad_back_in_the_middle_for_the_deck_and_the_window() {
        let app = quiet();
        let place = |value| Event::Strip {
            part: 3,
            dial: StripDial::Place,
            value,
        };
        let live = |event| Heard::Live { at: None, event };
        told(&app, [live(place(0.9))]);
        let output = Output {
            speakers: Speakers::Left,
            ..Song::default().mix.beat
        };
        let left = Change::Output {
            source: Source::Beat,
            output,
        };
        app.edit(left).unwrap();
        let orders: Vec<_> = std::iter::from_fn(|| app.wires.orders.pop()).collect();
        let [Order::Song(_), Order::Play(event)] = &orders[..] else {
            panic!("{orders:?}");
        };
        assert_eq!(*event, place(0.5));
        // The deck says what it did, as always, and that is what the window and the song get.
        let told = told(&app, [live(*event)]);
        assert!(told.iter().any(|(what, _)| what == "parts"));
        app.look(|recorder| assert_eq!(recorder.parts()[3], Song::default().parts[3]));
        app.edit(left).unwrap();
        assert!(app.wires.orders.is_empty());
    }

    #[test]
    fn a_note_played_while_recording_is_added_to_the_song() {
        let app = quiet();
        app.step(Order::Song, Recorder::started);
        let live = |at, event| Heard::Live {
            at: Some(at),
            event,
        };
        let (part, note) = (0, 60);
        let press = Event::NoteOn {
            part,
            note,
            velocity: 1.0,
        };
        let told = told(
            &app,
            [live(0, press), live(90, Event::NoteOff { part, note })],
        );
        assert_eq!(names(&told), ["live", "song", "live"]);
        assert!(matches!(app.wires.orders.pop(), Some(Order::Song(_))));
    }

    #[test]
    fn a_turned_knob_shows_its_new_place() {
        let event = Event::Volume {
            part: 2,
            value: 7.0,
        };
        let told = told(&quiet(), [Heard::Live { at: None, event }]);
        assert_eq!(names(&told), ["live", "parts"]);
        assert_eq!(told[1].1[2]["volume"], json!(1.0));
    }

    #[test]
    fn the_loop_and_the_buttons_reach_the_window() {
        let app = quiet();
        let _ = app.wires.controls.push(Control::Press(Button::Undo).into());
        let told = told(
            &app,
            [Heard::Step { step: -3 }, Heard::Loop { part: 1, note: 33 }],
        );
        let wanted = [
            ("step".to_owned(), json!(-3)),
            ("loop".to_owned(), json!([1, 33])),
            (
                "control".to_owned(),
                json!({ "kind": "press", "button": "undo" }),
            ),
        ];
        assert_eq!(told, wanted);
    }
}
