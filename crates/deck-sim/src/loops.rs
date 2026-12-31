//! Loops that are kept apart from their songs, to put them in any other one.

use crate::app::App;
use crate::app::sampler::check_room;
use crate::shown::ShownSong;
use deck_core::{Order, Song};
use deck_files::disk::Place;
use deck_files::samples::{self, Search};
use deck_files::{Result, Saved, look_at_loop, names, open_loop, save_loop};
use deck_recorder::Recorder;
use serde::Serialize;
use std::error::Error;
use std::string::FromUtf8Error;
use ts_rs::TS;

#[derive(Debug, PartialEq, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct KeptLoop {
    /// The name of its file, which has the time in it.
    name: String,
    title: String,
    bars: u8,
    /// How fast its song was, in beats per minute.
    tempo: f32,
    /// Whether it was recorded with a microphone, so that its pitch goes with the speed.
    has_voice: bool,
    /// Why it can't be used, in words.
    problem: Option<String>,
}

impl KeptLoop {
    fn new(name: String, title: String, song: &Song) -> Self {
        Self {
            name,
            title,
            bars: song.bars,
            tempo: song.tempo,
            has_voice: song.all_layers().any(|layer| layer.take.is_some()),
            problem: None,
        }
    }

    /// One that is in the list, but can't be used.
    fn unread(name: String, title: String, problem: &(dyn Error + 'static)) -> Self {
        Self {
            problem: Some(in_plain_words(problem)),
            ..Self::new(name, title, &Song::default())
        }
    }
}

/// What the system or the reader says about a file is not for whoever makes music.
pub fn in_plain_words(problem: &(dyn Error + 'static)) -> String {
    if problem.is::<serde_json::Error>() || problem.is::<FromUtf8Error>() {
        return "the file is damaged".into();
    }
    match problem.downcast_ref::<std::io::Error>() {
        Some(error) if error.kind() == std::io::ErrorKind::InvalidData => {
            "the file is damaged".into()
        }
        Some(_) => "the file can't be opened".into(),
        None => problem.to_string(),
    }
}

/// All of them, newest first. One that can't be used is there too, and says why.
pub fn list<'a>(place: impl Into<Place<'a>>) -> Vec<KeptLoop> {
    let place = place.into();
    let look = |search: &Search, name: String| match look_at_loop(place, &name) {
        Ok((title, song)) => {
            let is_whole = deck_files::has_recordings(place, &song);
            let gone = (!is_whole).then(|| "its recording is gone".into());
            KeptLoop {
                problem: gone.or_else(|| samples::first_missing(search, &song)),
                ..KeptLoop::new(name, title, &song)
            }
        }
        Err(problem) => {
            let title = deck_files::title_of(place, &name).unwrap_or_default();
            KeptLoop::unread(name, title, problem.as_ref())
        }
    };
    let names = names(place, Saved::Loop).into_iter();
    samples::searching(place, |search| {
        names.map(|name| look(search, name)).collect()
    })
}

impl App {
    /// Keeps a layer of the open part, or its beat when there is no layer. The song stays as it is.
    pub fn keep_loop_in<'a>(
        &self,
        place: impl Into<Place<'a>>,
        layer: Option<usize>,
    ) -> Result<KeptLoop> {
        let place = place.into();
        self.keep_samples(place);
        let song = self.look(Recorder::to_save);
        let (title, kept) = song.kept(layer).ok_or("there is nothing in it yet")?;
        let name = save_loop(place, title.clone(), &kept)?;
        Ok(KeptLoop::new(name, title, &kept))
    }

    /// Puts a kept loop in the open part, as one more layer.
    pub fn put_loop_in<'a>(&self, place: impl Into<Place<'a>>, name: &str) -> Result<ShownSong> {
        let kept = open_loop(place, name)?;
        if self.look(Recorder::is_recording) {
            return Err("finish the recording first".into());
        }
        let song = self.look(|recorder| Song::clone(recorder.song()));
        check_room(&song.with_samples(&kept.samples))?;
        Ok(self.step(Order::Song, |recorder| recorder.with_kept(kept)))
    }

    /// Plays a kept loop round and round, as it would sound in this song. The song stays as it is.
    pub fn hear_loop_in<'a>(&self, place: impl Into<Place<'a>>, name: &str) -> Result<bool> {
        let ticket = self.ticket();
        let kept = open_loop(place, name)?;
        if self.look(Recorder::is_recording) || self.is_listening() {
            return Err("finish the recording first".into());
        }
        let only = self.look(Recorder::to_save).only_kept(kept);
        let only = only.ok_or("there is nothing in it")?;
        Ok(self.try_out(ticket, only))
    }

    /// Throws a kept loop away. Every song that has it keeps it.
    pub fn throw_loop_in<'a>(&self, place: impl Into<Place<'a>>, name: &str) -> Result<()> {
        deck_files::throw(place.into(), Saved::Loop, name)?;
        self.end_trying();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::tests::quiet;
    use deck_core::{Alone, Arrange, BAR, Change, Deck, Event, Order, Take};
    use deck_files::pretend::Pretend;
    use deck_files::pretend::{steps_for_five_more, with_a_missing_sample};
    use std::fs;
    use std::path::Path;

    fn step(note: Option<u8>) -> Change {
        Change::Step {
            part: 1,
            step: 0,
            note,
        }
    }

    fn take() -> Take {
        Take {
            id: 5,
            ticks: BAR,
            sample_rate: 8_000,
            sound: vec![0.25; 100].into(),
        }
    }

    /// A song with a beat and a voice, that is about to be left for another one.
    fn first() -> App {
        let app = quiet();
        app.step(Order::Song, |recorder| {
            recorder
                .edited(Change::Tempo { tempo: 90.0 })
                .edited(step(Some(33)))
                .with_take(take())
        });
        app
    }

    fn titles(folder: &Path) -> Vec<String> {
        list(folder).into_iter().map(|kept| kept.title).collect()
    }

    #[test]
    fn a_loop_goes_from_one_song_to_another_with_its_sound_and_undo_takes_it_back() -> Result<()> {
        let place = tempfile::tempdir()?;
        let folder = place.path();
        let app = first();
        let old = app.look(Recorder::to_save);
        let beat = app.keep_loop_in(folder, None)?;
        let voice = app.keep_loop_in(folder, Some(0))?;
        assert_eq!(app.look(Recorder::to_save), old);
        assert_eq!(
            (beat.title.as_str(), beat.bars, beat.has_voice),
            ("Beat", 1, false)
        );
        assert_eq!(
            (voice.title.as_str(), voice.bars, voice.has_voice),
            ("Microphone", 2, true)
        );
        assert_eq!(list(folder), [voice, beat]);

        app.begin_in(folder)?;
        let empty = app.look(Recorder::to_save);
        app.step(Order::Song, |recorder| {
            recorder
                .edited(Change::Tempo { tempo: 120.0 })
                .heard(None, Event::Sound { part: 1, sound: 9 })
        });
        for kept in list(folder) {
            app.put_loop_in(folder, &kept.name)?;
        }
        let new = app.look(Recorder::to_save);
        assert_eq!((new.tempo, new.layers.len()), (120.0, 2));
        let heard = new.layers[0].take.as_ref().map(|take| take.sound.to_vec());
        assert_eq!(heard, Some(vec![0.25; 100]));
        assert_eq!(new.layers[1].notes[0].voice, old.parts[1]);
        assert_ne!(new.parts[1], old.parts[1]);
        app.step(Order::Song, |recorder| recorder.undone().undone());
        assert_eq!(app.look(Recorder::to_save).layers, empty.layers);
        // It is no part of undo that the loops are kept.
        assert_eq!(list(folder).len(), 2);
        Ok(())
    }

    #[test]
    fn samples_are_looked_for_once_for_the_whole_list() {
        let folder = Path::new("songs");
        let more = |loops: usize| {
            let disk = Pretend::empty();
            for _ in 0..loops {
                let title = "Loop".to_owned();
                save_loop(Place::on(&disk, folder), title, &with_a_missing_sample()).unwrap();
            }
            steps_for_five_more(&disk, folder, |place| {
                let all = list(place);
                assert_eq!(all.len(), loops);
                assert!(all.iter().all(|kept| kept.problem.is_some()));
            })
        };
        assert_eq!(more(1), more(20));
    }

    #[test]
    fn a_kept_loop_stays_when_its_song_changes_and_is_not_in_the_list_of_songs() -> Result<()> {
        let place = tempfile::tempdir()?;
        let app = first();
        app.keep_loop_in(place.path(), None)?;
        app.edit(step(None)).unwrap();
        assert!(app.keep_loop_in(place.path(), None).is_err());
        assert!(app.keep_loop_in(place.path(), Some(7)).is_err());
        assert_eq!(titles(place.path()), ["Beat"]);
        assert_eq!(names(place.path(), Saved::Song), [] as [String; 0]);
        Ok(())
    }

    #[test]
    fn a_loop_goes_into_the_part_that_is_open_and_never_into_a_recording() -> Result<()> {
        let place = tempfile::tempdir()?;
        let app = first();
        let kept = app.keep_loop_in(place.path(), None)?;
        app.edit(Change::Arrange { how: Arrange::Copy }).unwrap();
        app.step(Order::Song, Recorder::started);
        assert!(app.put_loop_in(place.path(), &kept.name).is_err());
        app.step(Order::Song, |recorder| recorder.finished(None));
        app.put_loop_in(place.path(), &kept.name)?;
        let counts = app.look(|recorder| {
            let song = recorder.song();
            (song.before[0].layers.len(), song.layers.len())
        });
        assert_eq!(counts, (1, 2));
        Ok(())
    }

    #[test]
    fn a_loop_that_is_damaged_or_gone_changes_nothing_and_leaves_the_others() -> Result<()> {
        let place = tempfile::tempdir()?;
        let folder = place.path();
        let app = first();
        let beat = app.keep_loop_in(folder, None)?;
        let voice = app.keep_loop_in(folder, Some(0))?;
        fs::write(folder.join("loop-1.json"), "{ half")?;
        fs::write(folder.join("loop-2.json"), "{\"format\":99}")?;
        fs::remove_file(folder.join("microphone-5.wav"))?;
        assert_eq!(titles(folder), ["", "Microphone", "Beat", ""]);
        let before = app.look(Recorder::to_save);
        let outside = format!("../{}", beat.name);
        let wrong = [
            "loop-1",
            "loop-2",
            "loop-3",
            "current",
            &outside,
            &voice.name,
        ];
        for name in wrong {
            assert!(app.put_loop_in(folder, name).is_err(), "{name}");
            assert!(app.hear_loop_in(folder, name).is_err(), "{name}");
        }
        assert_eq!(app.look(Recorder::to_save), before);
        app.put_loop_in(folder, &beat.name)?;
        Ok(())
    }

    #[test]
    fn a_loop_that_can_not_be_used_is_in_the_list_and_says_why() -> Result<()> {
        let place = tempfile::tempdir()?;
        let folder = place.path();
        let app = first();
        app.keep_loop_in(folder, None)?;
        app.keep_loop_in(folder, Some(0))?;
        fs::write(folder.join("loop-1000000007.json"), "{ half")?;
        fs::write(
            folder.join("loop-1000000006.json"),
            "{\"format\":99,\"title\":\"Organ\"}",
        )?;
        fs::write(folder.join("loop-1000000005.json"), [0xff, 0xfe, 0x00])?;
        fs::write(folder.join("loop-1000000004.json"), "{\"title\":\"Bass\"}")?;
        fs::create_dir(folder.join("loop-1000000003.json"))?;
        fs::write(folder.join("microphone-5.wav"), "no sound")?;
        let seen: Vec<_> = list(folder)
            .into_iter()
            .map(|kept| (kept.title, kept.problem.unwrap_or_default()))
            .collect();
        let seen: Vec<_> = seen
            .iter()
            .map(|(title, problem)| (title.as_str(), problem.as_str()))
            .collect();
        assert_eq!(
            seen,
            [
                ("Microphone", "its recording is gone"),
                ("Beat", ""),
                ("", "the file is damaged"),
                ("Organ", "it was made with a newer version of Synth Deck"),
                ("", "the file is damaged"),
                ("Bass", "the file is damaged"),
                ("", "the file can't be opened"),
            ]
        );
        Ok(())
    }

    fn orders(app: &App) -> Vec<Order> {
        std::iter::from_fn(|| app.wires.orders.pop()).collect()
    }

    /// What is heard of the next two seconds, at its loudest.
    fn loudest(deck: &mut Deck<Alone>, app: &App) -> f32 {
        let mut sound = vec![0.0; 96_000];
        deck.fill(&mut sound, 1, || app.wires.orders.pop(), |_| {});
        deck_core::loudest(&sound)
    }

    #[test]
    fn a_loop_is_heard_by_itself_and_the_song_stays_as_it_is() -> Result<()> {
        let place = tempfile::tempdir()?;
        let folder = place.path();
        let app = first();
        let beat = app.keep_loop_in(folder, None)?;
        let voice = app.keep_loop_in(folder, Some(0))?;
        app.begin_in(folder)?;
        orders(&app);
        let before = (app.look(Recorder::to_save), app.look(Recorder::can_undo));
        let mut deck = Deck::new(48_000, app.look(|it| it.song().clone()), Alone::default());
        app.wires.order(Order::Click(false));
        for kept in [&beat, &voice] {
            assert!(app.hear_loop_in(folder, &kept.name)?);
            assert!(loudest(&mut deck, &app) > 0.01, "{}", kept.title);
            assert!(deck.position().is_some());
            app.conduct(Order::Stop);
            loudest(&mut deck, &app);
            assert!(loudest(&mut deck, &app) < 0.001, "{}", kept.title);
            assert_eq!(deck.position(), None);
        }
        // Play is for the song again, and that is empty.
        app.conduct(Order::Run {
            count_in: false,
            whole: false,
        });
        assert!(loudest(&mut deck, &app) < 0.001);
        assert!(deck.position().is_some());
        let after = (app.look(Recorder::to_save), app.look(Recorder::can_undo));
        assert_eq!(after, before);
        Ok(())
    }

    #[test]
    fn whatever_is_done_next_goes_back_to_the_song() -> Result<()> {
        type Act = fn(&App, &Path, &str);
        let acts: [(&str, Act); 9] = [
            ("change", |app, _, _| {
                app.edit(step(Some(50))).unwrap();
            }),
            ("change nothing", |app, _, _| {
                app.edit(step(Some(33))).unwrap();
            }),
            ("undo", |app, _, _| {
                app.step(Order::Song, Recorder::undone);
            }),
            ("record", |app, _, _| {
                app.step(Order::Song, Recorder::started);
            }),
            ("put", |app, folder, name| {
                app.put_loop_in(folder, name).unwrap();
            }),
            ("throw away", |app, folder, name| {
                app.throw_loop_in(folder, name).unwrap();
            }),
            ("begin", |app, folder, _| {
                app.begin_in(folder).unwrap();
            }),
            ("run", |app, _, _| {
                app.conduct(Order::RunFrom {
                    from: 0,
                    place: None,
                });
            }),
            ("stop", |app, _, _| app.conduct(Order::Stop)),
        ];
        for (what, act) in acts {
            let place = tempfile::tempdir()?;
            let folder = place.path();
            let app = first();
            let kept = app.keep_loop_in(folder, None)?;
            assert!(app.hear_loop_in(folder, &kept.name)?);
            orders(&app);
            act(&app, folder, &kept.name);
            let orders = orders(&app);
            assert!(matches!(orders.first(), Some(Order::Stop)), "{what}");
            let last = orders.iter().rev().find_map(|order| match order {
                Order::Song(song) | Order::Open(song) => Some(song.clone()),
                _ => None,
            });
            assert_eq!(last, Some(app.look(|it| it.song().clone())), "{what}");
        }
        Ok(())
    }

    #[test]
    fn a_loop_is_not_heard_while_it_records() -> Result<()> {
        let place = tempfile::tempdir()?;
        let app = first();
        let kept = app.keep_loop_in(place.path(), None)?;
        app.step(Order::Song, Recorder::started);
        orders(&app);
        assert!(app.hear_loop_in(place.path(), &kept.name).is_err());
        assert!(orders(&app).is_empty());
        Ok(())
    }

    #[test]
    fn a_loop_that_is_thrown_away_stays_in_every_song_that_has_it() -> Result<()> {
        let place = tempfile::tempdir()?;
        let folder = place.path();
        let app = first();
        let voice = app.keep_loop_in(folder, Some(0))?;
        let beat = app.keep_loop_in(folder, None)?;
        app.begin_in(folder)?;
        app.put_loop_in(folder, &voice.name)?;
        let (saved, song) = app.save_in(folder)?;
        let files = fs::read_dir(folder)?.count();

        app.throw_loop_in(folder, &voice.name)?;
        assert_eq!(list(folder), [beat]);
        assert_eq!(fs::read_dir(folder)?.count(), files - 1);
        assert_eq!(app.look(Recorder::to_save), song);
        assert_eq!(deck_files::open(folder, &saved)?, song);
        let sound = song.layers[0].take.as_ref().map(|take| take.sound.len());
        assert_eq!(sound, Some(100));
        // Undo is for the song, so it brings no loop back.
        app.step(Order::Song, Recorder::undone);
        assert_eq!(list(folder).len(), 1);
        Ok(())
    }

    #[test]
    fn only_a_loop_from_the_list_can_be_thrown_away_also_a_damaged_one() -> Result<()> {
        let place = tempfile::tempdir()?;
        let folder = place.path();
        let app = first();
        let beat = app.keep_loop_in(folder, None)?;
        let (song, _) = app.save_in(folder)?;
        fs::write(folder.join("loop-1.json"), "{ half")?;
        let outside = format!("../{}", beat.name);
        let files = fs::read_dir(folder)?.count();
        for name in [
            &song,
            "current",
            &outside,
            "loop-2",
            "loop-",
            "",
            "microphone-5",
        ] {
            assert!(app.throw_loop_in(folder, name).is_err(), "{name}");
        }
        assert_eq!(fs::read_dir(folder)?.count(), files);
        app.throw_loop_in(folder, "loop-1")?;
        assert!(app.throw_loop_in(folder, "loop-1").is_err());
        assert_eq!(list(folder), [beat]);
        Ok(())
    }

    #[test]
    fn a_folder_that_can_not_be_used_is_reported_and_nothing_is_lost() -> Result<()> {
        let place = tempfile::tempdir()?;
        let file = place.path().join("file");
        fs::write(&file, "in the way")?;
        let app = first();
        let before = app.look(Recorder::to_save);
        assert!(app.keep_loop_in(&file, None).is_err());
        assert_eq!(list(&file), []);
        assert_eq!(app.look(Recorder::to_save), before);
        Ok(())
    }
}
