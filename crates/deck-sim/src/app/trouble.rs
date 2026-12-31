use super::news::Window;
use super::{App, locked};

/// Why something can't be kept now, or could not be opened.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Trouble {
    /// How far the songs of an older version are.
    pub(super) older: Option<String>,
    pub(super) opening: Option<String>,
    pub(super) song: Option<String>,
    /// Which recordings and samples of the open song can't be heard, or are not as they were.
    pub(super) recording: Option<String>,
    pub(super) settings: Option<String>,
}

impl Trouble {
    fn shown(&self) -> Option<String> {
        let Self {
            older,
            opening,
            song,
            recording,
            settings,
        } = self;
        [song, opening, recording, settings, older]
            .into_iter()
            .flatten()
            .next()
            .cloned()
    }
}

impl App {
    /// What somebody has to know until it is over.
    pub fn trouble(&self) -> Option<String> {
        locked(&self.trouble).shown()
    }

    pub(super) fn say_after_the_start(&self, text: String) {
        let mut trouble = locked(&self.trouble);
        trouble.opening = deck_files::joined([trouble.opening.take(), Some(text)]);
    }

    /// Something about the song that is open. It stays until somebody changes it.
    pub(super) fn say(&self, text: Option<String>) {
        let mut trouble = locked(&self.trouble);
        trouble.recording = deck_files::joined([text, trouble.recording.take()]);
    }

    pub(super) fn tell_trouble(&self, window: &impl Window) {
        let trouble = self.trouble();
        let mut told = locked(&self.told_trouble);
        if *told != trouble {
            window.tell("trouble", trouble.clone());
            *told = trouble;
        }
    }
}
