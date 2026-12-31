use super::reading::check_size;
use super::writing::{check, pack};
use super::*;
use crate::disk::Place;
use crate::pretend::{Goes, Pretend, tone};
use crate::recordings::file_of;
use crate::samples::number;
use crate::saved::{Result, TOO_NEW};
use crate::sound_file::{self, tones};
use deck_core::{
    Arrange, Change, Cut, Extra, Layer, Note, Part, SAMPLE, Sample, Take, first_parts, render,
};
use proptest::prelude::*;
use std::collections::BTreeMap;
use std::io::{Cursor, ErrorKind, Read, Write};
use std::path::Path;
use std::sync::Arc;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

const FILE: &str = "a.synthdeck";
const DAMAGED: &str = "it is damaged";

type Files = BTreeMap<u64, Vec<u8>>;
type Pieces = Vec<(String, Vec<u8>)>;

fn playing(id: u64) -> Part {
    let cut = Cut {
        id,
        root: 60,
        fine: 0.0,
        play: deck_core::Play::Once,
        backwards: false,
        piece: 0,
    };
    Part {
        sound: SAMPLE,
        sample: Some(cut),
        ..first_parts()[1]
    }
}

fn layer(id: u64, take: Option<Take>, muted: bool) -> Layer {
    let note = Note {
        at: 0,
        length: 240,
        part: 1,
        note: 60,
        velocity: 0.5,
        voice: playing(id),
        extra: Extra::default(),
    };
    Layer {
        muted,
        notes: vec![note],
        take,
        ..Layer::default()
    }
}

fn take(id: u64, sound: &[f32]) -> Take {
    Take {
        id,
        ticks: 960,
        sample_rate: 44_100,
        sound: sound.into(),
    }
}

fn sampled(name: &str, file: &[u8]) -> Sample {
    Sample {
        id: number(file),
        name: name.into(),
        wave: Arc::new(sound_file::read(file).unwrap()),
        is_changed: false,
    }
}

/// One sample is only on a pad that nothing plays, one in a layer that is off and one in a part that is not open. Each
/// part has a recording of its own.
fn song_with(files: [&[u8]; 3]) -> (Song, Files) {
    let [on_pad, off, elsewhere] = files.map(number);
    let mut parts = first_parts();
    parts[1] = playing(on_pad);
    let arrange = |how| Change::Arrange { how };
    let first = Song {
        parts: parts.to_vec(),
        layers: vec![layer(elsewhere, Some(take(5, &[0.25, -0.5, 1.5])), false)],
        ..Song::default()
    };
    let mut song = first.changed(arrange(Arrange::Copy));
    song.layers = vec![layer(off, Some(take(6, &[0.1, -0.7])), true)];
    song.samples = ["Pad", "Off", "Elsewhere"]
        .iter()
        .zip(files)
        .map(|(name, file)| sampled(name, file))
        .collect();
    let files = files.map(|file| (number(file), file.to_vec()));
    (song, files.into())
}

fn full() -> (Song, Files) {
    song_with([&tone(300, 0.05), tones::MP3, tones::FLAC])
}

fn small() -> (Song, Files) {
    song_with([&tone(100, 0.05), &tone(90, 0.03), &tone(80, 0.02)])
}

fn on(disk: &Pretend) -> Place<'_> {
    Place::on(disk, Path::new("songs"))
}

fn save(disk: &Pretend, name: &str, (song, files): &(Song, Files)) -> Result<FrontPage> {
    write(on(disk), FILE, name, song, |id| files.get(&id).cloned())
}

fn bytes_with(name: &str, song: &(Song, Files)) -> Vec<u8> {
    let disk = Pretend::empty();
    let page = save(&disk, name, song).unwrap();
    assert_eq!(page.missing, []);
    on(&disk).read(FILE).unwrap()
}

fn disk_with(bytes: &[u8]) -> Pretend {
    let disk = Pretend::empty();
    let done: std::io::Result<()> = on(&disk).write(FILE, "new", |file| file.write_all(bytes));
    done.unwrap();
    disk
}

fn try_open(bytes: &[u8]) -> std::result::Result<Opened, String> {
    let disk = disk_with(bytes);
    let mut file = SongFile::open(on(&disk), FILE).map_err(|error| error.to_string())?;
    file.song().map_err(|error| error.to_string())
}

fn page_of(bytes: &[u8]) -> Result<FrontPage> {
    let disk = disk_with(bytes);
    SongFile::open(on(&disk), FILE)?.front_page()
}

fn unpacked(bytes: &[u8]) -> Pieces {
    let mut zip = ZipArchive::new(Cursor::new(bytes)).unwrap();
    (0..zip.len())
        .map(|at| {
            let mut piece = zip.by_index(at).unwrap();
            let mut inside = Vec::new();
            piece.read_to_end(&mut inside).unwrap();
            (piece.name().unwrap().into_owned(), inside)
        })
        .collect()
}

fn packed(pieces: &[(String, Vec<u8>)]) -> Vec<u8> {
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for (path, inside) in pieces {
        zip.start_file(path, options).unwrap();
        zip.write_all(inside).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn with_piece(bytes: &[u8], path: &str, inside: Option<&[u8]>) -> Vec<u8> {
    let mut pieces = unpacked(bytes);
    pieces.retain(|(name, _)| name != path);
    pieces.extend(inside.map(|inside| (path.to_owned(), inside.to_vec())));
    packed(&pieces)
}

fn replaced(bytes: &[u8], from: &[u8], to: &[u8]) -> Vec<u8> {
    let mut bytes = bytes.to_vec();
    let places: Vec<usize> = (0..bytes.len())
        .filter(|at| bytes[*at..].starts_with(from))
        .collect();
    assert_ne!(places, Vec::<usize>::new());
    for at in places {
        bytes[at..at + to.len()].copy_from_slice(to);
    }
    bytes
}

fn waves(song: &Song) -> Vec<(u64, Arc<deck_core::Wave>)> {
    let samples = song.samples.iter();
    samples.map(|it| (it.id, Arc::clone(&it.wave))).collect()
}

fn heard(song: &Song) -> Vec<Vec<f32>> {
    song.takes().map(|take| take.sound.to_vec()).collect()
}

#[test]
fn the_file_alone_in_an_empty_folder_has_every_sound_and_sounds_the_same() {
    let (song, files) = full();
    let new = tempfile::tempdir().unwrap();
    {
        let old = tempfile::tempdir().unwrap();
        let page = write(old.path(), FILE, "Mine", &song, |id| {
            files.get(&id).cloned()
        });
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
fn the_front_page_says_what_is_in_the_song() {
    let song = full();
    let bytes = bytes_with("Mine", &song);
    let page = page_of(&bytes).unwrap();
    let summary = &page.summary;
    assert_eq!((summary.format, summary.kind), (1, Kind::Song));
    assert_eq!(
        (summary.name.as_str(), summary.tempo),
        ("Mine", song.0.tempo)
    );
    let seconds = song.0.minutes(1) as f32 * 60.0;
    assert!((summary.seconds - seconds).abs() < 0.001);
    let bars: u32 = song.0.sections().map(|(_, bars)| u32::from(bars)).sum();
    assert_eq!(summary.bars, bars);
    assert_eq!((page.parts.len(), page.order.len()), (2, 2));
    let sizes: BTreeMap<_, _> = page
        .sounds
        .iter()
        .map(|it| (it.sound, it.bytes.unwrap()))
        .collect();
    for (id, file) in &song.1 {
        assert_eq!(sizes[&Sound::Sample(*id)], file.len() as u64);
    }
    assert_eq!(sizes.len(), 5);
    assert!(page.sounds.iter().all(|it| it.seconds.is_some()));
    let names: BTreeSet<_> = page
        .sounds
        .iter()
        .filter_map(|it| it.name.clone())
        .collect();
    assert_eq!(names, ["Elsewhere", "Off", "Pad"].map(Into::into).into());
}

#[test]
fn the_front_page_is_read_without_the_song_and_is_made_again_when_it_is_gone() {
    let bytes = bytes_with("Mine", &small());
    let page = page_of(&bytes).unwrap();
    let alone = with_piece(&bytes, NOTES, Some(b"no notes"));
    assert_eq!(page_of(&alone).unwrap(), page);
    for inside in [None, Some(&b"{"[..])] {
        let without = with_piece(&bytes, ABOUT, inside);
        let again = page_of(&without).unwrap();
        assert_eq!(again.summary, page.summary);
        let sizes = |page: &FrontPage| -> Vec<_> {
            page.sounds.iter().map(|it| (it.sound, it.bytes)).collect()
        };
        assert_eq!(sizes(&again), sizes(&page));
        assert_eq!(try_open(&without).unwrap().song, small().0);
    }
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
    let page = write(on(&Pretend::empty()), FILE, "Mine", &song, |_| {
        Some(tone(70, 0.09))
    });
    assert_eq!(page.unwrap().missing.len(), 3);
}

#[test]
fn a_sound_that_was_cut_out_is_said_and_the_rest_plays() {
    let (song, files) = full();
    let bytes = bytes_with("Mine", &(song.clone(), files));
    let sounds: Vec<_> = needed(&song).into_iter().collect();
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
                name: sound.name_in(&song),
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
fn a_new_file_with_a_sound_gone_or_changed_does_not_pass() {
    let (song, files) = small();
    let disk = Pretend::empty();
    let place = on(&disk);
    let sample = format!("samples/{}.wav", number(&tone(100, 0.05)));
    let other = file_of(&take(5, &[0.5, 0.5, 0.5])).unwrap();
    let written = place.write_checked(
        FILE,
        "new",
        |file| pack(file, "Mine", &song, &mut |id| files.get(&id).cloned()),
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
fn a_file_from_a_newer_app_is_refused_and_still_says_what_it_is() {
    let bytes = bytes_with("Mine", &small());
    let summary = page_of(&bytes).unwrap().summary;
    let about = serde_json::json!({
        "format": 2, "kind": "song", "name": "Mine", "tempo": summary.tempo,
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
    let notes = replaced(&notes.unwrap().1, b"\"format\":1", b"\"format\":2");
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
fn nothing_inside_knows_the_name_of_the_app_and_the_ending_does_not_matter() {
    let bytes = bytes_with("Mine", &small());
    for (path, inside) in unpacked(&bytes) {
        let text = String::from_utf8_lossy(&inside).to_lowercase();
        assert!(!path.contains("deck") && !text.contains("deck"), "{path}");
    }
    let disk = disk_with(&bytes);
    on(&disk).rename(FILE, "a.other").unwrap();
    assert!(SongFile::open(on(&disk), "a.other").unwrap().song().is_ok());
    assert_eq!(file_name("../My song?"), format!("My song.{ENDING}"));
    assert_eq!(file_name("..."), format!("Song.{ENDING}"));
}

#[test]
fn the_first_piece_says_what_the_file_is() {
    let bytes = bytes_with("Mine", &small());
    let begin = [TYPE.as_bytes(), MIMETYPE.as_bytes()].concat();
    assert!(bytes[30..].starts_with(&begin));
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
    assert!(check_size(2 << 30, 2_000).is_ok());
    assert!(check_size((2 << 30) + 1, 0).is_err());
    assert!(check_size(0, 2_001).is_err());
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
