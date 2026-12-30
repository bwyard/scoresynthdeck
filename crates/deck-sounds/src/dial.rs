use crate::place::begin_of;

type Words = &'static [&'static str];

/// One thing a knob can pick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Choice {
    pub name: &'static str,
    /// Where on the knob it begins, from 0 to 1.
    pub from: f32,
    /// What another knob picks from while this is chosen, if that is a list.
    pub words: Words,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum List {
    None,
    /// All of them get as much of the knob.
    Even(Words),
    Uneven(&'static [Choice]),
}

/// What a knob does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dial {
    pub name: &'static str,
    /// What the lowest and the highest place do. Empty when it picks from a list.
    pub ends: [&'static str; 2],
    list: List,
}

/// A knob that turns smoothly between its ends.
pub const fn between(name: &'static str, low: &'static str, high: &'static str) -> Dial {
    Dial {
        name,
        ends: [low, high],
        list: List::None,
    }
}

const fn listed(name: &'static str, list: List) -> Dial {
    Dial {
        name,
        ends: ["", ""],
        list,
    }
}

/// A knob that picks from a list, in which all get as much of the knob.
pub const fn picks(name: &'static str, words: Words) -> Dial {
    listed(name, List::Even(words))
}

/// A knob that picks from a list which says itself where each one begins. They go up from 0.
pub const fn picks_unevenly(name: &'static str, choices: &'static [Choice]) -> Dial {
    listed(name, List::Uneven(choices))
}

impl Dial {
    pub fn is_list(&self) -> bool {
        self.list != List::None
    }

    /// What it picks from. Empty when it turns smoothly between its ends.
    pub fn choices(&self) -> Vec<Choice> {
        match self.list {
            List::None => Vec::new(),
            List::Even(words) => (0..)
                .zip(words)
                .map(|(at, name)| Choice {
                    name,
                    from: begin_of(at, words.len()),
                    words: &[],
                })
                .collect(),
            List::Uneven(choices) => choices.to_vec(),
        }
    }

    /// What another knob picks from while this one is here, if that is a list.
    pub fn words(&self, knob: f32) -> Words {
        let List::Uneven(choices) = self.list else {
            return &[];
        };
        let begun = choices.iter().take_while(|one| one.from <= knob);
        begun.last().map_or(&[], |one| one.words)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::place::{middle_of, place_of};

    const UNEVEN: Dial = picks_unevenly(
        "Says",
        &[
            Choice {
                name: "Vowels",
                from: 0.0,
                words: &[],
            },
            Choice {
                name: "Colors",
                from: 0.6,
                words: &["red", "blue"],
            },
        ],
    );

    #[test]
    fn a_smooth_knob_has_ends_and_no_list() {
        let dial = between("Brightness", "Dark", "Bright");
        assert_eq!((dial.name, dial.ends), ("Brightness", ["Dark", "Bright"]));
        assert!(!dial.is_list());
        assert_eq!(dial.choices(), []);
        assert_eq!(dial.words(0.5), [""; 0]);
    }

    #[test]
    fn an_even_list_says_where_each_one_begins() {
        let dial = picks("Wave", &["Saw", "Square", "Triangle"]);
        let choices = dial.choices();
        assert!(dial.is_list());
        assert_eq!(dial.words(0.5), [""; 0]);
        assert_eq!(choices[0].from, 0.0);
        for (at, one) in choices.iter().enumerate() {
            assert!(one.from < middle_of(at, choices.len()));
            assert_eq!(place_of(one.from + 1e-4, choices.len()), at, "{}", one.name);
        }
    }

    #[test]
    fn an_uneven_list_is_told_as_it_is() {
        assert!(UNEVEN.is_list());
        let begins: Vec<_> = UNEVEN.choices().iter().map(|one| one.from).collect();
        assert_eq!(begins, [0.0, 0.6]);
    }

    #[test]
    fn the_words_are_of_the_one_that_the_knob_is_at() {
        assert_eq!(UNEVEN.words(0.59), [""; 0]);
        assert_eq!(UNEVEN.words(0.6), ["red", "blue"]);
        assert_eq!(UNEVEN.words(1.0), ["red", "blue"]);
        assert_eq!(UNEVEN.words(f32::NAN), [""; 0]);
    }
}
