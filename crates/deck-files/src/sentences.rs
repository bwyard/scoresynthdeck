use crate::song_file::{FrontPage, Sound};

pub fn joined(news: impl IntoIterator<Item = Option<String>>) -> Option<String> {
    let news: Vec<_> = news.into_iter().flatten().collect();
    (!news.is_empty()).then(|| news.join(". "))
}

/// A sentence that begins with the names of these sounds.
pub(crate) fn told(sounds: &[(Sound, Option<String>)], one: &str, more: &str) -> Option<String> {
    let samples = sounds.iter().filter_map(|(_, name)| name.clone());
    let recordings = sounds
        .iter()
        .filter(|(sound, _)| matches!(sound, Sound::Recording(_)));
    let recordings = match (recordings.count(), sounds.len()) {
        (0, _) => None,
        (1, 1) => Some("A recording".to_owned()),
        (1, _) => Some("a recording".to_owned()),
        (count, _) => Some(format!("{count} recordings")),
    };
    let names: Vec<_> = samples.chain(recordings).collect();
    let (names, _) = one_or_more(&names, "", "");
    let rest = if sounds.len() == 1 { one } else { more };
    (!sounds.is_empty()).then(|| format!("{names} {rest}"))
}

pub(crate) fn without_room(sounds: &[(Sound, Option<String>)]) -> Option<String> {
    told(
        sounds,
        "is silent, because there is no room for it in the memory",
        "are silent, because there is no room for them in the memory",
    )
}

pub(crate) fn missing_text(
    gone: &[(Sound, Option<String>)],
    damaged: &[(Sound, Option<String>)],
) -> Option<String> {
    joined([
        told(
            gone,
            "is still missing in this file",
            "are still missing in this file",
        ),
        told(
            damaged,
            "is still damaged in this file",
            "are still damaged in this file",
        ),
    ])
}

pub(crate) fn missing_on(page: &FrontPage) -> Option<String> {
    let damaged = page.sounds.iter().filter(|it| it.is_damaged);
    let damaged: Vec<_> = damaged.map(|it| (it.sound, it.name.clone())).collect();
    let gone = page.missing.iter();
    let gone: Vec<_> = gone.map(|it| (it.sound, it.name.clone())).collect();
    missing_text(&gone, &damaged)
}

/// Those of one or of more of them, for a sentence.
pub(crate) fn one_or_more<'a>(
    names: &[impl AsRef<str>],
    one: &'a str,
    more: &'a str,
) -> (String, &'a str) {
    let names: Vec<_> = names.iter().map(AsRef::as_ref).collect();
    match names.as_slice() {
        [first @ .., last] if !first.is_empty() => {
            (format!("{} and {last}", first.join(", ")), more)
        }
        names => (names.concat(), one),
    }
}
