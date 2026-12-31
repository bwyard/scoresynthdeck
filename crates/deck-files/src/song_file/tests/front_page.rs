use super::*;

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
fn a_page_with_something_impossible_is_none_and_names_can_be_read() {
    let good = bytes_with("Mine", &small());
    let page = serde_json::to_value(page_of(&good).unwrap()).unwrap();
    let with = |key: &str, value: serde_json::Value| {
        let mut page = page.clone();
        page[key] = value;
        page_of(&with_piece(&good, ABOUT, Some(page.to_string().as_bytes()))).unwrap()
    };
    for (key, value) in [
        ("tempo", 1e300.into()),
        ("tempo", 0.into()),
        ("seconds", (-5).into()),
        ("bars", u32::MAX.into()),
        ("order", serde_json::json!([{"part": 9, "times": 1}])),
    ] {
        assert_eq!(
            with(key, value).summary,
            page_of(&good).unwrap().summary,
            "{key}"
        );
    }
    let bad = "\u{1b}[2J\u{202e}Kick\n";
    assert_eq!(with("name", bad.into()).summary.name, "[2JKick");
    assert_eq!(
        with("name", "é".repeat(5_000).into())
            .summary
            .name
            .chars()
            .count(),
        100
    );
    let (mut song, files) = small();
    song.samples[0].name = bad.into();
    let bytes = bytes_with(bad, &(song, files));
    assert_eq!(try_open(&bytes).unwrap().name, "[2JKick");
    let page = page_of(&bytes).unwrap();
    assert!(
        page.sounds
            .iter()
            .any(|it| it.name.as_deref() == Some("[2JKick"))
    );
}
