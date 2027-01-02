use super::*;
use deck_core::BoxKind;

#[test]
fn an_empty_layer_is_saved_as_any_other_and_makes_a_sound_file() -> Result<()> {
    let place = tempfile::tempdir()?;
    let song = beat().changed(Change::NewLayer);
    keep(place.path(), &song, Some("song-1"))?;
    assert_eq!(open(place.path(), "song-1")?, song);
    assert_eq!(kept(place.path())?.0, song);
    save_sound(place.path(), "song-1", song)?;
    assert!(place.path().join("song-1.wav").exists());
    // This is all that a layer had in the first version, which can still read it.
    let text = std::fs::read_to_string(place.path().join("song-1.json"))?;
    let saved: serde_json::Value = serde_json::from_str(&text)?;
    assert_eq!(
        saved["layers"],
        serde_json::json!([{ "muted": false, "notes": [] }])
    );
    assert_ne!(saved["format"], 2);
    Ok(())
}

#[test]
fn a_layer_that_waits_with_a_sound_is_saved_with_it() -> Result<()> {
    let place = tempfile::tempdir()?;
    let voice = deck_core::first_parts()[3];
    let song = beat().changed(Change::NewSound { voice });
    save(place.path(), "song-1", &song)?;
    assert_eq!(open(place.path(), "song-1")?, song);
    assert_eq!(song.layers[0].voice(), Some(&voice));
    let text = std::fs::read_to_string(place.path().join("song-1.json"))?;
    let saved: serde_json::Value = serde_json::from_str(&text)?;
    assert_eq!(saved["format"], 9);
    Ok(())
}

#[test]
fn a_split_that_needs_to_be_known_gets_a_new_format_and_any_other_keeps_its_own() -> Result<()> {
    let place = tempfile::tempdir()?;
    let read = || std::fs::read_to_string(place.path().join("song-1.json"));
    let add = |part, at| {
        let how = NoteChange::Add {
            layer: 0,
            at,
            length: 240,
            part,
            note: 64,
        };
        Change::Note { how }
    };
    // At the start of the second bar the two sounds begin the other way round.
    let notes = [add(0, 0), add(1, 240), add(1, 3840), add(0, 3840)];
    let edits = [Change::NewLayer].into_iter().chain(notes);
    let song = edits.fold(beat(), Song::changed);
    save(place.path(), "song-1", &song)?;
    let format = |text: &str| -> Result<Option<u64>> {
        let saved: serde_json::Value = serde_json::from_str(text)?;
        Ok(saved["format"].as_u64())
    };
    let before = read()?;
    assert!(!before.contains("together") && format(&before)? < Some(6));
    // Two sounds after each other need nothing of each other.
    let easy = [Change::NewLayer, add(0, 0), add(1, 240)];
    let easy = easy.into_iter().fold(beat(), Song::changed);
    let easy = easy.changed(Change::Split { layer: 0 });
    assert_eq!(easy.layers.len(), 2);
    save(place.path(), "song-1", &easy)?;
    assert_eq!(format(&read()?)?, format(&before)?);
    let split = song.changed(Change::Split { layer: 0 });
    assert_eq!(split.layers.len(), 2);
    save(place.path(), "song-1", &split)?;
    assert_eq!(open(place.path(), "song-1")?, split);
    let mut saved: serde_json::Value = serde_json::from_str(&read()?)?;
    assert_eq!(saved["format"], 6);
    // Without it every note is still there.
    for layer in saved["layers"].as_array_mut().unwrap() {
        assert!(layer.as_object_mut().unwrap().remove("together").is_some());
    }
    std::fs::write(place.path().join("song-1.json"), saved.to_string())?;
    let without = open(place.path(), "song-1")?;
    let notes = |song: &Song| {
        song.layers
            .iter()
            .map(|it| it.notes.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(notes(&without), notes(&split));
    Ok(())
}

#[test]
fn only_a_song_with_parts_needs_a_newer_version() -> Result<()> {
    let place = tempfile::tempdir()?;
    let format = |song: &Song| -> Result<bool> {
        save(place.path(), "song-1", song)?;
        let text = std::fs::read_to_string(place.path().join("song-1.json"))?;
        Ok(text.contains("\"format\":2"))
    };
    assert!(!format(&beat())?);
    assert!(format(
        &beat().changed(Change::Arrange { how: Arrange::Copy })
    )?);
    Ok(())
}

#[test]
fn a_place_that_is_different_is_saved_with_its_voice_and_only_then_needs_the_newest_version()
-> Result<()> {
    let place = tempfile::tempdir()?;
    let read = || std::fs::read_to_string(place.path().join("song-1.json"));
    let arrange = |song: Song, how| {
        song.clone()
            .changed(Change::Arrange { how })
            .followed_from(&song)
    };
    let twice = arrange(sung(), Arrange::Again { section: 0 });
    save(place.path(), "song-1", &twice)?;
    assert!(read()?.contains("\"format\":2") && !read()?.contains("\"id\":1,\"muted"));
    let here = arrange(twice.clone(), Arrange::Here { place: 1 });
    save(place.path(), "song-1", &here)?;
    assert!(read()?.contains("\"format\":4"));
    let opened = open(place.path(), "song-1")?;
    assert_eq!(opened, here);
    let voices = opened.all_layers().filter(|layer| {
        layer
            .take
            .as_ref()
            .is_some_and(|take| !take.sound.is_empty())
    });
    assert_eq!(voices.count(), 2);
    // Both places have the same recording, so there is one file of it.
    assert_eq!(takes_in(place.path())?, 1);
    std::fs::write(
        place.path().join("song-1.json"),
        read()?.replace("\"of\":0", "\"of\":9"),
    )?;
    assert!(open(place.path(), "song-1").is_err());
    assert_eq!(arrange(here, Arrange::AsElsewhere), twice);
    Ok(())
}

#[test]
fn a_song_that_never_used_the_groups_is_written_as_before() -> Result<()> {
    let place = tempfile::tempdir()?;
    save(place.path(), "song-1", &sung())?;
    let text = std::fs::read_to_string(place.path().join("song-1.json"))?;
    assert!(text.contains("\"format\":1"));
    assert!(!text.contains("mix") && !text.contains("output"));
    Ok(())
}

#[test]
fn a_song_from_the_first_version_opens_with_everything_in_it() -> Result<()> {
    let place = tempfile::tempdir()?;
    std::fs::write(place.path().join("song-1.json"), oldest().to_string())?;
    let song = open(place.path(), "song-1")?;
    let part = Part {
        sound: 3,
        knobs: [0.1, 0.2, 0.3, 0.4],
        note: 40,
        volume: 0.6,
        shape: Shape::default(),
        movement: Movement::default(),
        sample: None,
        stops: 0,
        strip: Strip::default(),
    };
    let note = Note {
        at: 480,
        length: 100,
        part: 1,
        note: 40,
        velocity: 0.5,
        voice: part,
        extra: Extra::default(),
    };
    let mut steps = Song::default().steps;
    steps[2][5] = Some(40);
    let wanted = Song {
        tempo: 125.0,
        bars: 4,
        parts: vec![part; 17],
        steps,
        layers: vec![Layer {
            muted: true,
            notes: vec![note],
            take: None,
            lines: vec![],
            output: Output::default(),
            ..Layer::default()
        }],
        effects: Effects::default(),
        easy: Easy::default(),
        ..Song::default()
    };
    assert_eq!(song, wanted);
    // Everything is at full, from both speakers, as it was then.
    assert!(song.has_first_mix() && !song.has_sides());
    assert_eq!(song.mix.levels, Levels::default());
    Ok(())
}

#[test]
fn a_song_is_saved_with_its_shapes() -> Result<()> {
    let place = tempfile::tempdir()?;
    let song = shaped(Shape {
        attack: 0.1,
        release: 0.2,
        cutoff: 0.3,
        resonance: 0.4,
    });
    save(place.path(), "song-1", &song)?;
    assert_eq!(open(place.path(), "song-1")?, song);
    Ok(())
}

#[test]
fn a_song_from_before_there_were_shapes_still_opens() -> Result<()> {
    let place = tempfile::tempdir()?;
    let song = shaped(Shape::default());
    let shape = format!(",\"shape\":{}", serde_json::to_string(&Shape::default())?);
    let old = serde_json::to_string(&song)?.replace(&shape, "");
    assert!(!old.contains("shape"));
    std::fs::write(place.path().join("song-1.json"), old)?;
    assert_eq!(open(place.path(), "song-1")?, song);
    Ok(())
}

#[test]
fn the_movement_is_saved_and_older_songs_have_none() -> Result<()> {
    let place = tempfile::tempdir()?;
    let movement = Movement {
        what: 0.1,
        amount: 0.2,
        speed: 0.3,
        kind: 0.4,
    };
    let mut song = beat();
    song.parts[1].movement = movement;
    save(place.path(), "song-1", &song)?;
    assert_eq!(open(place.path(), "song-1")?, song);
    let part = |movement| {
        serde_json::Result::Ok(format!(
            ",\"movement\":{}",
            serde_json::to_string(&movement)?
        ))
    };
    let old = serde_json::to_string(&song)?
        .replace(&part(movement)?, "")
        .replace(&part(Movement::default())?, "");
    assert!(!old.contains("movement"));
    std::fs::write(place.path().join("song-2.json"), old)?;
    assert_eq!(open(place.path(), "song-2")?, beat());
    Ok(())
}

#[test]
fn the_effects_are_saved_and_older_songs_have_none() -> Result<()> {
    let place = tempfile::tempdir()?;
    let effects = Effects {
        echo: 0.1,
        echo_time: 0.2,
        reverb: 0.3,
        room: 0.4,
    };
    let song = Song { effects, ..beat() };
    save(place.path(), "song-1", &song)?;
    assert_eq!(open(place.path(), "song-1")?, song);
    let part = format!(",\"effects\":{}", serde_json::to_string(&effects)?);
    let old = serde_json::to_string(&song)?.replace(&part, "");
    assert!(!old.contains("effects"));
    std::fs::write(place.path().join("song-2.json"), old)?;
    assert_eq!(open(place.path(), "song-2")?, beat());
    Ok(())
}

#[test]
fn the_swing_is_saved_and_older_songs_have_none() -> Result<()> {
    let place = tempfile::tempdir()?;
    let song = beat().changed(Change::Swing { amount: 0.5 });
    save(place.path(), "song-1", &song)?;
    assert_eq!(open(place.path(), "song-1")?, song);
    let file = place.path().join("song-1.json");
    let text = std::fs::read_to_string(&file)?;
    assert!(text.contains("\"swing\":0.5"));
    std::fs::write(&file, text.replace("\"swing\":0.5", "\"swing\":1.5"))?;
    assert!(open(place.path(), "song-1").is_err());
    save(place.path(), "song-2", &beat())?;
    let old = std::fs::read_to_string(place.path().join("song-2.json"))?;
    assert!(!old.contains("swing"));
    assert!(!open(place.path(), "song-2")?.has_swing());
    Ok(())
}

#[test]
fn a_triplet_in_the_beat_is_saved_and_only_then_an_older_app_can_not_open_it() -> Result<()> {
    let place = tempfile::tempdir()?;
    let file = place.path().join("song-1.json");
    save(place.path(), "song-1", &beat())?;
    let old = std::fs::read_to_string(&file)?;
    assert!(old.contains("\"format\":1") && !old.contains("between"));
    let song = beat().changed(Change::Hit {
        part: 1,
        at: 160,
        note: Some(35),
    });
    save(place.path(), "song-1", &song)?;
    assert_eq!(open(place.path(), "song-1")?, song);
    let text = std::fs::read_to_string(&file)?;
    assert!(text.contains("\"format\":6"));
    // In a part that is not open too.
    let copied = song.changed(Change::Arrange { how: Arrange::Copy });
    save(
        place.path(),
        "song-2",
        &copied.clone().changed(Change::Hit {
            part: 1,
            at: 160,
            note: None,
        }),
    )?;
    let text = std::fs::read_to_string(place.path().join("song-2.json"))?;
    assert!(text.contains("\"format\":6"));
    let wrong = std::fs::read_to_string(&file)?.replace("\"at\":160", "\"at\":161");
    std::fs::write(&file, wrong)?;
    assert!(open(place.path(), "song-1").is_err());
    Ok(())
}

#[test]
fn how_often_a_step_plays_is_saved_and_only_then_an_older_app_can_not_open_it() -> Result<()> {
    let place = tempfile::tempdir()?;
    let file = place.path().join("song-1.json");
    let text_of = |song: &Song| -> Result<String> {
        save(place.path(), "song-1", song)?;
        assert_eq!(open(place.path(), "song-1")?, *song);
        Ok(std::fs::read_to_string(&file)?)
    };
    let note = Note {
        at: 0,
        length: STEP,
        part: 0,
        note: 60,
        velocity: 0.8,
        voice: beat().parts[0],
        extra: Extra::default(),
    };
    let layers = vec![Layer {
        notes: vec![note],
        ..Layer::default()
    }];
    let song = Song { layers, ..beat() };
    let old = text_of(&song)?;
    assert!(!old.contains("extra") && !old.contains("special"));
    assert!(!old.contains("\"format\":7"));
    let of = |chance| Change::Note {
        how: NoteChange::Chance {
            layer: 0,
            index: 0,
            chance,
        },
    };
    let in_layer = song.changed(of(50));
    let text = text_of(&in_layer)?;
    assert!(text.contains("\"format\":7") && text.contains("\"extra\":{\"chance\":50}"));
    // Always is as before, to the last letter.
    let back = in_layer.changed(of(100));
    assert_eq!(text_of(&back)?, old);
    let part = 1;
    let in_beat = beat().changed(Change::Note {
        how: NoteChange::HitChance {
            part,
            at: 0,
            chance: 25,
        },
    });
    assert!(in_beat.has_extras());
    // In a part that is not open too.
    let copied = in_beat.changed(Change::Arrange { how: Arrange::Copy });
    let without = copied.changed(Change::Step {
        part,
        step: 0,
        note: None,
    });
    assert_eq!(without.special, []);
    let text = text_of(&without)?;
    assert!(text.contains("\"format\":7"));
    std::fs::write(&file, text.replace("\"chance\":25", "\"chance\":0"))?;
    assert!(open(place.path(), "song-1").is_err());
    Ok(())
}

#[test]
fn how_the_keys_are_played_is_saved_and_older_songs_have_no_help() -> Result<()> {
    let place = tempfile::tempdir()?;
    let easy = Easy {
        scale: Scale::Ryukyu,
        home: 9,
        chord: Chord::Wide,
        strum: Strum::Slow,
        arpeggio: Arpeggio::UpDown,
        pace: Pace::Three,
    };
    let song = beat().changed(Change::Easy { easy });
    save(place.path(), "song-1", &song)?;
    assert_eq!(open(place.path(), "song-1")?, song);
    let part = format!(",\"easy\":{}", serde_json::to_string(&easy)?);
    let old = serde_json::to_string(&song)?.replace(&part, "");
    assert!(!old.contains("easy"));
    std::fs::write(place.path().join("song-2.json"), old)?;
    assert_eq!(open(place.path(), "song-2")?, beat());
    Ok(())
}

/// So a later version can do more to each sound, and the songs of this one stay as they are.
#[test]
fn what_a_song_does_not_say_of_the_mixer_changes_nothing() -> Result<()> {
    let strip: Strip = serde_json::from_str(r#"{"echo": 0.5}"#)?;
    let rest = Strip::default();
    assert_eq!(strip, Strip { echo: 0.5, ..rest });
    let mut old = serde_json::to_value(Song::default())?;
    old.as_object_mut()
        .and_then(|song| song.insert("mixer".into(), serde_json::json!({ "isMakingRoom": true })));
    let song: Song = serde_json::from_value(old)?;
    assert!(song.mixer.is_making_room);
    assert_eq!(song.mixer.room.to_bits(), 0.5_f32.to_bits());
    Ok(())
}

#[test]
fn a_song_says_nothing_of_the_mixer_until_it_is_used() -> Result<()> {
    let place = tempfile::tempdir()?;
    let written = |song: &Song| -> Result<String> {
        save(place.path(), "song-1", song)?;
        assert_eq!(open(place.path(), "song-1")?, *song);
        Ok(std::fs::read_to_string(place.path().join("song-1.json"))?)
    };
    let plain = Song {
        layers: vec![sung().layers.remove(0)],
        ..Song::default()
    };
    let text = written(&plain)?;
    assert!(
        !["strip", "mixer", "quiet"]
            .iter()
            .any(|word| text.contains(word))
    );
    assert!(!text.contains("\"format\":6"));
    let mut pad = plain.clone();
    pad.parts.iter_mut().skip(4).take(1).for_each(|part| {
        part.strip.echo = 0.7;
    });
    let [mut voice, ..] = first_parts();
    voice.strip.reverb = 0.7;
    let mut note = plain.clone();
    note.layers.push(Layer {
        notes: vec![Note {
            at: 0,
            length: 100,
            part: 0,
            note: 60,
            velocity: 0.5,
            voice,
            extra: Extra::default(),
        }],
        ..Layer::default()
    });
    let changed = [
        Change::Strip {
            layer: 0,
            dial: StripDial::Reverb,
            value: 0.1,
        },
        Change::Mixer {
            dial: MixerDial::Room,
            value: 0.3,
        },
        Change::Off { part: 2, off: true },
        Change::MakeRoom { on: true },
    ];
    let changed = changed.map(|change| plain.clone().changed(change));
    for song in changed.iter().chain([&pad, &note]) {
        assert!(written(song)?.contains("\"format\":6"));
    }
    let solo = plain.soloed(Solo::Part { part: 1 });
    save(place.path(), "song-1", &solo)?;
    assert_eq!(open(place.path(), "song-1")?.mixer, Song::default().mixer);
    Ok(())
}

#[test]
fn a_song_with_effects_made_of_boxes_keeps_all_of_them_and_needs_this_version() -> Result<()> {
    let place = tempfile::tempdir()?;
    let ready = |rig, ready| Change::Rig {
        rig,
        how: RigChange::Ready { ready: Some(ready) },
    };
    let sent = |what, rig| Change::Through {
        what,
        to: Through { rig, share: 0.7 },
    };
    let group = SoundGroup::Two;
    let ways = [
        Sent::Part { part: 3 },
        Sent::Layer { layer: 0 },
        Sent::Group { group },
        Sent::Song,
    ];
    let first = Song {
        layers: vec![sung().layers.remove(0)],
        ..Song::default()
    };
    for what in ways {
        let song = first.clone().changed(ready(0, 0)).changed(ready(1, 11));
        let to = Through { rig: 1, share: 0.4 };
        let how = RigChange::GoOn { to };
        let song = song
            .changed(sent(what, 2))
            .changed(Change::Rig { rig: 1, how });
        assert_eq!(song.rigs[1].next(), to);
        assert!(!song.has_no_rigs() && song.rigs.len() == 2);
        save(place.path(), "song-1", &song)?;
        let text = std::fs::read_to_string(place.path().join("song-1.json"))?;
        assert!(text.contains("\"format\":8"), "{text}");
        assert_eq!(open(place.path(), "song-1")?, song);
    }
    Ok(())
}

/// Otherwise it would say that the file is damaged.
#[test]
fn with_a_new_synth_an_older_version_says_that_the_song_is_too_new() -> Result<()> {
    let place = tempfile::tempdir()?;
    let has_format = |song: &Song, format: &str| -> Result<bool> {
        save(place.path(), "song-1", song)?;
        assert_eq!(open(place.path(), "song-1")?, *song);
        let text = std::fs::read_to_string(place.path().join("song-1.json"))?;
        Ok(text.contains(format))
    };
    let new = number_of("Big mono")?;
    let in_every_part = |sound| {
        let song = Song::default();
        let parts = song.parts.iter().map(|part| Part { sound, ..*part });
        Song {
            parts: parts.collect(),
            ..song
        }
    };
    assert!(has_format(&in_every_part(new - 1), "\"format\":1")?);
    for sound in [new, number_of("BeepBox FM")?] {
        assert!(has_format(&in_every_part(sound), "\"format\":4")?);
    }
    let last = u8::try_from(deck_core::SOUNDS.len() - 1)?;
    for sound in [number_of("Stab")?, last] {
        assert!(has_format(&in_every_part(sound), "\"format\":8")?);
    }
    let mut played = sung();
    let [first, ..] = first_parts();
    let layer = played.layers.first_mut().ok_or("no layer")?;
    layer.notes.push(Note {
        at: 0,
        length: 10,
        part: 0,
        note: 60,
        velocity: 0.5,
        voice: Part {
            sound: new,
            ..first
        },
        extra: Extra::default(),
    });
    assert!(has_format(&played, "\"format\":4")?);
    // As the own sound of one note, and next to what a format before it was for.
    let note = played.layers[0].notes.last_mut().ok_or("no note")?;
    note.voice.sound = last;
    assert!(has_format(&played, "\"format\":8")?);
    let note = played.layers[0].notes.last_mut().ok_or("no note")?;
    note.extra.chance = 50;
    assert!(has_format(&played, "\"format\":8")?);
    let note = played.layers[0].notes.last_mut().ok_or("no note")?;
    note.voice.sound = new;
    assert!(has_format(&played, "\"format\":7")?);
    Ok(())
}

#[test]
fn a_volume_is_saved_and_only_then_an_older_version_refuses_the_song() -> Result<()> {
    let place = tempfile::tempdir()?;
    let written = |song: &Song| -> Result<String> {
        save(place.path(), "song-1", song)?;
        assert_eq!(open(place.path(), "song-1")?, *song);
        Ok(std::fs::read_to_string(place.path().join("song-1.json"))?)
    };
    let loudness = |layer, volume| Change::Loudness { layer, volume };
    let mute = |layer| Change::Mute { layer, muted: true };
    let round = Change::Round {
        layer: 0,
        bars: Some(1),
    };
    let fade = Ending {
        kind: EndingKind::Fade,
        beats: 4,
    };
    let ending = |ending| Change::Arrange {
        how: Arrange::Ending { place: 0, ending },
    };
    let when = |layer, when| Change::When { layer, when };
    assert!(sung().bars > 1);
    for change in [
        loudness(Some(0), 0.4),
        loudness(None, 1.5),
        mute(None),
        round,
        ending(Some(fade)),
        when(Some(0), When::LastBar),
        when(None, When::NotLastBar),
        Change::Swing { amount: 0.5 },
    ] {
        let song = sung()
            .changed(change)
            .changed(Change::Arrange { how: Arrange::Copy });
        assert!(written(&song)?.contains("\"format\":4"));
    }
    let as_before = sung()
        .changed(loudness(Some(0), 0.4))
        .changed(loudness(Some(0), 1.0))
        .changed(ending(Some(fade)))
        .changed(ending(None))
        .changed(Change::Swing { amount: 0.5 })
        .changed(Change::Swing { amount: 0.0 })
        .changed(when(Some(0), When::LastBar))
        .changed(when(Some(0), When::Always))
        .changed(mute(Some(0)));
    let text = written(&as_before)?;
    assert!(text.contains("\"format\":1") && !text.contains("volume\":1"));
    assert!(!text.contains("\"beat\"") && !text.contains("ending"));
    Ok(())
}

#[test]
fn a_song_with_a_move_says_so_and_opens_as_it_was() -> Result<()> {
    let place = tempfile::tempdir()?;
    let dial = SweepDial::Shape {
        dial: ShapeDial::Cutoff,
    };
    let echo = SweepDial::Effect {
        dial: EffectDial::Echo,
    };
    let slow = |dial| Change::Sweep {
        layer: None,
        dial,
        from: 0.2,
        to: 0.9,
        bars: 2,
    };
    let song = beat().changed(slow(dial)).changed(slow(echo));
    save(place.path(), "song-1", &song)?;
    let file = place.path().join("song-1.json");
    let text = std::fs::read_to_string(&file)?;
    assert!(text.contains("\"format\":8") && text.contains("\"sweep\""));
    assert_eq!(open(place.path(), "song-1")?, song);
    // Without its moves it is a song as before.
    let layers = (0..2).map(|_| Change::RemoveLayer { layer: 0 });
    let song = layers.fold(song, Song::changed);
    save(place.path(), "song-1", &song)?;
    let text = std::fs::read_to_string(&file)?;
    assert!(text.contains("\"format\":1") && !text.contains("sweep"));
    Ok(())
}

#[test]
fn an_own_name_of_a_part_is_saved_and_a_ready_one_needs_no_newer_version() -> Result<()> {
    let place = tempfile::tempdir()?;
    let named = |name| {
        sung().changed(Change::Arrange {
            how: Arrange::Name { name: Some(name) },
        })
    };
    let written = |song: &Song| -> Result<String> {
        save(place.path(), "song-1", song)?;
        Ok(std::fs::read_to_string(place.path().join("song-1.json"))?)
    };
    assert!(written(&named(SectionName::Verse))?.contains("\"name\":\"Verse\""));
    assert!(!written(&named(SectionName::Verse))?.contains("\"format\":8"));
    let hook = named(SectionName::Own(OwnName::try_from("Hook 2".to_owned())?));
    let text = written(&hook)?;
    assert!(text.contains("\"format\":8") && text.contains("{\"Own\":\"Hook 2\"}"));
    let opened = open(place.path(), "song-1")?;
    assert!(opened.sections().eq(hook.sections()));
    let file = place.path().join("song-1.json");
    std::fs::write(&file, text.replace("Hook 2", ""))?;
    assert!(open(place.path(), "song-1").is_err());
    Ok(())
}

#[test]
fn a_row_of_effects_is_saved_as_it_is_and_an_older_version_refuses_it() -> Result<()> {
    let place = tempfile::tempdir()?;
    let what = Sent::Part { part: 1 };
    let effects = |how| Change::Effects { what, how };
    let put = |kind_of_box| effects(RigChange::Put { kind_of_box });
    let off = |id| effects(RigChange::Off { id, off: true });
    let ready = effects(RigChange::Ready { ready: Some(0) });
    for (changes, format) in [
        (vec![ready], 8),
        (vec![ready, off(None)], 10),
        (vec![ready, put(BoxKind::Filter)], 10),
        (
            vec![put(BoxKind::Filter), put(BoxKind::Echo), off(Some(0))],
            10,
        ),
    ] {
        let song = changes.into_iter().fold(beat(), Song::changed);
        save(place.path(), "song-1", &song)?;
        let text = std::fs::read_to_string(place.path().join("song-1.json"))?;
        assert!(text.contains(&format!("\"format\":{format}")), "{text}");
        assert_eq!(open(place.path(), "song-1")?, song);
    }
    Ok(())
}

#[test]
fn an_effect_that_nothing_uses_is_not_saved_and_keeps_no_older_version_out() -> Result<()> {
    let place = tempfile::tempdir()?;
    let effect = Change::Effects {
        what: Sent::Layer { layer: 0 },
        how: RigChange::Put {
            kind_of_box: BoxKind::Filter,
        },
    };
    let changes = [Change::NewLayer, effect, Change::RemoveLayer { layer: 0 }];
    let song = changes.into_iter().fold(beat(), Song::changed);
    assert_eq!(song.rigs.len(), 1);
    save(place.path(), "song-1", &song)?;
    save(place.path(), "song-2", &beat())?;
    let text = |name| std::fs::read_to_string(place.path().join(name));
    assert_eq!(open(place.path(), "song-1")?, open(place.path(), "song-2")?);
    assert!(!text("song-1.json")?.contains("rigs"));
    Ok(())
}

#[test]
fn a_song_from_a_newer_version_is_refused_and_left_whole() -> Result<()> {
    let place = tempfile::tempdir()?;
    let file = place.path().join("song-1.json");
    save(place.path(), "song-1", &beat())?;
    let text = std::fs::read_to_string(&file)?;
    let newer = text.replace("\"format\":1", &format!("\"format\":{}", FORMAT + 1));
    assert_ne!(text, newer);
    std::fs::write(&file, &newer)?;
    let problem = open(place.path(), "song-1").err().map(|e| e.to_string());
    assert!(problem.is_some_and(|text| text.contains("newer version")));
    assert_eq!(std::fs::read_to_string(&file)?, newer);
    Ok(())
}
