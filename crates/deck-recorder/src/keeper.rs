use crate::recorder::Recorder;
use deck_core::{Arrange, Change, Sample, Solo, Song};
use std::sync::Arc;

/// Holds the recorder, and every song the sound thread may still have, so that it never frees one.
#[derive(Debug, Default)]
pub struct Keeper {
    recorder: Recorder,
    /// The song from before somebody began to play live. While it is here, it is the one that is saved.
    before_live: Option<Recorder>,
    lent: Vec<Arc<Song>>,
    /// Whether the sound thread has something else now, that is only tried.
    is_trying: bool,
    /// How often trying was ended, or something else was done instead.
    ended: u64,
    /// The only sound that is heard. No song has it, so nothing of it is saved.
    solo: Option<Solo>,
}

/// Whether both have the same layers open, so that the number of a layer still means the same one.
fn has_layers_of(song: &Song, other: &Song) -> bool {
    (song.open(), song.layers.len()) == (other.open(), other.layers.len())
}

impl Keeper {
    pub fn recorder(&self) -> &Recorder {
        &self.recorder
    }

    /// The song that is saved. `now` is where it is, if it plays.
    pub fn to_keep(&self, now: Option<i64>) -> Song {
        let live = self.before_live.as_ref();
        live.unwrap_or(&self.recorder).to_save_at(now)
    }

    pub fn is_live(&self) -> bool {
        self.before_live.is_some()
    }

    /// Whether anything is different since somebody began to play live. Which part is open does not count.
    pub fn has_live_changes(&self) -> bool {
        self.before_live.as_ref().is_some_and(|before| {
            let now = self.recorder.to_save();
            let how = Arrange::Open {
                section: now.open(),
            };
            before.to_save().changed(Change::Arrange { how }) != now
        })
    }

    pub fn begin_live(&mut self) {
        self.before_live = Some(self.recorder.clone());
    }

    /// Gives the song from before.
    pub fn end_live(&mut self) -> Option<Recorder> {
        self.before_live.take()
    }

    /// The song, for the sound thread.
    pub fn lend(&mut self) -> Arc<Song> {
        let song = Arc::clone(self.recorder.song());
        self.lend_this(self.as_heard(song))
    }

    fn as_heard(&self, song: Arc<Song>) -> Arc<Song> {
        match self.solo {
            Some(solo) => Arc::new(Song::clone(&song).soloed(solo)),
            None => song,
        }
    }

    /// Lets only this be heard from now on, or everything again.
    pub fn solo(&mut self, solo: Option<Solo>) -> Option<Arc<Song>> {
        let is_new = self.solo != solo;
        self.solo = solo;
        is_new.then(|| self.lend())
    }

    /// The song with its sounds as they are now, for a sound thread that begins. A song only gets them when it
    /// is written down.
    pub fn lend_as_now(&mut self) -> Arc<Song> {
        self.lend_this(self.as_heard(Arc::new(self.recorder.as_it_plays())))
    }

    /// Frees every song that the sound thread has let go of.
    pub fn sweep(&mut self) {
        self.lent.retain(|lent| Arc::strong_count(lent) > 1);
    }

    /// Goes on live with another song, which the sound thread has already.
    pub fn go_on_live(&mut self, song: Song) {
        self.is_trying = false;
        self.ended += 1;
        // It was about the song before.
        self.solo = None;
        self.recorder = self.recorder.clone().opened(song);
        self.begin_live();
        self.sweep();
    }

    /// The song from before somebody changed it live.
    pub fn before_live(&self) -> Option<&Recorder> {
        self.before_live.as_ref()
    }

    pub fn lend_this(&mut self, song: Arc<Song>) -> Arc<Song> {
        self.sweep();
        self.lent.push(Arc::clone(&song));
        song
    }

    /// The song with one more sample, that is only tried. The next change of the song takes it away again.
    pub fn lend_with(&mut self, sample: Sample) -> Arc<Song> {
        let song = Song::clone(self.recorder.song());
        self.lend_this(self.as_heard(Arc::new(song.with_samples(&[sample]))))
    }

    /// What `try_out` has to be given. It is worth nothing any more when something else was done meanwhile.
    pub fn ticket(&self) -> u64 {
        self.ended
    }

    /// Gives the sound thread something else for a while. The song stays as it is.
    pub fn try_out(&mut self, ticket: u64, other: Song) -> Option<Arc<Song>> {
        if ticket != self.ended {
            return None;
        }
        self.is_trying = true;
        Some(self.lend_this(Arc::new(other)))
    }

    /// The song for the sound thread, when that has something else.
    pub fn end_trying(&mut self) -> Option<Arc<Song>> {
        self.ended += 1;
        std::mem::take(&mut self.is_trying).then(|| self.lend())
    }

    /// Takes the next step, and gives the song when the sound thread needs the new one.
    pub fn update(&mut self, step: impl FnOnce(Recorder) -> Recorder) -> Option<Arc<Song>> {
        let next = step(self.recorder.clone());
        let is_new = !Arc::ptr_eq(next.song(), self.recorder.song());
        self.solo = self.solo.filter(|solo| {
            matches!(solo, Solo::Part { .. }) || has_layers_of(next.song(), self.recorder.song())
        });
        self.recorder = next;
        is_new.then(|| self.lend())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_changed_song_goes_to_the_sound_thread() {
        let mut keeper = Keeper::default();
        keeper.update(|recorder| recorder.edited(Change::Bars { bars: 2 }));
        assert!(keeper.update(Recorder::started).is_none());
        assert!(keeper.update(Recorder::undone).is_none());
        let song = keeper.update(|recorder| recorder.edited(Change::Bars { bars: 4 }));
        assert_eq!(song.map(|song| song.bars), Some(4));
    }

    #[test]
    fn what_is_tried_never_becomes_the_song_and_comes_too_late_after_something_else() {
        let mut keeper = Keeper::default();
        let other = || Song {
            bars: 8,
            ..Song::default()
        };
        assert!(keeper.end_trying().is_none());
        let ticket = keeper.ticket();
        assert_eq!(keeper.try_out(ticket, other()).map(|it| it.bars), Some(8));
        assert_eq!(keeper.recorder().song().bars, 2);
        assert_eq!(keeper.end_trying().map(|it| it.bars), Some(2));
        assert!(keeper.end_trying().is_none());
        assert!(keeper.try_out(ticket, other()).is_none());
        assert!(keeper.end_trying().is_none());
    }

    #[test]
    fn solo_is_only_for_the_ears_and_is_over_when_its_layer_may_be_another() {
        let mut keeper = Keeper::default();
        let song = Song::default().changed(Change::NewLayer);
        keeper.update(|recorder| recorder.opened(song));
        let solo = Some(Solo::Part { part: 3 });
        let heard = keeper.solo(solo).unwrap();
        assert_ne!(*heard, keeper.to_keep(None));
        assert!(keeper.solo(solo).is_none());
        assert!(!serde_json::to_string(&*heard).unwrap().contains("quiet"));
        keeper.solo(Some(Solo::Layer { layer: 0 }));
        let volume = |song: &Song| song.layers.first().map(|layer| layer.volume);
        let faster = keeper.update(|it| it.edited(Change::Tempo { tempo: 90.0 }));
        assert_eq!(
            volume(&faster.unwrap()),
            Some(0.0),
            "an empty layer has no kind"
        );
        let gone = keeper.update(|it| it.edited(Change::RemoveLayer { layer: 0 }));
        assert_eq!(*gone.unwrap(), **keeper.recorder().song());
        assert!(keeper.solo(None).is_none());
        // The next song of a show is heard with all its sounds.
        keeper.solo(solo);
        keeper.go_on_live(Song::default());
        assert_eq!(*keeper.lend(), Song::default());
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
