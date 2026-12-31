use super::*;
use crate::older::bring_over;
use crate::samples::FOLDER;
use crate::save;
use crate::song_file::tests::{packed, unpacked};
use crate::song_file::{ENDING, SongFile, Sound, write_over};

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

/// The file of a version that knows more says a higher number.
fn from_a_newer_version(file: &Path) {
    let bytes = std::fs::read(file).unwrap();
    let mut pieces = unpacked(&bytes);
    let page = pieces.iter_mut().find(|(path, _)| path == "about.json");
    let page = &mut page.unwrap().1;
    let mut about: serde_json::Value = serde_json::from_slice(page).unwrap();
    about["fileFormat"] = 99.into();
    *page = serde_json::to_vec(&about).unwrap();
    std::fs::write(file, packed(&pieces)).unwrap();
}

type Spoil = fn(&Path);

#[test]
fn a_song_whose_file_can_not_be_replaced_goes_on_in_a_new_one() {
    let cut_off = |file: &Path| {
        let bytes = std::fs::read(file).unwrap();
        std::fs::write(file, &bytes[..bytes.len() / 2]).unwrap();
    };
    let cases: [(Spoil, &str); 2] = [
        (cut_off, "it is damaged"),
        (
            from_a_newer_version,
            "it was made with a newer version of Synth Deck",
        ),
    ];
    for (spoil, why) in cases {
        let place = tempfile::tempdir().unwrap();
        let song = full(place.path().into());
        save(place.path(), "song-1", &song).unwrap();
        let file = place.path().join(song_file("song-1"));
        spoil(&file);
        let before = std::fs::read(&file).unwrap();
        let saved = save(place.path(), "song-1", &faster(&song)).unwrap();
        assert_ne!(saved.name, "song-1", "{why}: {saved:?}");
        let told = format!(
            "{} stays as it is: {why}. The song goes on in a new file",
            song_file("song-1")
        );
        assert_eq!(saved.beside, Some(told));
        assert_eq!(std::fs::read(&file).unwrap(), before);
        let new = opened(place.path().into(), &saved.name).song;
        assert_eq!(whole(&new), whole(&faster(&song)));
    }
}

/// Two computers can give two recordings the same number.
#[test]
fn a_recording_beside_the_songs_never_takes_the_place_of_the_one_in_the_file() {
    let place = tempfile::tempdir().unwrap();
    let with = |x: f32| {
        let mut song = sung();
        for layer in &mut song.layers {
            if let Some(take) = &mut layer.take {
                take.sound = vec![x; 300].into();
            }
        }
        song
    };
    let theirs = with(0.25);
    save(place.path(), "song-1", &theirs).unwrap();
    keep(place.path(), &with(0.5), None, false).unwrap();
    keep(place.path(), &faster(&theirs), Some("song-1"), false).unwrap();
    let last = kept(place.path()).unwrap().opened;
    assert_eq!(whole(&last.song), whole(&faster(&theirs)));
}

#[test]
fn a_file_that_a_power_cut_left_goes_when_its_song_is_whole_and_becomes_one_when_it_is_not() {
    let place = tempfile::tempdir().unwrap();
    let at = |name: &str| place.path().join(name);
    save(place.path(), "song-1", &sung()).unwrap();
    let whole_file = std::fs::read(at(&song_file("song-1"))).unwrap();
    let half = &whole_file[..whole_file.len() / 2];
    let after = |file: &[u8], new: &[u8]| {
        for file in names_of(place.path()) {
            std::fs::remove_file(at(&file)).unwrap();
        }
        if !file.is_empty() {
            std::fs::write(at("song-1.synthdeck"), file).unwrap();
        }
        std::fs::write(at("song-1.synthdeck.new"), new).unwrap();
        tidy(place.path());
        let is_left = at("song-1.synthdeck.new").exists();
        (is_left, names(place.path(), Saved::Song).len())
    };
    assert_eq!(after(&whole_file, &whole_file), (false, 1));
    assert_eq!(after(&whole_file, half), (false, 1));
    assert_eq!(after(&[], &whole_file), (false, 1));
    assert_eq!(open(place.path(), "song-1").unwrap(), sung());
    assert_eq!(after(half, &whole_file), (false, 2));
    assert_eq!(std::fs::read(at("song-1.synthdeck")).unwrap(), half);
    assert_eq!(after(&[], half), (true, 0));
    assert_eq!(after(half, half), (true, 1));
}

#[test]
fn a_song_in_a_show_copies_no_sample_until_somebody_asks() {
    let first = tempfile::tempdir().unwrap();
    let song = full(first.path().into());
    save(first.path(), "song-1", &song).unwrap();
    let there = copied(first.path(), "song-1");
    let place = Place::from(there.path());
    let song = open_for_show(place, "song-1", &[]).unwrap().song;
    assert_eq!(place.names_in(FOLDER), Vec::<String>::new());
    keep_samples(place, "song-1", &song);
    assert_eq!(place.names_in(FOLDER).len(), 2);
    assert_eq!(samples::list(place), []);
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
