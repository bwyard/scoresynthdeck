use super::*;

fn open_with(bytes: &[u8], limits: Limits) -> std::result::Result<Vec<Silent>, String> {
    let disk = disk_with(bytes);
    let opened = SongFile::open_within(on(&disk), FILE, limits).and_then(|mut it| it.song());
    opened
        .map(|it| it.silent)
        .map_err(|error| error.to_string())
}

#[test]
fn all_sounds_of_a_song_share_one_limit_of_the_memory() {
    let song = small();
    let bytes = bytes_with("Mine", &song);
    let samples: usize = song.1.values().map(Vec::len).sum();
    let frames: usize = song.0.samples.iter().map(|it| it.wave.frames()).sum();
    // The recordings are in the file as they are in the memory, and whoever has room for the file has room for them.
    let enough = (samples + 8 * frames) as u64;
    let within = |memory| open_with(&bytes, Limits { memory, ..USUAL }).unwrap();
    assert_eq!(within(enough), []);
    // Whoever only looks at the song says the same.
    for memory in (0..=enough + 997).step_by(997) {
        let disk = disk_with(&bytes);
        let limits = Limits { memory, ..USUAL };
        let mut file = SongFile::open_within(on(&disk), FILE, limits).unwrap();
        let sounds: Vec<_> = needed(&song.0).unwrap().into_iter().collect();
        let silent = within(memory).into_iter();
        let mut silent = silent.filter(|it| it.why.contains("no room"));
        let first = silent.next().map(|it| it.sound);
        assert_eq!(file.first_without_room(&sounds), first, "{memory}");
    }
    let without = |memory| {
        within(memory)
            .iter()
            .filter(|it| it.why.contains("no room"))
            .count()
    };
    assert_eq!(without(enough - 1), 1);
    assert_eq!(without(0), 3);
}

#[test]
fn a_recording_that_gets_larger_when_it_is_unpacked_needs_room_for_that() {
    let song = small();
    let few_bits = tone(4_000, 0.0);
    let pieces = unpacked(&bytes_with("Mine", &song)).into_iter();
    let pieces: Vec<_> = pieces
        .map(|(path, file)| {
            let is_it = path == "recordings/5.wav";
            (path, if is_it { few_bits.clone() } else { file })
        })
        .collect();
    let bytes = packed(&pieces);
    let is_out = |memory| {
        let silent = open_with(&bytes, Limits { memory, ..USUAL }).unwrap();
        let mut silent = silent.iter();
        silent.any(|it| it.sound == Sound::Recording(5) && it.why.contains("no room"))
    };
    assert!(is_out(7_900));
    assert!(!is_out(1_000_000));
}

/// A sample that has no sound in it was unpacked all the same.
#[test]
fn a_sample_that_gives_nothing_takes_its_part_of_the_memory() {
    let silence = |frames: u16| tone(frames, 0.0);
    let files = [silence(50), silence(51), silence(52)];
    let song = Song {
        layers: files
            .iter()
            .map(|file| layer(number(file), None, false))
            .collect(),
        ..Song::default()
    };
    let files = files
        .iter()
        .map(|file| (number(file), file.clone()))
        .collect();
    let bytes = bytes_with("Mine", &(song, files));
    let one = 8 * deck_core::MOST_FRAMES as u64 + 1_000;
    let silent = open_with(
        &bytes,
        Limits {
            memory: one,
            ..USUAL
        },
    )
    .unwrap();
    let why: Vec<_> = silent.iter().map(|it| it.why.contains("no room")).collect();
    assert_eq!(why, [false, true, true]);
}

#[test]
fn a_file_over_the_limit_is_not_opened_and_not_written() {
    let song = small();
    let bytes = bytes_with("Mine", &song);
    let within = |file| Limits { file, ..USUAL };
    let size = bytes.len() as u64;
    assert_eq!(open_with(&bytes, within(size)).unwrap(), []);
    assert!(
        open_with(&bytes, within(size - 1))
            .unwrap_err()
            .contains("larger")
    );

    let disk = disk_with(&bytes);
    let write = |limits| {
        disk.goes(Goes::Well);
        let song = ("New", &song.0);
        save_within(on(&disk), FILE, song, None, &mut from(&small().1), limits)
    };
    assert!(
        write(within(3_000))
            .unwrap_err()
            .to_string()
            .contains("larger")
    );
    let steps = disk.steps();
    assert!(on(&disk).read(FILE).unwrap() == bytes);
    assert!(write(USUAL).is_ok() && steps < disk.steps());
}
