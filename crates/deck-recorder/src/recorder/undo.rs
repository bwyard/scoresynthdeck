//! What undo goes back to, and how it does.

use super::recording::Recording;
use super::{Parts, Recorder};
use deck_core::{MOST_FRAMES_IN_A_SONG, Mix, PARTS, Song};
use std::collections::BTreeSet;
use std::sync::Arc;

pub(super) const MOST_UNDOS: usize = 200;

/// What undo goes back to.
#[derive(Clone, Debug)]
pub(super) struct Before {
    pub(super) song: Arc<Song>,
    /// Only when the sounds were changed too, by picking a sample, a kit or pieces. A knob does not count.
    pub(super) parts: Option<Box<Parts>>,
    /// Whether somebody had said how long the loop is.
    pub(super) is_picked: bool,
    /// Whether the step after it brought sounds from somewhere else, which can take the places of other effects.
    pub(super) has_brought: bool,
}

pub(super) fn remembered<T>(before: Vec<T>, last: T) -> Vec<T> {
    let too_many = (before.len() + 1).saturating_sub(MOST_UNDOS);
    before.into_iter().skip(too_many).chain([last]).collect()
}

/// As many of the last changes as there is memory for their samples. Most of them have the same ones.
pub(super) fn as_far_as_they_fit(before: Vec<Before>) -> Vec<Before> {
    let mut known = BTreeSet::new();
    let mut frames = 0;
    let count = before
        .iter()
        .rev()
        .take_while(|before| {
            for sample in &before.song.samples {
                if known.insert(Arc::as_ptr(&sample.wave)) {
                    frames += sample.wave.frames();
                }
            }
            frames <= MOST_FRAMES_IN_A_SONG
        })
        .count();
    let too_many = before.len() - count;
    before.into_iter().skip(too_many).collect()
}

impl Recorder {
    pub fn can_undo(&self) -> bool {
        let has_played = |now: &Recording| !now.steps.is_empty();
        self.recording.as_ref().is_some_and(has_played) || self.song_before().is_some()
    }

    /// The song that undo goes back to. What is recorded belongs to the part that is open, so that one stays
    /// open meanwhile.
    fn song_before(&self) -> Option<&Before> {
        let can_go =
            |last: &&Before| self.recording.is_none() || last.song.has_parts_of(&self.song);
        self.before.last().filter(can_go)
    }

    /// With how it is now as the last thing that undo goes back to.
    pub(super) fn remembering(self) -> Self {
        let now = Before {
            song: Arc::clone(&self.song),
            parts: None,
            is_picked: self.is_picked,
            has_brought: false,
        };
        Self {
            before: remembered(self.before, now),
            ..self
        }
    }

    /// Goes back one change. While it records, that is the last thing that was played.
    pub fn undone(mut self) -> Self {
        let played = self.recording.as_mut().and_then(|now| now.steps.pop());
        let mut now = self.with_recording(Recording::without_turns);
        if let Some(last) = played {
            return now.gone_back_to(&last.song);
        }
        let Some(last) = now.song_before().cloned() else {
            return now;
        };
        now.before.pop();
        let (parts, chosen) = match last.parts {
            Some(parts) => (*parts, [None; PARTS]),
            None => (now.parts, now.chosen),
        };
        Self {
            parts,
            chosen,
            is_picked: last.is_picked,
            ..now
        }
        .with_recording(Recording::interrupted)
        .gone_back_to(&last.song)
    }

    fn gone_back_to(self, song: &Song) -> Self {
        let next = self.without_lost_moves(song);
        Self {
            song: next.as_now(song),
            ..next
        }
        .without_lost_layer()
    }

    /// The same while notes can be held. With another length the song goes on from another moment, so they end
    /// before that.
    pub fn undone_at(self, now: Option<i64>) -> Self {
        let is_as_long = self.clone().undone().song.bars == self.song.bars;
        if is_as_long {
            self.undone()
        } else {
            self.let_go(now).undone()
        }
    }

    /// This song with the tempo, the effects, the sliders and the way the keys are played of now. It has the samples
    /// of the sounds of now too. One whose file was found in the meantime is not missing again.
    pub(super) fn as_now(&self, song: &Song) -> Arc<Song> {
        Arc::new(
            Song {
                tempo: self.song.tempo,
                effects: self.song.effects,
                easy: self.song.easy,
                mix: Mix {
                    levels: self.song.mix.levels,
                    ..song.mix
                },
                mixer: self.song.mixer.off_as(song.mixer),
                parts: self.chosen_parts().to_vec(),
                samples: self.song.samples.clone(),
                ..song.clone()
            }
            .with_samples(&song.samples)
            .with_needed_samples(),
        )
    }
}
