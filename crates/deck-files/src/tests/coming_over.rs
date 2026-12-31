use super::*;
use crate::notes::write_notes;
use crate::older::{bring_over, compare};
use crate::pretend::{Goes, Watched};
use crate::save;
use crate::saved::Head;
use std::io::ErrorKind;
use std::sync::atomic::AtomicU32;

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
        ready.for_each(|name| drop(bring_over(place.path(), &name).unwrap()));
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

/// A recording never changes, so it is no recording of the song any more.
#[test]
fn a_song_whose_sound_changed_while_it_came_over_stays_as_it_is() {
    let disk = Pretend::empty();
    let song = full(on(&disk));
    save_as_before(on(&disk), "song-1", &song).unwrap();
    let file = "microphone-5.wav";
    let looked = AtomicU32::new(0);
    let watched = Watched {
        disk: &disk,
        before: |path: &Path| {
            if path.ends_with(file) && looked.fetch_add(1, Ordering::Relaxed) == 1 {
                let other = tone(500, 0.03);
                let write = on(&disk).write(file, "new", |it| it.write_all(&other));
                write.unwrap();
            }
        },
    };
    let place = Place::on(&watched, Path::new("songs"));
    let problem = bring_over(place, "song-1").unwrap_err().to_string();
    assert_eq!(problem, "the new file is not the same");
    let left = place.names();
    assert!(left.contains(&"song-1.json".into()), "{left:?}");
    assert!(!left.iter().any(|it| it.contains("coming")), "{left:?}");
}

#[test]
fn a_song_that_came_over_meanwhile_is_no_problem() {
    let place = tempfile::tempdir().unwrap();
    save_as_before(place.path(), "song-1", &sung()).unwrap();
    let ready = older_songs(place.path()).ready;
    save(place.path(), "song-1", &faster(&sung())).unwrap();
    let over = bring_all_over(place.path(), &ready);
    assert_eq!((over.count, over.stays), (1, vec![]));
    assert_eq!(names(place.path(), Saved::Song), ["song-1"]);
}

#[test]
fn songs_come_over_until_the_disk_has_only_room_for_new_recordings() {
    let start = Pretend::empty();
    for at in 1..=6_u16 {
        let mut song = sung();
        let take = song.layers.iter_mut().find_map(|it| it.take.as_mut());
        let take = take.unwrap();
        (take.id, take.sound) = (u64::from(at), vec![0.5; 5_000].into());
        save_as_before(on(&start), &format!("song-{at}"), &song).unwrap();
    }
    let ready = older_songs(on(&start)).ready;
    let used = start.used();
    let with_room = |room: u64| {
        let disk = start.copy();
        disk.goes(Goes::FullAt(used + room));
        let over = bring_all_over(on(&disk), &ready);
        disk.goes(Goes::Well);
        assert_eq!(names(on(&disk), Saved::Song), ready);
        for name in &ready {
            assert_eq!(opened(on(&disk), name).news, None);
        }
        assert!(!on(&disk).names().iter().any(|it| it.contains(".coming")));
        (over, disk.used() - used)
    };
    let none = CameOver {
        without_room: 6,
        ..CameOver::default()
    };
    assert_eq!(with_room(ROOM - 1), (none, 0));
    let (some, more) = with_room(ROOM + 100_000);
    assert_eq!(some.count + some.without_room, 6);
    assert!((1..6).contains(&some.count) && some.stays.is_empty());
    assert!(more <= 100_000, "{more}");
    assert_eq!(with_room(ROOM + 1_000_000).0.count, 6);
}

#[test]
fn an_older_song_without_one_of_its_sounds_says_so_when_it_came_over() {
    let place = tempfile::tempdir().unwrap();
    save_as_before(place.path(), "song-1", &sung()).unwrap();
    std::fs::remove_file(place.path().join("microphone-5.wav")).unwrap();
    let over = bring_all_over(place.path(), &["song-1".into()]);
    let missing = "A recording is still missing in this file";
    assert_eq!(over.missing, [("song-1".into(), missing.into())]);
}

/// Sixty rounds of the microphone, 48 seconds each, are more than 512 MB.
#[test]
#[ignore = "takes 2 GB of the disk and of the memory"]
fn a_song_with_more_recordings_than_any_other_is_whole_after_it_came_over() {
    let place = tempfile::tempdir().unwrap();
    let sound: Arc<[f32]> = (0..48 * 48_000).map(|at| (at as f32 * 0.1).sin()).collect();
    let layers = (1..=60).map(|id| Layer {
        take: Some(Take {
            id,
            ticks: 1_920,
            sample_rate: 48_000,
            sound: Arc::clone(&sound),
        }),
        ..Layer::default()
    });
    let song = Song {
        layers: layers.collect(),
        ..Song::default()
    };
    save_as_before(place.path(), "song-1", &song).unwrap();
    bring_over(place.path(), "song-1").unwrap();
    let after = opened(place.path().into(), "song-1");
    assert_eq!(after.news, None);
    assert!(after.song.takes().all(|it| it.sound == sound));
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
