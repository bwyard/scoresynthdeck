use super::*;

/// The song is saved after one step of reading it went wrong, so that a sound may be silent in the memory.
#[test]
fn saving_never_loses_a_sound_that_could_not_be_read() {
    let song = small();
    let start = disk_with(&bytes_with("Mine", &song));
    let counted = start.copy();
    counted.goes(Goes::Well);
    let _ = opened(&counted);
    let mut silent = 0;
    for step in 0..counted.steps() {
        let disk = start.copy();
        disk.goes(Goes::WrongAt(step, ErrorKind::Other));
        let read = SongFile::open(on(&disk), FILE).and_then(|mut file| file.song());
        disk.goes(Goes::Well);
        let Ok(now) = read else {
            continue;
        };
        silent += now.silent.len();
        let page = write_over(on(&disk), FILE, "Mine", &now.song, |_| None).unwrap();
        assert_eq!(page.missing, [], "{step}");
        let after = opened(&disk);
        assert_eq!((after.silent, heard(&after.song)), (vec![], heard(&song.0)));
    }
    assert!(silent > 0);
}

#[test]
fn a_damaged_sound_is_kept_as_it_is_and_still_said_to_be_damaged() {
    let song = small();
    let bytes = bytes_with("Mine", &song);
    let one = file_of(&take(5, &[0.25, -0.5, 1.5])).unwrap();
    let sample = &tone(90, 0.03);
    for (sound, file) in [
        (Sound::Recording(5), &one),
        (Sound::Sample(number(sample)), sample),
    ] {
        let at = bytes.windows(file.len()).position(|it| it == file).unwrap();
        let mut bad = bytes.clone();
        bad[at + file.len() - 1] ^= 1;
        let disk = disk_with(&bad);
        for _ in 0..2 {
            let before = opened(&disk);
            let silent: Vec<_> = before
                .silent
                .iter()
                .map(|it| (it.sound, it.why.as_str()))
                .collect();
            assert_eq!(silent, [(sound, DAMAGED)]);
            let page = write_over(on(&disk), FILE, "Mine", &before.song, |_| None).unwrap();
            let damaged: Vec<_> = page.sounds.iter().filter(|it| it.is_damaged).collect();
            assert_eq!((damaged.len(), damaged[0].sound), (1, sound));
            let now = on(&disk).read(FILE).unwrap();
            assert!(
                now.windows(file.len())
                    .any(|it| *it == bad[at..at + file.len()])
            );
        }
        let page = write_over(on(&disk), FILE, "Mine", &song.0, |it| {
            (it == sound).then(|| file.clone())
        });
        assert!(page.unwrap().sounds.iter().all(|it| !it.is_damaged));
        assert_eq!(opened(&disk).silent, []);
    }
}

#[test]
fn the_file_that_is_there_stays_when_it_is_no_song_of_this_app() {
    let good = bytes_with("Mine", &small());
    let page = String::from_utf8(serde_json::to_vec(&page_of(&good).unwrap()).unwrap()).unwrap();
    let with_page = |from: &str, to: &str| {
        assert!(page.contains(from));
        with_piece(&good, ABOUT, Some(page.replace(from, to).as_bytes()))
    };
    let notes = unpacked(&good)
        .into_iter()
        .find(|(path, _)| path == NOTES)
        .unwrap()
        .1;
    let newer = replaced(&notes, b"\"fileFormat\":1", b"\"fileFormat\":2");
    for bad in [
        b"no song at all".to_vec(),
        good[..good.len() - 30].to_vec(),
        with_page("\"fileFormat\":1", "\"fileFormat\":2"),
        with_page("\"kind\":\"song\"", "\"kind\":\"kit\""),
        with_piece(&with_piece(&good, ABOUT, None), NOTES, Some(&newer)),
    ] {
        let disk = disk_with(&bad);
        assert!(save(&disk, "Mine", &small()).is_err());
        assert!(on(&disk).read(FILE).unwrap() == bad);
        assert_eq!(on(&disk).names(), [FILE]);
    }
}

#[test]
fn what_this_app_does_not_know_is_said_and_files_come_along() {
    let song = small();
    let good = bytes_with("Mine", &song);
    assert!(!try_open(&good).unwrap().has_unknown);
    let more = with_piece(&good, "played.json", Some(b"what the hands did"));
    let more = with_piece(&more, "notes/ideas.txt", Some(&[b'a'; 5_000]));
    let more = with_piece(&more, "../evil", Some(b"evil"));
    let disk = disk_with(&more);
    assert!(opened(&disk).has_unknown);
    let _ = save(&disk, "Mine", &song).unwrap();
    let now = unpacked(&on(&disk).read(FILE).unwrap());
    let inside = |path: &str| {
        now.iter()
            .find(|(it, _)| it == path)
            .map(|(_, inside)| inside.clone())
    };
    assert_eq!(inside("played.json").unwrap(), b"what the hands did");
    assert_eq!(inside("notes/ideas.txt").unwrap(), [b'a'; 5_000]);
    assert_eq!(inside("../evil"), None);

    let notes = unpacked(&good)
        .into_iter()
        .find(|(path, _)| path == NOTES)
        .unwrap()
        .1;
    let later = String::from_utf8(notes)
        .unwrap()
        .replacen('{', "{\"later\":1,", 1);
    let opened = try_open(&with_piece(&good, NOTES, Some(later.as_bytes()))).unwrap();
    assert!(opened.has_unknown && opened.song == song.0);
}

#[test]
fn a_copy_with_its_folders_turned_around_has_its_sounds() {
    let song = small();
    let mut pieces = unpacked(&bytes_with("Mine", &song));
    for (path, _) in &mut pieces {
        *path = path.replace('/', "\\");
    }
    let disk = disk_with(&packed(&pieces));
    let before = opened(&disk);
    assert_eq!((before.silent, before.has_unknown), (vec![], false));
    let _ = write_over(on(&disk), FILE, "Mine", &song.0, |_| None).unwrap();
    assert!(
        unpacked(&on(&disk).read(FILE).unwrap())
            .iter()
            .all(|(path, _)| !path.contains('\\'))
    );
    assert_eq!(opened(&disk).silent, []);
}
