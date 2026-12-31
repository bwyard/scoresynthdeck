use super::*;
use crate::disk::Place;
use crate::older::compare;
use crate::pretend::{Goes, Pretend, tone};
use crate::samples::{self, FOLDER};
use crate::save;
use crate::saved::{Head, song_file};
use crate::song_file::{ENDING, SongFile, Sound, write_over};
use crate::songs::write_notes;
use deck_core::{SAMPLE, Sample};
use std::io::ErrorKind;

type Heard = Vec<Vec<f32>>;

/// A song with a recording and a sample from the list.
fn full(place: Place) -> Song {
    let kept = samples::keep(place, "Kick", &tone(300, 0.05)).unwrap();
    with_sample(sung(), &samples::open(place, kept.id).unwrap().1)
}

fn with_sample(mut song: Song, sample: &Sample) -> Song {
    let cut = serde_json::json!({ "id": sample.id, "root": 60 });
    song.parts[1] = Part {
        sound: SAMPLE,
        sample: serde_json::from_value(cut).unwrap(),
        ..song.parts[1]
    };
    song.with_samples(std::slice::from_ref(sample))
        .changed(Change::Step {
            part: 1,
            step: 0,
            note: Some(60),
        })
}

fn faster(song: &Song) -> Song {
    song.clone().changed(Change::Tempo { tempo: 150.0 })
}

/// Songs are the same without a sound too, so that is asked apart.
fn whole(song: &Song) -> (Song, Heard) {
    let takes = song.takes().map(|take| take.sound.to_vec());
    let samples = song.samples.iter().map(|it| it.wave.sound().to_vec());
    (song.clone(), takes.chain(samples).collect())
}

fn on(disk: &Pretend) -> Place<'_> {
    Place::on(disk, Path::new("songs"))
}

fn opened(place: Place, name: &str) -> OpenedSong {
    open_beside(place, name, &[]).unwrap()
}

fn copied(from: &Path, name: &str) -> tempfile::TempDir {
    let place = tempfile::tempdir().unwrap();
    let file = song_file(name);
    std::fs::copy(from.join(&file), place.path().join(&file)).unwrap();
    place
}

/// The file without one of its sounds, as if it was never put in.
fn without(place: &Path, name: &str, gone: Sound) {
    let file = song_file(name);
    let (song, sounds) = {
        let mut old = SongFile::open(place, &file).unwrap();
        let mut song = old.song().unwrap().song;
        let ids = song.samples.iter().map(|it| Sound::Sample(it.id));
        let ids: Vec<_> = ids.filter(|it| *it != gone).collect();
        let sounds: Vec<_> = (ids.into_iter())
            .map(|it| (it, old.sound(it).unwrap()))
            .collect();
        if matches!(gone, Sound::Recording(_)) {
            song = song.with_all_layers(|mut layer| {
                if let Some(take) = &mut layer.take {
                    take.sound = Arc::default();
                }
                layer
            });
        }
        (song, sounds)
    };
    std::fs::remove_file(place.join(&file)).unwrap();
    let sound = |wanted| {
        let mut all = sounds.iter();
        all.find(|(it, _)| *it == wanted)
            .map(|(_, file)| file.clone())
    };
    let page = write_over(place, &file, "", &song, sound).unwrap();
    assert_eq!(page.missing.len(), 1);
}

#[test]
fn a_saved_song_is_one_file_with_all_its_sounds_and_the_list_of_samples_elsewhere_stays() {
    let place = tempfile::tempdir().unwrap();
    let song = full(place.path().into());
    let saved = save(place.path(), "song-1", &song).unwrap();
    assert_eq!((saved.name.as_str(), saved.missing), ("song-1", None));
    let elsewhere = copied(place.path(), "song-1");
    let place = elsewhere.path().into();
    assert_eq!(names(place, Saved::Song), ["song-1"]);
    let there = opened(place, "song-1");
    assert_eq!(whole(&there.song), whole(&song));
    assert_eq!(
        (there.news, there.missing, there.is_saved),
        (None, None, true)
    );
    assert_eq!(look_at_song(place, "song-1").unwrap(), song);
    // What is made of it goes on after a power cut, and nothing is new in the list of samples.
    keep(place, &faster(&song), None, false).unwrap();
    assert_eq!(
        whole(&kept(place).unwrap().opened.song),
        whole(&faster(&song))
    );
    assert_eq!(samples::list(place), []);
}

#[test]
fn a_song_with_a_sound_gone_says_so_and_takes_it_from_beside_it_when_it_is_there() {
    let first = tempfile::tempdir().unwrap();
    let song = full(first.path().into());
    let id = song.samples[0].id;
    for (gone, name) in [
        (Sound::Sample(id), "Kick"),
        (Sound::Recording(5), "A recording"),
    ] {
        save(first.path(), "song-1", &song).unwrap();
        without(first.path(), "song-1", gone);
        let elsewhere = copied(first.path(), "song-1");
        let there = opened(elsewhere.path().into(), "song-1");
        assert!(there.news.unwrap().starts_with(name));
        let missing = format!("{name} is still missing in this file");
        assert_eq!(there.missing.as_deref(), Some(missing.as_str()));
        let again = save(elsewhere.path(), "song-1", &there.song).unwrap();
        assert_eq!(again.missing, Some(missing));

        write_takes(first.path().into(), &song).unwrap();
        let here = opened(first.path().into(), "song-1");
        assert_eq!(whole(&here.song), whole(&song));
        let news = here.news.unwrap();
        assert!(
            news.starts_with(&format!("{name} was not in this song")),
            "{news}"
        );
        assert!(!here.is_saved);
        assert_eq!(
            save(first.path(), "song-1", &here.song).unwrap().missing,
            None
        );
        assert_eq!(opened(first.path().into(), "song-1").news, None);
    }
}

#[test]
fn a_sample_that_another_program_changed_goes_in_with_its_new_number() {
    let place = tempfile::tempdir().unwrap();
    let song = full(place.path().into());
    let old = song.samples[0].id;
    save_as_before(place.path(), "song-1", &song).unwrap();
    save(place.path(), "song-2", &song).unwrap();
    let folder = place.path().join(FOLDER);
    let file = names_of(&folder).into_iter().find(|it| it.contains(".wav"));
    let other = tone(200, 0.07);
    std::fs::write(folder.join(file.unwrap()), &other).unwrap();

    // The file of a song has its own.
    assert_eq!(
        whole(&opened(place.path().into(), "song-2").song),
        whole(&song)
    );
    let changed = opened(place.path().into(), "song-1").song;
    assert!(changed.samples[0].is_changed);
    save_beside(place.path().into(), None, &changed).unwrap();
    bring_over(place.path(), "song-1").unwrap();
    let saved = names(place.path(), Saved::Song);
    assert_eq!(saved.len(), 3);
    for name in saved.iter().filter(|name| *name != "song-2") {
        let there = copied(place.path(), name);
        let song = opened(there.path().into(), name).song;
        assert_eq!(song.samples[0].id, samples::number(&other), "{name}");
        assert_ne!(song.samples[0].id, old);
        assert_eq!(song.samples[0].wave, changed.samples[0].wave);
        assert_eq!(song.sample_ids(), [song.samples[0].id].into());
    }
}

fn names_of(folder: &Path) -> Vec<String> {
    let mut names = Place::from(folder).names();
    names.sort();
    names
}

/// Makes the notes of a file say something that this version does not know.
fn from_later(place: &Path, name: &str) -> Vec<u8> {
    use std::io::{Cursor, Read, Write};
    use zip::write::SimpleFileOptions;
    let path = place.join(song_file(name));
    let mut old = zip::ZipArchive::new(Cursor::new(std::fs::read(&path).unwrap())).unwrap();
    let mut new = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let stored = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for at in 0..old.len() {
        let mut piece = old.by_index(at).unwrap();
        let mut bytes = Vec::new();
        piece.read_to_end(&mut bytes).unwrap();
        let name = piece.name().unwrap().into_owned();
        if name == "song.json" {
            bytes.splice(1..1, br#""smell":"roses","#.iter().copied());
        }
        new.start_file(name, stored).unwrap();
        new.write_all(&bytes).unwrap();
    }
    let bytes = new.finish().unwrap().into_inner();
    std::fs::write(&path, &bytes).unwrap();
    bytes
}

#[test]
fn a_song_with_something_unknown_in_it_is_saved_beside_the_first_one() {
    let place = tempfile::tempdir().unwrap();
    let song = full(place.path().into());
    save(place.path(), "song-1", &song).unwrap();
    let first = from_later(place.path(), "song-1");
    let there = opened(place.path().into(), "song-1");
    assert!(there.news.unwrap().contains("does not know"));
    let saved = save(place.path(), "song-1", &faster(&song)).unwrap();
    assert_ne!(saved.name, "song-1");
    let file = place.path().join(song_file("song-1"));
    assert_eq!(std::fs::read(file).unwrap(), first);
    let second = opened(place.path().into(), &saved.name);
    assert_eq!(
        (whole(&second.song), second.news),
        (whole(&faster(&song)), None)
    );
}

/// The file of the song was behind, or somebody put another one in its place.
#[test]
fn the_newest_work_opens_at_the_start() {
    let place = tempfile::tempdir().unwrap();
    let song = full(place.path().into());
    save(place.path(), "song-1", &song).unwrap();
    keep(place.path(), &faster(&song), Some("song-1"), false).unwrap();
    let last = kept(place.path()).unwrap();
    assert_eq!(
        (last.opened.song, last.opened.is_saved),
        (faster(&song), false)
    );

    keep(place.path(), &song, Some("song-1"), true).unwrap();
    save(place.path(), "song-1", &faster(&song)).unwrap();
    let last = kept(place.path()).unwrap();
    assert_eq!(
        (last.opened.song, last.opened.is_saved),
        (faster(&song), true)
    );

    std::fs::write(place.path().join(song_file("song-1")), "rubbish").unwrap();
    let last = kept(place.path()).unwrap();
    assert_eq!(whole(&last.opened.song), whole(&song));
    assert!(!last.opened.is_saved);
}

/// The sample is not beside the songs, but in the saved song that the one being made belongs to.
#[test]
fn what_is_being_made_finds_its_sounds_in_its_song_file() {
    let place = tempfile::tempdir().unwrap();
    let song = full(place.path().into());
    save(place.path(), "song-1", &song).unwrap();
    let elsewhere = copied(place.path(), "song-1");
    keep(elsewhere.path(), &faster(&song), Some("song-1"), false).unwrap();
    std::fs::remove_file(elsewhere.path().join("microphone-5.wav")).unwrap();
    let last = kept(elsewhere.path()).unwrap().opened;
    assert_eq!(
        (whole(&last.song), last.news),
        (whole(&faster(&song)), None)
    );
}

#[test]
fn an_older_song_becomes_one_file_and_the_old_one_is_only_moved() {
    let place = tempfile::tempdir().unwrap();
    let song = full(place.path().into());
    save_as_before(place.path(), "song-1", &song).unwrap();
    save_as_before(place.path(), "song-2", &faster(&song)).unwrap();
    std::fs::write(place.path().join("song-3.json"), "{ half").unwrap();
    let text = std::fs::read(place.path().join("song-1.json")).unwrap();
    assert_eq!(
        names(place.path(), Saved::Song),
        ["song-3", "song-2", "song-1"]
    );
    let older = older_songs(place.path());
    assert_eq!(older.ready, ["song-2", "song-1"]);
    assert_eq!(older.unreadable[0].0, "song-3");
    for name in &older.ready {
        bring_over(place.path(), name).unwrap();
    }
    assert_eq!(older_songs(place.path()).ready, Vec::<String>::new());
    assert_eq!(
        names(place.path(), Saved::Song),
        ["song-3", "song-2", "song-1"]
    );
    let away = place.path().join(crate::older::FOLDER);
    assert_eq!(names_of(&away), ["song-1.json", "song-2.json"]);
    assert_eq!(std::fs::read(away.join("song-1.json")).unwrap(), text);
    assert!(place.path().join("microphone-5.wav").exists());
    let there = copied(place.path(), "song-1");
    assert_eq!(
        whole(&opened(there.path().into(), "song-1").song),
        whole(&song)
    );
}

/// A version from before may still be open on the same folder, and writes its songs again.
#[test]
fn an_older_version_that_goes_on_writing_never_loses_or_hides_a_song() {
    let place = tempfile::tempdir().unwrap();
    let song = full(place.path().into());
    let bring_all = || {
        let ready = older_songs(place.path()).ready.into_iter();
        ready.for_each(|name| bring_over(place.path(), &name).unwrap());
    };
    let tempos = || {
        let names = names(place.path(), Saved::Song).into_iter();
        let mut tempos: Vec<_> = names
            .map(|name| open(place.path(), &name).unwrap().tempo as u32)
            .collect();
        tempos.sort_unstable();
        tempos
    };
    let at = |tempo| song.clone().changed(Change::Tempo { tempo });
    save_as_before(place.path(), "song-1", &at(100.0)).unwrap();
    bring_all();
    // The same again, and then another one with that name.
    save_as_before(place.path(), "song-1", &at(100.0)).unwrap();
    bring_all();
    assert_eq!(tempos(), [100]);
    save(place.path(), "song-1", &at(110.0)).unwrap();
    save_as_before(place.path(), "song-1", &at(120.0)).unwrap();
    bring_all();
    assert_eq!(tempos(), [110, 120]);
    assert_eq!(open(place.path(), "song-1").unwrap().tempo, 110.0);
    save_as_before(place.path(), "song-1", &at(120.0)).unwrap();
    bring_all();
    assert_eq!(tempos(), [110, 120]);
    assert_eq!(names_of(&place.path().join(crate::older::FOLDER)).len(), 4);

    // It also has a song that nobody saved.
    keep(place.path(), &at(110.0), Some("song-1"), true).unwrap();
    save_as_before(place.path(), "current", &at(130.0)).unwrap();
    bring_all();
    assert_eq!(tempos(), [110, 120, 130]);
    let head = |name: &str| Head {
        saved_as: Some(name.to_owned()),
        ..Head::default()
    };
    let current = |song: &Song, name| {
        write_notes(place.path().into(), "current", song, head(name)).unwrap();
        bring_all();
        tempos()
    };
    assert_eq!(current(&at(110.0), "song-9"), [110, 120, 130]);
    assert_eq!(current(&Song::default(), "song-9"), [110, 120, 130]);
    keep(place.path(), &at(115.0), Some("song-1"), false).unwrap();
    assert_eq!(current(&at(110.0), "song-1"), [110, 120, 130]);
    assert_eq!(current(&at(140.0), "song-1"), [110, 120, 130, 140]);
}

#[test]
fn the_song_of_an_older_version_only_comes_over_when_there_is_another_one_to_go_on_with() {
    let place = tempfile::tempdir().unwrap();
    let song = full(place.path().into());
    save_as_before(place.path(), "current", &song).unwrap();
    assert_eq!(older_songs(place.path()).ready, Vec::<String>::new());
    keep(place.path(), &song, None, false).unwrap();
    assert_eq!(older_songs(place.path()).ready, ["current"]);
    put_current_away(place.path()).unwrap();
    assert_eq!(older_songs(place.path()).ready, Vec::<String>::new());
    let away = place.path().join(crate::older::FOLDER);
    assert_eq!(names_of(&away), ["current.json"]);
}

#[test]
fn a_new_file_with_other_notes_or_another_sound_than_the_older_song_is_noticed() {
    let place = tempfile::tempdir().unwrap();
    let song = full(place.path().into());
    keep(place.path(), &song, None, false).unwrap();
    save(place.path(), "song-1", &song).unwrap();
    let is_same = |song: &Song| {
        samples::searching(place.path().into(), |search| {
            compare(place.path().into(), search, &song_file("song-1"), song)
        })
        .is_ok()
    };
    assert!(is_same(&song));
    assert!(!is_same(&faster(&song)));
    let recording = place.path().join("microphone-5.wav");
    let other = std::fs::read(&recording).unwrap();
    std::fs::write(&recording, tone(500, 0.03)).unwrap();
    assert!(!is_same(&song));
    std::fs::write(&recording, other).unwrap();
    assert!(is_same(&song));
}

#[test]
fn a_song_that_is_saved_before_it_came_over_does_not_leave_a_second_one() {
    let place = tempfile::tempdir().unwrap();
    let song = full(place.path().into());
    save_as_before(place.path(), "song-1", &song).unwrap();
    assert_eq!(
        save(place.path(), "song-1", &faster(&song)).unwrap().name,
        "song-1"
    );
    assert_eq!(older_songs(place.path()), Older::default());
    assert_eq!(names(place.path(), Saved::Song), ["song-1"]);
    assert_eq!(open(place.path(), "song-1").unwrap(), faster(&song));
}

#[test]
fn a_power_cut_or_a_failure_while_a_song_comes_over_loses_nothing() {
    let start = Pretend::empty();
    let song = full(on(&start));
    save_as_before(on(&start), "song-1", &song).unwrap();
    let counted = start.copy();
    counted.goes(Goes::Well);
    bring_over(on(&counted), "song-1").unwrap();
    let steps = counted.steps();
    assert!(steps > 20, "{steps}");
    for step in 0..=steps {
        for goes in [
            Goes::WrongFrom(step, ErrorKind::Other),
            Goes::WrongAt(step, ErrorKind::StorageFull),
        ] {
            let disk = start.copy();
            disk.goes(goes);
            let _ = bring_over(on(&disk), "song-1");
            disk.goes(Goes::Well);
            for later in disk.after_a_power_cut().into_iter().chain([disk]) {
                let place = on(&later);
                assert_eq!(names(place, Saved::Song), ["song-1"], "{goes:?}");
                assert_eq!(
                    whole(&opened(place, "song-1").song),
                    whole(&song),
                    "{goes:?}"
                );
                for name in older_songs(place).ready {
                    bring_over(place, &name).unwrap();
                }
                assert_eq!(
                    whole(&opened(place, "song-1").song),
                    whole(&song),
                    "{goes:?}"
                );
                assert_eq!(names(place, Saved::Song), ["song-1"], "{goes:?}");
                assert!(place.has(&song_file("song-1")).unwrap());
            }
        }
    }
}

#[test]
fn a_disk_that_lies_while_a_song_comes_over_leaves_the_old_one() {
    let start = Pretend::empty();
    let song = full(on(&start));
    save_as_before(on(&start), "song-1", &song).unwrap();
    let counted = start.copy();
    counted.goes(Goes::Well);
    bring_over(on(&counted), "song-1").unwrap();
    for step in 0..counted.steps() {
        let disk = start.copy();
        disk.goes(Goes::LiesAt(step));
        let _ = bring_over(on(&disk), "song-1");
        disk.goes(Goes::Well);
        assert_eq!(
            whole(&opened(on(&disk), "song-1").song),
            whole(&song),
            "{step}"
        );
    }
}

#[test]
fn only_a_song_can_have_the_ending_of_a_song_file() {
    let place = tempfile::tempdir().unwrap();
    for name in ["loop-1", "sound-1", "song-1"] {
        std::fs::write(place.path().join(format!("{name}.{ENDING}")), "").unwrap();
    }
    std::fs::write(place.path().join("song-2.synthdeck.new"), "").unwrap();
    assert_eq!(names(place.path(), Saved::Song), ["song-1"]);
    assert_eq!(names(place.path(), Saved::Loop), Vec::<String>::new());
}
