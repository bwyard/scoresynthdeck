use super::*;

#[test]
fn the_file_alone_in_an_empty_folder_has_every_sound_and_sounds_the_same() {
    let (song, files) = full();
    let new = tempfile::tempdir().unwrap();
    {
        let old = tempfile::tempdir().unwrap();
        let page = write_new(old.path(), FILE, "Mine", &song, from(&files));
        assert_eq!(page.unwrap().missing, []);
        std::fs::copy(old.path().join(FILE), new.path().join(FILE)).unwrap();
        assert_eq!(std::fs::read_dir(old.path()).unwrap().count(), 1);
    }
    let mut file = SongFile::open(new.path(), FILE).unwrap();
    for (id, bytes) in &files {
        assert!(file.sound(Sound::Sample(*id)).unwrap() == *bytes);
    }
    for take in song.takes() {
        let bytes = file.sound(Sound::Recording(take.id)).unwrap();
        assert!(bytes == file_of(take).unwrap());
    }
    let opened = file.song().unwrap();
    assert_eq!((opened.name.as_str(), opened.silent), ("Mine", vec![]));
    assert_eq!(opened.song, song);
    assert_eq!(heard(&opened.song), heard(&song));
    assert_eq!(waves(&opened.song), waves(&song));
    let sound = |song: Song| render(&Arc::new(song), 48_000, 1);
    let first = sound(song);
    assert!(first.iter().any(|x| *x != 0.0));
    assert_eq!(first, sound(opened.song));
}

#[test]
fn a_sound_that_nobody_has_is_named_and_the_song_is_still_saved() {
    let (mut song, mut files) = small();
    let gone = number(&tone(90, 0.03));
    files.remove(&gone);
    song.layers[0].take = Some(take(6, &[]));
    let disk = Pretend::empty();
    let page = save(&disk, "Mine", &(song.clone(), files)).unwrap();
    let missing: Vec<_> = page
        .missing
        .iter()
        .map(|it| (it.sound, it.name.as_deref()))
        .collect();
    let wanted = [
        (Sound::Recording(6), None),
        (Sound::Sample(gone), Some("Off")),
    ];
    assert_eq!(missing, wanted);
    let mut file = SongFile::open(on(&disk), FILE).unwrap();
    assert_eq!(file.front_page().unwrap(), page);
    let opened = file.song().unwrap();
    assert_eq!(opened.song, song);
    let silent: Vec<_> = opened.silent.iter().map(|it| it.sound).collect();
    assert_eq!(silent, wanted.map(|(sound, _)| sound));
}

#[test]
fn another_file_than_the_song_wants_does_not_go_in_under_its_number() {
    let (song, _) = small();
    let page = write_new(on(&Pretend::empty()), FILE, "Mine", &song, |_| {
        Some(tone(70, 0.09))
    });
    assert_eq!(page.unwrap().missing.len(), 3);
}

#[test]
fn a_recording_without_its_sound_comes_from_whoever_has_it() {
    let silent = Song {
        layers: vec![Layer {
            take: Some(take(5, &[])),
            ..Layer::default()
        }],
        ..Song::default()
    };
    let file = file_of(&take(5, &[0.5, 0.25])).unwrap();
    let disk = Pretend::empty();
    let page = write_new(on(&disk), FILE, "Mine", &silent, |it| {
        (it == Sound::Recording(5)).then(|| file.clone())
    });
    assert_eq!(page.unwrap().missing, []);
    assert_eq!(heard(&opened(&disk).song), [[0.5, 0.25]]);
}

#[test]
fn of_two_takes_with_one_number_the_one_with_sound_counts() {
    let layers = [vec![0.5, 0.25], vec![]].map(|sound| Layer {
        take: Some(take(5, &sound)),
        ..Layer::default()
    });
    let song = Song {
        layers: layers.to_vec(),
        ..Song::default()
    };
    for layers in [
        song.layers.clone(),
        song.layers.iter().rev().cloned().collect(),
    ] {
        let song = Song {
            layers,
            ..song.clone()
        };
        let disk = disk_with(&bytes_with("Mine", &(song, Files::new())));
        assert_eq!(heard(&opened(&disk).song), [[0.5, 0.25]; 2]);
    }
}

#[test]
fn a_sample_that_no_app_would_read_does_not_go_in() {
    let huge = vec![0; crate::wav::MOST_BYTES as usize + 1];
    let id = number(&huge);
    let song = Song {
        layers: vec![layer(id, None, false)],
        ..Song::default()
    };
    let page = write_new(on(&Pretend::empty()), FILE, "Mine", &song, |_| {
        Some(huge.clone())
    });
    assert_eq!(page.unwrap().missing[0].sound, Sound::Sample(id));
}

#[test]
fn nothing_inside_knows_the_name_of_the_app_and_the_ending_does_not_matter() {
    let bytes = bytes_with("Mine", &small());
    for (path, inside) in unpacked(&bytes) {
        let text = String::from_utf8_lossy(&inside).to_lowercase();
        assert!(!path.contains("deck") && !text.contains("deck"), "{path}");
    }
    let disk = disk_with(&bytes);
    on(&disk).rename(FILE, "a.other").unwrap();
    assert!(SongFile::open(on(&disk), "a.other").unwrap().song().is_ok());
}

#[test]
fn the_first_piece_says_what_the_file_is() {
    let bytes = bytes_with("Mine", &small());
    let begin = [TYPE.as_bytes(), MIMETYPE.as_bytes()].concat();
    assert!(bytes[30..].starts_with(&begin));
}

#[test]
fn a_new_file_with_a_sound_gone_or_changed_does_not_pass() {
    let (song, files) = small();
    let disk = Pretend::empty();
    let place = on(&disk);
    let sample = format!("samples/{}.wav", number(&tone(100, 0.05)));
    let other = file_of(&take(5, &[0.5, 0.5, 0.5])).unwrap();
    let written = place.write_checked(
        FILE,
        "new",
        |file| pack(file, ("Mine", &song), None, &mut from(&files), USUAL),
        |(page, pieces)| {
            let passes = |bytes: &[u8]| {
                let disk = disk_with(bytes);
                check(SongFile::open(on(&disk), FILE).unwrap(), page, pieces).is_ok()
            };
            let new = place.read("new")?;
            assert!(passes(&new));
            assert!(!passes(&with_piece(&new, &sample, None)));
            assert!(!passes(&with_piece(&new, "recordings/5.wav", Some(&other))));
            let more = FrontPage {
                missing: page.sounds.clone(),
                ..page.clone()
            };
            assert!(check(SongFile::open(place, "new")?, &more, pieces).is_err());
            Ok(())
        },
    );
    assert!(written.is_ok());
}

#[test]
fn a_disk_that_fails_at_any_step_leaves_the_old_song_or_the_new_one_whole() {
    let old = small();
    let new = song_with([&tone(60, 0.05), &tone(50, 0.03), &tone(40, 0.02)]);
    let start = Pretend::empty();
    let _ = save(&start, "Old", &old).unwrap();
    let before = on(&start).read(FILE).unwrap();
    let after = bytes_with("New", &new);
    let counted = start.copy();
    counted.goes(Goes::Well);
    let _ = save(&counted, "New", &new).unwrap();
    assert!(counted.steps() > 10);
    for step in 0..counted.steps() {
        for goes in [
            Goes::WrongAt(step, ErrorKind::StorageFull),
            Goes::WrongFrom(step, ErrorKind::Other),
        ] {
            let disk = start.copy();
            disk.goes(goes);
            let saved = save(&disk, "New", &new);
            disk.goes(Goes::Well);
            assert!(saved.is_err() || matches!(goes, Goes::WrongAt(..)));
            for later in disk.after_a_power_cut().into_iter().chain([disk]) {
                let now = on(&later).read(FILE).unwrap();
                assert!(
                    now == after || (saved.is_err() && now == before),
                    "{goes:?}"
                );
                let _ = save(&later, "New", &new).unwrap();
                assert!(on(&later).read(FILE).unwrap() == after, "{goes:?}");
            }
        }
    }
}

#[test]
fn a_disk_that_says_it_went_well_when_it_did_not_leaves_the_old_song() {
    let start = Pretend::empty();
    let _ = save(&start, "Old", &small()).unwrap();
    let before = on(&start).read(FILE).unwrap();
    let after = bytes_with("New", &small());
    let counted = start.copy();
    counted.goes(Goes::Well);
    let _ = save(&counted, "New", &small()).unwrap();
    let lies = |step| {
        let disk = start.copy();
        disk.goes(Goes::LiesAt(step));
        let saved = save(&disk, "New", &small());
        let now = on(&disk).read(FILE).unwrap();
        assert!(
            now == if saved.is_ok() { &after } else { &before }[..],
            "{step}"
        );
        saved.is_err()
    };
    assert!((0..counted.steps()).filter(|step| lies(*step)).count() > 1);
}

#[test]
fn a_file_that_could_not_be_finished_does_not_fill_the_disk() {
    let disk = Pretend::empty();
    let _ = save(&disk, "Old", &small()).unwrap();
    disk.goes(Goes::WrongAt(3, ErrorKind::StorageFull));
    assert!(save(&disk, "New", &small()).is_err());
    assert_eq!(on(&disk).names(), [FILE]);
}

#[test]
fn a_new_song_never_takes_the_place_of_another() {
    let disk = Pretend::empty();
    let place = on(&disk);
    let (song, files) = small();
    let mut used = Vec::new();
    for name in ["Mine", "Mine?", "mine", "../Mine", "..."] {
        let file = free_name(place, name).unwrap();
        let _ = write_new(place, &file, name, &song, from(&files)).unwrap();
        assert!(write_new(place, &file, "Other", &song, from(&files)).is_err());
        let there = SongFile::open(place, &file).unwrap().song().unwrap();
        assert_eq!(there.name, name);
        used.push(file);
    }
    let wanted = ["Mine", "Mine 2", "mine 3", "Mine 4", "Song"];
    assert_eq!(used, wanted.map(|name| format!("{name}.{ENDING}")));
}

#[test]
fn a_song_is_written_by_one_at_a_time() {
    let disk = Pretend::empty();
    let (song, files) = small();
    let (begun, has_begun) = std::sync::mpsc::channel();
    std::thread::scope(|threads| {
        let mut second = None;
        let page = write_over(on(&disk), FILE, "First", &song, |it| {
            second.get_or_insert_with(|| {
                let (begun, disk, song, files) = (begun.clone(), &disk, &song, &files);
                threads.spawn(move || {
                    let page = write_over(on(disk), FILE, "Second", song, |it| {
                        let _ = begun.send(());
                        from(files)(it)
                    });
                    assert_eq!(page.unwrap().missing, []);
                })
            });
            let wait = std::time::Duration::from_millis(100);
            assert!(has_begun.recv_timeout(wait).is_err());
            from(&files)(it)
        });
        assert_eq!(page.unwrap().missing, []);
    });
    assert_eq!(opened(&disk).name, "Second");
}

#[test]
fn a_song_file_can_go_to_another_thread() {
    let (disk, song) = (Pretend::empty(), small());
    let _ = save(&disk, "Mine", &song).unwrap();
    let mut file = SongFile::open(on(&disk), FILE).unwrap();
    let opened = std::thread::scope(|threads| {
        threads
            .spawn(|| file.song().unwrap().silent)
            .join()
            .unwrap()
    });
    assert_eq!(opened, []);
}

proptest! {
    #[test]
    fn every_sound_of_any_song_is_in_its_file(
        layers in prop::collection::vec((0_u16..6, any::<bool>(), prop::option::of(1_u64..4)), 0..6),
        pad in prop::option::of(0_u16..6),
    ) {
        let file = |at: u16| tone(60 + at, 0.05);
        let mut parts = first_parts();
        if let Some(at) = pad {
            parts[1] = playing(number(&file(at)));
        }
        let made = |(at, muted, id): &(u16, bool, Option<u64>)| {
            layer(number(&file(*at)), id.map(|id| take(id, &[0.5, id as f32 / 8.0])), *muted)
        };
        let used: BTreeSet<u16> = layers.iter().map(|it| it.0).chain(pad).collect();
        let song = Song {
            parts: parts.to_vec(),
            layers: layers.iter().map(made).collect(),
            samples: used.iter().map(|at| sampled("One", &file(*at))).collect(),
            ..Song::default()
        };
        let files = used.iter().map(|at| (number(&file(*at)), file(*at))).collect();
        let song = (song, files);
        let bytes = bytes_with("Mine", &song);
        let recordings: BTreeSet<u64> = layers.iter().filter_map(|it| it.2).collect();
        let inside = unpacked(&bytes);
        prop_assert_eq!(inside.len(), 4 + used.len() + recordings.len());
        let opened = try_open(&bytes).unwrap();
        prop_assert_eq!(opened.silent, vec![]);
        prop_assert_eq!(&opened.song, &song.0);
        prop_assert_eq!(heard(&opened.song), heard(&song.0));
        prop_assert!(waves(&opened.song) == waves(&song.0));
    }
}
