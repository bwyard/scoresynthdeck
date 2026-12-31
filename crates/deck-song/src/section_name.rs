//! What a part of a song can be called.

use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
pub enum SectionName {
    Intro,
    Verse,
    Chorus,
    Bridge,
    Solo,
    Break,
    End,
    /// What somebody typed.
    Own(#[cfg_attr(feature = "types", ts(type = "string"))] OwnName),
}

impl fmt::Display for SectionName {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Own(name) => name.fmt(to),
            ready => fmt::Debug::fmt(ready, to),
        }
    }
}

/// Fits on the button of a part.
const LONGEST_NAME: usize = 20;
const NONE: char = '\0';

/// A few letters in a row that are never empty. It has always the same size, so that a change of a song can be copied.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct OwnName([char; LONGEST_NAME]);

impl TryFrom<String> for OwnName {
    type Error = &'static str;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        let text = text.trim();
        if text.is_empty() {
            return Err("a name needs a letter");
        }
        if text.chars().any(char::is_control) {
            return Err("a name can only have letters, numbers and signs");
        }
        if text.chars().count() > LONGEST_NAME {
            return Err("the name is too long");
        }
        let mut letters = [NONE; LONGEST_NAME];
        letters
            .iter_mut()
            .zip(text.chars())
            .for_each(|(place, letter)| *place = letter);
        Ok(Self(letters))
    }
}

impl From<OwnName> for String {
    fn from(name: OwnName) -> Self {
        name.0
            .into_iter()
            .take_while(|letter| *letter != NONE)
            .collect()
    }
}

impl fmt::Display for OwnName {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str(&String::from(*self))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn own(text: &str) -> Result<OwnName, &'static str> {
        OwnName::try_from(text.to_owned())
    }

    #[test]
    fn keeps_what_was_typed_without_the_space_around_it() {
        assert_eq!(
            own("  Big drop 2 ").map(String::from),
            Ok("Big drop 2".into())
        );
        assert_eq!(
            own("Überleitung ♥").map(String::from),
            Ok("Überleitung ♥".into())
        );
    }

    #[test]
    fn has_at_least_one_letter_and_at_most_as_many_as_fit() {
        assert!(own("").is_err() && own("   ").is_err() && own("a\nb").is_err());
        let longest = "é".repeat(LONGEST_NAME);
        assert_eq!(own(&longest).map(String::from), Ok(longest.clone()));
        assert!(own(&format!("{longest}e")).is_err());
    }

    #[test]
    fn is_shown_as_it_is_called() {
        let hook = own("Hook").map(SectionName::Own);
        assert_eq!(hook.map(|name| name.to_string()), Ok("Hook".into()));
        assert_eq!(SectionName::Verse.to_string(), "Verse");
    }
}
