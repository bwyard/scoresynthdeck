use crate::audio::{self, Wires};
use crate::files;
use crate::keeper::Keeper;
use crate::mic::{self, Catch, Microphone};
use crate::midi;
use crate::recorder::Recorder;
use crate::shown::ShownSong;
use deck_core::{BEAT, Event, Heard, Order, Song, Take};
use serde::Serialize;
use std::path::Path;
use std::sync::atomic::Ordering;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{park, sleep, spawn};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const KEEP_EVERY: Duration = Duration::from_secs(2);
const LISTEN_EVERY: Duration = Duration::from_millis(5);
/// The song plays while the microphone records. When it is quiet for so long, it won't play any more.
const LONGEST_WAIT: Duration = Duration::from_secs(10);
/// Every how many of those the picture of the sound is sent.
const DRAW_EVERY: u32 = 6;

pub fn is_device() -> bool {
    std::env::var_os("SYNTH_DECK_DEVICE").is_some()
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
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

/// The sound, the keyboards and the song that is being made.
#[derive(Clone)]
pub struct App {
    pub wires: Arc<Wires>,
    keeper: Arc<Mutex<Keeper>>,
    keyboards: Arc<Mutex<Vec<String>>>,
    /// The song as it was last written down by itself.
    kept: Arc<Mutex<Option<Song>>>,
    listening: Arc<Mutex<Option<Listening>>>,
    /// Why there is no sound.
    pub problem: Option<String>,
}

impl App {
    pub fn start() -> Self {
        let wires = Arc::new(Wires::new());
        let mut keeper = Keeper::default();
        let problem = start_sound(&wires, keeper.lend()).err();
        let keyboards = Arc::default();
        midi::listen(Arc::clone(&wires), Arc::clone(&keyboards));
        Self {
            wires,
            keeper: Arc::new(Mutex::new(keeper)),
            keyboards,
            kept: Arc::default(),
            listening: Arc::default(),
            problem,
        }
    }

    /// Brings back the song of the last time, and keeps it safe from now on.
    pub fn remember(&self) {
        let Ok(folder) = files::folder() else {
            return;
        };
        self.bring_back(&folder);
        let app = self.clone();
        spawn(move || {
            loop {
                sleep(KEEP_EVERY);
                app.keep_in(&folder);
            }
        });
    }

    /// Writes the song down before the app closes.
    pub fn keep(&self) {
        if let Ok(folder) = files::folder() {
            self.keep_in(&folder);
        }
    }

    fn bring_back(&self, folder: &Path) {
        match files::kept(folder) {
            Ok(song) => {
                self.step(Order::Open, |recorder| recorder.opened(song));
            }
            // It also fails when there is no song yet, and then there is nothing to move.
            Err(_) => {
                let _ = files::set_aside(folder);
            }
        }
        *locked(&self.kept) = Some(self.look(Recorder::to_save));
    }

    fn keep_in(&self, folder: &Path) {
        let mut kept = locked(&self.kept);
        let song = Some(self.look(Recorder::to_save));
        // When it can't be written now, the next time tries again.
        if *kept != song
            && song
                .as_ref()
                .is_some_and(|song| files::keep(folder, song).is_ok())
        {
            *kept = song;
        }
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
        song.into_iter()
            .map(order)
            .for_each(|order| self.wires.order(order));
        is_new
    }

    /// Takes the next step with the song, and gives what the window shows of it.
    pub fn step(
        &self,
        order: fn(Arc<Song>) -> Order,
        step: impl FnOnce(Recorder) -> Recorder,
    ) -> ShownSong {
        self.change(order, step);
        self.shown_song()
    }

    fn heard(&self, at: Option<i64>, event: Event, window: &impl Window) {
        if self.change(Order::Song, |recorder| recorder.heard(at, event)) {
            window.tell("song", self.shown_song());
        }
        window.tell("live", event);
        if event.is_setting() {
            window.tell("parts", self.look(|recorder| *recorder.parts()));
        }
    }

    /// Records the next round of the loop.
    pub fn open_microphone(&self) -> Result<(), String> {
        if self.problem.is_some() {
            return Err("the deck has no sound to sing along with".into());
        }
        let microphone = mic::open()?;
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

    /// Goes on with another song. What the microphone was recording belonged to the old one.
    pub fn open(&self, song: Song) {
        let mut listening = locked(&self.listening);
        *listening = None;
        self.step(Order::Open, |recorder| recorder.opened(song));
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
        let ear = &microphone.ear;
        let (tempo, ticks) = self.look(|recorder| {
            let song = recorder.song();
            (song.tempo, song.length())
        });
        catch.fit(ticks);
        let seconds_per_tick = 60.0 / (f64::from(tempo) * BEAT as f64);
        while let Some(seen) = self.wires.moments.pop() {
            catch.follow(seen, seconds_per_tick);
            *playing = Instant::now();
        }
        let sound: Vec<f32> = std::iter::from_fn(|| ear.sound.pop()).collect();
        catch.hear(ear.began.get().copied(), sound);
        let is_cut_off = ear.lost.load(Ordering::Relaxed) || playing.elapsed() > LONGEST_WAIT;
        if !*ending && !is_cut_off && !catch.is_done() {
            return None;
        }
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        let id = now.map_or(0, |now| now.as_millis() as u64);
        let caught = catch.take(id).map_or(Caught::Silence, Caught::Sound);
        *place = None;
        Some(caught)
    }

    /// Adds a finished round to the song. No other song can be opened in between.
    fn catch_round(&self, window: &impl Window) {
        let mut listening = locked(&self.listening);
        match self.listen(&mut listening) {
            Some(Caught::Sound(take)) => {
                let song = self.step(Order::Song, |recorder| recorder.with_take(take));
                window.tell("song", song);
                window.tell("microphone", true);
            }
            Some(Caught::Silence) => window.tell("microphone", false),
            None => {}
        }
    }

    /// Passes on everything that happened since the last time.
    fn pass_on(&self, window: &impl Window) {
        self.catch_round(window);
        while let Some(what) = self.wires.heard.pop() {
            match what {
                Heard::Live { at, event } => self.heard(at, event, window),
                Heard::Key { note } => window.tell("key", note),
                Heard::Loop { part, note } => window.tell("loop", (part, note)),
                Heard::Step { step } => window.tell("step", step),
            }
        }
        while let Some(control) = self.wires.controls.pop() {
            window.tell("control", control);
        }
    }

    /// Keeps the window up to date from now on.
    pub fn follow(self, window: impl Window) {
        spawn(move || {
            for turn in (0..DRAW_EVERY).cycle() {
                self.pass_on(&window);
                if turn == 0 {
                    let drawing: Vec<f32> =
                        std::iter::from_fn(|| self.wires.drawing.pop()).collect();
                    window.tell("drawing", drawing);
                }
                sleep(LISTEN_EVERY);
            }
        });
    }
}

/// Whoever is told what the deck does.
pub trait Window: Send + 'static {
    fn tell(&self, what: &str, details: impl Serialize + Clone);
}

impl Window for tauri::AppHandle {
    fn tell(&self, what: &str, details: impl Serialize + Clone) {
        // It only fails while the window is closing.
        let _ = tauri::Emitter::emit(self, what, details);
    }
}

/// Starts the sound on a thread that keeps it, because not every system lets it move.
fn start_sound(wires: &Arc<Wires>, song: Arc<Song>) -> Result<(), String> {
    let (tell, told) = channel();
    let wires = Arc::clone(wires);
    spawn(move || match audio::start(&wires, song) {
        Ok(stream) => {
            let _ = tell.send(Ok(()));
            let _kept = stream;
            loop {
                park();
            }
        }
        Err(error) => {
            let _ = tell.send(Err(error.to_string()));
        }
    });
    told.recv().unwrap_or_else(|error| Err(error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::Moment;
    use crate::mic::Ear;
    use deck_core::Change;
    use deck_panel::{Button, Control};
    use serde_json::{Value, json};
    use std::time::Instant;

    /// An app without a sound card or keyboards.
    fn quiet() -> App {
        App {
            wires: Arc::new(Wires::new()),
            keeper: Arc::default(),
            keyboards: Arc::default(),
            kept: Arc::default(),
            listening: Arc::default(),
            problem: None,
        }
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
        locked(&window.0).clone()
    }

    fn names(told: &[(String, Value)]) -> Vec<&str> {
        told.iter().map(|(what, _)| what.as_str()).collect()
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
    fn the_song_and_its_sounds_are_there_again_after_a_restart() {
        let place = tempfile::tempdir().unwrap();
        let app = quiet();
        app.bring_back(place.path());
        app.keep_in(place.path());
        assert!(files::kept(place.path()).is_err());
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
        assert_eq!(files::kept(place.path()).unwrap().bars, 4);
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
        assert!(files::kept(&folder).is_err());
        std::fs::remove_file(&folder).unwrap();
        app.keep_in(&folder);
        assert_eq!(files::kept(&folder).unwrap().bars, 4);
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

    #[test]
    fn silence_or_a_lost_microphone_adds_nothing() {
        let app = quiet();
        let told_of_silence = heard_by(&app, 0.0);
        assert_eq!(told_of_silence, [("microphone".to_owned(), json!(false))]);

        let ear = Arc::new(Ear::new(8_000));
        app.listen_to(Microphone::pretend(Arc::clone(&ear)));
        ear.lost.store(true, Ordering::Relaxed);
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
        app.open(Song::default());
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
            problem: Some("no speakers".into()),
            ..quiet()
        };
        assert!(app.open_microphone().is_err());
    }

    #[test]
    fn undo_without_a_change_sends_nothing() {
        let app = quiet();
        app.step(Order::Song, Recorder::undone);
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
