//! A slow move: a knob that somebody turned while recording, or from here to there over some bars. The song turns
//! it by itself from then on.

use crate::effects::EffectDial;
use crate::sample::Sample;
use crate::shape::ShapeDial;
use crate::song::{BAR, BEAT, Layer, Song};
use crate::sounds::sound_at;
use crate::synth::{PARTS, Part};
use crate::when::When;
use deck_sounds::KNOBS;
use serde::{Deserialize, Serialize};
use std::ops::RangeInclusive;

/// A place can play a part of 8 bars 16 times.
pub(crate) const MOST_BARS: u8 = 128;
/// How far a thinned move may be from what was turned.
const ERROR: f32 = 0.004;
/// How quickly a knob gets to where somebody grabbed it, in ticks. In no time would be a jump.
const GRAB: i64 = 48;

/// Which knob a move turns.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SweepDial {
    /// One of the knobs of the sound itself.
    Knob {
        knob: u8,
    },
    Shape {
        dial: ShapeDial,
    },
    /// Of the whole song.
    Effect {
        dial: EffectDial,
    },
}

/// Whose knob that is.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Whose {
    /// The notes of these keys or this pad with the same sound, and its steps in the beat.
    Sound { part: u8, voice: Part },
    /// Every pad of the beat.
    Beat,
    /// Everything that is heard.
    Song,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
pub struct SweepPoint {
    /// Ticks since the move began.
    #[cfg_attr(feature = "types", ts(type = "number"))]
    pub at: i64,
    pub value: f32,
}

/// Where a knob is during its layer. Before the first point and after the last one it stands still.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sweep {
    pub whose: Whose,
    pub dial: SweepDial,
    /// How long it was when it was made. In a longer or shorter layer it goes slower or faster.
    pub ticks: i64,
    points: Vec<SweepPoint>,
}

/// A knob that somebody turned a little further, in ticks since the open part first began to go round.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turn {
    pub from: SweepPoint,
    pub to: SweepPoint,
    /// Whether it went from there to here in a straight line. Otherwise it stayed where it was until now.
    pub goes_on: bool,
}

/// The value at this tick.
fn value_at(points: &[SweepPoint], tick: f64) -> Option<f32> {
    let next = points.partition_point(|point| point.at as f64 <= tick);
    let before = next.checked_sub(1).and_then(|at| points.get(at));
    match (before, points.get(next)) {
        (Some(before), Some(after)) => {
            let share = (tick - before.at as f64) / (after.at - before.at).max(1) as f64;
            Some(before.value + (after.value - before.value) * share as f32)
        }
        (Some(only), None) | (None, Some(only)) => Some(only.value),
        (None, None) => None,
    }
}

/// Without every point that a straight line between two others passes close by.
fn thinned(points: &[SweepPoint]) -> Vec<SweepPoint> {
    let Some((first, rest)) = points.split_first() else {
        return Vec::new();
    };
    let open = (f32::NEG_INFINITY, f32::INFINITY);
    let mut kept = vec![*first];
    let (mut from, mut last, mut slopes) = (*first, None, open);
    let slope = |from: SweepPoint, to: SweepPoint, error: f32| {
        (to.value - from.value + error) / (to.at - from.at).max(1) as f32
    };
    let past = |(low, high): (f32, f32), from, by| {
        (
            low.max(slope(from, by, -ERROR)),
            high.min(slope(from, by, ERROR)),
        )
    };
    for point in rest {
        let is_near = (slopes.0..=slopes.1).contains(&slope(from, *point, 0.0));
        if let Some(before) = last.filter(|_| !is_near) {
            kept.push(before);
            from = before;
            slopes = open;
        }
        slopes = past(slopes, from, *point);
        last = Some(*point);
    }
    kept.extend(last);
    kept
}

/// Whether two parts play the same sound. Its knobs can be different, because those are what is turned.
fn is_same_sound(one: &Part, other: &Part) -> bool {
    let piece = |part: &Part| part.sample.map(|cut| (cut.id, cut.piece));
    one.sound == other.sound && piece(one) == piece(other)
}

/// A note that sounds, for whoever asks if a move is for it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Sounding<'a> {
    pub part: u8,
    /// How it sounds without any move.
    pub voice: &'a Part,
    /// Whether it is a step of the beat.
    pub is_step: bool,
}

impl SweepDial {
    fn is_sound(self, whose: &Whose) -> bool {
        match (self, whose) {
            (Self::Knob { knob }, Whose::Sound { .. }) => usize::from(knob) < KNOBS,
            (Self::Shape { .. }, Whose::Sound { .. } | Whose::Beat)
            | (Self::Effect { .. }, Whose::Song) => true,
            _ => false,
        }
    }
}

impl Whose {
    /// Whether both are the same knobs, wherever those are now.
    pub fn is_same(&self, other: &Self) -> bool {
        match (self, other) {
            (
                Self::Sound { part, voice },
                Self::Sound {
                    part: other_part,
                    voice: other_voice,
                },
            ) => part == other_part && is_same_sound(voice, other_voice),
            (Self::Beat, Self::Beat) | (Self::Song, Self::Song) => true,
            _ => false,
        }
    }

    fn is_sound(&self) -> bool {
        match self {
            Self::Sound { part, voice } => usize::from(*part) < PARTS && voice.is_sound(),
            Self::Beat | Self::Song => true,
        }
    }

    /// The knobs of its sound that can be turned slowly. A list would jump from one sound to another.
    pub fn knobs(&self) -> impl Iterator<Item = (u8, &'static str)> {
        let sound = match self {
            Self::Sound { voice, .. } => sound_at(voice.sound),
            Self::Beat | Self::Song => None,
        };
        sound.into_iter().flat_map(|sound| {
            let named = |knob: usize| Some((knob as u8, sound.dials().nth(knob)?.name));
            sound.moving_knobs().filter_map(named)
        })
    }
}

impl Sweep {
    /// It stays at `from`, and is at `to` when `ticks` are over. That takes `over` ticks.
    fn between(
        (whose, dial): (Whose, SweepDial),
        (from, to): (f32, f32),
        ticks: i64,
        over: i64,
    ) -> Self {
        let point = |at, value: f32| SweepPoint {
            at,
            value: value.clamp(0.0, 1.0),
        };
        Self {
            whose,
            dial,
            ticks,
            points: vec![point(ticks - over, from), point(ticks, to)],
        }
    }

    pub fn points(&self) -> &[SweepPoint] {
        &self.points
    }

    pub(crate) fn is_sound(&self) -> bool {
        let is_in = |point: &SweepPoint| {
            (0..=self.ticks).contains(&point.at) && (0.0..=1.0).contains(&point.value)
        };
        self.whose.is_sound()
            && self.dial.is_sound(&self.whose)
            && (1..=i64::from(MOST_BARS) * BAR).contains(&self.ticks)
            && !self.points.is_empty()
            && self.points.iter().all(is_in)
            && self.points.is_sorted_by(|one, next| one.at < next.at)
    }

    fn turns_same(&self, whose: &Whose, dial: SweepDial) -> bool {
        self.dial == dial && self.whose.is_same(whose)
    }

    fn is_for(&self, it: Sounding) -> bool {
        match (&self.whose, self.dial) {
            (Whose::Beat, _) => it.is_step,
            (Whose::Sound { part, .. }, SweepDial::Shape { .. }) if it.is_step => *part == it.part,
            (Whose::Sound { part, voice }, _) => *part == it.part && is_same_sound(voice, it.voice),
            (Whose::Song, _) => false,
        }
    }

    /// The same move in another number of ticks.
    fn lasting(self, ticks: i64) -> Self {
        let points = self.points.iter().map(|point| SweepPoint {
            at: point.at * ticks / self.ticks.max(1),
            ..*point
        });
        let mut points: Vec<_> = points.collect();
        points.dedup_by_key(|point| point.at);
        Self {
            ticks,
            points,
            ..self
        }
    }

    /// Only what it is until then.
    fn until(self, ticks: i64) -> Self {
        let goes_on = self.points.last().is_some_and(|last| last.at >= ticks);
        let end = value_at(&self.points, ticks as f64).filter(|_| goes_on);
        let end = end.map(|value| SweepPoint { at: ticks, value });
        let inside = self.points.into_iter().filter(|point| point.at < ticks);
        Self {
            ticks,
            points: inside.chain(end).collect(),
            ..self
        }
    }

    /// With a straight line between these two in place of what was there. The first one is not later.
    fn with_line(self, from: Option<SweepPoint>, to: SweepPoint) -> Self {
        let begin = from.map_or(to.at, |from| from.at);
        let (before, rest): (Vec<_>, Vec<_>) =
            self.points.into_iter().partition(|point| point.at < begin);
        let after = rest.into_iter().filter(|point| point.at > to.at);
        let from = from.filter(|from| from.at < to.at);
        let points = before.into_iter().chain(from).chain([to]).chain(after);
        Self {
            points: points.collect(),
            ..self
        }
    }

    /// With a line that can go on in the next round of the move.
    fn with_long_line(self, from: SweepPoint, to: SweepPoint) -> Self {
        let round = self.ticks;
        let begin = to.at.div_euclid(round) * round;
        let within = |point: SweepPoint| SweepPoint {
            at: point.at - begin,
            ..point
        };
        if from.at >= begin {
            return self.with_line(Some(within(from)), within(to));
        }
        let value = value_at(&[from, to], begin as f64).unwrap_or(to.value);
        let before = SweepPoint {
            at: (from.at - begin + round).max(0),
            ..from
        };
        let (first, last) = (SweepPoint { at: 0, value }, SweepPoint { at: round, value });
        self.with_line(Some(before), last)
            .with_line(Some(first), within(to))
    }

    /// With this turn in place of what was there meanwhile. Everything else stays.
    fn turned(self, Turn { from, to, goes_on }: Turn) -> Self {
        if goes_on {
            return self.with_long_line(from, to);
        }
        let at = to.at.rem_euclid(self.ticks);
        let begin = (at - GRAB).max(0);
        let stayed = value_at(&self.points, begin as f64);
        let stayed = stayed.map(|value| SweepPoint { at: begin, value });
        self.with_line(stayed, SweepPoint { at, ..to })
    }

    fn thinned(self) -> Self {
        Self {
            points: thinned(&self.points),
            ..self
        }
    }
}

impl Layer {
    /// How long a move is before it begins again. It can go on while its part goes round.
    fn sweep_length(&self) -> i64 {
        i64::from(self.bars.unwrap_or(1).max(1)) * BAR
    }

    /// The move in it, where it is after so many ticks of its place, and since when it goes round, counted from
    /// now.
    pub(crate) fn sweep_at(&self, passed: f64) -> Option<(&Sweep, f32, f64)> {
        let sweep = self.sweep.as_ref()?;
        let length = self.sweep_length() as f64;
        let since = passed.max(0.0) % length;
        let value = value_at(&sweep.points, since / length * sweep.ticks as f64)?;
        Some((sweep, value, since))
    }

    fn is_sweep_of(&self, whose: &Whose, dial: SweepDial) -> bool {
        let sweep = self.sweep.as_ref();
        let is_usual = !self.muted && self.when == When::Always;
        is_usual && sweep.is_some_and(|sweep| sweep.turns_same(whose, dial))
    }

    /// A move has a layer for itself, and one without a length does not play.
    pub(crate) fn has_sound_sweep(&self) -> bool {
        let bars: RangeInclusive<u8> = 1..=MOST_BARS;
        self.sweep.as_ref().is_none_or(|sweep| {
            sweep.is_sound()
                && self.bars.is_some_and(|own| bars.contains(&own))
                && self.notes.is_empty()
                && self.take.is_none()
                && self.lines.is_empty()
        })
    }
}

impl Layer {
    /// Who plays in it, each sound once.
    pub fn whose(&self) -> Vec<Whose> {
        self.notes.iter().fold(Vec::new(), |mut sounds, note| {
            let (part, voice) = (note.part, note.voice);
            let whose = Whose::Sound { part, voice };
            if !sounds.iter().any(|it: &Whose| it.is_same(&whose)) {
                sounds.push(whose);
            }
            sounds
        })
    }

    pub fn voice(&self) -> Option<&Part> {
        match self.whose().as_slice() {
            [] => self.sound.as_ref(),
            [_] => self.notes.first().map(|note| &note.voice),
            _ => None,
        }
    }

    /// A turned knob leaves the others alone, such as the word of a robot voice.
    pub(crate) fn give(&mut self, voice: &Part, knob: Option<u8>) {
        if self.voice().is_none() {
            return;
        }
        let voices = self.notes.iter_mut().map(|note| &mut note.voice);
        for own in voices.chain(&mut self.sound) {
            let Some(knob) = knob.map(usize::from) else {
                *own = Part {
                    volume: own.volume,
                    stops: own.stops,
                    strip: own.strip,
                    ..*voice
                };
                continue;
            };
            if let (Some(own), Some(turned)) = (own.knobs.get_mut(knob), voice.knobs.get(knob)) {
                *own = *turned;
            }
        }
    }
}

impl Song {
    /// Whether the song turns any knob by itself.
    pub fn has_sweeps(&self) -> bool {
        self.all_layers().any(|layer| layer.sweep.is_some())
    }

    pub(crate) fn sweeps_effects(&self) -> bool {
        let mut sweeps = self.all_layers().filter(|layer| !layer.muted);
        sweeps.any(|layer| {
            let sweep = layer.sweep.as_ref();
            sweep.is_some_and(|sweep| matches!(sweep.whose, Whose::Song))
        })
    }

    /// How many bars the longest move of the open part can have: as many as it plays in a row.
    pub fn longest_sweep(&self) -> u8 {
        let here = self.order.iter().filter(|it| it.section == self.open());
        let times = here.map(|place| place.times).max().unwrap_or(1);
        self.bars.max(1).saturating_mul(times).min(MOST_BARS)
    }

    /// Whose knobs a layer of the open part has. Without a layer it is the beat.
    pub fn whose(&self, layer: Option<usize>) -> Vec<Whose> {
        layer.map_or_else(
            || vec![Whose::Beat],
            |at| self.layers.get(at).map_or_else(Vec::new, Layer::whose),
        )
    }

    /// Whether anything in the open part is heard with this sound.
    pub fn plays(&self, part: u8, voice: &Part) -> bool {
        let mut notes = self.layers.iter().flat_map(|layer| &layer.notes);
        let mut steps = self.steps.get(usize::from(part)).into_iter().flatten();
        steps.any(Option::is_some)
            || notes.any(|note| note.part == part && is_same_sound(&note.voice, voice))
    }

    /// Whether the open part has a move of this knob.
    pub fn sweeps(&self, whose: &Whose, dial: SweepDial) -> bool {
        self.layers.iter().any(|it| it.is_sweep_of(whose, dial))
    }

    /// With this move. It takes the place of another one of the same knob, or gets a layer on top.
    fn with_sweep(mut self, new: Layer) -> Self {
        let same = new.sweep.as_ref().and_then(|new| {
            let is_same = |layer: &Layer| layer.is_sweep_of(&new.whose, new.dial);
            self.layers.iter().rposition(is_same)
        });
        match same.and_then(|at| self.layers.get_mut(at)) {
            Some(old) => {
                old.sweep = new.sweep;
                old.bars = new.bars;
            }
            None => self.layers.push(new),
        }
        self
    }

    /// Lets the song turn this knob of a layer, or of its beat, from here to there. It gets there when the part is
    /// over, and that takes so many bars.
    pub(crate) fn swept(
        self,
        (layer, dial): (Option<usize>, SweepDial),
        (from, to): (f32, f32),
        bars: u8,
    ) -> Self {
        if !(from.is_finite() && to.is_finite()) {
            return self;
        }
        let longest = self.longest_sweep();
        let whose = match dial {
            SweepDial::Effect { .. } => vec![Whose::Song],
            _ => self.whose(layer),
        };
        let has_knob = |whose: &Whose| match dial {
            SweepDial::Knob { knob } => whose.knobs().any(|(at, _)| at == knob),
            _ => true,
        };
        let length = i64::from(longest) * BAR;
        let over = i64::from(bars.clamp(1, longest)) * BAR;
        let new = |whose| Layer {
            bars: Some(longest),
            sweep: Some(Sweep::between((whose, dial), (from, to), length, over)),
            ..Layer::default()
        };
        let all = whose.into_iter().filter(has_knob).map(new);
        all.fold(self, Self::with_sweep)
    }

    /// With a knob turned by hand while the open part went round.
    #[must_use]
    pub fn turned(self, whose: Whose, dial: SweepDial, turn: Turn) -> Self {
        let longest = self.longest_sweep();
        let same = |layer: &&Layer| layer.is_sweep_of(&whose, dial);
        let old = self.layers.iter().rev().find(same).cloned();
        let layer = old.unwrap_or_else(|| Layer {
            bars: Some(longest),
            sweep: Some(Sweep {
                whose,
                dial,
                ticks: i64::from(longest) * BAR,
                points: vec![SweepPoint { at: 0, ..turn.from }],
            }),
            ..Layer::default()
        });
        let length = layer.sweep_length();
        let sweep = layer.sweep.map(|sweep| sweep.lasting(length).turned(turn));
        self.with_sweep(Layer { sweep, ..layer })
    }

    /// With the moves of the open part no longer than so many bars. What came later in them is gone.
    #[must_use]
    pub fn with_moves_until(mut self, bars: u8) -> Self {
        let bars = bars.max(1);
        for layer in &mut self.layers {
            let length = layer.sweep_length();
            if length > i64::from(bars) * BAR {
                let sweep = layer.sweep.take().map(|sweep| sweep.lasting(length));
                layer.bars = sweep.as_ref().map_or(layer.bars, |_| Some(bars));
                layer.sweep = sweep.map(|sweep| sweep.until(i64::from(bars) * BAR));
            }
        }
        self
    }

    /// With as few points in its moves as they need. It is for when all of a turn is there.
    #[must_use]
    pub fn with_thin_sweeps(mut self) -> Self {
        for layer in &mut self.layers {
            layer.sweep = layer.sweep.take().map(Sweep::thinned);
        }
        self
    }
}

/// What a move turns, for somebody who reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SweepName {
    /// The knob of a sound has a name of its own.
    pub knob: Option<&'static str>,
    pub sound: Option<String>,
}

impl Sweep {
    pub fn name(&self, samples: &[Sample]) -> SweepName {
        let knob = match self.dial {
            SweepDial::Knob { knob } => self.whose.knobs().find(|(at, _)| *at == knob),
            _ => None,
        };
        SweepName {
            knob: knob.map(|(_, name)| name),
            sound: match &self.whose {
                Whose::Sound { voice, .. } => Some(crate::alike::named_in(samples, voice)),
                Whose::Beat => Some("Beat".into()),
                Whose::Song => None,
            },
        }
    }
}

/// How fast a hand has to go on turning so that a move does not take its knob back, in ticks.
const HELD: f64 = BEAT as f64;
const SHAPES: usize = 4;
const EFFECTS: usize = 4;
const DIALS: usize = KNOBS + SHAPES;

/// The knobs that somebody turned while the song played: where to, and when.
#[derive(Debug)]
pub(crate) struct Grabs {
    sounds: [[Option<(f32, f64)>; DIALS]; PARTS],
    effects: [Option<(f32, f64)>; EFFECTS],
}

impl Grabs {
    pub const NONE: Self = Self {
        sounds: [[None; DIALS]; PARTS],
        effects: [None; EFFECTS],
    };

    fn place(&mut self, part: u8, dial: SweepDial) -> Option<&mut Option<(f32, f64)>> {
        match dial {
            SweepDial::Effect { dial } => self.effects.get_mut(dial as usize),
            _ => self.sounds.get_mut(usize::from(part))?.get_mut(place(dial)),
        }
    }

    pub fn grab(&mut self, part: u8, dial: SweepDial, value: f32, now: f64) {
        if let Some(place) = self.place(part, dial).filter(|_| value.is_finite()) {
            *place = Some((value.clamp(0.0, 1.0), now));
        }
    }

    fn of(&self, part: u8, dial: SweepDial) -> Option<(f32, f64)> {
        match dial {
            SweepDial::Effect { dial } => *self.effects.get(dial as usize)?,
            _ => *self.sounds.get(usize::from(part))?.get(place(dial))?,
        }
    }

    /// Where the hand has the knob, unless the move began again since. A hand that still turns keeps it.
    pub fn held(&self, part: u8, dial: SweepDial, now: f64, since: f64) -> Option<f32> {
        let (value, at) = self.of(part, dial)?;
        (at >= now - since || now - at < HELD).then_some(value)
    }
}

/// Where a knob of a sound is among all of them.
fn place(dial: SweepDial) -> usize {
    match dial {
        SweepDial::Knob { knob } => usize::from(knob),
        SweepDial::Shape { dial } => KNOBS + dial as usize,
        SweepDial::Effect { .. } => DIALS,
    }
}

/// Where the song has the knobs of one note now. The others are where they were recorded.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Swept([Option<f32>; DIALS]);

impl Swept {
    pub fn with(mut self, dial: SweepDial, value: f32) -> Self {
        if let Some(place) = self.0.get_mut(place(dial)) {
            *place = Some(value);
        }
        self
    }

    pub fn is_on(&self) -> bool {
        self.0.iter().any(Option::is_some)
    }

    /// Where the moves have the knobs of the sound itself.
    pub fn knobs(&self) -> [Option<f32>; KNOBS] {
        std::array::from_fn(|knob| self.0.get(knob).copied().flatten())
    }

    pub fn shaped(&self, part: Part) -> Part {
        const ALL: [ShapeDial; SHAPES] = [
            ShapeDial::Attack,
            ShapeDial::Release,
            ShapeDial::Cutoff,
            ShapeDial::Resonance,
        ];
        let values = self.0.iter().skip(KNOBS);
        let shape = ALL
            .into_iter()
            .zip(values)
            .filter_map(|(dial, value)| Some((dial, (*value)?)))
            .fold(part.shape, |shape, (dial, value)| shape.with(dial, value));
        Part { shape, ..part }
    }
}

/// Everything that turns now, for the voices to ask.
#[derive(Clone, Copy)]
pub(crate) struct Turning<'a, Layers> {
    /// The layers that are heard now, the newest last.
    pub layers: Layers,
    /// Ticks since the place began.
    pub passed: f64,
    pub now: f64,
    pub grabs: &'a Grabs,
    /// How everything sounds that is played by hand.
    pub parts: &'a [Part; PARTS],
}

impl<'a, Layers: Iterator<Item = &'a Layer> + Clone> Turning<'a, Layers> {
    /// Where these moves have their knobs. In the beat, a hand has the knobs of `part`.
    fn values(
        &self,
        part: u8,
        is_for: impl Fn(&Sweep) -> bool,
    ) -> impl Iterator<Item = (SweepDial, f32)> {
        let layers = self.layers.clone();
        let sweeps = layers.filter_map(|layer| layer.sweep_at(self.passed));
        sweeps
            .filter(move |(sweep, ..)| is_for(sweep))
            .map(move |(sweep, value, since)| {
                let held = self.hand_on(sweep, since, part);
                (sweep.dial, held.unwrap_or(value))
            })
    }

    fn hand_on(&self, sweep: &Sweep, since: f64, pad: u8) -> Option<f32> {
        let part = match &sweep.whose {
            Whose::Sound { part, voice } => {
                let hand = self.parts.get(usize::from(*part))?;
                is_same_sound(hand, voice).then_some(*part)?
            }
            Whose::Beat => pad,
            Whose::Song => 0,
        };
        self.grabs.held(part, sweep.dial, self.now, since)
    }

    pub fn of(&self, it: Sounding) -> Swept {
        self.values(it.part, |sweep| sweep.is_for(it))
            .fold(Swept::default(), |swept, (dial, value)| {
                swept.with(dial, value)
            })
    }

    /// Where the effects are, if the song turns any of them.
    pub fn effects(&self) -> impl Iterator<Item = (EffectDial, f32)> {
        self.values(0, |sweep| matches!(sweep.whose, Whose::Song))
            .filter_map(|(dial, value)| match dial {
                SweepDial::Effect { dial } => Some((dial, value)),
                _ => None,
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::first_parts;

    const CUTOFF: SweepDial = SweepDial::Shape {
        dial: ShapeDial::Cutoff,
    };

    fn point(at: i64, value: f32) -> SweepPoint {
        SweepPoint { at, value }
    }

    fn sweep(ticks: i64, points: &[(i64, f32)]) -> Sweep {
        Sweep {
            whose: Whose::Beat,
            dial: CUTOFF,
            ticks,
            points: points
                .iter()
                .map(|(at, value)| point(*at, *value))
                .collect(),
        }
    }

    fn points(sweep: &Sweep) -> Vec<(i64, f32)> {
        sweep.points.iter().map(|it| (it.at, it.value)).collect()
    }

    fn turn(from: (i64, f32), to: (i64, f32), goes_on: bool) -> Turn {
        Turn {
            from: point(from.0, from.1),
            to: point(to.0, to.1),
            goes_on,
        }
    }

    #[test]
    fn it_stands_still_around_its_points_and_goes_straight_between_them() {
        let all = [point(100, 0.2), point(300, 0.6)];
        let at = |tick| value_at(&all, tick).unwrap();
        assert!((at(200.0) - 0.4).abs() < 1e-6);
        assert_eq!(
            [at(0.0), at(100.0), at(300.0), at(900.0)],
            [0.2, 0.2, 0.6, 0.6]
        );
        assert_eq!(value_at(&[], 5.0), None);
    }

    #[test]
    fn a_new_turn_only_replaces_what_was_there_meanwhile() {
        let old = sweep(BAR, &[(0, 0.0), (BAR, 1.0)]);
        let new = old.turned(turn((960, 0.9), (960, 0.9), false)).turned(turn(
            (960, 0.9),
            (1_920, 0.5),
            true,
        ));
        let begin = 960 - GRAB;
        let stayed = begin as f32 / BAR as f32;
        let wanted = [
            (0, 0.0),
            (begin, stayed),
            (960, 0.9),
            (1_920, 0.5),
            (BAR, 1.0),
        ];
        assert_eq!(points(&new), wanted);
        assert!(new.is_sound());
    }

    #[test]
    fn a_turn_that_goes_over_the_end_goes_on_at_the_start() {
        let new = sweep(BAR, &[(0, 0.2)]).turned(turn((BAR - 100, 0.2), (BAR + 100, 0.4), true));
        let all = points(&new);
        assert_eq!(all.len(), 4, "{all:?}");
        assert_eq!(
            [all[0].0, all[1].0, all[2].0, all[3].0],
            [0, 100, BAR - 100, BAR]
        );
        assert!((all[0].1 - 0.3).abs() < 1e-6 && (all[3].1 - 0.3).abs() < 1e-6);
        assert!(new.is_sound());
    }

    #[test]
    fn a_grab_at_the_very_start_leaves_one_point_there() {
        let new = sweep(BAR, &[(0, 0.2)]).turned(turn((0, 0.7), (0, 0.7), false));
        assert_eq!(points(&new), [(0, 0.7)]);
    }

    #[test]
    fn it_goes_slower_in_a_longer_layer_and_loses_nothing_in_a_short_one() {
        let old = sweep(BAR, &[(0, 0.0), (960, 0.5), (BAR, 1.0)]);
        let long = old.clone().lasting(BAR * 4);
        assert_eq!(points(&long), [(0, 0.0), (BAR, 0.5), (BAR * 4, 1.0)]);
        assert_eq!(long.lasting(BAR), old);
    }

    #[test]
    fn a_thinned_turn_stays_close_to_what_was_turned() {
        let curve = |at: i64| (at as f32 / 9_000.0).sin().abs();
        let turned: Vec<_> = (0..1_000).map(|n| point(n * 10, curve(n * 10))).collect();
        let thin = thinned(&turned);
        assert!(thin.len() < 60, "{}", thin.len());
        for it in &turned {
            let value = value_at(&thin, it.at as f64).unwrap();
            assert!((value - it.value).abs() < ERROR * 2.0, "{it:?} {value}");
        }
    }

    #[test]
    fn a_broken_move_is_refused() {
        let good = sweep(BAR, &[(0, 0.0), (BAR, 1.0)]);
        assert!(good.is_sound());
        let whose = Whose::Sound {
            part: 1,
            voice: first_parts()[1],
        };
        let broken = [
            sweep(BAR, &[]),
            sweep(0, &[(0, 0.0)]),
            sweep(BAR, &[(0, 1.1)]),
            sweep(BAR, &[(0, f32::NAN)]),
            sweep(BAR, &[(BAR + 1, 0.5)]),
            sweep(BAR, &[(9, 0.5), (9, 0.6)]),
            sweep(i64::from(MOST_BARS) * BAR + 1, &[(0, 0.5)]),
            Sweep {
                dial: SweepDial::Knob { knob: 0 },
                ..good.clone()
            },
            Sweep {
                whose: Whose::Song,
                ..good.clone()
            },
            Sweep {
                whose,
                dial: SweepDial::Knob { knob: 4 },
                ..good.clone()
            },
        ];
        for (at, sweep) in broken.iter().enumerate() {
            assert!(!sweep.is_sound(), "number {at}");
        }
        let layer = |bars| Layer {
            bars,
            sweep: Some(good.clone()),
            ..Layer::default()
        };
        assert!(layer(Some(1)).has_sound_sweep());
        assert!(!layer(None).has_sound_sweep() && !layer(Some(0)).has_sound_sweep());
    }

    #[test]
    fn a_hand_keeps_its_knob_until_the_move_begins_again_and_while_it_turns() {
        let mut grabs = Grabs::NONE;
        grabs.grab(3, CUTOFF, 0.7, 5_000.0);
        let held = |now, since| grabs.held(3, CUTOFF, now, since);
        assert_eq!(held(7_000.0, 3_000.0), Some(0.7));
        assert_eq!(held(7_000.0, 1_000.0), None, "it began again");
        assert_eq!(held(5_500.0, 100.0), Some(0.7), "it was turned just now");
        assert_eq!(grabs.held(4, CUTOFF, 5_500.0, 900.0), None);
        let other = SweepDial::Knob { knob: 2 };
        assert_eq!(grabs.held(3, other, 5_500.0, 900.0), None);
    }

    #[test]
    fn the_longest_move_goes_as_long_as_its_part_plays_in_a_row() {
        use crate::sections::Arrange;
        use crate::song::Change;
        let song = Song {
            bars: 8,
            ..Song::default()
        };
        assert_eq!(song.longest_sweep(), 8);
        let twice = Arrange::Times { place: 0, times: 2 };
        assert_eq!(
            song.changed(Change::Arrange { how: twice }).longest_sweep(),
            16
        );
    }
}
