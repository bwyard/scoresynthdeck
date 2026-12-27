//! The keys of a synth that plays one note at a time. Those that are held under the one that sounds come back
//! when it is let go.

const MOST: usize = 8;

/// A key that is still down, or a recorded note that is not over.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Waiting {
    pub note: u8,
    /// Blocks until it lets go by itself.
    pub blocks: Option<u32>,
}

/// From the first to the last.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Under([Option<Waiting>; MOST]);

impl Under {
    fn kept(self, keep: impl Fn(&Waiting) -> bool) -> Self {
        let mut left = self.0.into_iter().flatten().filter(keep);
        Self(std::array::from_fn(|_| left.next()))
    }

    /// With one more on top. When there are too many, the first is forgotten.
    #[must_use]
    pub fn with(self, waiting: Waiting) -> Self {
        let others = self.without(waiting.note);
        let is_full = others.0.iter().all(Option::is_some);
        let mut all = others.0.into_iter().flatten().skip(usize::from(is_full));
        let mut added = Some(waiting);
        Self(std::array::from_fn(|_| all.next().or_else(|| added.take())))
    }

    #[must_use]
    pub fn without(self, note: u8) -> Self {
        self.kept(|waiting| waiting.note != note)
    }

    /// The last one, and the rest.
    pub fn last(self) -> Option<(Waiting, Self)> {
        let last = self.0.into_iter().flatten().last()?;
        Some((last, self.without(last.note)))
    }

    /// A block later, without those that are over.
    #[must_use]
    pub fn later(self) -> Self {
        let counted = self.0.map(|waiting| {
            waiting.map(|one| Waiting {
                blocks: one.blocks.map(|left| left.saturating_sub(1)),
                ..one
            })
        });
        Self(counted).kept(|waiting| waiting.blocks != Some(0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn under(notes: &[u8]) -> Under {
        let key = |note: &u8| Waiting {
            note: *note,
            blocks: None,
        };
        notes.iter().map(key).fold(Under::default(), Under::with)
    }

    fn notes(under: Under) -> Vec<u8> {
        under.0.into_iter().flatten().map(|one| one.note).collect()
    }

    #[test]
    fn the_last_key_comes_back_first() {
        let (last, rest) = under(&[60, 64, 67]).last().unwrap();
        assert_eq!((last.note, notes(rest)), (67, vec![60, 64]));
        assert!(under(&[]).last().is_none());
    }

    #[test]
    fn a_key_is_there_once_and_can_go_from_the_middle() {
        assert_eq!(notes(under(&[60, 64, 60])), [64, 60]);
        assert_eq!(notes(under(&[60, 64, 67]).without(64)), [60, 67]);
    }

    #[test]
    fn with_too_many_keys_the_first_is_forgotten() {
        let all: Vec<u8> = (1..=9).collect();
        assert_eq!(notes(under(&all)), all[1..]);
    }

    #[test]
    fn a_recorded_note_goes_when_it_is_over() {
        let short = Waiting {
            note: 64,
            blocks: Some(2),
        };
        let once = under(&[60]).with(short).later();
        assert_eq!(notes(once), [60, 64]);
        assert_eq!(notes(once.later()), [60]);
    }
}
