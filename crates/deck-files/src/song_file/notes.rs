use super::FORMAT;
use crate::saved::{Result, TOO_NEW};
use crate::songs::text_of;
use deck_core::Song;
use serde::de::{Error, IgnoredAny, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use std::fmt;
use std::marker::PhantomData;

/// Many more than anybody records over each other.
pub(super) const MOST_LAYERS: usize = 2_000;
/// As many as the core lets a song have.
const MOST_PARTS: usize = 64;

/// The song has a line `name` of its own, which is that of the open part.
#[derive(Deserialize, Serialize)]
pub(super) struct Head {
    #[serde(rename = "fileFormat")]
    pub format: u32,
    #[serde(default)]
    title: String,
}

pub(crate) struct Notes {
    pub title: String,
    pub song: Song,
    /// Something in the text is not known here, and would be lost.
    pub has_unknown: bool,
}

/// A list that is counted without keeping any of it.
struct Counted<T, const MOST: usize>(PhantomData<T>);

impl<'de, T: Deserialize<'de>, const MOST: usize> Visitor<'de> for Counted<T, MOST> {
    type Value = ();

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a list")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut list: A) -> std::result::Result<(), A::Error> {
        let mut count = 0;
        while list.next_element::<T>()?.is_some() {
            count += 1;
            if count > MOST {
                return Err(A::Error::custom("it has too many layers or parts"));
            }
        }
        Ok(())
    }
}

fn counted<'de, D: Deserializer<'de>, T: Deserialize<'de>, const MOST: usize>(
    list: D,
) -> std::result::Result<(), D::Error> {
    list.deserialize_seq(Counted::<T, MOST>(PhantomData))
}

#[derive(Deserialize)]
struct Part {
    #[serde(
        rename = "layers",
        deserialize_with = "counted::<_, IgnoredAny, MOST_LAYERS>"
    )]
    _layers: (),
}

/// A short text can have so many empty layers that they fill the memory.
#[derive(Deserialize)]
struct Lists {
    #[serde(
        rename = "layers",
        deserialize_with = "counted::<_, IgnoredAny, MOST_LAYERS>"
    )]
    _layers: (),
    #[serde(
        default,
        rename = "before",
        deserialize_with = "counted::<_, Part, MOST_PARTS>"
    )]
    _before: (),
    #[serde(
        default,
        rename = "after",
        deserialize_with = "counted::<_, Part, MOST_PARTS>"
    )]
    _after: (),
}

pub(super) fn write(title: String, song: &Song) -> Result<String> {
    let format = FORMAT;
    text_of(Head { format, title }, song)
}

pub(super) fn head_of(text: &[u8]) -> Result<Head> {
    Ok(serde_json::from_slice(text)?)
}

pub(super) fn read(text: &[u8]) -> Result<Notes> {
    let Head { format, title } = head_of(text)?;
    if format > FORMAT {
        return Err(TOO_NEW.into());
    }
    let _: Lists = serde_json::from_slice(text)?;
    let song: Song = serde_json::from_slice(text)?;
    if !song.is_sound() {
        return Err("it is damaged".into());
    }
    let has_unknown = write(title.clone(), &song)?.as_bytes() != text;
    Ok(Notes {
        title,
        song: song.with_needed_samples(),
        has_unknown,
    })
}
