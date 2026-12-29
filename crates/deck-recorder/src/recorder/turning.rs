//! Knobs that are turned while it records become moves of the song.

use super::hearing::STILL;
use super::recording::Recording;
use super::{Parts, Recorder};
use deck_core::{
    BAR, Change, EffectDial, Effects, Event, Song, SweepDial, SweepPoint, Turn, Whose, chooses_word,
};
use std::sync::Arc;

/// A knob that was only touched, or turned by less, makes no move.
const TOUCHED: f32 = 0.02;

/// How far a knob can go at once in a slow turn. More than that is a jump.
const SLOWLY: f32 = 0.05;

/// A knob that somebody turns while it records.
#[derive(Clone, Copy, Debug)]
pub(super) struct Turning {
    pub(super) whose: Whose,
    pub(super) dial: SweepDial,
    /// Where it was before the first turn.
    pub(super) before: f32,
    /// Where the turn began, and where it was written last.
    pub(super) first: Option<SweepPoint>,
    pub(super) last: Option<SweepPoint>,
}

impl Turning {
    fn is_of(&self, whose: &Whose, dial: SweepDial) -> bool {
        self.dial == dial && self.whose.is_same(whose)
    }

    /// The same while it is turned. What was only touched a while ago has nothing to do with this turn.
    pub(super) fn at(self, now: SweepPoint, value: f32) -> Self {
        let is_new = |first: &SweepPoint| (0..=BAR).contains(&(now.at - first.at));
        let first = self
            .first
            .filter(|first| self.last.is_some() || is_new(first));
        let begin = SweepPoint { at: now.at, value };
        Self {
            first: Some(first.unwrap_or(begin)),
            ..self
        }
    }

    fn is_only_touched(&self, now: SweepPoint) -> bool {
        let first = self.first.map_or(now.value, |first| first.value);
        self.last.is_none() && (now.value - first).abs() < TOUCHED
    }

    /// Where it goes on from, and whether it went from there to here without a stop.
    pub(super) fn goes_on(&self, now: SweepPoint) -> Option<(SweepPoint, bool)> {
        let from = self.last.or(self.first)?;
        let passed = now.at - from.at;
        let is_slow = passed <= BAR && (now.value - from.value).abs() <= SLOWLY;
        Some((from, passed >= 0 && (passed <= STILL || is_slow)))
    }
}

/// Which knob an event turns, whose it is, and from where to where.
pub(super) fn turn_in(
    event: Event,
    parts: &Parts,
    effects: Effects,
) -> Option<(Whose, SweepDial, f32, f32)> {
    let (part, dial, value) = match event {
        Event::Knob { part, knob, value } => (part, SweepDial::Knob { knob }, value),
        Event::Shape { part, dial, value } => (part, SweepDial::Shape { dial }, value),
        Event::Effect { dial, value } => {
            let whose = Whose::Song;
            let from = effects.of(dial);
            return Some((
                whose,
                SweepDial::Effect { dial },
                from,
                value.clamp(0.0, 1.0),
            ));
        }
        _ => return None,
    };
    let voice = *parts.get(usize::from(part))?;
    let from = match dial {
        SweepDial::Knob { knob } => *voice.knobs.get(usize::from(knob))?,
        SweepDial::Shape { dial } => voice.shape.of(dial),
        SweepDial::Effect { .. } => return None,
    };
    let whose = Whose::Sound { part, voice };
    Some((whose, dial, from, value.clamp(0.0, 1.0)))
}

/// Where the effects are when this knob is back where it was before it was turned.
fn put_back(effects: Effects, knob: &Turning) -> Effects {
    match knob.dial {
        SweepDial::Effect { dial } => with_dial(effects, dial, knob.before),
        _ => effects,
    }
}

fn with_dial(effects: Effects, dial: EffectDial, value: f32) -> Effects {
    let song = Song {
        effects,
        ..Song::default()
    };
    song.changed(Change::Effect { dial, value }).effects
}

impl Recorder {
    /// Follows a knob that turned by itself for one note. The song keeps it where a hand left it.
    pub fn turned_from(self, chosen: Event, at: Option<i64>, event: Event) -> Self {
        let mut next = self.heard(at, event);
        let part = chooses_word(chosen).map(usize::from);
        if let Some(place) = part.and_then(|part| next.chosen.get_mut(part)) {
            *place = Some(chosen);
        }
        next
    }

    pub(super) fn with_effect(self, event: Event) -> Self {
        let Event::Effect { dial, value } = event else {
            return self;
        };
        self.with_recording(|recording| Recording {
            effects: with_dial(recording.effects, dial, value),
            ..recording
        })
    }

    /// Whether a move of this knob would be heard in the part that is recorded into.
    fn can_turn(&self, whose: &Whose, dial: SweepDial) -> bool {
        let Whose::Sound { part, voice } = whose else {
            return true;
        };
        let is_list = |knob| !whose.knobs().any(|(at, _)| at == knob);
        if matches!(dial, SweepDial::Knob { knob } if is_list(knob)) {
            return false;
        }
        let mut held = self.recording.iter().flat_map(|now| now.held.keys());
        held.any(|(held, _)| held == part) || self.song.plays(*part, voice)
    }

    /// Follows a knob, and lets the song turn it from now on.
    pub(super) fn turned_by(
        self,
        (whose, dial, from): (Whose, SweepDial, f32),
        now: SweepPoint,
    ) -> Self {
        if !self.can_turn(&whose, dial) {
            return self;
        }
        let knobs = self.recording.iter().flat_map(|now| &now.turning);
        let known = knobs.copied().find(|it| it.is_of(&whose, dial));
        let knob = known.unwrap_or(Turning {
            whose,
            dial,
            before: from,
            first: None,
            last: None,
        });
        let knob = knob.at(now, from);
        if knob.is_only_touched(now) {
            self.with_turning(knob)
        } else {
            self.with_turn(knob, now)
        }
    }

    fn with_turn(self, knob: Turning, now: SweepPoint) -> Self {
        let Some((from, goes_on)) = knob.goes_on(now) else {
            return self;
        };
        let (whose, dial) = (knob.whose, knob.dial);
        let is_new = knob.last.is_none();
        let begins = Turn {
            from,
            to: from,
            goes_on: false,
        };
        let turn = Turn {
            from,
            to: now,
            goes_on,
        };
        let change = |song: &Song| {
            let first = (is_new && goes_on).then_some(begins);
            first
                .into_iter()
                .chain([turn])
                .fold(song.clone(), |song, turn| song.turned(whose, dial, turn))
        };
        self.recorded(None, is_new || !goes_on, change)
            .with_turning(Turning {
                last: Some(now),
                ..knob
            })
    }

    fn with_turning(self, knob: Turning) -> Self {
        self.with_recording(|recording| {
            let others = recording.turning.into_iter();
            let others = others.filter(|it| !it.is_of(&knob.whose, knob.dial));
            Recording {
                turning: others.chain([knob]).collect(),
                ..recording
            }
        })
    }

    /// With the moves as they are kept. An effect that has one goes back to where it was before, because the other
    /// parts of the song have it from there.
    pub(super) fn with_moves(self) -> Self {
        let turning = self.recording.iter().flat_map(|now| &now.turning);
        let moved: Vec<_> = turning
            .filter(|knob| self.song.sweeps(&knob.whose, knob.dial))
            .collect();
        if moved.is_empty() {
            return self;
        }
        let song = Song::clone(&self.song).with_thin_sweeps();
        let song = Song {
            effects: moved.into_iter().fold(song.effects, put_back),
            ..song
        };
        Self {
            song: self.next(song),
            ..self
        }
    }

    /// With an effect where it was before, when going back to this song takes away its move that is recorded now.
    pub(super) fn without_lost_moves(self, before: &Song) -> Self {
        let Some(recording) = &self.recording else {
            return self;
        };
        let has = |song: &Song, knob: &Turning| song.sweeps(&knob.whose, knob.dial);
        let is_lost = |knob: &&Turning| has(&self.song, knob) && !has(before, knob);
        let gone: Vec<_> = recording.turning.iter().filter(is_lost).copied().collect();
        let back = |effects| gone.iter().fold(effects, put_back);
        let song = Arc::new(Song {
            effects: back(self.song.effects),
            ..Song::clone(&self.song)
        });
        Self { song, ..self }.with_recording(|recording| Recording {
            effects: back(recording.effects),
            ..recording
        })
    }
}
