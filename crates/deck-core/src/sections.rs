//! The parts of a song, such as its verse and its chorus, and the order they are played in. On the
//! screen they are called parts. In the code a `Part` is already what a pad plays.

use crate::easy::NOTES;
use crate::ending::{Closing, Ending};
use crate::extra::{self, Moment, Special, extra_of};
use crate::hits::{Hit, are_sound};
use crate::line::{Line, Point};
use crate::mix::{Level, Output, Route, is_as_made, is_first, is_volume};
use crate::section_name::SectionName;
use crate::song::{BAR, BEAT, Due, Layer, MAX_BARS, Note, STEP, STEPS, Song};
use crate::span::Track;
use crate::synth::{BLOCK, PARTS, Part};
use crate::take::{Cut, Take, Window};
use crate::when::When;
use serde::{Deserialize, Serialize};

/// Not counted are those that are only different in one place.
const MOST_SECTIONS: usize = 16;
const MOST_PLACES: usize = 64;
const MOST_TIMES: u8 = 16;

/// A part of the song that is not open now.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Section {
    #[serde(default)]
    pub name: Option<SectionName>,
    /// The part that this one is, except for what is different in its only place.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub of: Option<usize>,
    pub bars: u8,
    pub steps: Vec<[Option<u8>; STEPS]>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub between: Vec<Hit>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub special: Vec<Special>,
    pub layers: Vec<Layer>,
    #[serde(default, skip_serializing_if = "is_first")]
    pub beat: Level,
}

impl Section {
    fn empty(bars: u8) -> Self {
        Self {
            name: None,
            of: None,
            bars,
            steps: vec![[None; STEPS]; PARTS],
            between: Vec::new(),
            special: Vec::new(),
            layers: Vec::new(),
            beat: Level::default(),
        }
    }
}

/// One place in the order of the song.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
pub struct Place {
    /// Stays with it when the order changes, so that it is known again while it plays.
    pub id: u32,
    pub section: usize,
    /// How often it is played here.
    pub times: u8,
    /// How it ends, if not simply with the next one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ending: Option<Ending>,
}

/// What a song without an order plays: its only part, once.
const ONLY: Place = Place {
    id: 0,
    section: 0,
    times: 1,
    ending: None,
};

/// Changes the parts of a song, or their order.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Arrange {
    /// Goes on in another part. It changes nothing that is heard in the whole song.
    Open {
        section: usize,
    },
    /// Goes on in a copy of the open part, which is played last.
    Copy,
    /// Goes on in an empty part as long as the open one, which is played right after this place.
    Add {
        place: usize,
    },
    /// Names the open part.
    Name {
        name: Option<SectionName>,
    },
    /// Plays a part once more, last.
    Again {
        section: usize,
    },
    Move {
        from: usize,
        to: usize,
    },
    Times {
        place: usize,
        times: u8,
    },
    /// Says how a place ends.
    Ending {
        place: usize,
        ending: Option<Ending>,
    },
    /// Goes on in a part that is only for this place, so that a change of it is heard nowhere else.
    Here {
        place: usize,
    },
    /// Goes on in the usual one of a part that is different in one place.
    Everywhere,
    /// Plays the open part as in its other places again.
    AsElsewhere,
    /// Takes a place out of the order. A part that is played nowhere any more goes away.
    Remove {
        place: usize,
    },
}

/// What goes round: the beat and the layers of one part of the song.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Round<'a> {
    bars: u8,
    pub(crate) steps: &'a [[Option<u8>; STEPS]],
    pub(crate) between: &'a [Hit],
    special: &'a [Special],
    layers: &'a [Layer],
    beat: Level,
    /// The only thing that is heard, if not everything is.
    only: Option<Track>,
    /// How often it goes round before its last bar is over.
    times: u8,
    /// The number of the place that plays it.
    place: u32,
}

pub(crate) const STEP_VELOCITY: f32 = 0.8;
pub(crate) const STEP_LENGTH: i64 = STEP * 9 / 10;

impl<'a> Round<'a> {
    /// Ticks.
    pub fn length(self) -> i64 {
        i64::from(self.bars.max(1)) * BAR
    }

    /// With only one layer or one beat, also when that layer is turned off.
    pub fn only(self, only: Option<Track>) -> Self {
        Self { only, ..self }
    }

    pub fn bars(self, bars: u8) -> Self {
        Self { bars, ..self }
    }

    /// In a place that plays it so often.
    pub fn in_place(self, Place { times, id, .. }: Place) -> Self {
        Self {
            times,
            place: id,
            ..self
        }
    }

    /// All of its place, in ticks.
    pub fn whole(self) -> i64 {
        self.length() * i64::from(self.times.max(1))
    }

    /// In which bars it is heard. By itself it always is.
    fn when(self, when: When) -> When {
        self.only.map_or(when, |_| When::Always)
    }

    fn is_time_for(self, when: When, passed: i64) -> bool {
        let whole = self.whole();
        self.when(when).window(whole).contains(&(passed % whole))
    }

    fn heard(self) -> impl DoubleEndedIterator<Item = (usize, &'a Layer)> {
        let all = self.layers.iter().enumerate();
        all.filter(move |(at, layer)| match self.only {
            None => !layer.muted,
            Some(Track::Layer { layer }) => layer == *at,
            Some(Track::Beat { .. }) => false,
        })
    }

    /// The layers whose moves are heard now, also with a layer that is heard by itself.
    pub fn sweeping(self, passed: f64) -> impl Iterator<Item = &'a Layer> + Clone {
        let whole = self.whole();
        let now = passed.max(0.0) as i64 % whole;
        let layers = self.layers.iter();
        layers.filter(move |layer| {
            !layer.muted && layer.sweep.is_some() && layer.when.window(whole).contains(&now)
        })
    }

    fn has_beat_of(self, part: u8) -> bool {
        self.only
            .map_or(!self.beat.muted, |only| only == Track::Beat { part })
    }

    pub fn has_first_levels(self) -> bool {
        is_first(&self.beat)
            && self
                .layers
                .iter()
                .all(|layer| is_as_made(&layer.volume) && is_first(&layer.when))
    }

    pub fn is_empty(self) -> bool {
        self.layers.iter().all(Layer::is_silent) && !self.has_beat()
    }

    /// Whether any part plays something in the beat.
    pub fn has_beat(self) -> bool {
        self.has_hits_between() || self.steps.iter().flatten().any(Option::is_some)
    }

    pub fn has_special(self) -> bool {
        !self.special.is_empty()
    }

    pub fn has_hits_between(self) -> bool {
        !self.between.is_empty()
    }

    /// Where the hand is on the theremin, and where that sound goes. The last layer with a line at this
    /// moment counts.
    pub fn hand_at(self, passed: f64) -> Option<(Point, Route)> {
        let now = passed as i64;
        let is_heard = |layer: &Layer| self.is_time_for(layer.when, now);
        let mut heard = self.heard().rev().filter(|(_, layer)| is_heard(layer));
        heard.find_map(|(_, layer)| {
            let tick = passed % self.length() as f64 % layer.round(self.length()) as f64;
            let hand = layer.lines.iter().rev().find_map(|line| line.at(tick))?;
            Some((hand, layer.route()))
        })
    }

    /// Where the beat goes, and how loud it is.
    pub fn beat_route(self, output: Output) -> Route {
        Route {
            volume: self.beat.volume,
            ..output.into()
        }
    }

    /// Which layer of this version of the song this one of an older version is. When it was split, it is the one
    /// with this note.
    pub fn layer_since(
        self,
        old: Self,
        layer: usize,
        is_it: impl Fn(&Note) -> bool,
    ) -> Option<usize> {
        let was = old.layers.get(layer)?;
        let has_same = |at: &usize| self.layers.get(*at).is_some_and(|it| it.notes == was.notes);
        if self.layers.len() == old.layers.len() {
            let now = self.layers.get(layer)?;
            return (was.notes.len() == now.notes.len()).then_some(layer);
        }
        let moved = (layer + self.layers.len()).checked_sub(old.layers.len());
        let is_new = |now: &Layer| old.layers.iter().all(|it| it.notes != now.notes);
        let has_note = |now: &Layer| is_new(now) && now.notes.iter().any(&is_it);
        let whole = [Some(layer), moved].into_iter().flatten().find(has_same);
        whole.or_else(|| self.layers.iter().position(has_note))
    }

    pub fn route(self, layer: usize) -> Option<Route> {
        self.layers.get(layer).map(Layer::route)
    }

    /// The first of the layers that were one with this before it was split, or itself. A synth that plays one
    /// note at a time does so in all of them.
    pub fn line(self, layer: usize) -> usize {
        let of = self.layers.get(layer);
        let is_together = |it: &Layer| of.is_some_and(|of| it.is_together_with(of));
        self.layers.iter().position(is_together).unwrap_or(layer)
    }

    /// The notes of a layer that begin so many ticks after it began to go round. The first of those that were one
    /// layer has those of all of them, and the others none.
    fn played(
        self,
        first: usize,
        passed: i64,
    ) -> impl Iterator<Item = (usize, &'a Layer, &'a Note)> {
        let part = self.length();
        let tick = passed % part;
        let of = self.layers.get(first);
        let is_one = move |(at, layer): &(usize, &Layer)| {
            let is_member = *at == first || of.is_some_and(|of| layer.is_together_with(of));
            is_member && self.is_time_for(layer.when, passed)
        };
        let all = move || self.heard().filter(is_one);
        let is_first = all().next().is_some_and(|(at, _)| at == first);
        // Only once for all of them, because it looks at every turn that they have.
        let last = if is_first {
            let turns = all().map(|(_, layer)| layer.last_turn(layer.moment(tick, part)));
            turns.max()
        } else {
            None
        };
        let turns = last.into_iter().flat_map(|last| 0..=last);
        turns.flat_map(move |turn| {
            all().flat_map(move |(at, layer)| {
                let notes = layer.notes_at(layer.moment(tick, part), turn);
                notes.map(move |note| (at, layer, note))
            })
        })
    }

    /// The notes that begin so many ticks after it began to go round. The beat goes to `output`.
    pub fn due(self, passed: i64, output: Output) -> impl Iterator<Item = Due> {
        let (whole, tick) = (self.whole(), passed % self.length());
        let step = (tick % STEP == 0).then_some((tick / STEP) as usize % STEPS);
        let is_time = self.is_time_for(self.beat.when, passed);
        let moment = Moment {
            place: self.place,
            passed,
        };
        let is_played = move |part| {
            let extra = extra_of(self.special, part, tick % BAR);
            is_time && self.has_beat_of(part) && extra.plays(moment, part, None)
        };
        let hit = move |part, note, length| Due {
            part,
            note,
            velocity: STEP_VELOCITY,
            own: None,
            length,
            route: self.beat_route(output),
            layer: None,
            line: None,
        };
        let steps = (0_u8..).zip(self.steps).filter_map(move |(part, steps)| {
            let note = (*steps.get(step?)?)?;
            is_played(part).then(|| hit(part, note, STEP_LENGTH))
        });
        let now = self.between.iter().filter(move |it| it.at == tick % BAR);
        let between = now
            .filter(move |it| is_played(it.part))
            .map(move |it| hit(it.part, it.note, it.length()));
        let part = self.length();
        let heard = self.heard();
        let played = heard.flat_map(move |(first, _)| self.played(first, passed));
        // After the turns of the notes, so that one that is left out changes nothing for the others.
        let played = played
            .filter(move |(_, _, note)| note.extra.plays(moment, note.part, Some(&note.voice)));
        let played = played.map(move |(at, layer, note)| Due {
            part: note.part,
            note: note.note,
            velocity: note.velocity,
            own: Some(note.voice),
            length: self.when(layer.when).heard_length(
                layer.heard_length(note.length, part),
                passed % whole,
                whole,
            ),
            route: layer.route(),
            layer: Some(at),
            line: Some(self.line(at)),
        });
        steps.chain(between).chain(played)
    }

    /// What the microphone recorded, from this moment on. `each` gets it layer by layer, with its place among the
    /// recordings of this part.
    pub fn each_take(
        self,
        (now, ticks_per_frame): (f64, f64),
        mut each: impl FnMut(usize, Route, [f32; BLOCK]),
    ) {
        let length = self.length() as f64;
        for (at, layer) in self.heard() {
            let Some(take) = &layer.take else {
                continue;
            };
            let round = layer.round(self.length()) as f64;
            let is_cut = layer.bars.is_some() || take.ticks as f64 > length;
            let cut = is_cut.then_some(Cut {
                round,
                part: length,
                ticks_per_frame,
            });
            let window = Window::of(self.when(layer.when), self.whole(), ticks_per_frame);
            let sound = std::array::from_fn(|frame| {
                let passed = now + frame as f64 * ticks_per_frame;
                if passed < 0.0 {
                    return 0.0;
                }
                let tick = passed % length;
                let open = cut.map_or(1.0, |cut| cut.level(tick)) * window.level(passed);
                take.at(tick % round) * open
            });
            let before = self.layers.iter().take(at);
            let place = before.filter(|it| it.take.is_some()).count();
            each(place, layer.route(), sound);
        }
    }

    fn is_sound(self) -> bool {
        let mut steps = self.steps.iter().flatten().flatten();
        let mut layers = self.layers.iter();
        (1..=MAX_BARS).contains(&self.bars)
            && is_volume(self.beat.volume)
            && self.steps.len() == PARTS
            && steps.all(|note| *note < NOTES)
            && are_sound(self.between)
            && extra::are_sound(self.special)
            && layers.all(|layer| {
                is_volume(layer.volume)
                    && layer.strip.is_sound()
                    && (layer.sweep.is_some()
                        || layer.bars.is_none_or(|bars| (1..=MAX_BARS).contains(&bars)))
                    && layer.has_sound_sweep()
                    && layer.notes.iter().all(Note::is_sound)
                    && layer.sound.iter().all(Part::is_sound)
                    && (layer.sound.is_none() || layer.is_empty())
                    && layer.take.iter().all(Take::is_sound)
                    && layer.lines.iter().all(Line::is_sound)
            })
    }
}

impl Section {
    pub(crate) fn round(&self) -> Round<'_> {
        Round {
            bars: self.bars,
            steps: &self.steps,
            between: &self.between,
            special: &self.special,
            layers: &self.layers,
            beat: self.beat,
            only: None,
            times: 1,
            place: 0,
        }
    }
}

/// The order with this part once more, last.
fn with_section(mut order: Vec<Place>, section: usize) -> Vec<Place> {
    let is_free = |id: &u32| order.iter().all(|place| place.id != *id);
    let id = (0..=MOST_PLACES as u32).find(is_free).unwrap_or_default();
    order.push(Place {
        id,
        section,
        times: 1,
        ending: None,
    });
    order
}

impl Song {
    /// Which of its parts is open.
    pub fn open(&self) -> usize {
        self.before.len()
    }

    pub(crate) fn open_round(&self) -> Round<'_> {
        Round {
            bars: self.bars,
            steps: &self.steps,
            between: &self.between,
            special: &self.special,
            layers: &self.layers,
            beat: self.beat,
            only: None,
            times: 1,
            place: 0,
        }
    }

    pub(crate) fn round(&self, section: usize) -> Option<Round<'_>> {
        match section.checked_sub(self.open()) {
            None => self.before.get(section).map(Section::round),
            Some(0) => Some(self.open_round()),
            Some(after) => self.after.get(after - 1).map(Section::round),
        }
    }

    pub(crate) fn section(&self, section: usize) -> Option<&Section> {
        match section.checked_sub(self.open()) {
            None => self.before.get(section),
            Some(after) => self.after.get(after.checked_sub(1)?),
        }
    }

    /// Which part this one is, if it is only different in one place.
    pub fn of(&self, section: usize) -> Option<usize> {
        if section == self.open() {
            return self.of;
        }
        self.section(section).and_then(|section| section.of)
    }

    pub(crate) fn rounds(&self) -> impl Iterator<Item = Round<'_>> {
        let before = self.before.iter().map(Section::round);
        let after = self.after.iter().map(Section::round);
        before.chain([self.open_round()]).chain(after)
    }

    /// The name and the number of bars of every part.
    pub fn sections(&self) -> impl Iterator<Item = (Option<SectionName>, u8)> {
        let shown = |section: &Section| (section.name, section.bars);
        let before = self.before.iter().map(shown);
        let after = self.after.iter().map(shown);
        before.chain([(self.name, self.bars)]).chain(after)
    }

    /// The layers of all parts.
    pub fn all_layers(&self) -> impl Iterator<Item = &Layer> {
        self.rounds().flat_map(|round| round.layers)
    }

    /// What the microphone recorded, in all parts.
    pub fn takes(&self) -> impl Iterator<Item = &Take> {
        self.all_layers().filter_map(|layer| layer.take.as_ref())
    }

    /// The song with every layer of all parts changed.
    #[must_use]
    pub fn with_all_layers(self, change: impl Fn(Layer) -> Layer) -> Self {
        self.with_all_sections(|section| Section {
            layers: section.layers.into_iter().map(&change).collect(),
            ..section
        })
    }

    pub(crate) fn with_all_sections(self, change: impl Fn(Section) -> Section) -> Self {
        let open = self.open();
        let (rest, sections) = self.taken_apart();
        rest.put_together(sections.into_iter().map(change).collect(), open)
    }

    /// Its parts, each where it is played for the first time.
    pub(crate) fn sections_as_played(&self) -> Vec<Section> {
        let mut seen = Vec::new();
        for place in self.order_now() {
            if !seen.contains(&place.section) {
                seen.push(place.section);
            }
        }
        let (_, sections) = self.clone().taken_apart();
        seen.into_iter()
            .filter_map(|at| sections.get(at).cloned())
            .collect()
    }

    /// Whether it is more than one loop that goes round.
    pub fn is_arranged(&self) -> bool {
        !self.order.is_empty()
    }

    /// What is played at this place of the whole song. A song without an order is its only part, once.
    pub(crate) fn place(&self, at: usize) -> Option<Place> {
        let is_only = at == 0 && self.order.is_empty();
        self.order
            .get(at)
            .copied()
            .or_else(|| is_only.then_some(ONLY))
    }

    /// Where this place of an older order is now. When it is gone, where the next one is that is not.
    pub(crate) fn place_from(&self, old: &Self, at: usize) -> (usize, bool) {
        let known = |place: Place| self.order.iter().position(|now| now.id == place.id);
        let mut found = (at..).map_while(|at| Some((at, known(old.place(at)?))));
        let first = found.find_map(|(from, now)| Some((now?, from == at)));
        // Behind the last one, unless there is only one loop left.
        first.unwrap_or((self.order.len(), false))
    }

    /// How many minutes the whole song takes. One loop is played a number of times.
    pub fn minutes(&self, times: u16) -> f64 {
        let ticks = if self.is_arranged() {
            self.whole_length()
        } else {
            self.length() * i64::from(times)
        };
        ticks as f64 / BEAT as f64 / f64::from(self.tempo)
    }

    /// Whether as many parts are there, and the same one is open.
    pub fn has_parts_of(&self, other: &Self) -> bool {
        let parts = |song: &Self| (song.open(), song.after.len());
        parts(self) == parts(other)
    }

    /// Whether both have the same parts in the same order. What is in the parts can be different.
    pub fn is_arranged_as(&self, other: &Self) -> bool {
        self.has_parts_of(other) && self.name == other.name && self.order == other.order
    }

    /// What `Order::RunFrom` needs to begin where another device is, that has played for so many ticks. Without a
    /// place it is the open part. Gives nothing when the whole song is over by then.
    ///
    /// The last number is the tick at which that place or round began.
    pub fn begin_at(&self, heard: f64, is_whole: bool) -> Option<(i64, Option<usize>, i64)> {
        let heard = heard.max(0.0);
        let (place, began) = if is_whole {
            let place = self.place_at(heard)?;
            (Some(place), self.began(place))
        } else {
            (None, heard as i64 / self.length() * self.length())
        };
        let from = self.swing.written(heard - began as f64).round() as i64;
        Some((from, place, began))
    }

    /// The place of the whole song that plays after so many ticks.
    fn place_at(&self, heard: f64) -> Option<usize> {
        let mut places = (0..).take_while(|at| self.place(*at).is_some());
        places.find(|at| heard < self.began(at + 1) as f64)
    }

    /// Where `Order::RunFrom` begins with this, in ticks as they are heard since the whole song or the loop began.
    pub fn begins_at(&self, from: i64, place: Option<usize>) -> f64 {
        place.map_or(0, |place| self.began(place)) as f64 + self.swing.heard(from as f64)
    }

    /// The tick at which a place of the whole song begins.
    pub(crate) fn began(&self, place: usize) -> i64 {
        let before = (0..place).map_while(|at| self.place(at));
        before.map(|place| self.span(place)).sum()
    }

    /// How long a place takes, in ticks.
    pub(crate) fn span(&self, place: Place) -> i64 {
        self.round(place.section).map_or(0, Round::length) * i64::from(place.times)
    }

    /// Where the ending of this place is, so many ticks after the place began.
    pub(crate) fn closing(&self, place: usize, passed: f64) -> Option<Closing> {
        let place = self.place(place)?;
        place.ending?.at(passed, self.span(place))
    }

    /// The whole song in ticks.
    pub(crate) fn whole_length(&self) -> i64 {
        (0..)
            .map_while(|at| self.place(at))
            .map(|place| self.span(place))
            .sum()
    }

    pub(crate) fn has_sound_sections(&self) -> bool {
        let sections = self.before.len() + 1 + self.after.len();
        self.parts_played() <= MOST_SECTIONS
            && sections <= MOST_PLACES
            && self.has_sound_family()
            && self.order.len() <= MOST_PLACES
            && (sections == 1 || self.is_arranged())
            && self
                .order
                .iter()
                .filter_map(|it| it.ending)
                .all(Ending::is_sound)
            && self
                .order
                .iter()
                .all(|place| place.section < sections && (1..=MOST_TIMES).contains(&place.times))
            && (1..).zip(&self.order).all(|(next, place)| {
                let mut others = self.order.iter().skip(next);
                others.all(|other| other.id != place.id)
            })
            && self.rounds().all(Round::is_sound)
    }

    /// How many parts it has, without those that are only different in one place.
    fn parts_played(&self) -> usize {
        let sections = self.before.len() + 1 + self.after.len();
        (0..sections).filter(|at| self.of(*at).is_none()).count()
    }

    /// The part that is open.
    pub(crate) fn open_section(&self) -> Section {
        Section {
            name: self.name,
            of: self.of,
            bars: self.bars,
            steps: self.steps.clone(),
            between: self.between.clone(),
            special: self.special.clone(),
            layers: self.layers.clone(),
            beat: self.beat,
        }
    }

    /// All parts in a row, and the song without them.
    pub(crate) fn taken_apart(mut self) -> (Self, Vec<Section>) {
        let open = Section {
            name: self.name,
            of: self.of,
            bars: self.bars,
            steps: std::mem::take(&mut self.steps),
            between: std::mem::take(&mut self.between),
            special: std::mem::take(&mut self.special),
            layers: std::mem::take(&mut self.layers),
            beat: self.beat,
        };
        let mut sections = std::mem::take(&mut self.before);
        sections.push(open);
        sections.append(&mut self.after);
        (self, sections)
    }

    /// The song with these parts, of which one is open.
    pub(crate) fn put_together(self, mut before: Vec<Section>, open: usize) -> Self {
        let last = before.len().saturating_sub(1);
        let mut after = before.split_off(open.min(last)).into_iter();
        let Some(now) = after.next() else {
            return self;
        };
        Self {
            name: now.name,
            of: now.of,
            bars: now.bars,
            steps: now.steps,
            between: now.between,
            special: now.special,
            layers: now.layers,
            beat: now.beat,
            before,
            after: after.collect(),
            ..self
        }
    }

    /// Goes on in this part, which comes behind all others in the list.
    fn going_on_in(self, section: Section) -> Self {
        let (rest, mut all) = self.taken_apart();
        let last = all.len();
        all.push(section);
        rest.put_together(all, last)
    }

    pub(crate) fn opened_at(self, section: usize) -> Self {
        let (rest, sections) = self.taken_apart();
        rest.put_together(sections, section)
    }

    fn order_now(&self) -> Vec<Place> {
        (0..).map_while(|at| self.place(at)).collect()
    }

    /// A song that is only one part, once, has no order.
    pub(crate) fn in_order(self, order: Vec<Place>) -> Self {
        let is_one = self.before.is_empty()
            && self.after.is_empty()
            && matches!(
                order.as_slice(),
                [Place {
                    times: 1,
                    ending: None,
                    ..
                }]
            );
        Self {
            // Nobody sees the name of the only part, and an older version does not know it.
            name: if is_one { None } else { self.name },
            order: if is_one { Vec::new() } else { order },
            ..self
        }
    }

    /// The song after its parts or their order were changed. What can't be done changes nothing.
    #[must_use]
    pub(crate) fn arranged(self, change: Arrange) -> Self {
        let sections = self.before.len() + 1 + self.after.len();
        let mut order = self.order_now();
        match change {
            Arrange::Open { section } if section < sections => self.opened_at(section),
            Arrange::Name { name } => self.named(name),
            Arrange::Copy if self.parts_played() < MOST_SECTIONS && order.len() < MOST_PLACES => {
                let copy = Section {
                    name: None,
                    of: None,
                    ..self.open_section().without_numbers()
                };
                self.going_on_in(copy)
                    .in_order(with_section(order, sections))
            }
            Arrange::Add { place }
                if place < order.len()
                    && self.parts_played() < MOST_SECTIONS
                    && order.len() < MOST_PLACES =>
            {
                let empty = Section::empty(self.bars);
                let mut order = with_section(order, sections);
                if let Some(later) = order.get_mut(place + 1..) {
                    later.rotate_right(1);
                }
                self.going_on_in(empty).in_order(order)
            }
            Arrange::Again { section } if section < sections && order.len() < MOST_PLACES => {
                self.again(with_section(order, section), section)
            }
            Arrange::Here { place } if self.can_differ(&order, place) => {
                self.different_at(order, place)
            }
            Arrange::Everywhere => self.everywhere(order),
            Arrange::AsElsewhere => self.like_elsewhere(order),
            Arrange::Move { from, to } if from < order.len() && to < order.len() => {
                let place = order.remove(from);
                order.insert(to, place);
                self.in_order(order)
            }
            Arrange::Times { place, times } => {
                if let Some(place) = order.get_mut(place) {
                    place.times = times.clamp(1, MOST_TIMES);
                }
                self.in_order(order)
            }
            Arrange::Ending { place, ending } => {
                if let Some(place) = order.get_mut(place) {
                    place.ending = ending.map(Ending::kept);
                }
                self.in_order(order)
            }
            Arrange::Remove { place } if place < order.len() && order.len() > 1 => {
                let gone = order.remove(place).section;
                if order.iter().any(|place| place.section == gone) {
                    return self.in_order(order);
                }
                let open = self.open();
                self.without_section(order, gone, open)
            }
            _ => self,
        }
    }
}
