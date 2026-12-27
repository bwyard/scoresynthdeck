use crate::recorder::Recorder;
use deck_core::{Sample, Song};
use std::sync::Arc;

/// Holds the recorder, and every song the sound thread may still have, so that it never frees one.
#[derive(Default)]
pub struct Keeper {
    recorder: Recorder,
    lent: Vec<Arc<Song>>,
}

impl Keeper {
    pub fn recorder(&self) -> &Recorder {
        &self.recorder
    }

    /// The song, for the sound thread.
    pub fn lend(&mut self) -> Arc<Song> {
        self.lend_this(Arc::clone(self.recorder.song()))
    }

    /// The song with its sounds as they are now, for a sound thread that begins. A song only gets them when it
    /// is written down.
    pub fn lend_as_now(&mut self) -> Arc<Song> {
        self.lend_this(Arc::new(self.recorder.to_save()))
    }

    fn lend_this(&mut self, song: Arc<Song>) -> Arc<Song> {
        self.lent.retain(|lent| Arc::strong_count(lent) > 1);
        self.lent.push(Arc::clone(&song));
        song
    }

    /// The song with one more sample, that is only tried. The next change of the song takes it away again.
    pub fn lend_with(&mut self, sample: Sample) -> Arc<Song> {
        let song = Song::clone(self.recorder.song());
        self.lend_this(Arc::new(song.with_samples(&[sample])))
    }

    /// Takes the next step, and gives the song when the sound thread needs the new one.
    pub fn update(&mut self, step: impl FnOnce(Recorder) -> Recorder) -> Option<Arc<Song>> {
        let next = step(self.recorder.clone());
        let is_new = !Arc::ptr_eq(next.song(), self.recorder.song());
        self.recorder = next;
        is_new.then(|| self.lend())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use deck_core::Change;

    #[test]
    fn only_a_changed_song_goes_to_the_sound_thread() {
        let mut keeper = Keeper::default();
        assert!(keeper.update(Recorder::started).is_none());
        assert!(keeper.update(Recorder::undone).is_none());
        let song = keeper.update(|recorder| recorder.edited(Change::Bars { bars: 4 }));
        assert_eq!(song.map(|song| song.bars), Some(4));
    }

    #[test]
    fn a_song_is_kept_until_the_sound_thread_lets_go_of_it() {
        let mut keeper = Keeper::default();
        let lent = keeper.lend();
        let kept = Arc::downgrade(&lent);
        keeper.update(|recorder| recorder.opened(Song::default()));
        drop(lent);
        assert!(kept.upgrade().is_some());
        keeper.lend();
        assert!(kept.upgrade().is_none());
    }
}
