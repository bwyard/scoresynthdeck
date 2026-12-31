use super::*;

/// A real file of each format. They are never made again, so that every later version has to open them.
const FORMAT_1: &[u8] = include_bytes!("../format-1.zip");

/// When this is not right any more, a song has other lines than before. Then `FORMAT` goes up, and the new format gets a
/// file of its own beside `FORMAT_1`.
const LINES: &str = include_str!("../format-1.txt");

/// The names of all lines in a song, also of those that are left out of the file when they are as usual.
fn lines_of(song: &Song) -> String {
    let text = format!("{song:?}");
    let words = text.split(|letter: char| !(letter.is_alphanumeric() || "_:".contains(letter)));
    let lines: BTreeSet<_> = words.filter_map(|word| word.strip_suffix(':')).collect();
    lines.into_iter().collect::<Vec<_>>().join(" ")
}

#[test]
#[ignore = "makes the file of a new format, once"]
fn make_the_file_of_this_format() {
    let file = std::env::var("NEW_SONG_FILE").unwrap();
    std::fs::write(file, bytes_with("First", &small())).unwrap();
}

#[test]
fn the_first_format_still_opens() {
    let opened = try_open(FORMAT_1).unwrap();
    let (song, _) = small();
    assert_eq!((opened.name.as_str(), &opened.silent), ("First", &vec![]));
    assert_eq!(opened.song, song);
    assert_eq!(heard(&opened.song), heard(&song));
    assert!(!opened.has_unknown);
}

#[test]
fn a_song_with_other_lines_or_another_old_format_has_a_new_number() {
    assert_eq!((FORMAT, crate::notes::FORMAT), (1, 9));
    let point = |at| deck_core::Point {
        at,
        pitch: 60.0,
        volume: 0.5,
    };
    let song = small().0.drawn(&[point(0), point(960)]).unwrap();
    assert_eq!(lines_of(&song), LINES.trim());
}
