//! What the app does with samples and drum kits.

use super::news::Window;
use super::{App, locked};
use crate::browse;
use crate::shown::{Dressed, OwnSample, Tried};
use deck_core::{
    Cut, Event, Extra, KEYS, MOST_FRAMES_IN_A_SONG, Note, Order, Part, Play, Rig, SAMPLE, Sample,
    Song, Wave, hits, sound_at,
};
use deck_files::disk::Place;
use deck_files::kits::{self, Kit};
use deck_files::samples::{self, Kept};
use deck_files::sound_file;
use deck_recorder::Recorder;
use std::path::Path;
use std::sync::Arc;

type Answer<T> = Result<T, String>;

/// The key that plays a sample as it was recorded, until somebody says another.
const FIRST_ROOT: u8 = 60;
/// Long enough for every sample, in ticks. The deck ends it earlier.
const UNTIL_ITS_END: i64 = i64::MAX / 4;
/// How many lines a waveform has on the screen of the page where files are picked.
const LINES: usize = 240;

// It stands for a function that takes the problem away with it.
#[allow(clippy::needless_pass_by_value)]
fn in_words(problem: impl ToString) -> String {
    problem.to_string()
}

/// This part with a sample as its sound, in the way that suits keys or a pad.
pub fn with_sample(part: u8, before: Part, id: u64, kept: Option<Part>) -> Part {
    let is_pad = part != KEYS;
    let cut = Cut {
        id,
        root: FIRST_ROOT,
        fine: 0.0,
        play: if is_pad { Play::Once } else { Play::Held },
        backwards: false,
        piece: 0,
    };
    let knobs = sound_at(SAMPLE).map_or(before.knobs, |sound| sound.knobs);
    let new = Part {
        sound: SAMPLE,
        knobs,
        shape: deck_core::Shape::default(),
        movement: deck_core::Movement::default(),
        sample: Some(cut),
        ..before
    };
    let new = kept.map_or(new, |kept| Part {
        stops: before.stops,
        ..kept
    });
    // A pad that is hit again begins again, and does not play twice.
    let own = u16::from(part)
        .checked_sub(1)
        .map_or(0, |pad| 1_u16.checked_shl(pad.into()).unwrap_or(0));
    Part {
        note: new.sample.map_or(FIRST_ROOT, |cut| cut.root),
        stops: before.stops | own,
        ..new
    }
}

/// This part with only what is between two places of its sample.
fn only_between(part: Part, (start, end): (f32, f32)) -> Part {
    let [_, _, back, fade] = part.knobs;
    Part {
        knobs: [start, end, back, fade],
        ..part
    }
}

/// Why this song can't have any more, if all it plays would take too much memory.
pub fn check_room(song: &Song) -> Answer<()> {
    let frames: usize = song.samples.iter().map(|sample| sample.wave.frames()).sum();
    if frames <= MOST_FRAMES_IN_A_SONG {
        return Ok(());
    }
    Err("this song has no room for it. All its samples together can be 10 minutes long".into())
}

impl App {
    /// Goes on with other sounds, which undo can take back. Those from somewhere else bring their effects.
    pub fn dress_with(
        &self,
        new: &[(u8, Part)],
        samples: &[Sample],
        rigs: Option<&[Rig]>,
        window: &impl Window,
    ) -> Answer<Dressed> {
        let step = |recorder: Recorder| match rigs {
            Some(rigs) => recorder.with_parts_and_rigs(new, samples, rigs),
            None => recorder.with_parts(new, samples),
        };
        let wanted = self.look(|recorder| Song::clone(step(recorder.clone()).song()));
        check_room(&wanted)?;
        Ok(self.sounds_step(window, step))
    }

    /// Takes a step that can change the sounds, and lets the sound thread and the window know which.
    pub(super) fn sounds_step(
        &self,
        window: &impl Window,
        step: impl FnOnce(Recorder) -> Recorder,
    ) -> Dressed {
        self.end_trying();
        {
            let mut keeper = locked(&self.keeper);
            let before = *keeper.recorder().parts();
            // The song has the samples that the new sounds need, so it goes first.
            if let Some(song) = keeper.update(step) {
                self.wires.order(Order::Song(song));
            }
            let now = *keeper.recorder().parts();
            for (part, (old, to)) in (0..).zip(before.iter().zip(now)) {
                if *old != to {
                    self.wires.order(Order::Play(Event::Part { part, to }));
                }
            }
        }
        let dressed = self.dressed();
        window.tell("parts", dressed.parts);
        dressed
    }

    pub fn undo(&self, window: &impl Window) -> Dressed {
        let now = self.wires.position();
        self.sounds_step(window, |recorder| self.with_ahead(recorder.undone_at(now)))
    }

    pub fn dress(&self, new: &[(u8, Part)], window: &impl Window) -> Answer<Dressed> {
        self.dress_with(new, &[], None, window)
    }

    /// Lets a part be heard once as it would be, with a sample that is not in the song yet if there is one.
    fn hear_part(&self, part: u8, voice: Part, sample: Option<Sample>) {
        // A loop that is heard by itself would go on with the song.
        self.end_trying();
        let mut keeper = locked(&self.keeper);
        let song = match sample {
            Some(sample) => keeper.lend_with(sample),
            None => keeper.lend(),
        };
        let route = song.mix.played(part).into();
        self.wires.order(Order::Song(song));
        let note = Note {
            at: 0,
            length: UNTIL_ITS_END,
            part,
            note: voice.note,
            velocity: 0.8,
            voice,
            extra: Extra::default(),
        };
        self.wires.order(Order::Hear(note, route));
    }

    pub fn hear_as(&self, part: u8, voice: Part) {
        self.hear_part(part, voice, None);
    }

    /// Plays a file, without keeping anything of it.
    pub fn try_file(&self, file: &Path) -> Answer<Tried> {
        let bytes = browse::read(file)?;
        let id = samples::number(&bytes);
        let wave = Arc::new(sound_file::read(&bytes)?);
        let tried = Tried {
            seconds: wave.seconds(),
            outline: wave.outline(0.0, 1.0, LINES),
        };
        let first = self.look(|recorder| recorder.parts().first().copied());
        if let Some(first) = first {
            let voice = with_sample(KEYS, first, id, None);
            let name = String::new();
            let sample = Sample {
                id,
                name,
                wave,
                is_changed: false,
            };
            self.hear_part(KEYS, voice, Some(sample));
        }
        Ok(tried)
    }

    pub(super) fn pick(
        &self,
        part: u8,
        (kept, sample): (Kept, Sample),
        window: &impl Window,
    ) -> Answer<Dressed> {
        let before = self.look(|recorder| recorder.parts().get(usize::from(part)).copied());
        let before = before.ok_or("there is no such pad")?;
        let new = with_sample(part, before, kept.id, kept.part);
        let new = match (kept.part, kept.between) {
            (None, Some(between)) => only_between(new, between),
            _ => new,
        };
        self.dress_with(&[(part, new)], &[sample], None, window)
    }

    /// Keeps a copy of a file, and plays it from now on with the keys or a pad.
    pub fn use_file(
        &self,
        (place, file): (Place, &Path),
        name: &str,
        part: u8,
        window: &impl Window,
    ) -> Answer<Dressed> {
        let bytes = browse::read(file)?;
        let wave = Arc::new(sound_file::read(&bytes)?);
        let kept = samples::keep(place, name, &bytes)
            .map_err(|error| format!("the copy could not be written: {error}"))?;
        let sample = Sample {
            id: kept.id,
            name: kept.name.clone(),
            wave,
            is_changed: false,
        };
        self.pick(part, (kept, sample), window)
    }

    /// Plays a sample of the list from now on with the keys or a pad.
    pub fn use_sample(
        &self,
        place: Place,
        id: u64,
        part: u8,
        window: &impl Window,
    ) -> Answer<Dressed> {
        let found = samples::open(place, id).map_err(in_words)?;
        self.pick(part, found, window)
    }

    pub fn name_sample(&self, place: Place, id: u64, name: &str) -> Answer<Dressed> {
        let kept = samples::rename(place, id, name).map_err(in_words)?;
        self.change(Order::Song, |recorder| {
            recorder.with_name_of(id, &kept.name)
        });
        Ok(self.dressed())
    }

    /// Remembers how this part plays its sample, for the next time that somebody picks it.
    pub fn keep_settings(&self, place: Place, part: u8) -> Answer<()> {
        let part = self.look(|recorder| recorder.parts().get(usize::from(part)).copied());
        let id = part.as_ref().and_then(deck_core::sample_of);
        let (Some(part), Some(id)) = (part, id) else {
            return Err("this is no sample".into());
        };
        let set = |kept| Kept {
            part: Some(Part { stops: 0, ..part }),
            ..kept
        };
        samples::change(place, id, set).map_err(in_words)?;
        Ok(())
    }

    fn wave_of(&self, id: u64) -> Option<Arc<Wave>> {
        self.look(|recorder| {
            let mut samples = recorder.song().samples.iter();
            samples
                .find(|sample| sample.id == id)
                .map(|sample| Arc::clone(&sample.wave))
        })
    }

    pub fn chop(&self, id: u64, between: (f32, f32), sensitivity: f32) -> Vec<f32> {
        let wave = self.wave_of(id);
        wave.map_or_else(Vec::new, |wave| hits(&wave, between, sensitivity))
    }

    /// The lowest and the highest of a sample of the song, in so many equal parts, to draw it.
    pub fn outline(&self, id: u64, (from, to): (f32, f32), parts: usize) -> Vec<(f32, f32)> {
        self.wave_of(id)
            .map_or_else(Vec::new, |wave| wave.outline(from, to, parts.min(4_000)))
    }

    pub fn keep_kit(&self, place: Place, name: &str, replaces: bool) -> Answer<String> {
        self.keep_samples(place);
        let kit = self.look(|recorder| Kit::of(&recorder.to_save()));
        kits::keep(place, name, &kit, replaces).map_err(in_words)
    }

    /// Gives all pads what they have in this kit. It also says which samples are missing.
    pub fn open_kit(
        &self,
        place: Place,
        name: &str,
        window: &impl Window,
    ) -> Answer<(Dressed, Option<String>)> {
        let kit = kits::open(place, name).map_err(in_words)?;
        let dressed = self.dress_with(&kit.parts(), &kit.samples, Some(&kit.rigs), window)?;
        let news = samples::news(&kit.samples);
        Ok((dressed, news))
    }
}

/// The list as the window shows it.
pub fn own_samples(place: Place) -> Vec<OwnSample> {
    let list = samples::list(place).into_iter();
    list.map(|kept| OwnSample {
        id: kept.id,
        name: kept.name,
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use deck_core::{Change, Heard, NoteChange};
    use deck_files::pretend::tone;
    use serde::Serialize;

    struct Nobody;

    impl Window for Nobody {
        fn tell(&self, _: &str, _: impl Serialize + Clone) {}
    }

    /// An app, and a folder with a file to open.
    fn start() -> (tempfile::TempDir, std::path::PathBuf, App) {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("from a stick.wav");
        std::fs::write(&file, tone(4_000, 0.05)).unwrap();
        (folder, file, App::quiet())
    }

    fn orders(app: &App) -> Vec<Order> {
        std::iter::from_fn(|| app.wires.orders.pop()).collect()
    }

    fn use_file(app: &App, folder: &Path, file: &Path, part: u8) -> Dressed {
        app.use_file((folder.into(), file), "Kick", part, &Nobody)
            .unwrap()
    }

    #[test]
    fn a_file_is_heard_before_it_is_picked_and_nothing_is_kept() {
        let (folder, file, app) = start();
        let tried = app.try_file(&file).unwrap();
        assert_eq!(
            (tried.outline.len(), tried.seconds),
            (LINES, 4_000.0 / 48_000.0)
        );
        let orders = orders(&app);
        let [Order::Song(song), Order::Hear(note, _)] = &orders[..] else {
            panic!("{orders:?}");
        };
        assert_eq!(
            note.voice.sample.map(|cut| cut.id),
            Some(song.samples[0].id)
        );
        assert!(app.look(|recorder| recorder.song().samples.is_empty() && !recorder.can_undo()));
        assert!(!folder.path().join(samples::FOLDER).exists());
    }

    #[test]
    fn the_song_with_the_sample_comes_before_the_pad_that_plays_it_and_undo_takes_both_back() {
        let (folder, file, app) = start();
        let before = app.look(|recorder| *recorder.parts());
        let dressed = use_file(&app, folder.path(), &file, 3);
        let sent = orders(&app);
        assert!(
            matches!(&sent[..], [
            Order::Song(song),
            Order::Play(Event::Part { part: 3, to }),
        ] if song.samples.len() == 1 && to.note == 60 && to.stops == 0b100),
            "{sent:?}"
        );
        assert_eq!(dressed.parts[3].volume, before[3].volume);
        assert_eq!(app.undo(&Nobody).parts, before);
        assert!(app.look(|recorder| recorder.to_save().samples.is_empty()));
        assert_eq!(orders(&app).len(), 2);
    }

    #[test]
    fn a_song_keeps_its_sample_without_the_first_file() {
        let (folder, file, app) = start();
        use_file(&app, folder.path(), &file, 3);
        app.keep_in(folder.path());
        std::fs::remove_file(&file).unwrap();
        let text = std::fs::read_to_string(folder.path().join("working.json")).unwrap();
        assert!(text.contains("\"format\":5"));
        let later = App::quiet();
        later.bring_back(folder.path());
        assert_eq!(later.trouble(), None);
        let song = later.look(Recorder::to_save);
        assert_eq!(
            (song.samples[0].wave.frames(), song.samples[0].name.as_str()),
            (4_000, "Kick")
        );
        later
            .edit(Change::Step {
                part: 3,
                step: 0,
                note: Some(60),
            })
            .unwrap();
        later.keep_in(folder.path());
        // It is gone now, but the song is not, and can be saved again.
        std::fs::remove_dir_all(folder.path().join(samples::FOLDER)).unwrap();
        let last = App::quiet();
        last.bring_back(folder.path());
        assert!(last.trouble().unwrap().contains("Kick is missing"));
        let (name, _) = last.save_in(folder.path()).unwrap();
        let missing = Some("Kick is still missing in this file".to_owned());
        assert_eq!(last.missing_in_file(), missing);
        last.open_in(folder.path(), &name).unwrap();
        assert_eq!(last.missing_in_file(), missing);
        last.keep_in(folder.path());
        assert!(last.trouble().unwrap().contains("Kick is missing"));
        last.edit(Change::Bars { bars: 4 }).unwrap();
        last.keep_in(folder.path());
        let song = deck_files::kept(folder.path()).unwrap().opened.song;
        assert_eq!((song.bars, song.samples.len()), (4, 1));
        assert!(song.parts[3].sample.is_some());
        // The same file, from anywhere, brings it back.
        std::fs::write(&file, tone(4_000, 0.05)).unwrap();
        use_file(&last, folder.path(), &file, 5);
        assert!(last.look(|recorder| !recorder.song().samples[0].is_missing()));
        last.undo(&Nobody);
        assert!(last.look(|recorder| !recorder.song().samples[0].is_missing()));
        last.close_in(folder.path()).unwrap();
        assert_eq!(last.missing_in_file(), None);
    }

    #[test]
    fn a_pad_keeps_what_it_stops_and_a_kept_sample_its_settings() {
        let (folder, file, app) = start();
        let first = use_file(&app, folder.path(), &file, 3).parts[3];
        let cut = first.sample.map(|cut| Cut {
            root: 48,
            backwards: true,
            ..cut
        });
        let changed = Part {
            sample: cut,
            stops: 0b1001,
            knobs: [0.25, 0.75, 0.0, 0.5],
            ..first
        };
        app.dress(&[(3, changed)], &Nobody).unwrap();
        app.keep_settings(folder.path().into(), 3).unwrap();
        let id = first.sample.unwrap().id;
        let part = |part| {
            let used = app.use_sample(folder.path().into(), id, part, &Nobody);
            used.unwrap().parts[usize::from(part)]
        };
        let same = part(3);
        assert_eq!(
            (same.sample, same.knobs, same.stops),
            (cut, changed.knobs, 0b1101)
        );
        assert_eq!((same.note, part(4).stops), (48, 0b1000));
        assert!(app.keep_settings(folder.path().into(), 9).is_err());
        let named = app.name_sample(folder.path().into(), id, "Boom").unwrap();
        assert!(serde_json::to_string(&named.song).unwrap().contains("Boom"));
        assert_eq!(own_samples(folder.path().into())[0].name, "Boom");
    }

    #[test]
    fn a_layer_without_its_last_note_keeps_its_sample_in_the_song() {
        let (folder, file, app) = start();
        let first = app.look(|recorder| recorder.parts()[0]);
        use_file(&app, folder.path(), &file, KEYS);
        app.edit(Change::NewLayer).unwrap();
        let layer = 0;
        let add = NoteChange::Add {
            layer,
            at: 0,
            length: 240,
            part: KEYS,
            note: 60,
        };
        let take_out = NoteChange::Remove { layer, index: 0 };
        for how in [add, take_out] {
            app.edit(Change::Note { how }).unwrap();
        }
        app.dress(&[(KEYS, first)], &Nobody).unwrap();
        app.keep_in(folder.path());
        let opened = App::quiet();
        opened.bring_back(folder.path());
        assert_eq!(opened.trouble(), None);
        let song = opened.look(Recorder::to_save);
        let voice = song.layers[0].voice().unwrap();
        assert_eq!(deck_core::sample_of(voice), Some(song.samples[0].id));
        assert_eq!(song.samples[0].wave.frames(), 4_000);
        assert!(song.parts[0].sample.is_none());
    }

    #[test]
    fn a_kit_is_one_step_and_brings_its_samples() {
        let (folder, file, app) = start();
        let place: Place = folder.path().into();
        use_file(&app, folder.path(), &file, 3);
        app.keep_kit(place, "Mine", false).unwrap();
        let mine = app.look(|recorder| *recorder.parts());
        let (first, news) = app.open_kit(place, kits::FIRST, &Nobody).unwrap();
        assert!(first.parts[3].sample.is_none() && news.is_none());
        assert!(app.look(|recorder| recorder.song().samples.is_empty()));
        assert_eq!(app.open_kit(place, "Mine", &Nobody).unwrap().0.parts, mine);
        assert!(app.look(|recorder| !recorder.song().samples[0].is_missing()));
        app.undo(&Nobody);
        assert_eq!(app.undo(&Nobody).parts, mine);
        std::fs::remove_dir_all(folder.path().join(samples::FOLDER)).unwrap();
        let other = App::quiet();
        let news = other.open_kit(place, "Mine", &Nobody).unwrap().1;
        assert!(news.unwrap().contains("Kick is missing"));
    }

    #[test]
    fn too_much_for_one_song_is_refused_and_changes_nothing() {
        let app = App::quiet();
        let part = with_sample(1, app.look(|recorder| recorder.parts()[1]), 1, None);
        let sample = |frames| Sample {
            id: 1,
            wave: Arc::new(deck_core::Wave::new(48_000, vec![0.0; frames])),
            ..Sample::default()
        };
        let try_it = |frames| app.dress_with(&[(1, part)], &[sample(frames)], None, &Nobody);
        assert!(try_it(MOST_FRAMES_IN_A_SONG + 1).is_err());
        assert!(app.look(|recorder| !recorder.can_undo()) && orders(&app).is_empty());
        assert!(try_it(1_000).is_ok());
    }

    #[test]
    fn a_wrong_file_says_why() {
        let (folder, _, app) = start();
        let file = folder.path().join("wrong.wav");
        std::fs::write(&file, "words").unwrap();
        assert!(app.try_file(&file).unwrap_err().contains("no WAV"));
        let used = app.use_file((folder.path().into(), &file), "x", 1, &Nobody);
        assert!(used.is_err() && own_samples(folder.path().into()).is_empty());
        assert!(app.try_file(&folder.path().join("gone.wav")).is_err());
    }

    #[test]
    fn a_pad_that_plays_a_sample_is_recorded_with_it() {
        let (folder, file, app) = start();
        use_file(&app, folder.path(), &file, 3);
        app.step(Order::Song, Recorder::started);
        for event in [
            Event::NoteOn {
                part: 3,
                note: 60,
                velocity: 0.8,
            },
            Event::NoteOff { part: 3, note: 60 },
        ] {
            let at = Some(100);
            app.wires.heard.force_push(Heard::Live { at, event });
        }
        app.pass_on(&Nobody);
        app.step(Order::Song, |recorder| recorder.finished(Some(200)));
        // The pad has another sound now, and the note still has its own.
        let sound = Event::Sound { part: 3, sound: 2 };
        app.step(Order::Song, |recorder| recorder.heard(None, sound));
        let song = app.look(Recorder::to_save);
        assert_eq!(
            (song.samples.len(), song.layers[0].notes[0].voice.sound),
            (1, SAMPLE)
        );
    }
}
