//! Records from the microphone straight onto the keys or a pad.

use super::{App, Window, locked};
use crate::mic::Microphone;
use crate::shown::{Dressed, OverBecause, Recorded, SoFar};
use crate::trim::trimmed;
use deck_core::{MOST_FRAMES, Sample};
use deck_files::disk::Place;
use deck_files::samples::{self, Kept};
use deck_files::wav;
use std::sync::Arc;

type Answer<T> = Result<T, String>;

const NAME: &str = "Recording";

/// A sound that is being recorded for the keys or a pad.
pub struct Sampling {
    /// Nothing once it is over. What was heard still has to be kept then.
    microphone: Option<Microphone>,
    sample_rate: u32,
    part: u8,
    sound: Vec<f32>,
}

impl Sampling {
    pub fn new(microphone: Microphone, part: u8) -> Self {
        Self {
            sample_rate: microphone.ear.sample_rate,
            microphone: Some(microphone),
            part,
            sound: Vec::new(),
        }
    }

    /// Takes what the microphone heard since the last time, as far as it fits. Says how it is now, or nothing
    /// when it was over before.
    fn hear(&mut self) -> Option<SoFar> {
        let microphone = self.microphone.as_mut()?;
        let is_lost = microphone.is_lost();
        let ear = &microphone.ear;
        let before = self.sound.len();
        let room = MOST_FRAMES.saturating_sub(before);
        self.sound
            .extend(std::iter::from_fn(|| ear.sound.pop()).take(room));
        let new = self.sound.get(before..).unwrap_or_default();
        let loudness = new.iter().fold(0.0_f32, |most, x| most.max(x.abs()));
        let over = if self.sound.len() >= MOST_FRAMES {
            Some(OverBecause::Full)
        } else {
            is_lost.then_some(OverBecause::Lost)
        };
        if over.is_some() {
            self.microphone = None;
        }
        Some(SoFar {
            seconds: self.sound.len() as f32 / self.sample_rate.max(1) as f32,
            loudness,
            over,
        })
    }
}

/// Keeps all of a recording as a sample, and remembers where the sound is in it. Nothing when there is none.
fn keep(place: Place, sampling: &Sampling) -> Answer<Option<(Kept, Sample)>> {
    let Some(trimmed) = trimmed(&sampling.sound, sampling.sample_rate) else {
        return Ok(None);
    };
    let file = wav::made(&trimmed.sound, sampling.sample_rate)?;
    let name = samples::next_name(place, NAME);
    let kept = samples::keep(place, &name, &file)
        .and_then(|kept| {
            samples::change(place, kept.id, |kept| Kept {
                between: Some(trimmed.between),
                ..kept
            })
        })
        .map_err(|error| format!("the recording could not be written: {error}"))?;
    // As it is in the file, so that it sounds the same when the song is opened again.
    let wave = Arc::new(wav::read(&file)?);
    let sample = Sample {
        id: kept.id,
        name: kept.name.clone(),
        wave,
        is_changed: false,
    };
    Ok(Some((kept, sample)))
}

impl App {
    /// Opens the microphone, and records for the keys or this pad until somebody ends it.
    pub fn record_sample(&self, place: Place, part: u8) -> Answer<()> {
        self.keep_recording(place)?;
        if locked(&self.listening).is_some() {
            return Err("it is recording a layer now".into());
        }
        self.end_trying();
        locked(&self.trying).end();
        let microphone = self.microphone()?;
        self.sample_with(microphone, part);
        Ok(())
    }

    pub(super) fn sample_with(&self, microphone: Microphone, part: u8) {
        *locked(&self.sampling) = Some(Sampling::new(microphone, part));
    }

    /// Whether the microphone is in use for a sample.
    pub(super) fn is_sampling(&self) -> bool {
        let sampling = locked(&self.sampling);
        sampling.as_ref().is_some_and(|it| it.microphone.is_some())
    }

    /// Says how long and how loud the recording is, and when it ended by itself.
    pub(super) fn tell_sampling(&self, window: &impl Window) {
        let so_far = locked(&self.sampling).as_mut().and_then(Sampling::hear);
        if let Some(so_far) = so_far {
            window.tell("sampling", so_far);
        }
    }

    /// Ends the recording and keeps it. When it can't be written it is still there, for another try.
    fn end_recording(&self, place: Place) -> Answer<Option<(u8, (Kept, Sample))>> {
        // Writing takes a while, so nobody has to wait for it.
        let Some(mut ended) = locked(&self.sampling).take() else {
            return Ok(None);
        };
        ended.hear();
        ended.microphone = None;
        let part = ended.part;
        let kept = keep(place, &ended);
        if kept.is_err() {
            locked(&self.sampling).get_or_insert(ended);
        }
        kept.map(|kept| kept.map(|kept| (part, kept)))
    }

    /// Puts a recording that nobody ended in the list, before the app closes or another one begins.
    pub(super) fn keep_recording(&self, place: Place) -> Answer<()> {
        self.end_recording(place).map(|_| ())
    }

    /// Ends the recording, and plays it from now on with the keys or the pad it is for. Nothing when nothing was
    /// heard.
    pub fn finish_sample(&self, place: Place, window: &impl Window) -> Answer<Option<Recorded>> {
        let Some((part, (kept, sample))) = self.end_recording(place)? else {
            return Ok(None);
        };
        let name = kept.name.clone();
        let (dressed, problem) = match self.pick(part, (kept, sample), window) {
            Ok(dressed) => (dressed, None),
            Err(problem) => (self.dressed(), Some(problem)),
        };
        Ok(Some(Recorded {
            part,
            name,
            dressed,
            problem,
        }))
    }

    pub(super) fn dressed(&self) -> Dressed {
        self.look(|recorder| Dressed {
            parts: *recorder.parts(),
            song: recorder.into(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::sampler::own_samples;
    use crate::mic::Ear;
    use deck_core::{Event, KEYS, Order, Part, Play};
    use deck_files::disk::Place;
    use deck_files::pretend::{Goes, Pretend};
    use deck_recorder::Recorder;
    use serde::Serialize;
    use serde_json::{Value, json};
    use std::io::ErrorKind;
    use std::path::Path;
    use std::sync::Mutex;

    const RATE: u32 = 8_000;

    #[derive(Default)]
    struct Notebook(Mutex<Vec<(String, Value)>>);

    impl Window for Notebook {
        fn tell(&self, what: &str, details: impl Serialize + Clone) {
            let details = serde_json::to_value(details).unwrap();
            locked(&self.0).push((what.to_owned(), details));
        }
    }

    fn told(app: &App) -> Vec<(String, Value)> {
        let window = Notebook::default();
        app.tell_sampling(&window);
        window.0.into_inner().unwrap()
    }

    /// A quarter of a second of silence, a hit, and silence until a second is over.
    fn hit(pitch: f32) -> Vec<f32> {
        (0..RATE)
            .map(|at| {
                let since = at.saturating_sub(RATE / 4) as f32 / RATE as f32;
                0.4 * (-30.0 * since).exp() * (since * pitch).sin()
            })
            .collect()
    }

    fn open(app: &App, part: u8) -> Arc<Ear> {
        let ear = Arc::new(Ear::new(RATE));
        app.sample_with(Microphone::pretend(Arc::clone(&ear)), part);
        ear
    }

    fn hears(ear: &Ear, sound: &[f32]) {
        for x in sound {
            ear.sound.push(*x).unwrap();
        }
    }

    fn orders(app: &App) -> Vec<Order> {
        std::iter::from_fn(|| app.wires.orders.pop()).collect()
    }

    fn finish(app: &App, folder: &Path) -> Option<Recorded> {
        app.finish_sample(folder.into(), &Notebook::default())
            .unwrap()
    }

    fn names(place: Place) -> Vec<String> {
        own_samples(place).into_iter().map(|own| own.name).collect()
    }

    #[test]
    fn a_recording_is_on_its_pad_at_once_from_where_the_sound_begins() {
        let folder = tempfile::tempdir().unwrap();
        let app = App::quiet();
        let before = app.look(|recorder| *recorder.parts());
        let ear = open(&app, 3);
        hears(&ear, &hit(2_000.0));
        let news = told(&app);
        assert_eq!(news[0].0, "sampling");
        assert_eq!(news[0].1["seconds"], json!(1.0));
        assert!(news[0].1["loudness"].as_f64().unwrap() > 0.3);
        assert_eq!(news[0].1["over"], Value::Null);
        assert!(orders(&app).is_empty());

        let recorded = finish(&app, folder.path()).unwrap();
        assert_eq!((recorded.part, recorded.name.as_str()), (3, "Recording 1"));
        assert_eq!(recorded.problem, None);
        let pad = recorded.dressed.parts[3];
        let [start, end, ..] = pad.knobs;
        assert!((0.235..=0.25).contains(&start), "{start}");
        assert!((0.3..0.6).contains(&end), "{end}");
        assert_eq!(pad.sample.map(|cut| cut.play), Some(Play::Once));
        // The song that has the sound comes first, and then the pad that plays it.
        assert!(matches!(
            &orders(&app)[..],
            [Order::Song(_), Order::Play(Event::Part { part: 3, .. })]
        ));
        // All of it is kept, louder than it was.
        let song = app.look(Recorder::to_save);
        let wave = &song.samples[0].wave;
        assert_eq!((wave.frames(), wave.rate()), (RATE as usize, RATE));
        let most = wave
            .sound()
            .iter()
            .fold(0.0_f32, |most, x| most.max(x.abs()));
        assert!((most - 0.7).abs() < 0.01, "{most}");
        // It is over, and undo gives the pad what it had.
        assert_eq!(told(&app), []);
        assert!(finish(&app, folder.path()).is_none());
        assert_eq!(app.undo(&Notebook::default()).parts, before);
        assert_eq!(names(folder.path().into()), ["Recording 1"]);
    }

    #[test]
    fn it_is_there_again_with_its_song_and_can_have_another_name() {
        let folder = tempfile::tempdir().unwrap();
        let app = App::quiet();
        hears(&open(&app, 3), &hit(2_000.0));
        let pad = finish(&app, folder.path()).unwrap().dressed.parts[3];
        let id = pad.sample.unwrap().id;
        app.name_sample(folder.path().into(), id, "Knock").unwrap();
        app.keep_in(folder.path());
        let later = App::quiet();
        later.bring_back(folder.path());
        assert_eq!(later.trouble(), None);
        let (one, two) = (app.look(Recorder::to_save), later.look(Recorder::to_save));
        assert_eq!(one, two);
        let is_same = one.samples[0].wave.sound() == two.samples[0].wave.sound();
        assert!(is_same);
        assert_eq!(two.samples[0].name, "Knock");
        // The next one gets the name that is free, and another part begins at the same place in the sound.
        hears(&open(&later, 5), &hit(3_000.0));
        assert_eq!(finish(&later, folder.path()).unwrap().name, "Recording 1");
        let place = folder.path().into();
        let keys = later.use_sample(place, id, KEYS, &Notebook::default());
        let keys = keys.unwrap().parts[usize::from(KEYS)];
        assert_eq!(keys.knobs, pad.knobs);
        assert_eq!(keys.sample.map(|cut| cut.play), Some(Play::Held));
        // Unless somebody said how it begins.
        let wanted = Part {
            knobs: [0.1, 0.9, 0.0, 0.5],
            ..pad
        };
        later.dress(&[(3, wanted)], &Notebook::default()).unwrap();
        later.keep_settings(folder.path().into(), 3).unwrap();
        let again = later.use_sample(folder.path().into(), id, 7, &Notebook::default());
        assert_eq!(again.unwrap().parts[7].knobs, wanted.knobs);
    }

    #[test]
    fn silence_changes_nothing() {
        let folder = tempfile::tempdir().unwrap();
        let app = App::quiet();
        hears(&open(&app, 3), &[0.001; 4_000]);
        assert!(finish(&app, folder.path()).is_none());
        assert_eq!(names(folder.path().into()).len(), 0);
        assert!(orders(&app).is_empty() && !app.is_sampling());
    }

    #[test]
    fn a_complaint_does_not_end_a_recording_while_sound_comes_in() {
        let folder = tempfile::tempdir().unwrap();
        let app = App::quiet();
        let ear = open(&app, 2);
        let complain = || {
            let unclear = cpal::ErrorKind::BackendError;
            ear.pulse.complain(cpal::Error::new(unclear));
        };
        let over = || told(&app)[0].1["over"].clone();
        for _ in 0..70 {
            complain();
            ear.hear(&hit(2_000.0), 1);
            assert_eq!(over(), json!(null));
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        complain();
        let looks = (0..200).find(|_| {
            std::thread::sleep(std::time::Duration::from_millis(10));
            over() == json!("lost")
        });
        assert!(looks.is_some_and(|looks| looks >= 25), "{looks:?}");
        assert!(finish(&app, folder.path()).is_some());
    }

    #[test]
    fn a_microphone_that_goes_leaves_what_it_heard() {
        let folder = tempfile::tempdir().unwrap();
        let app = App::quiet();
        let ear = open(&app, 2);
        hears(&ear, &hit(2_000.0));
        ear.pulse.lose();
        assert_eq!(told(&app)[0].1["over"], json!("lost"));
        assert_eq!(told(&app), []);
        assert!(!app.is_sampling());
        assert!(finish(&app, folder.path()).is_some());
    }

    #[test]
    fn the_longest_recording_ends_by_itself_and_fits() {
        let app = App::quiet();
        let ear = open(&app, 2);
        let fill = vec![0.25; MOST_FRAMES - 100];
        locked(&app.sampling).as_mut().unwrap().sound = fill;
        hears(&ear, &[0.5; 300]);
        let news = told(&app);
        assert_eq!(news[0].1["over"], json!("full"));
        let frames = locked(&app.sampling).as_ref().map(|it| it.sound.len());
        assert_eq!(frames, Some(MOST_FRAMES));
        assert_eq!(Arc::strong_count(&ear), 1, "the microphone is closed");
    }

    #[test]
    fn a_full_disk_loses_nothing_and_the_next_try_works() {
        let disk = Pretend::empty();
        let place = || Place::on(&disk, Path::new("songs"));
        let app = App::quiet();
        hears(&open(&app, 3), &hit(2_000.0));
        disk.goes(Goes::WrongFrom(0, ErrorKind::StorageFull));
        let window = Notebook::default();
        let problem = app.finish_sample(place(), &window).unwrap_err();
        assert!(problem.contains("could not be written"), "{problem}");
        assert!(orders(&app).is_empty() && !app.is_sampling());
        // Another one does not take its place.
        assert!(app.record_sample(place(), 4).is_err());
        disk.goes(Goes::Well);
        let recorded = app.finish_sample(place(), &window).unwrap().unwrap();
        assert_eq!(
            (recorded.part, names(place())),
            (3, vec!["Recording 1".into()])
        );
    }

    #[test]
    fn a_song_without_room_leaves_it_in_the_list() {
        let folder = tempfile::tempdir().unwrap();
        let app = App::quiet();
        // Four minutes for each of two pads at the rate of the engine, and then more than is left.
        let long = |id| Sample {
            id,
            wave: Arc::new(deck_core::Wave::new(48_000, vec![0.1; MOST_FRAMES - 1_000])),
            ..Sample::default()
        };
        let parts = app.look(|recorder| *recorder.parts());
        hears(&open(&app, 1), &hit(2_000.0));
        let pad = finish(&app, folder.path()).unwrap().dressed.parts[1];
        let with = |id| Part {
            sample: pad.sample.map(|cut| deck_core::Cut { id, ..cut }),
            ..pad
        };
        let full = [(1, with(1)), (2, with(2))];
        app.step(Order::Song, |recorder| {
            recorder.with_parts(&full, &[long(1), long(2)])
        });
        hears(&open(&app, 3), &hit(3_000.0));
        let recorded = finish(&app, folder.path()).unwrap();
        assert!(recorded.problem.unwrap().contains("no room"));
        assert_eq!(recorded.dressed.parts[3], parts[3]);
        assert_eq!(names(folder.path().into()).len(), 2);
    }

    #[test]
    fn closing_the_app_keeps_what_was_recorded() {
        let folder = tempfile::tempdir().unwrap();
        let app = App::quiet_in(folder.path());
        hears(&open(&app, 3), &hit(2_000.0));
        app.keep();
        assert_eq!(names(folder.path().into()), ["Recording 1"]);
    }

    #[test]
    fn the_microphone_does_one_thing_at_a_time() {
        let app = App::quiet();
        let _ear = open(&app, 3);
        for problem in [app.open_microphone(), app.try_microphone(true)] {
            assert!(problem.unwrap_err().contains("records a sample"));
        }
        assert!(app.try_microphone(false).is_ok() && app.is_sampling());
    }
}
