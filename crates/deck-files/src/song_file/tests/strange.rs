use super::*;

#[test]
fn a_sound_that_was_cut_out_is_said_and_the_rest_plays() {
    let (song, files) = full();
    let bytes = bytes_with("Mine", &(song.clone(), files));
    let sounds: Vec<_> = needed(&song).unwrap().into_iter().collect();
    assert_eq!(sounds.len(), 5);
    for sound in sounds {
        let paths = sound.paths();
        let pieces = unpacked(&bytes);
        let (path, _) = pieces.iter().find(|(it, _)| paths.contains(it)).unwrap();
        for (inside, why) in [
            (None, "it is not in the file"),
            (Some(&b"no sound"[..]), DAMAGED),
        ] {
            let opened = try_open(&with_piece(&bytes, path, inside)).unwrap();
            let silent = Silent {
                sound,
                name: match sound {
                    Sound::Recording(_) => None,
                    Sound::Sample(id) => {
                        let mut samples = song.samples.iter();
                        samples.find(|it| it.id == id).map(|it| it.name.clone())
                    }
                },
                why: why.into(),
            };
            assert_eq!(opened.silent, [silent]);
            assert_eq!(opened.song, song);
            let whole = opened.song.takes().filter(|it| !it.sound.is_empty());
            let samples = opened.song.samples.iter().filter(|it| !it.is_missing());
            assert_eq!(whole.count() + samples.count(), 4);
        }
    }
}

#[test]
fn a_file_from_a_newer_app_is_refused_and_still_says_what_it_is() {
    let bytes = bytes_with("Mine", &small());
    let summary = page_of(&bytes).unwrap().summary;
    let about = serde_json::json!({
        "fileFormat": 2, "kind": "song", "name": "Mine", "tempo": summary.tempo,
        "bars": summary.bars, "seconds": summary.seconds, "sounds": "in another way",
    });
    let newer = with_piece(&bytes, ABOUT, Some(about.to_string().as_bytes()));
    let page = page_of(&newer).unwrap();
    assert!(page.is_too_new());
    assert_eq!(
        page.summary,
        Summary {
            format: 2,
            ..summary
        }
    );
    assert_eq!(try_open(&newer).unwrap_err(), TOO_NEW);
    assert_eq!(
        try_open(&with_piece(&newer, NOTES, None)).unwrap_err(),
        TOO_NEW
    );

    let notes = unpacked(&bytes).into_iter().find(|(path, _)| path == NOTES);
    let notes = replaced(&notes.unwrap().1, b"\"fileFormat\":1", b"\"fileFormat\":2");
    let notes = with_piece(&bytes, NOTES, Some(&notes));
    let without = with_piece(&notes, ABOUT, None);
    assert_eq!(try_open(&without).unwrap_err(), TOO_NEW);
}

#[test]
fn something_that_is_no_song_is_not_opened_as_one() {
    let bytes = bytes_with("Mine", &small());
    let about = String::from_utf8(serde_json::to_vec(&page_of(&bytes).unwrap()).unwrap()).unwrap();
    let kit = about.replace(r#""kind":"song""#, r#""kind":"kit""#);
    assert_ne!(kit, about);
    let kit = with_piece(&bytes, ABOUT, Some(kit.as_bytes()));
    assert_eq!(page_of(&kit).unwrap().summary.kind, Kind::Unknown);
    assert_eq!(try_open(&kit).unwrap_err(), "it is not a song");
    for inside in [None, Some(&b"application/epub+zip"[..])] {
        let other = with_piece(&bytes, TYPE, inside);
        assert_eq!(try_open(&other).unwrap_err(), "it is not a song file");
    }
}

#[test]
fn two_pieces_with_one_name_are_refused() {
    let bytes = bytes_with("Mine", &small());
    let two = with_piece(&bytes, "song.jso_", Some(b"other notes"));
    assert!(try_open(&two).is_ok());
    let two = replaced(&two, b"song.jso_", NOTES.as_bytes());
    assert_eq!(try_open(&two).unwrap_err(), DAMAGED);
    // The crate shows one of them only.
    let zip = ZipArchive::new(Cursor::new(&two)).unwrap();
    assert_eq!(
        zip.file_names()
            .filter(|it| it.as_deref().unwrap() == NOTES)
            .count(),
        1
    );
}

#[test]
fn pieces_that_lie_on_each_other_are_refused() {
    let bytes = bytes_with("Mine", &small());
    let mut zip = ZipWriter::new_append(Cursor::new(bytes)).unwrap();
    zip.shallow_copy_file("recordings/5.wav", "recordings/7.wav")
        .unwrap();
    let bytes = zip.finish().unwrap().into_inner();
    assert_eq!(try_open(&bytes).unwrap_err(), DAMAGED);
}

#[test]
fn a_path_out_of_the_folder_goes_nowhere() {
    let bytes = bytes_with("Mine", &small());
    let outside = tempfile::tempdir().unwrap();
    let folder = outside.path().join("in/songs");
    std::fs::create_dir_all(&folder).unwrap();
    let absolute = outside.path().join("evil").display().to_string();
    let bad = ["../evil", "..\\evil", "samples/../../evil", &absolute]
        .iter()
        .fold(bytes, |bytes, path| with_piece(&bytes, path, Some(b"evil")));
    std::fs::write(folder.join(FILE), bad).unwrap();
    let mut file = SongFile::open(folder.as_path(), FILE).unwrap();
    assert_eq!(file.song().unwrap().song, small().0);
    assert!(file.front_page().is_ok());
    let _ = write_over(folder.as_path(), FILE, "Mine", &small().0, from(&small().1)).unwrap();
    let again = std::fs::read(folder.join(FILE)).unwrap();
    let paths: Vec<_> = unpacked(&again).into_iter().map(|(path, _)| path).collect();
    assert!(!paths.iter().any(|path| path.contains("evil")));
    let names = |folder: &Path| std::fs::read_dir(folder).unwrap().count();
    assert_eq!((names(&folder), names(outside.path())), (1, 1));
}

#[test]
fn a_piece_that_unpacks_to_more_than_fits_is_refused() {
    let bytes = bytes_with("Mine", &small());
    let huge = |most: usize| vec![b' '; most + 1];
    let notes = with_piece(&bytes, NOTES, Some(&huge(32 << 20)));
    assert!(notes.len() < 100_000);
    assert_eq!(try_open(&notes).unwrap_err(), "it is too large");

    let about = with_piece(&bytes, ABOUT, Some(&huge(1 << 20)));
    assert_eq!(page_of(&about).unwrap().summary.name, "Mine");

    let recording = with_piece(&bytes, "recordings/5.wav", Some(&huge(128 << 20)));
    let opened = try_open(&recording).unwrap();
    assert_eq!(opened.silent.len(), 1);
    assert_eq!(opened.silent[0].why, "it is too large");
}

#[test]
fn unpacking_stops_at_the_limit() {
    let bytes = bytes_with("Mine", &small());
    let steps = |megabytes: usize| {
        let notes = vec![b' '; megabytes << 20];
        let disk = disk_with(&with_piece(&bytes, NOTES, Some(&notes)));
        disk.goes(Goes::Well);
        assert!(SongFile::open(on(&disk), FILE).unwrap().song().is_err());
        disk.steps()
    };
    assert!(steps(200) <= steps(33) + 2);
}

#[test]
fn a_piece_that_lies_about_its_size_is_refused() {
    let bytes = bytes_with("Mine", &small());
    let notes = vec![b' '; 5_000_000];
    let bytes = with_piece(&bytes, NOTES, Some(&notes));
    let size = |bytes: u32| bytes.to_le_bytes();
    let lie = replaced(&bytes, &size(5_000_000), &size(10));
    assert!(try_open(&lie).is_err());
}

#[test]
fn a_file_that_is_too_large_or_has_too_many_pieces_is_refused() {
    assert!(USUAL.check(2 << 30, 2_000).is_ok());
    assert!(USUAL.check((2 << 30) + 1, 0).is_err());
    let with_more = |count: usize| {
        let mut pieces = unpacked(&bytes_with("Mine", &small()));
        let more = count - pieces.len();
        pieces.extend((0..more).map(|at| (format!("more/{at}"), Vec::new())));
        packed(&pieces)
    };
    assert!(try_open(&with_more(2_000)).is_ok());
    let problem = try_open(&with_more(2_001)).unwrap_err();
    assert_eq!(problem, "it has more than 2000 files in it");
    // This list is not even read to its end.
    assert_eq!(try_open(&with_more(90_000)).unwrap_err(), DAMAGED);
}

#[test]
fn a_song_that_needs_too_many_sounds_or_layers_is_refused_at_once() {
    let good = bytes_with("Mine", &small());
    let with_song = |song: &Song| {
        let text = notes::write("Mine".into(), song).unwrap();
        with_piece(
            &with_piece(&good, ABOUT, None),
            NOTES,
            Some(text.as_bytes()),
        )
    };
    let mut many = layer(1, None, false);
    many.notes = (0..20_000)
        .map(|id| layer(id, None, false).notes[0])
        .collect();
    let song = |layers: Vec<Layer>| Song {
        layers,
        samples: (0..100_000)
            .map(|id| Sample {
                id,
                ..Sample::default()
            })
            .collect(),
        ..Song::default()
    };
    let bytes = with_song(&song(vec![many]));
    assert_eq!(
        try_open(&bytes).unwrap_err(),
        "it has more than 2000 sounds"
    );
    assert_eq!(
        page_of(&bytes).unwrap_err().to_string(),
        "it has more than 2000 sounds"
    );

    let layers = |count| song(vec![Layer::default(); count]);
    assert!(try_open(&with_song(&layers(MOST_LAYERS))).is_ok());
    let problem = try_open(&with_song(&layers(MOST_LAYERS + 1))).unwrap_err();
    assert!(problem.starts_with("it has too many layers"), "{problem}");
}

#[test]
fn a_file_that_was_cut_off_anywhere_does_not_open() {
    let bytes = bytes_with("Mine", &small());
    for length in (0..bytes.len()).step_by(7).chain([bytes.len() - 1]) {
        assert!(try_open(&bytes[..length]).is_err(), "{length}");
    }
}

/// Whatever opens has the right song, and says which of its sounds are not right.
fn is_right_or_says_so(bytes: &[u8], (song, _): &(Song, Files)) {
    let Ok(opened) = try_open(bytes) else {
        return;
    };
    assert_eq!(opened.song, *song);
    let is_silent = |sound| opened.silent.iter().any(|it| it.sound == sound);
    for (now, before) in opened.song.takes().zip(song.takes()) {
        assert!(is_silent(Sound::Recording(now.id)) || now.sound == before.sound);
    }
    for (now, before) in opened.song.samples.iter().zip(&song.samples) {
        assert!(is_silent(Sound::Sample(now.id)) || now.wave == before.wave);
    }
}

#[test]
fn a_damaged_byte_is_found_wherever_it_is() {
    let song = small();
    let bytes = bytes_with("Mine", &song);
    for at in (0..bytes.len()).step_by(3) {
        let mut damaged = bytes.clone();
        damaged[at] ^= 0x55;
        is_right_or_says_so(&damaged, &song);
    }
}

proptest! {
    #[test]
    fn rubbish_never_opens(bytes in prop::collection::vec(any::<u8>(), 0..4_000)) {
        prop_assert!(try_open(&bytes).is_err());
    }

    #[test]
    fn rubbish_in_the_middle_of_a_song_is_found(
        at in any::<prop::sample::Index>(),
        rubbish in prop::collection::vec(any::<u8>(), 1..200),
    ) {
        let song = small();
        let mut bytes = bytes_with("Mine", &song);
        let at = at.index(bytes.len() - rubbish.len());
        bytes[at..at + rubbish.len()].copy_from_slice(&rubbish);
        is_right_or_says_so(&bytes, &song);
    }

    #[test]
    fn rubbish_inside_a_good_zip_does_no_harm(
        which in 0_usize..3,
        rubbish in prop::collection::vec(any::<u8>(), 0..300),
    ) {
        let path = [NOTES, ABOUT, "recordings/5.wav"][which];
        let bytes = with_piece(&bytes_with("Mine", &small()), path, Some(&rubbish));
        prop_assert_eq!(try_open(&bytes).is_ok(), which != 0);
    }
}
