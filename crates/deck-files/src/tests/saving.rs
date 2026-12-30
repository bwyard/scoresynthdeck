use super::*;

#[test]
fn a_saved_song_is_listed_newest_first_and_opens_the_same() -> Result<()> {
    let place = tempfile::tempdir()?;
    let folder = place.path().join("not made yet");
    save(&folder, "song-1", &Song::default())?;
    save(&folder, "song-2", &beat())?;
    assert_eq!(names(&folder, Saved::Song), ["song-2", "song-1"]);
    assert_eq!(open(&folder, "song-2")?, beat());
    Ok(())
}

#[test]
fn the_song_being_made_is_kept_apart_from_the_saved_ones() -> Result<()> {
    let place = tempfile::tempdir()?;
    let folder = place.path().join("not made yet");
    assert!(kept(&folder).is_err());
    keep(&folder, &Song::default(), None)?;
    keep(&folder, &beat(), None)?;
    assert_eq!(kept(&folder)?.0, beat());
    assert_eq!(names(&folder, Saved::Song), Vec::<String>::new());
    assert!(!folder.join("current.new").exists());
    Ok(())
}

#[test]
fn a_song_is_saved_with_all_its_parts_and_what_was_sung_in_them() -> Result<()> {
    let place = tempfile::tempdir()?;
    let arrange = |how| Change::Arrange { how };
    let name = Some(SectionName::Chorus);
    let song = sung()
        .changed(arrange(Arrange::Copy))
        .changed(arrange(Arrange::Name { name }))
        .changed(Change::Bars { bars: 4 })
        .changed(arrange(Arrange::Times { place: 0, times: 3 }))
        .changed(arrange(Arrange::Open { section: 0 }));
    save(place.path(), "song-1", &song)?;
    let opened = open(place.path(), "song-1")?;
    assert_eq!(opened, song);
    assert_eq!(heard(&opened), [0.25, -0.5, 0.25, -0.5]);
    Ok(())
}

#[test]
fn a_new_layer_beside_the_first_group_is_saved_with_its_group_and_its_notes() -> Result<()> {
    let place = tempfile::tempdir()?;
    let add = NoteChange::Add {
        layer: 0,
        at: 240,
        length: 240,
        part: 0,
        note: 64,
    };
    let song = [
        Change::Output {
            source: Source::Keys,
            output: LEFT,
        },
        Change::NewLayer,
        Change::Note { how: add },
    ]
    .into_iter()
    .fold(beat(), Song::changed);
    save(place.path(), "song-1", &song)?;
    let opened = open(place.path(), "song-1")?;
    assert_eq!(opened, song);
    assert_eq!(opened.layers[0].output, LEFT);
    assert_eq!(opened.layers[0].notes.len(), 1);
    let text = std::fs::read_to_string(place.path().join("song-1.json"))?;
    assert!(text.contains("\"format\":3"));
    Ok(())
}

#[test]
fn a_song_is_saved_with_its_groups_places_and_sliders() -> Result<()> {
    let place = tempfile::tempdir()?;
    let output = LEFT;
    let to = |source| Change::Output { source, output };
    let slide = |dial, value| Change::Mix { dial, value };
    let mut song = sung();
    for change in [
        to(Source::Layer { layer: 0 }),
        Change::Arrange { how: Arrange::Copy },
        to(Source::Beat),
        to(Source::Keys),
        to(Source::Theremin),
        slide(MixDial::Fade, 0.1),
        slide(MixDial::One, 0.2),
        slide(MixDial::Two, 0.3),
    ] {
        song = song.changed(change);
    }
    save(place.path(), "song-1", &song)?;
    let opened = open(place.path(), "song-1")?;
    assert_eq!(opened, song);
    let levels = Levels {
        fade: 0.1,
        one: 0.2,
        two: 0.3,
    };
    let mix = Mix {
        levels,
        beat: LEFT,
        keys: LEFT,
        theremin: LEFT,
    };
    assert_eq!(opened.mix, mix);
    assert!(opened.all_layers().all(|layer| layer.output == LEFT));
    let text = std::fs::read_to_string(place.path().join("song-1.json"))?;
    assert!(text.contains("\"format\":3"));
    std::fs::write(
        place.path().join("song-1.json"),
        text.replace("\"fade\":0.1", "\"fade\":1.1"),
    )?;
    assert!(open(place.path(), "song-1").is_err());
    Ok(())
}

#[test]
fn a_song_that_is_too_large_is_not_opened_and_not_written_and_says_why() -> Result<()> {
    let place = tempfile::tempdir()?;
    let text = serde_json::to_string(&beat())?;
    let spaces = " ".repeat(MOST_NOTES as usize);
    std::fs::write(place.path().join("song-1.json"), text + &spaces)?;
    let problem = open(place.path(), "song-1").err().map(|e| e.to_string());
    assert_eq!(problem.as_deref(), Some("the file is larger than 32 MB"));

    let part = Song::default().parts[0];
    let note = |at| Note {
        at,
        length: 1,
        part: 0,
        note: 60,
        velocity: 0.5,
        voice: part,
        extra: Extra::default(),
    };
    let song = Song {
        layers: vec![Layer {
            notes: (0..250_000).map(note).collect(),
            ..Layer::default()
        }],
        ..Song::default()
    };
    let problem = save(place.path(), "song-2", &song).err();
    let problem = problem.map(|e| e.to_string());
    assert_eq!(problem.as_deref(), Some("the song is larger than 32 MB"));
    assert_eq!(names(place.path(), Saved::Song), ["song-1"]);
    Ok(())
}

/// A folder in the place of the new file stops the writing, like a full disk does.
#[test]
fn a_song_that_can_not_be_written_leaves_the_old_one_whole() -> Result<()> {
    let place = tempfile::tempdir()?;
    let folder = place.path();
    keep(folder, &beat(), None)?;
    save(folder, "song-1", &beat())?;
    for name in ["current.new", "song-1.new"] {
        std::fs::create_dir(folder.join(name))?;
    }
    assert!(keep(folder, &sung(), None).is_err());
    assert!(save(folder, "song-1", &sung()).is_err());
    assert_eq!(kept(folder)?.0, beat());
    assert_eq!(open(folder, "song-1")?, beat());
    Ok(())
}

#[test]
fn a_folder_that_can_not_be_made_is_reported() -> Result<()> {
    let place = tempfile::tempdir()?;
    let folder = place.path().join("a file");
    std::fs::write(&folder, "")?;
    assert!(keep(&folder, &beat(), None).is_err());
    assert!(save(&folder, "song-1", &beat()).is_err());
    Ok(())
}

#[test]
fn a_missing_folder_has_no_songs() {
    assert_eq!(
        names(Path::new("there is no such folder"), Saved::Song),
        Vec::<String>::new()
    );
}

#[test]
fn only_songs_in_the_folder_can_be_opened() -> Result<()> {
    let place = tempfile::tempdir()?;
    let folder = place.path().join("songs");
    save(&folder, "song-1", &beat())?;
    std::fs::copy(folder.join("song-1.json"), place.path().join("song-9.json"))?;
    assert!(open(&folder, "../song-9").is_err());
    assert!(open(&folder, "song-2").is_err());
    Ok(())
}

#[test]
fn new_synths_in_loops_of_different_lengths_sound_the_same_when_opened_again() -> Result<()> {
    let place = tempfile::tempdir()?;
    let [first, ..] = first_parts();
    let looped = |name, note: u8, bars| {
        let sound = number_of(name)?;
        let voice = Part { sound, ..first };
        // Two notes at once, and one that begins before the other ends.
        let notes = [(0, 0), (0, 7), (deck_core::BEAT, 3)].map(|(at, above)| Note {
            at,
            length: 2 * deck_core::BEAT,
            part: 0,
            note: note + above,
            velocity: 0.8,
            voice,
            extra: Extra::default(),
        });
        Ok::<_, Box<dyn Error>>(Layer {
            notes: notes.into(),
            bars,
            ..Layer::default()
        })
    };
    let layers = vec![
        looped("Big mono", 36, Some(1))?,
        looped("Warm poly", 60, None)?,
        Layer {
            when: When::LastBar,
            ..looped("Pocket chip", 72, Some(3))?
        },
    ];
    let song = Song {
        bars: 4,
        layers,
        ..beat()
    }
    .changed(Change::Arrange {
        how: Arrange::Ending {
            place: 0,
            ending: Some(Ending {
                kind: EndingKind::Silence,
                beats: 1,
            }),
        },
    });
    let sound = |song: &Song| render(&Arc::new(song.clone()), 48_000, 1);
    let before = sound(&song);
    for layer in 0..3 {
        let mut without = song.clone();
        without.layers.remove(layer);
        assert_ne!(sound(&without), before, "layer {layer} is not heard");
        let mut once = song.clone();
        once.layers[layer].bars = None;
        assert_eq!(sound(&once) == before, layer == 1, "layer {layer}");
    }
    save(place.path(), "song-1", &song)?;
    let opened = open(place.path(), "song-1")?;
    assert_eq!(opened, song);
    assert_eq!(sound(&opened), before);

    // The same for one of them that is kept and put in another song.
    let (title, kept) = song.kept(Some(2)).ok_or("nothing is kept")?;
    let name = save_loop(place.path(), title, &kept)?;
    let text = std::fs::read_to_string(place.path().join(notes_file(&name)))?;
    assert!(text.contains("\"format\":4"));
    let with = |kept| sound(&beat().with_kept(kept).unwrap_or_default());
    assert_eq!(with(open_loop(place.path(), &name)?), with(kept));
    Ok(())
}

#[test]
fn a_saved_song_that_is_being_made_keeps_its_changes_in_both_places() -> Result<()> {
    let place = tempfile::tempdir()?;
    keep(place.path(), &beat(), Some("song-1"))?;
    assert_eq!(kept(place.path())?, (beat(), Some("song-1".into())));
    assert_eq!(open(place.path(), "song-1")?, beat());
    Ok(())
}

#[test]
fn a_song_only_ever_saves_itself_as_a_song_in_the_folder() -> Result<()> {
    let place = tempfile::tempdir()?;
    for name in ["../song-1", "song-/../../x", "settings"] {
        write_notes(
            place.path().into(),
            CURRENT,
            &beat(),
            belonging_to(Some(name)),
        )?;
        assert_eq!(kept(place.path())?.1, None, "{name}");
    }
    Ok(())
}

#[test]
fn two_songs_in_the_same_second_get_different_names() -> Result<()> {
    let place = tempfile::tempdir()?;
    for _ in 0..3 {
        save(place.path(), &new_name(place.path(), Saved::Song)?, &beat())?;
    }
    assert_eq!(names(place.path(), Saved::Song).len(), 3);
    Ok(())
}

#[test]
fn a_damaged_file_is_refused() -> Result<()> {
    let place = tempfile::tempdir()?;
    let faster = serde_json::to_string(&beat())?.replace("100.0", "9000.0");
    std::fs::write(place.path().join("song-1.json"), "{")?;
    std::fs::write(place.path().join("song-2.json"), faster)?;
    assert!(open(place.path(), "song-1").is_err());
    assert!(open(place.path(), "song-2").is_err());
    Ok(())
}
