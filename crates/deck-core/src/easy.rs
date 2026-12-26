//! What makes the piano keys easier to play: only notes that fit, chords, strumming and arpeggios.
//! Which keys give which notes. When they sound is up to the hands.

use crate::song::BEAT;
use serde::{Deserialize, Serialize};

/// MIDI has this many notes.
pub(crate) const NOTES: u8 = 128;
const OCTAVE: u8 = 12;

/// A set of notes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Notes(u128);

impl Notes {
    pub const NONE: Self = Self(0);

    pub fn of(note: u8) -> Self {
        Self(1_u128.checked_shl(u32::from(note)).unwrap_or(0))
    }

    pub fn with(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    pub fn without(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }

    pub fn shared(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }

    pub fn has(self, note: u8) -> bool {
        self.shared(Self::of(note)) != Self::NONE
    }

    pub fn is_empty(self) -> bool {
        self == Self::NONE
    }

    pub fn count(self) -> u32 {
        self.0.count_ones()
    }

    /// From low to high.
    pub fn each(self) -> impl DoubleEndedIterator<Item = u8> {
        (0..NOTES).filter(move |note| self.has(*note))
    }
}

/// The notes that fit together. The window has a plain name for each of them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum Scale {
    /// All twelve, as on any piano.
    #[default]
    Every,
    MajorPentatonic,
    MinorPentatonic,
    Major,
    Minor,
    Ryukyu,
    Balinese,
    MajorBlues,
    MinorBlues,
    Dorian,
    Lydian,
    PhrygianDominant,
    HarmonicMinor,
}

impl Scale {
    pub const ALL: [Self; 13] = [
        Self::Every,
        Self::MajorPentatonic,
        Self::MinorPentatonic,
        Self::Major,
        Self::Minor,
        Self::Ryukyu,
        Self::Balinese,
        Self::MajorBlues,
        Self::MinorBlues,
        Self::Dorian,
        Self::Lydian,
        Self::PhrygianDominant,
        Self::HarmonicMinor,
    ];

    /// How far its notes are above the home note.
    fn steps(self) -> &'static [u8] {
        match self {
            Self::Every => &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
            Self::MajorPentatonic => &[0, 2, 4, 7, 9],
            Self::MinorPentatonic => &[0, 3, 5, 7, 10],
            Self::Major => &[0, 2, 4, 5, 7, 9, 11],
            Self::Minor => &[0, 2, 3, 5, 7, 8, 10],
            Self::Ryukyu => &[0, 4, 5, 7, 11],
            Self::Balinese => &[0, 1, 3, 7, 8],
            Self::MajorBlues => &[0, 2, 3, 4, 7, 9],
            Self::MinorBlues => &[0, 3, 5, 6, 7, 10],
            Self::Dorian => &[0, 2, 3, 5, 7, 9, 10],
            Self::Lydian => &[0, 2, 4, 6, 7, 9, 11],
            Self::PhrygianDominant => &[0, 1, 4, 5, 7, 8, 10],
            Self::HarmonicMinor => &[0, 2, 3, 5, 7, 8, 11],
        }
    }
}

/// What one key plays.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum Chord {
    /// One note.
    #[default]
    Off,
    /// The note, its third and its fifth.
    Simple,
    /// With a seventh on top.
    Rich,
    /// Without the third, so neither happy nor sad.
    Strong,
    /// With the third an octave higher.
    Wide,
}

/// Every tone of a chord, as how far it may be above the key, with the best first.
type Tone = &'static [u8];
const THIRD: Tone = &[4, 3, 5, 2];
const FIFTH: Tone = &[7, 6, 8];
const SEVENTH: Tone = &[11, 10, 9];
const EIGHTH: Tone = &[12];
const TENTH: Tone = &[16, 15, 17, 14];

impl Chord {
    fn tones(self) -> &'static [Tone] {
        match self {
            Self::Off => &[],
            Self::Simple => &[THIRD, FIFTH],
            Self::Rich => &[THIRD, FIFTH, SEVENTH],
            Self::Strong => &[FIFTH, EIGHTH],
            Self::Wide => &[FIFTH, TENTH],
        }
    }
}

/// How the notes of a chord follow each other.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum Strum {
    /// All at once.
    #[default]
    Off,
    Quick,
    Medium,
    Slow,
}

impl Strum {
    /// Between two notes.
    pub(crate) fn seconds(self) -> f32 {
        match self {
            Self::Off => 0.0,
            Self::Quick => 0.025,
            Self::Medium => 0.06,
            Self::Slow => 0.14,
        }
    }
}

/// In what order held notes are played one by one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum Arpeggio {
    #[default]
    Off,
    Up,
    Down,
    UpDown,
    Random,
}

/// How many notes of an arpeggio fit in a beat.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum Pace {
    One,
    #[default]
    Two,
    Three,
    Four,
}

impl Pace {
    pub(crate) fn ticks(self) -> i64 {
        match self {
            Self::One => BEAT,
            Self::Two => BEAT / 2,
            Self::Three => BEAT / 3,
            Self::Four => BEAT / 4,
        }
    }
}

/// How the piano keys are played. As it begins, a key plays its own note.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(default)]
pub struct Easy {
    pub scale: Scale,
    /// From 0, a C, to 11, a B.
    pub home: u8,
    pub chord: Chord,
    pub strum: Strum,
    pub arpeggio: Arpeggio,
    pub pace: Pace,
}

impl Easy {
    pub(crate) fn is_sound(self) -> bool {
        self.home < OCTAVE
    }

    #[must_use]
    pub(crate) fn kept(self) -> Self {
        Self {
            home: self.home % OCTAVE,
            ..self
        }
    }

    fn fits(self, note: u8) -> bool {
        note < NOTES
            && self
                .scale
                .steps()
                .contains(&((note + OCTAVE - self.home % OCTAVE) % OCTAVE))
    }

    /// The nearest note that fits. The lower one when two are as near.
    fn nearest(self, note: u8) -> u8 {
        (0..OCTAVE)
            .flat_map(|far| [note.checked_sub(far), note.checked_add(far)])
            .flatten()
            .find(|near| self.fits(*near))
            .unwrap_or(note)
    }

    /// What a key plays, all of it from the scale.
    pub(crate) fn notes(self, key: u8) -> Notes {
        let lowest = self.nearest(key);
        let tone = |ways: &Tone| {
            ways.iter()
                .map(|far| lowest.saturating_add(*far))
                .find(|note| self.fits(*note))
        };
        self.chord
            .tones()
            .iter()
            .filter_map(tone)
            .map(Notes::of)
            .fold(Notes::of(lowest), Notes::with)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    const CHORDS: [Chord; 5] = [
        Chord::Off,
        Chord::Simple,
        Chord::Rich,
        Chord::Strong,
        Chord::Wide,
    ];

    fn easy(scale: Scale, home: u8, chord: Chord) -> Easy {
        Easy {
            scale,
            home,
            chord,
            ..Easy::default()
        }
    }

    fn played(easy: Easy, key: u8) -> Vec<u8> {
        easy.notes(key).each().collect()
    }

    #[test]
    fn a_key_outside_the_scale_plays_the_nearest_note() {
        let keys = |easy: Easy| {
            (60..72)
                .flat_map(|key| played(easy, key))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            keys(easy(Scale::Major, 0, Chord::Off)),
            [60, 60, 62, 62, 64, 65, 65, 67, 67, 69, 69, 71]
        );
        assert_eq!(
            keys(easy(Scale::MajorPentatonic, 2, Chord::Off)),
            [59, 62, 62, 62, 64, 64, 66, 66, 69, 69, 69, 71]
        );
    }

    #[test]
    fn chords_follow_the_scale() {
        let major = |chord, key| played(easy(Scale::Major, 0, chord), key);
        assert_eq!(major(Chord::Simple, 60), [60, 64, 67]);
        assert_eq!(major(Chord::Simple, 62), [62, 65, 69]);
        assert_eq!(major(Chord::Simple, 71), [71, 74, 77]);
        assert_eq!(major(Chord::Rich, 60), [60, 64, 67, 71]);
        assert_eq!(major(Chord::Rich, 67), [67, 71, 74, 77]);
        assert_eq!(major(Chord::Strong, 65), [65, 72, 77]);
        assert_eq!(major(Chord::Wide, 60), [60, 67, 76]);
        assert_eq!(
            played(easy(Scale::Minor, 9, Chord::Simple), 69),
            [69, 72, 76]
        );
    }

    #[test]
    fn a_chord_takes_the_next_best_tone_when_the_best_is_not_in_the_scale() {
        let of = |scale, chord, key| played(easy(scale, 0, chord), key);
        assert_eq!(of(Scale::MajorPentatonic, Chord::Simple, 62), [62, 67, 69]);
        assert_eq!(of(Scale::Ryukyu, Chord::Simple, 71), [71, 76, 77]);
        assert_eq!(
            of(Scale::MajorPentatonic, Chord::Rich, 60),
            [60, 64, 67, 69]
        );
        assert_eq!(of(Scale::Minor, Chord::Wide, 60), [60, 67, 75]);
        assert_eq!(of(Scale::MajorPentatonic, Chord::Wide, 62), [62, 69, 79]);
    }

    #[test]
    fn at_the_top_a_chord_leaves_out_what_midi_does_not_have() {
        let top = |chord, key| played(easy(Scale::Major, 0, chord), key);
        assert_eq!(top(Chord::Rich, 120), [120, 124, 127]);
        assert_eq!(top(Chord::Wide, 127), [127]);
    }

    #[test]
    fn every_scale_has_its_own_steps() {
        for (scale, wanted) in [
            (Scale::Every, &[1; 12][..]),
            (Scale::MajorPentatonic, &[2, 2, 3, 2, 3]),
            (Scale::MinorPentatonic, &[3, 2, 2, 3, 2]),
            (Scale::Major, &[2, 2, 1, 2, 2, 2, 1]),
            (Scale::Minor, &[2, 1, 2, 2, 1, 2, 2]),
            (Scale::Ryukyu, &[4, 1, 2, 4, 1]),
            (Scale::Balinese, &[1, 2, 4, 1, 4]),
            (Scale::MajorBlues, &[2, 1, 1, 3, 2, 3]),
            (Scale::MinorBlues, &[3, 2, 1, 1, 3, 2]),
            (Scale::Dorian, &[2, 1, 2, 2, 2, 1, 2]),
            (Scale::Lydian, &[2, 2, 2, 1, 2, 2, 1]),
            (Scale::PhrygianDominant, &[1, 3, 1, 2, 1, 2, 2]),
            (Scale::HarmonicMinor, &[2, 1, 2, 2, 1, 3, 1]),
        ] {
            let easy = easy(scale, 4, Chord::Off);
            let notes: Vec<u8> = (64..=76).filter(|note| easy.fits(*note)).collect();
            let gaps: Vec<u8> = notes.windows(2).map(|two| two[1] - two[0]).collect();
            assert_eq!(gaps, wanted, "{scale:?}");
        }
    }

    #[test]
    fn a_home_note_above_the_octave_is_not_sound_and_is_kept_inside() {
        let at = |home| easy(Scale::Major, home, Chord::Off);
        assert!(at(11).is_sound() && !at(12).is_sound());
        assert_eq!(at(14).kept(), at(2));
        assert_eq!(at(11).kept(), at(11));
    }

    proptest! {
        #[test]
        fn as_it_begins_every_key_plays_its_own_note(key in 0..NOTES, home in 0..OCTAVE) {
            prop_assert_eq!(played(easy(Scale::Every, home, Chord::Off), key), [key]);
        }

        #[test]
        fn all_that_sounds_is_in_the_scale(
            key in 0..NOTES,
            home in 0..OCTAVE,
            scale in prop::sample::select(&Scale::ALL[..]),
            chord in prop::sample::select(&CHORDS[..]),
        ) {
            let easy = easy(scale, home, chord);
            let notes = played(easy, key);
            prop_assert!(notes.iter().all(|note| easy.fits(*note)));
            prop_assert!((1..=4).contains(&notes.len()));
            let lowest = notes[0];
            prop_assert!(lowest.abs_diff(key) <= 3);
            let is_nearest = (0..NOTES)
                .filter(|note| easy.fits(*note))
                .all(|note| note.abs_diff(key) >= lowest.abs_diff(key));
            prop_assert!(is_nearest);
        }

        #[test]
        fn a_note_that_fits_stays(
            key in 0..NOTES,
            home in 0..OCTAVE,
            scale in prop::sample::select(&Scale::ALL[..]),
        ) {
            let easy = easy(scale, home, Chord::Off);
            let once = easy.nearest(key);
            prop_assert_eq!(easy.nearest(once), once);
        }
    }
}
