//! Changes of the song that somebody makes by hand. Each is one step for undo.

use super::Recorder;
use super::recording::Recording;
use super::undo::{Before, MOST_UNDOS, as_far_as_they_fit, remembered};
use deck_core::{
    Arrange, Change, Clip, Event, Layer, MOST_FRAMES_IN_A_SONG, Part, Point, Rig, Sample, Sent,
    Song, Span, Strip, Take, Through, Track, changed,
};
use std::sync::Arc;

impl Recorder {
    pub fn edited(self, change: Change) -> Self {
        if let Change::Bars { bars } = change {
            return Self {
                is_picked: true,
                ..self
                    .with_end(|song| song.clone().with_moves_until(bars))
                    .changed(change)
            };
        }
        self.changed(change)
    }

    pub(super) fn changed(self, change: Change) -> Self {
        if let Change::Through {
            what: Sent::Part { .. },
            ..
        }
        | Change::Effects {
            what: Sent::Part { .. },
            ..
        } = change
        {
            return self.sent(change);
        }
        // What is recorded belongs to the part that is open, so that one stays open.
        let waits = matches!(
            change,
            Change::Arrange { .. }
                | Change::NewLayer
                | Change::NewSound { .. }
                | Change::RemoveLayer { .. }
                | Change::Round { .. }
                | Change::Sweep { .. }
                | Change::Pull { .. }
                | Change::Split { .. }
        );
        if waits && self.recording.is_some() {
            return self;
        }
        if let Change::Note { .. } | Change::Notes { .. } = change {
            let next = self.as_it_plays().changed(change);
            return self.with_notes(next, change);
        }
        if let Change::Erase { .. } | Change::ClearLines = change {
            let next = Song::clone(&self.song).changed(change);
            return self.redrawn(next);
        }
        let mut before = Song::clone(&self.song);
        // The guess is made from the pads as they sound now.
        let guess = Some(before.kick_among(&self.parts));
        if let Change::MakeRoom { .. } = change {
            before.mixer.kick = guess;
        }
        let has_kick = before.mixer.kick.is_some();
        let mut next = if let Change::Effects { .. } = change {
            // Who goes through an effect is asked of the pads as they are now.
            let parts = std::mem::replace(&mut before.parts, self.chosen_parts().to_vec());
            Song {
                parts,
                ..before.changed(change)
            }
        } else {
            before.changed(change)
        };
        if let Change::Rig { .. } | Change::Effects { .. } = change
            && !has_kick
        {
            next.mixer.kick = next.mixer.kick.and(guess);
        }
        let song = match change {
            // It splits the same part in other places too.
            Change::Split { .. } => Arc::new(next),
            _ => self.next(next),
        };
        let is_same = match change {
            Change::Arrange { .. } => song.is_arranged_as(&self.song),
            _ => song == self.song,
        };
        if is_same {
            return self;
        }
        let is_kept = matches!(
            change,
            Change::Tempo { .. }
                | Change::Effect { .. }
                | Change::Easy { .. }
                | Change::Mix { .. }
                | Change::Mixer { .. }
                | Change::MakeRoom { .. }
                | Change::Kick { .. }
                | Change::Arrange {
                    how: Arrange::Open { .. }
                }
        ) || self.only_opens(change, &song);
        if is_kept {
            return Self { song, ..self };
        }
        self.gone_on_to(song, change)
    }

    /// Goes on with this song. All of one turn of a knob is one change.
    fn gone_on_to(self, song: Arc<Song>, change: Change) -> Self {
        let is_turn = change.is_turn(&self.song);
        let next = if self.goes_on(change) {
            self
        } else {
            self.remembering()
        };
        Self {
            turned: is_turn.then(|| (change, Arc::clone(&song))),
            song,
            ..next
        }
        .with_recording(Recording::interrupted)
        .without_lost_layer()
    }

    /// Goes on with this song, as a change of its own.
    fn replaced_by(self, next: Song) -> Self {
        let song = self.next(next);
        Self {
            song,
            turned: None,
            ..self.remembering()
        }
    }

    /// Sends the keys or a pad through an effect, or changes the one it has. All of one turn is one change.
    fn sent(self, change: Change) -> Self {
        let goes_on = self.goes_on(change);
        let Song {
            parts, rigs, mixer, ..
        } = self.to_save().changed(change);
        let is_same = parts == self.parts;
        let song = Song {
            rigs,
            mixer,
            ..Song::clone(&self.song)
        };
        if is_same && song != *self.song {
            return self.gone_on_to(Arc::new(song), change);
        }
        let new: Vec<_> = (0_u8..).zip(parts).collect();
        let mut next = self.with_parts_in(song, &new, &[]);
        if goes_on && !is_same {
            next.before.pop();
        }
        Self {
            turned: Some((change, Arc::clone(&next.song))),
            ..next
        }
    }

    /// Whether it goes on in the usual part and changes nothing.
    fn only_opens(&self, change: Change, song: &Song) -> bool {
        let how = Arrange::Everywhere;
        change == Change::Arrange { how } && song.order == self.song.order
    }

    /// Whether a knob is only turned further. Whatever else is done makes another song, and then a new turn
    /// begins.
    pub(super) fn goes_on(&self, change: Change) -> bool {
        self.turned
            .as_ref()
            .is_some_and(|(last, song)| change.goes_on_from(*last) && Arc::ptr_eq(song, &self.song))
    }

    fn has_notes_of(&self, next: &Song) -> bool {
        (&next.layers, &next.steps, &next.between, &next.special)
            == (
                &self.song.layers,
                &self.song.steps,
                &self.song.between,
                &self.song.special,
            )
    }

    /// Goes on with other notes, but not while it records.
    fn with_notes(self, next: Song, change: Change) -> Self {
        if self.recording.is_some() || self.has_notes_of(&next) {
            return self;
        }
        let song = self.next(next);
        self.gone_on_to(song, change)
    }

    /// The same with sounds from somewhere else, whose effects come along.
    pub fn with_parts_and_rigs(self, new: &[(u8, Part)], samples: &[Sample], rigs: &[Rig]) -> Self {
        let mut left = self.chosen_parts();
        for (part, _) in new {
            if let Some(part) = left.get_mut(usize::from(*part)) {
                part.strip.through = Through::default();
            }
        }
        let ways = new.iter().map(|(_, to)| to.strip.through);
        let song = Song::clone(&self.song).with_room_for(&left, rigs, ways);
        let first = (song, Vec::with_capacity(new.len()));
        let (song, parts) = new.iter().fold(first, |(song, mut parts), (part, to)| {
            let (song, through) = song.with_rig_of(rigs, to.strip.through);
            let strip = Strip {
                through,
                ..to.strip
            };
            parts.push((*part, Part { strip, ..*to }));
            (song, parts)
        });
        let steps = self.before.len();
        let before = self.parts;
        let mut next = self.with_parts_in(song, &parts, samples);
        if next.parts != before
            && let Some(step) = next.before.get_mut(steps.min(MOST_UNDOS - 1))
        {
            step.has_brought = true;
        }
        next
    }

    /// Gives parts the sounds back that they had before, with the effects that those went through then.
    pub fn with_parts_back(self, old: &[(u8, Part)], samples: &[Sample]) -> Self {
        // Only a sound from somewhere else gives the number of an effect away. Who changes an effect is done with trying.
        let songs = self.before.iter().map(|before| &before.song).skip(1);
        let after = songs.chain([&self.song]);
        let steps: Vec<_> = self.before.iter().zip(after).collect();
        let since = steps.iter().rev();
        let tried: Vec<_> = since
            .take_while(|(before, after)| before.has_brought || before.song.rigs == after.rigs)
            .filter_map(|(before, _)| before.has_brought.then_some(*before))
            .collect();
        let find = |is_same: fn(&Part, &Part) -> bool| {
            tried.iter().rev().find(|before| {
                let had = |part: u8| before.parts.as_deref()?.get(usize::from(part));
                old.iter()
                    .all(|(part, to)| had(*part).is_some_and(|had| is_same(had, to)))
            })
        };
        // A ready-made sound is no step, so the old one can have been replaced before the first step.
        let had = find(|had, to| had == to)
            .or_else(|| find(|had, to| had.strip.through == to.strip.through));
        match had.map(|before| before.song.rigs.clone()) {
            Some(rigs) => self.with_parts_and_rigs(old, samples, &rigs),
            None => self.with_parts(old, samples),
        }
    }

    /// The same in a song that has other effects by now. Undo takes them away again too.
    fn with_parts_in(self, song: Song, parts: &[(u8, Part)], samples: &[Sample]) -> Self {
        let before = Arc::clone(&self.song);
        let count = self.before.len();
        let has_changed = parts.iter().any(|(part, to)| {
            let own = self.parts.get(usize::from(*part));
            own.is_some_and(|own| own != to)
        });
        let mut next = Self {
            song: Arc::new(song),
            ..self
        }
        .with_parts(parts, samples);
        let last = count.min(MOST_UNDOS - 1);
        if let Some(last) = next.before.get_mut(last).filter(|_| has_changed) {
            last.song = before;
        }
        next
    }

    /// Goes on with other sounds, and the samples they need. What was played in between stays as it is.
    pub fn with_parts(self, new: &[(u8, Part)], samples: &[Sample]) -> Self {
        let old = self.chosen_parts();
        let set = |parts, (part, to): &(u8, Part)| {
            let (part, to) = (*part, *to);
            changed(parts, Event::Part { part, to })
        };
        let parts = new.iter().fold(self.parts, set);
        let is_new = |at: usize| new.iter().any(|(part, _)| usize::from(*part) == at);
        let mut chosen = self.chosen;
        (0..)
            .zip(&mut chosen)
            .filter(|(at, _)| is_new(*at))
            .for_each(|(_, chosen)| *chosen = None);
        let song = Song {
            parts: parts.to_vec(),
            ..Song::clone(&self.song)
        };
        let next = Self {
            song: Arc::new(song.with_samples(samples).with_needed_samples()),
            turned: None,
            ..self
        };
        // The same as it sounds now can still be another one than a hand chose.
        let is_chosen = chosen.into_iter().flatten().fold(parts, changed) == old;
        if parts == next.parts && is_chosen {
            return next;
        }
        let before = Before {
            song: self.song,
            parts: Some(Box::new(old)),
            is_picked: self.is_picked,
            has_brought: false,
        };
        Self {
            before: as_far_as_they_fit(remembered(next.before, before)),
            parts,
            chosen,
            ..next
        }
        .with_recording(Recording::interrupted)
    }

    /// Gives a sample of the song another name.
    pub fn with_name_of(self, id: u64, name: &str) -> Self {
        let mut song = Song::clone(&self.song);
        let samples = song.samples.iter_mut();
        samples
            .filter(|sample| sample.id == id)
            .for_each(|sample| name.clone_into(&mut sample.name));
        Self {
            song: Arc::new(song),
            ..self
        }
    }

    /// Remembers these notes, to put them somewhere else.
    pub fn copied(self, span: Span) -> Self {
        let clip = self.as_it_plays().copied(span);
        Self {
            clip_samples: self.song.samples_for(&clip),
            clip_rigs: self.song.rigs.clone(),
            clip: Arc::new(clip),
            ..self
        }
    }

    /// Puts what was copied into a layer or a beat, from this moment on, but not while it records.
    pub fn pasted(self, track: Track, at: i64) -> Self {
        let song = self.as_it_plays();
        let (song, clip) = match track {
            Track::Layer { .. } => self.clip.with_effects_in(song, track, &self.clip_rigs),
            // A beat plays them with the sound of its pad.
            Track::Beat { .. } => (song, Clip::clone(&self.clip)),
        };
        let next = song
            .pasted(&clip, track, at)
            .with_samples(&self.clip_samples)
            .with_needed_samples();
        let frames: usize = next.samples.iter().map(|it| it.wave.frames()).sum();
        if self.recording.is_some() || frames > MOST_FRAMES_IN_A_SONG || self.has_notes_of(&next) {
            return self;
        }
        self.replaced_by(next)
    }

    /// Adds a line for the theremin, as it was drawn.
    pub fn drawn(self, stroke: &[Point]) -> Self {
        match self.song.drawn(stroke) {
            Some(next) => self.redrawn(next),
            None => self,
        }
    }

    /// Goes on with other lines. Layers may have moved, so what is recorded next begins another one.
    fn redrawn(self, next: Song) -> Self {
        if next == *self.song {
            return self;
        }
        self.replaced_by(next)
            .with_recording(|recording| Recording {
                layer: None,
                has_begun: false,
                steps: Vec::new(),
                first: None,
                ..recording
            })
    }

    /// Adds what the microphone heard, as a layer of its own.
    pub fn with_take(self, take: Take) -> Self {
        let layer = Layer {
            take: Some(take),
            ..Layer::default()
        };
        let layers = self.song.layers.iter().cloned().chain([layer]).collect();
        let next = Song {
            layers,
            ..Song::clone(&self.song)
        };
        self.replaced_by(next)
            .with_recording(Recording::interrupted)
    }

    /// With a kept loop as one more layer, but not while it records.
    pub fn with_kept(self, kept: Song) -> Self {
        let now = Song {
            parts: self.chosen_parts().to_vec(),
            ..Song::clone(&self.song)
        };
        let next = now.with_kept(kept);
        let Some(next) = next.filter(|_| self.recording.is_none()) else {
            return self;
        };
        let parts = self.song.parts.clone();
        self.replaced_by(Song { parts, ..next })
    }
}
