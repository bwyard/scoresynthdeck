use super::news::Window;
use super::{App, locked};
use crate::mic::{self, Catch, Microphone};
use deck_core::{BEAT, Order, Take, loudest};
use std::hash::{BuildHasher, RandomState};
use std::time::{Duration, Instant, SystemTime};

/// The song plays while the microphone records. When it is quiet for so long, it won't play any more.
const LONGEST_WAIT: Duration = Duration::from_secs(10);

/// Why the microphone can't do something else.
const FOR_A_PAD: &str = "it records a sample now. End that first";

/// A microphone that is only tried, to see how loud it is.
#[derive(Default)]
pub(super) struct Trying {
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

    pub(super) fn end(&mut self) {
        *self = Self {
            turn: self.turn + 1,
            ..Self::default()
        };
    }
}

/// A round of the loop that is being recorded from the microphone.
pub(super) struct Listening {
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

impl App {
    /// The next recording is from this microphone. One that is being tried makes room for it.
    pub fn use_microphone(&self, microphone: Option<String>) -> Result<(), String> {
        self.remember_gear(|chosen| chosen.microphone = microphone);
        let is_trying = locked(&self.trying).is_wanted;
        if is_trying {
            self.try_microphone(true)?;
        }
        Ok(())
    }

    pub(super) fn microphone(&self) -> Result<Microphone, String> {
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
    pub(super) fn try_with(
        &self,
        open: impl FnOnce() -> Result<Microphone, String>,
    ) -> Result<(), String> {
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
    pub(super) fn tell_loudness(&self, window: &impl Window) {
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

    pub(super) fn listen_to(&self, microphone: Microphone) {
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

    /// Ends the round early, with what was heard until now.
    pub fn close_microphone(&self) {
        if let Some(listening) = locked(&self.listening).as_mut() {
            listening.ending = true;
        }
    }

    pub fn is_listening(&self) -> bool {
        locked(&self.listening).is_some()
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
    pub(super) fn catch_round(&self, window: &impl Window) {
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
}

/// For a new recording. It is by chance, from the system: a deck without a battery begins with the same time
/// after every power cut, and a number that is used again would bring back another recording.
fn new_number(now: SystemTime) -> u64 {
    RandomState::new().hash_one(now)
}

#[cfg(test)]
mod tests {
    use super::super::news::LISTEN_EVERY;
    use super::super::pretend::heard_by;
    use super::super::pretend::window::{Notebook, names, told};
    use super::*;
    use crate::audio::Moment;
    use crate::mic::Ear;
    use deck_core::Song;
    use deck_recorder::Recorder;
    use serde_json::json;
    use std::sync::{Arc, Mutex};
    use std::time::UNIX_EPOCH;

    #[test]
    fn a_round_from_the_microphone_becomes_a_layer_and_can_be_undone() {
        let app = App::quiet();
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
            let app = App::quiet();
            app.step(Order::Song, |recorder| recorder.with_take(take));
            let (name, _) = app.save_in(place.path()).unwrap();
            let song = deck_files::open(place.path(), &name).unwrap();
            song.takes().flat_map(|take| take.sound.to_vec()).next()
        });
        assert_eq!(heard, [Some(0.25), Some(0.5)]);
    }

    #[test]
    fn silence_or_a_lost_microphone_adds_nothing() {
        let app = App::quiet();
        let told_of_silence = heard_by(&app, 0.0);
        assert_eq!(told_of_silence, [("microphone".to_owned(), json!(false))]);

        let ear = Arc::new(Ear::new(8_000));
        app.listen_to(Microphone::pretend(Arc::clone(&ear)));
        ear.pulse.lose();
        assert_eq!(names(&told(&app)), ["microphone"]);
    }

    #[test]
    fn a_round_never_ends_up_in_a_song_that_was_opened_meanwhile() {
        let app = App::quiet();
        let ear = Arc::new(Ear::new(8_000));
        app.listen_to(Microphone::pretend(Arc::clone(&ear)));
        let now = Instant::now();
        ear.began.set(now).unwrap();
        app.wires.moments.force_push(Moment {
            heard: now,
            tick: 0,
        });
        (0..8_000).for_each(|_| ear.sound.push(0.5).unwrap());
        assert_eq!(names(&told(&app)), Vec::<&str>::new());
        app.close_microphone();
        app.go_on_with(Song::default());
        assert_eq!(names(&told(&app)), Vec::<&str>::new());
        assert!(app.look(|recorder| recorder.song().is_empty()));
    }

    #[test]
    fn the_microphone_closes_when_the_song_does_not_play() {
        let app = App::quiet();
        app.listen_to(Microphone::pretend(Arc::new(Ear::new(8_000))));
        let long_ago = Instant::now().checked_sub(LONGEST_WAIT + LISTEN_EVERY);
        locked(&app.listening).as_mut().unwrap().playing = long_ago.unwrap();
        assert_eq!(names(&told(&app)), ["microphone"]);
        assert!(locked(&app.listening).is_none());
    }

    #[test]
    fn without_sound_the_microphone_stays_closed() {
        let app = App {
            problem: Arc::new(Mutex::new(Some("no speakers".into()))),
            ..App::quiet()
        };
        assert!(app.open_microphone().is_err());
    }

    #[test]
    fn a_microphone_that_is_tried_says_how_loud_it_is_and_records_nothing() {
        let app = App::quiet();
        let loudness = |app: &App| {
            let window = Notebook::default();
            app.tell_loudness(&window);
            window.told()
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
            let app = App::quiet();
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
        let app = App::quiet();
        let broken = || Err("broken".to_owned());
        assert_eq!(app.try_with(broken), broken().map(|_: Microphone| ()));
        assert!(!locked(&app.trying).is_wanted);
        let unwanted = app.try_with(|| {
            app.try_microphone(false)?;
            broken()
        });
        assert_eq!(unwanted, Ok(()));
    }
}
