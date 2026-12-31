use super::*;
use crate::pretend::{Goes, Pretend, tone};
use deck_core::{Cut, SAMPLE, Song, first_parts};
use std::io::ErrorKind;
use std::path::Path;

/// A song whose first pad plays this.
fn song_with(kept: &Kept) -> Song {
    let mut parts = first_parts();
    parts[1].sound = SAMPLE;
    parts[1].sample = Some(Cut {
        id: kept.id,
        root: 60,
        fine: 0.0,
        play: deck_core::Play::Once,
        backwards: false,
        piece: 0,
    });
    Song {
        parts: parts.to_vec(),
        samples: vec![Sample {
            id: kept.id,
            name: kept.name.clone(),
            ..Sample::default()
        }],
        ..Song::default()
    }
}

fn on_disk(test: impl Fn(Place)) {
    let folder = tempfile::tempdir().unwrap();
    test(folder.path().into());
    let disk = Pretend::empty();
    test(Place::on(&disk, Path::new("songs")));
}

fn copies(place: Place) -> Vec<String> {
    let mut names = place.names_in(FOLDER);
    names.retain(|name| name.to_lowercase().ends_with(".wav"));
    names
}

fn raw(place: Place, name: &str, file: &[u8]) {
    place.with_folder(FOLDER, |place| {
        let done: std::io::Result<()> = place.write(name, "x.new", |new| new.write_all(file));
        done.unwrap();
    });
}

#[test]
fn a_file_is_copied_once_and_the_same() {
    on_disk(|place| {
        let file = tone(300, 0.05);
        let first = keep(place, "Kick", &file).unwrap();
        let again = keep(place, "Another name", &file).unwrap();
        assert_eq!(first, again);
        assert_eq!(copies(place), [file_name("Kick", first.id, &file)]);
        let copy = place.with_folder(FOLDER, |it| it.read(&file_name("Kick", first.id, &file)));
        assert_eq!(copy.unwrap(), file);
        keep(place, "Bass", &tone(300, 0.02)).unwrap();
        let names: Vec<_> = list(place).into_iter().map(|kept| kept.name).collect();
        assert_eq!(names, ["Bass", "Kick"]);
    });
}

#[test]
fn what_is_taken_off_the_list_stays_for_songs_and_can_come_back() {
    on_disk(|place| {
        let file = tone(300, 0.05);
        let kept = keep(place, "Kick", &file).unwrap();
        let hide = |kept| Kept {
            hidden: true,
            ..kept
        };
        change(place, kept.id, hide).unwrap();
        assert_eq!(list(place), []);
        assert!(!bring(place, song_with(&kept)).samples[0].is_missing());
        assert_eq!(keep(place, "Kick again", &file).unwrap().name, "Kick again");
        assert_eq!((list(place).len(), copies(place).len()), (1, 1));
    });
}

#[test]
fn a_new_name_and_settings_are_kept() {
    on_disk(|place| {
        let kept = keep(place, "Kick", &tone(300, 0.05)).unwrap();
        let part = song_with(&kept).parts[1];
        let set = |kept| Kept {
            part: Some(part),
            ..kept
        };
        change(place, kept.id, set).unwrap();
        rename(place, kept.id, " Boom / ").unwrap();
        let (now, sample) = open(place, kept.id).unwrap();
        assert_eq!((now.name.as_str(), now.part), ("Boom", Some(part)));
        assert_eq!((sample.name.as_str(), sample.wave.frames()), ("Boom", 300));
        assert!(rename(place, 5, "x").is_err() && open(place, 5).is_err());
    });
}

#[test]
fn a_song_finds_its_sample_under_another_name() {
    on_disk(|place| {
        let kept = keep(place, "Kick", &tone(300, 0.05)).unwrap();
        for name in [
            format!("My kick {:014x}.wav", kept.id),
            "Whatever.WAV".into(),
        ] {
            let old = copies(place).remove(0);
            place.with_folder(FOLDER, |it| it.rename(&old, &name).unwrap());
            let song = bring(place, song_with(&kept));
            assert_eq!(song.samples[0].wave.frames(), 300, "{name}");
            assert!(!song.samples[0].is_changed && news(&song.samples).is_none());
        }
    });
}

#[test]
fn a_missing_sample_is_named_and_comes_back_with_its_file() {
    on_disk(|place| {
        let file = tone(300, 0.05);
        let kept = Kept {
            id: number(&file),
            name: "Kick".into(),
            hidden: false,
            part: None,
            between: None,
        };
        let song = bring(place, song_with(&kept));
        assert!(song.samples[0].is_missing());
        assert!(news(&song.samples).unwrap().contains("Kick is missing."));
        assert_eq!(song.samples.len(), 1);
        keep(place, "Any name", &file).unwrap();
        assert!(news(&bring(place, song).samples).is_none());
    });
}

#[test]
fn a_changed_file_plays_as_it_is_and_says_so() {
    on_disk(|place| {
        let kept = keep(place, "Kick", &tone(300, 0.05)).unwrap();
        let name = file_name("Kick", kept.id, b"");
        raw(place, &name, &tone(200, 0.07));
        let song = bring(place, song_with(&kept));
        assert_eq!(song.samples[0].wave.frames(), 200);
        assert!(
            news(&song.samples)
                .unwrap()
                .contains("Changed by another program: Kick")
        );
        raw(place, &name, b"nothing that plays");
        assert!(bring(place, song_with(&kept)).samples[0].is_missing());
        // The right one is there again beside it.
        keep(place, "Kick", &tone(300, 0.05)).unwrap();
        let song = bring(place, song_with(&kept));
        assert_eq!(
            (song.samples[0].wave.frames(), news(&song.samples)),
            (300, None)
        );
    });
}

#[test]
fn a_damaged_list_is_made_again_and_stays_beside_the_new_one() {
    on_disk(|place| {
        keep(place, "Kick", &tone(300, 0.05)).unwrap();
        raw(place, LIST, b"{ half a li");
        assert_eq!(list(place)[0].name, "Kick");
        keep(place, "Bass", &tone(300, 0.02)).unwrap();
        assert_eq!(list(place).len(), 2);
        let old = place.with_folder(FOLDER, |place| place.read("samples-damaged-1.json"));
        assert_eq!(old.unwrap(), b"{ half a li");
    });
}

#[test]
fn more_than_fits_in_memory_stays_out() {
    on_disk(|place| {
        let kept = keep(place, "Kick", &tone(300, 0.05)).unwrap();
        let mut song = song_with(&kept);
        let one = song.samples[0].clone();
        song.samples.push(one);
        let song = bring(place, song);
        assert!(song.samples.iter().all(|sample| !sample.is_missing()));
    });
}

fn place(disk: &Pretend) -> Place<'_> {
    Place::on(disk, Path::new("songs"))
}

/// Whatever goes wrong while a file is kept, there is never a broken copy that counts as the sample, and the
/// next time it works.
#[test]
fn a_disk_that_fails_at_any_step_leaves_nothing_wrong() {
    let (one, two) = (tone(300, 0.05), tone(300, 0.02));
    let start = Pretend::empty();
    let first = keep(place(&start), "Kick", &one).unwrap();
    let counted = start.copy();
    counted.goes(Goes::Well);
    keep(place(&counted), "Bass", &two).unwrap();
    for step in 0..counted.steps() {
        for goes in [
            Goes::WrongAt(step, ErrorKind::StorageFull),
            Goes::WrongFrom(step, ErrorKind::Other),
        ] {
            let disk = start.copy();
            disk.goes(goes);
            let kept = keep(place(&disk), "Bass", &two);
            disk.goes(Goes::Well);
            for later in disk.after_a_power_cut().into_iter().chain([disk]) {
                let place = place(&later);
                assert!(!bring(place, song_with(&first)).samples[0].is_missing());
                if let Ok(kept) = &kept {
                    assert!(
                        news(&bring(place, song_with(kept)).samples).is_none(),
                        "{goes:?}"
                    );
                }
                assert!(
                    list(place).iter().any(|kept| kept.name == "Kick"),
                    "{goes:?}"
                );
                let again = keep(place, "Bass", &two).unwrap();
                assert!(
                    news(&bring(place, song_with(&again)).samples).is_none(),
                    "{goes:?}"
                );
            }
        }
    }
}

/// Its copy is the same file, so it is as small as it was, and another program can open it too.
#[test]
fn an_mp3_and_a_flac_are_kept_as_they_are_and_found_again() {
    use crate::sound_file::tones::{FLAC, MP3};
    on_disk(|place| {
        for (file, ending) in [(MP3, "mp3"), (FLAC, "flac")] {
            let kept = keep(place, "Tone", file).unwrap();
            assert_eq!(keep(place, "Again", file).unwrap(), kept);
            let name = format!("Tone {:014x}.{ending}", kept.id);
            let read = |name: &str| place.with_folder(FOLDER, |place| place.read(name));
            assert_eq!(read(&name).unwrap(), file);
            let is_there = |place| {
                let song = bring(place, song_with(&kept));
                let wave = &song.samples[0].wave;
                let missing = searching(place, |search| first_missing(search, &song));
                (wave.frames(), missing, news(&song.samples))
            };
            assert_eq!(is_there(place), (22_050, None, None));
            place.with_folder(FOLDER, |place| {
                place.rename(&name, &format!("x.{ending}")).unwrap();
            });
            assert_eq!(is_there(place), (22_050, None, None));
        }
        assert_eq!(list(place).len(), 2);
    });
}
