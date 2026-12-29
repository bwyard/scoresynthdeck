//! A recording from its begin to its end, and how it gets into the song.

use super::hearing::Held;
use super::turning::Turning;
use super::undo::{Before, remembered};
use super::{Key, Recorder};
use deck_core::{Effects, LONGEST, Layer, Output, Point, Song};
use std::collections::BTreeMap;
use std::sync::Arc;

/// Something that was played, however many notes it has. Each has a number of its own.
#[derive(Clone, Debug)]
pub(super) struct Step {
    pub(super) song: Arc<Song>,
    pub(super) by: Option<u64>,
}

/// How it was before the first recording, which says how long the loop is.
#[derive(Clone, Debug)]
pub(super) struct First {
    pub(super) bars: u8,
    pub(super) before: Vec<Before>,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Recording {
    pub(super) first_loop: Option<First>,
    /// The last moment that something was heard of.
    pub(super) reached: i64,
    /// Made by the first note, so that recording nothing adds nothing.
    pub(super) layer: Option<usize>,
    /// Whether anything was recorded since it began, or since the layers moved.
    pub(super) has_begun: bool,
    /// The knobs that were turned, and where the effects are by what was heard so far.
    pub(super) turning: Vec<Turning>,
    pub(super) effects: Effects,
    /// Something else was changed since the last note, so the next one can be undone by itself.
    pub(super) interrupted: bool,
    /// The notes that are held, by part and note.
    pub(super) held: BTreeMap<Key, Held>,
    /// Which hold every key or pad is in. All that it plays by itself meanwhile belongs to that.
    pub(super) holds: BTreeMap<Key, u64>,
    pub(super) count: u64,
    /// What was played first, which has no step of its own.
    pub(super) first: Option<u64>,
    /// Where the hand on the theremin was, since it came.
    pub(super) hand: Vec<Point>,
    /// The song before each thing that was played, but not before the first. Undo goes back through them.
    pub(super) steps: Vec<Step>,
    /// Whether what is played now is only heard.
    pub(super) is_paused: bool,
}

impl Recording {
    /// Whoever takes a turn back begins another one with the next.
    pub(super) fn without_turns(self) -> Self {
        let turning = self.turning.into_iter();
        let turning = turning.map(|knob| Turning {
            first: None,
            last: None,
            ..knob
        });
        Self {
            turning: turning.collect(),
            ..self
        }
    }

    pub(super) fn interrupted(self) -> Self {
        Self {
            interrupted: true,
            steps: Vec::new(),
            first: None,
            ..self
        }
    }

    /// From which step on the songs before it have what this played already. Nothing when it is new.
    pub(super) fn since(&self, by: Option<u64>) -> Option<usize> {
        by?;
        let is_mine = |step: &Step| step.by == by;
        let own = self.steps.iter().position(is_mine).map(|at| at + 1);
        own.or_else(|| (self.first == by).then_some(0))
    }

    /// The number of what this key or pad plays now.
    pub(super) fn hold(&self, key: Key, is_again: bool) -> u64 {
        let going = self.holds.get(&key).filter(|_| is_again);
        going.copied().unwrap_or(self.count + 1)
    }
}

/// The song with this layer changed, or with a new one after the last, which goes to `output`.
pub(super) fn with_layer(
    song: &Song,
    (layer, output): (usize, Output),
    change: impl Fn(Layer) -> Layer,
) -> Song {
    let new = Layer {
        output,
        ..Layer::default()
    };
    let missing = (layer + 1).saturating_sub(song.layers.len());
    let layers = song
        .layers
        .iter()
        .cloned()
        .chain(std::iter::repeat_n(new, missing))
        .enumerate()
        .map(|(at, old)| if at == layer { change(old) } else { old })
        .collect();
    Song {
        layers,
        ..song.clone()
    }
}

impl Recorder {
    /// Records from now on. In a song without anything in it the loop goes on for as long as that does.
    pub fn started(self) -> Self {
        if !self.is_open_ended() {
            return Self {
                recording: Some(Recording::default()),
                ..self
            };
        }
        let first = First {
            bars: self.song.bars,
            before: self.before,
        };
        Self {
            song: Arc::new(Song {
                bars: LONGEST,
                ..Song::clone(&self.song)
            }),
            before: Vec::new(),
            recording: Some(Recording {
                first_loop: Some(first),
                effects: self.song.effects,
                ..Recording::default()
            }),
            ..self
        }
    }

    /// Whether the next recording says how long the loop is.
    pub(super) fn is_open_ended(&self) -> bool {
        !self.is_picked && self.song.is_empty() && !self.song.is_arranged()
    }

    /// Ends the recording, with the notes that are still held.
    pub fn finished(self, now: Option<i64>) -> Self {
        Self {
            recording: None,
            ..self.let_go(now).measured().with_moves()
        }
    }

    /// Now the first recording is over, so the loop is as long as that.
    pub(super) fn measured(self) -> Self {
        let Some(reached) = self.recording.as_ref().map(|recording| recording.reached) else {
            return self;
        };
        let bars = self.song.bars_until(reached);
        self.with_end(|song| song.clone().closed(bars).with_moves_until(bars))
    }

    /// Ends that, with every song since then as `closed` gives it. One without anything in it is as long as before.
    pub(super) fn with_end(mut self, closed: impl Fn(&Song) -> Song) -> Self {
        let recording = self.recording.as_mut();
        let Some(first) = recording.and_then(|recording| recording.first_loop.take()) else {
            return self;
        };
        let ended = |song: &Song| {
            Arc::new(if song.is_empty() {
                Song {
                    bars: first.bars,
                    ..song.clone()
                }
                .with_moves_until(first.bars)
            } else {
                closed(song)
            })
        };
        let since = self.before.iter().map(|before| Before {
            song: ended(&before.song),
            parts: before.parts.clone(),
            is_picked: before.is_picked,
        });
        let before = since.fold(first.before.clone(), remembered);
        Self {
            song: ended(&self.song),
            before,
            ..self
        }
    }

    /// What is played after this is only heard, until it goes on. What is held now ends here.
    pub fn paused(self) -> Self {
        self.with_pause(true)
    }

    /// Records again, into the same layer.
    pub fn resumed(self) -> Self {
        self.with_pause(false)
    }

    pub(super) fn with_pause(self, is_paused: bool) -> Self {
        Self {
            recording: self.recording.map(|recording| Recording {
                is_paused,
                ..recording
            }),
            ..self
        }
    }

    /// Writes what is held into the song.
    pub fn let_go(self, now: Option<i64>) -> Self {
        let mut next = self.reaching(now);
        next.ahead.clear();
        let held: Vec<Key> = next
            .recording
            .iter()
            .flat_map(|recording| recording.held.keys().copied())
            .collect();
        match now {
            Some(now) => held
                .into_iter()
                .fold(next, |recorder, key| recorder.released(key, now))
                .taken_away(Some(now)),
            None => next,
        }
    }

    pub(super) fn reaching(self, now: Option<i64>) -> Self {
        Self {
            recording: self.recording.map(|recording| Recording {
                reached: now.unwrap_or(recording.reached),
                ..recording
            }),
            ..self
        }
    }

    /// Changes the layer that is recorded into. The first time, it is made, and goes where the sound that was
    /// played goes.
    pub(super) fn written(
        self,
        output: Output,
        by: Option<u64>,
        change: impl Fn(Layer) -> Layer,
    ) -> Self {
        let known = self.recording.as_ref().and_then(|now| now.layer);
        let layer = known.unwrap_or(self.song.layers.len());
        let next = self.recorded(by, true, |song| with_layer(song, (layer, output), &change));
        Self {
            recording: next.recording.map(|recording| Recording {
                layer: Some(layer),
                ..recording
            }),
            ..next
        }
    }

    /// Goes on with what was recorded. All of it is one change afterwards, but until then every step of it can be
    /// undone.
    pub(super) fn recorded(
        self,
        by: Option<u64>,
        is_step: bool,
        change: impl Fn(&Song) -> Song,
    ) -> Self {
        let Some(recording) = self.recording else {
            return self;
        };
        let goes_on = recording.has_begun && !recording.interrupted;
        let with = |song: &Song| Arc::new(change(song).followed_from(song));
        let since = recording.since(by).filter(|_| goes_on);
        let first = if goes_on { recording.first } else { by };
        let (before, steps) = match since {
            // Undo takes back what came later, and this one stays.
            Some(since) => {
                let (old, rest) = recording.steps.split_at(since);
                let rest = rest.iter().map(|step| Step {
                    song: with(&step.song),
                    ..step.clone()
                });
                (self.before, old.iter().cloned().chain(rest).collect())
            }
            None if goes_on && !is_step => (self.before, recording.steps),
            None if goes_on => {
                let song = Arc::clone(&self.song);
                (self.before, remembered(recording.steps, Step { song, by }))
            }
            None => (
                remembered(self.before, Before::of(&self.song, self.is_picked)),
                Vec::new(),
            ),
        };
        Self {
            parts: self.parts,
            chosen: self.chosen,
            song: with(&self.song),
            before,
            recording: Some(Recording {
                has_begun: true,
                interrupted: false,
                steps,
                first,
                ..recording
            }),
            turned: None,
            clip: self.clip,
            clip_samples: self.clip_samples,
            pull: self.pull,
            ahead: self.ahead,
            is_picked: self.is_picked,
        }
    }

    /// Makes the next note begin another layer when the one that was recorded into is gone.
    pub(super) fn without_lost_layer(self) -> Self {
        let layers = self.song.layers.len();
        Self {
            recording: self.recording.map(|recording| Recording {
                layer: recording.layer.filter(|at| *at < layers),
                ..recording
            }),
            ..self
        }
    }
}
