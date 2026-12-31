use super::*;

#[test]
fn a_recording_can_be_written_twice_at_the_same_moment() -> Result<()> {
    let place = tempfile::tempdir()?;
    let take = Take {
        id: 5,
        ticks: 100,
        sample_rate: 8_000,
        sound: vec![0.25; 100_000].into(),
    };
    let song = Song {
        layers: vec![Layer {
            muted: false,
            notes: vec![],
            take: Some(take),
            ..Layer::default()
        }],
        ..Song::default()
    };
    let went_well = std::thread::scope(|threads| {
        let writers: Vec<_> = (0..8)
            .map(|_| threads.spawn(|| write_takes(place.path().into(), &song).is_ok()))
            .collect();
        writers
            .into_iter()
            .all(|writer| writer.join().unwrap_or(false))
    });
    assert!(went_well);
    Ok(())
}

#[test]
fn what_the_microphone_heard_is_saved_with_the_song() -> Result<()> {
    let place = tempfile::tempdir()?;
    save(place.path(), "song-1", &sung())?;
    assert_eq!(heard(&open(place.path(), "song-1")?), [0.25, -0.5]);
    keep(place.path(), &sung(), None, false)?;
    assert_eq!(heard(&last(place.path())?.0), [0.25, -0.5]);
    assert_eq!(names(place.path(), Saved::Song), ["song-1"]);
    Ok(())
}

#[test]
fn a_song_opens_without_a_recording_that_is_gone() -> Result<()> {
    let place = tempfile::tempdir()?;
    save(place.path(), "song-1", &sung())?;
    std::fs::write(place.path().join("microphone-5.wav"), "no sound")?;
    let song = open(place.path(), "song-1")?;
    assert_eq!((song.layers.len(), heard(&song)), (1, vec![]));
    Ok(())
}

#[test]
fn a_recording_that_can_not_be_read_is_told_with_the_reason() -> Result<()> {
    let place = tempfile::tempdir()?;
    let file = place.path().join("microphone-5.wav");
    save(place.path(), "song-1", &sung())?;
    let told = || -> Result<Option<String>> {
        let place = place.path();
        Ok(silent(place.into(), &open(place, "song-1")?))
    };
    assert_eq!(told()?, None);
    std::fs::write(&file, "no sound")?;
    let begins = "A recording in this song is silent: ";
    assert_eq!(told()?, Some(format!("{begins}its file is damaged")));
    std::fs::remove_file(&file)?;
    assert_eq!(told()?, Some(format!("{begins}its file is gone")));
    // It has no bytes in it, but it says that it is this long.
    std::fs::File::create(&file)?.set_len(MOST_SOUND + 1)?;
    let why = "the file is larger than 128 MB";
    assert_eq!(told()?, Some(format!("{begins}{why}")));
    Ok(())
}

#[test]
fn many_silent_recordings_are_counted_and_a_copied_one_only_once() {
    let layer = |id| Layer {
        take: Some(Take {
            id,
            ticks: 100,
            sample_rate: 8_000,
            sound: Arc::from([]),
        }),
        ..Layer::default()
    };
    let song = Song {
        layers: vec![layer(1), layer(2), layer(1)],
        ..Song::default()
    };
    let told = silent(Path::new("there is no such folder").into(), &song);
    let wanted = "2 recordings in this song are silent: its file is gone";
    assert_eq!(told.as_deref(), Some(wanted));
}

#[test]
fn a_song_is_not_written_down_without_its_recording() -> Result<()> {
    let place = tempfile::tempdir()?;
    let folder = place.path();
    std::fs::create_dir(folder.join("microphone-5.new"))?;
    assert!(save(folder, "song-1", &sung()).is_err());
    assert!(keep(folder, &sung(), None, false).is_err());
    assert_eq!(names(folder, Saved::Song), Vec::<String>::new());
    assert!(kept(folder).is_err());
    Ok(())
}

#[test]
fn a_recording_that_is_gone_from_memory_does_not_replace_its_file() -> Result<()> {
    let place = tempfile::tempdir()?;
    let folder = place.path();
    save(folder, "song-1", &sung())?;
    let mut silent = sung();
    silent.layers[0].take = silent.layers[0].take.take().map(|take| Take {
        sound: vec![].into(),
        ..take
    });
    keep(folder, &silent, None, false)?;
    assert_eq!(heard(&open(folder, "song-1")?), [0.25, -0.5]);
    std::fs::remove_file(folder.join("microphone-5.wav"))?;
    keep(folder, &silent, None, false)?;
    assert!(!folder.join("microphone-5.wav").exists());
    Ok(())
}

#[test]
fn a_recording_with_impossible_numbers_is_silent() -> Result<()> {
    let place = tempfile::tempdir()?;
    let mut song = sung();
    song.layers[0].take = song.layers[0].take.take().map(|take| Take {
        sound: vec![0.5, f32::NAN].into(),
        ..take
    });
    save(place.path(), "song-1", &song)?;
    assert_eq!(heard(&open(place.path(), "song-1")?), Vec::<f32>::new());
    Ok(())
}
