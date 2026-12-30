use deck_core::{
    Ahead, Arrange, BAR, Change, Clip, EffectDial, Effects, Event, Extra, LONGEST, Layer, Line,
    MOST_FRAMES_IN_A_SONG, Mix, Note, Output, PARTS, Part, Point, Pull, Rig, STEP, Sample, Sent,
    Song, Span, Strip, SweepDial, SweepPoint, Take, Track, Turn, Whose, changed, chooses_word,
    first_parts, with_once,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

const MOST_UNDOS: usize = 200;
/// A first note is often a little early.
const EARLY: i64 = STEP / 2;
/// After this long without news, in ticks, a hand on the theremin stood still and did not glide.
const STILL: i64 = 48;
/// A knob that was only touched, or turned by less, makes no move.
const TOUCHED: f32 = 0.02;
/// How far a knob can go at once in a slow turn. More than that is a jump.
const SLOWLY: f32 = 0.05;

type Key = (u8, u8);
type Parts = [Part; PARTS];

/// What undo goes back to.
#[derive(Clone, Debug)]
struct Before {
    song: Arc<Song>,
    /// Only when the sounds were changed too, by picking a sample, a kit or pieces. A knob does not count.
    parts: Option<Box<Parts>>,
    /// Whether somebody had said how long the loop is.
    is_picked: bool,
}

impl Before {
    fn of(song: &Arc<Song>, is_picked: bool) -> Self {
        Self {
            song: Arc::clone(song),
            parts: None,
            is_picked,
        }
    }
}

/// A knob that somebody turns while it records.
#[derive(Clone, Copy, Debug)]
struct Turning {
    whose: Whose,
    dial: SweepDial,
    /// Where it was before the first turn.
    before: f32,
    /// Where the turn began, and where it was written last.
    first: Option<SweepPoint>,
    last: Option<SweepPoint>,
}

impl Turning {
    fn is_of(&self, whose: &Whose, dial: SweepDial) -> bool {
        self.dial == dial && self.whose.is_same(whose)
    }

    /// The same while it is turned. What was only touched a while ago has nothing to do with this turn.
    fn at(self, now: SweepPoint, value: f32) -> Self {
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
    fn goes_on(&self, now: SweepPoint) -> Option<(SweepPoint, bool)> {
        let from = self.last.or(self.first)?;
        let passed = now.at - from.at;
        let is_slow = passed <= BAR && (now.value - from.value).abs() <= SLOWLY;
        Some((from, passed >= 0 && (passed <= STILL || is_slow)))
    }
}

/// Which knob an event turns, whose it is, and from where to where.
fn turn_in(event: Event, parts: &Parts, effects: Effects) -> Option<(Whose, SweepDial, f32, f32)> {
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

/// Something that was played, however many notes it has. Each has a number of its own.
#[derive(Clone, Debug)]
struct Step {
    song: Arc<Song>,
    by: Option<u64>,
}

/// A note that is still played.
#[derive(Clone, Copy, Debug)]
struct Held {
    note: Note,
    /// Where it will be written, when it is pulled into time.
    pulled: Option<i64>,
    /// Whether an equal note on the same step takes it in.
    is_once: bool,
}

/// How it was before the first recording, which says how long the loop is.
#[derive(Clone, Debug)]
struct First {
    bars: u8,
    before: Vec<Before>,
}

#[derive(Clone, Debug, Default)]
struct Recording {
    first_loop: Option<First>,
    /// The last moment that something was heard of.
    reached: i64,
    /// Made by the first note, so that recording nothing adds nothing.
    layer: Option<usize>,
    /// Whether anything was recorded since it began, or since the layers moved.
    has_begun: bool,
    /// The knobs that were turned, and where the effects are by what was heard so far.
    turning: Vec<Turning>,
    effects: Effects,
    /// Something else was changed since the last note, so the next one can be undone by itself.
    interrupted: bool,
    /// The notes that are held, by part and note.
    held: BTreeMap<Key, Held>,
    /// Which hold every key or pad is in. All that it plays by itself meanwhile belongs to that.
    holds: BTreeMap<Key, u64>,
    count: u64,
    /// What was played first, which has no step of its own.
    first: Option<u64>,
    /// Where the hand on the theremin was, since it came.
    hand: Vec<Point>,
    /// The song before each thing that was played, but not before the first. Undo goes back through them.
    steps: Vec<Step>,
    /// Whether what is played now is only heard.
    is_paused: bool,
}

/// The song, and what is being recorded into it. Every step gives the next one back.
#[derive(Clone, Debug)]
pub struct Recorder {
    parts: [Part; PARTS],
    /// The knobs that turned by themselves since a hand chose, by part, where that hand left them.
    chosen: [Option<Event>; PARTS],
    song: Arc<Song>,
    before: Vec<Before>,
    recording: Option<Recording>,
    /// The last turn of a knob for a note, or for many, and the song after it.
    turned: Option<(Change, Arc<Song>)>,
    /// What was copied last. It is no part of the song, so another song can get it too.
    clip: Arc<Clip>,
    /// The samples it needs, for a song that does not have them.
    clip_samples: Vec<Sample>,
    /// How notes are pulled into time while they are recorded. It is no part of the song either.
    pull: Option<Pull>,
    /// What was written just now, at a moment that the song still comes to.
    ahead: Vec<Ahead>,
    /// Somebody said how long the loop is, so no recording does.
    is_picked: bool,
}

impl Default for Recorder {
    fn default() -> Self {
        Self {
            parts: first_parts(),
            chosen: [None; PARTS],
            song: Arc::default(),
            before: Vec::new(),
            recording: None,
            turned: None,
            clip: Arc::default(),
            clip_samples: Vec::new(),
            pull: None,
            ahead: Vec::new(),
            is_picked: false,
        }
    }
}

fn remembered<T>(before: Vec<T>, last: T) -> Vec<T> {
    let too_many = (before.len() + 1).saturating_sub(MOST_UNDOS);
    before.into_iter().skip(too_many).chain([last]).collect()
}

/// As many of the last changes as there is memory for their samples. Most of them have the same ones.
fn as_far_as_they_fit(before: Vec<Before>) -> Vec<Before> {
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

/// The hand at the next moment. Where it was not heard of for a while, it stayed where it was.
fn followed(hand: Vec<Point>, next: Point) -> Vec<Point> {
    let Some(last) = hand.last().copied() else {
        return vec![next];
    };
    let stayed = Point {
        at: next.at - STILL,
        ..last
    };
    hand.into_iter()
        .filter(|point| point.at < next.at)
        .chain((stayed.at > last.at).then_some(stayed))
        .chain([next])
        .collect()
}

/// The song with this layer changed, or with a new one after the last, which goes to `output`.
fn with_layer(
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

impl Recording {
    /// Whoever takes a turn back begins another one with the next.
    fn without_turns(self) -> Self {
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

    fn interrupted(self) -> Self {
        Self {
            interrupted: true,
            steps: Vec::new(),
            first: None,
            ..self
        }
    }

    /// From which step on the songs before it have what this played already. Nothing when it is new.
    fn since(&self, by: Option<u64>) -> Option<usize> {
        by?;
        let is_mine = |step: &Step| step.by == by;
        let own = self.steps.iter().position(is_mine).map(|at| at + 1);
        own.or_else(|| (self.first == by).then_some(0))
    }

    /// The number of what this key or pad plays now.
    fn hold(&self, key: Key, is_again: bool) -> u64 {
        let going = self.holds.get(&key).filter(|_| is_again);
        going.copied().unwrap_or(self.count + 1)
    }
}

impl Recorder {
    pub fn parts(&self) -> &[Part; PARTS] {
        &self.parts
    }

    pub fn song(&self) -> &Arc<Song> {
        &self.song
    }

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

    /// The sounds as a hand chose them, without what turned by itself since.
    fn chosen_parts(&self) -> Parts {
        self.chosen.into_iter().flatten().fold(self.parts, changed)
    }

    /// The song to write down. In the first recording it is as long as what was played until now.
    pub fn to_save(&self) -> Song {
        self.to_save_at(None)
    }

    /// The same when it is known where the song is.
    pub fn to_save_at(&self, now: Option<i64>) -> Song {
        if self.is_first_loop() {
            return self.clone().reaching(now).measured().as_it_plays();
        }
        self.as_it_plays()
    }

    /// The song with the sounds as they are now.
    pub fn as_it_plays(&self) -> Song {
        Song {
            parts: self.chosen_parts().to_vec(),
            ..Song::clone(&self.song)
        }
        .with_needed_samples()
    }

    /// The same with sounds from somewhere else, whose effects come along.
    pub fn with_parts_and_rigs(self, new: &[(u8, Part)], samples: &[Sample], rigs: &[Rig]) -> Self {
        let first = (Song::clone(&self.song), Vec::with_capacity(new.len()));
        let (song, parts) = new.iter().fold(first, |(song, mut parts), (part, to)| {
            let (song, through) = song.with_rig_of(rigs, to.strip.through);
            let strip = Strip {
                through,
                ..to.strip
            };
            parts.push((*part, Part { strip, ..*to }));
            (song, parts)
        });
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
        .with_parts(&parts, samples);
        // Undo takes the effects away again too.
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
        };
        Self {
            before: as_far_as_they_fit(remembered(next.before, before)),
            recording: next.recording.map(Recording::interrupted),
            parts,
            chosen,
            ..next
        }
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

    /// What it goes on with. Where the open part is played differently, what is not different goes with it.
    fn next(&self, song: Song) -> Arc<Song> {
        Arc::new(song.followed_from(&self.song))
    }

    /// Sends the keys or a pad through an effect. All of one turn is one change.
    fn sent(self, change: Change) -> Self {
        let goes_on = self.goes_on(change);
        let song = self.to_save().changed(change);
        let is_same = song.parts == self.parts;
        let new: Vec<_> = (0_u8..).zip(song.parts).collect();
        let mut next = self.with_parts(&new, &[]);
        if goes_on && !is_same {
            next.before.pop();
        }
        Self {
            turned: Some((change, Arc::clone(&next.song))),
            ..next
        }
    }

    /// Whether the loop goes on for as long as the first recording does.
    pub fn is_first_loop(&self) -> bool {
        let recording = self.recording.as_ref();
        recording.is_some_and(|recording| recording.first_loop.is_some())
    }

    /// Whether the next recording says how long the loop is.
    fn is_open_ended(&self) -> bool {
        !self.is_picked && self.song.is_empty() && !self.song.is_arranged()
    }

    /// Ends that, with every song since then as `closed` gives it. One without anything in it is as long as before.
    fn with_end(mut self, closed: impl Fn(&Song) -> Song) -> Self {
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

    /// Now the first recording is over, so the loop is as long as that.
    fn measured(self) -> Self {
        let Some(reached) = self.recording.as_ref().map(|recording| recording.reached) else {
            return self;
        };
        let bars = self.song.bars_until(reached);
        self.with_end(|song| song.clone().closed(bars).with_moves_until(bars))
    }

    /// Without anything in it, for another song. A length that nobody picked does not stay.
    pub fn cleared(&self) -> Song {
        let song = self.to_save().changed(Change::Clear);
        if self.is_picked {
            return song;
        }
        Song {
            bars: Song::default().bars,
            ..song
        }
    }

    /// Goes on with another song that has nothing in it. A length that somebody picked is still picked.
    pub fn begun(self) -> Self {
        let (song, is_picked) = (self.cleared(), self.is_picked);
        Self {
            is_picked,
            ..self.opened(song)
        }
    }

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

    fn changed(self, change: Change) -> Self {
        if let Change::Through {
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
        let mut next = before.changed(change);
        if let Change::Rig { .. } = change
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
        let goes_on = self.goes_on(change);
        Self {
            turned: change
                .is_turn(&self.song)
                .then(|| (change, Arc::clone(&song))),
            before: if goes_on {
                self.before
            } else {
                remembered(self.before, Before::of(&self.song, self.is_picked))
            },
            song,
            parts: self.parts,
            chosen: self.chosen,
            recording: self.recording.map(Recording::interrupted),
            clip: self.clip,
            clip_samples: self.clip_samples,
            pull: self.pull,
            ahead: self.ahead,
            is_picked: self.is_picked,
        }
        .without_lost_layer()
    }

    /// Whether it goes on in the usual part and changes nothing.
    fn only_opens(&self, change: Change, song: &Song) -> bool {
        let how = Arrange::Everywhere;
        change == Change::Arrange { how } && song.order == self.song.order
    }

    /// Whether a knob is only turned further. Whatever else is done makes another song, and then a new turn
    /// begins.
    fn goes_on(&self, change: Change) -> bool {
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

    /// Goes on with other notes, but not while it records. All of one turn of a knob is one change.
    fn with_notes(self, next: Song, change: Change) -> Self {
        if self.recording.is_some() {
            return self;
        }
        if self.has_notes_of(&next) {
            return self;
        }
        let goes_on = self.goes_on(change);
        let song = self.next(next);
        Self {
            turned: change
                .is_turn(&self.song)
                .then(|| (change, Arc::clone(&song))),
            before: if goes_on {
                self.before
            } else {
                remembered(self.before, Before::of(&self.song, self.is_picked))
            },
            song,
            ..self
        }
    }

    /// Remembers these notes, to put them somewhere else.
    pub fn copied(self, span: Span) -> Self {
        let clip = self.as_it_plays().copied(span);
        Self {
            clip_samples: self.song.samples_for(&clip),
            clip: Arc::new(clip),
            ..self
        }
    }

    pub fn clip(&self) -> &Clip {
        &self.clip
    }

    /// Puts what was copied into a layer or a beat, from this moment on, but not while it records.
    pub fn pasted(self, track: Track, at: i64) -> Self {
        let next = self
            .as_it_plays()
            .pasted(&self.clip, track, at)
            .with_samples(&self.clip_samples)
            .with_needed_samples();
        let frames: usize = next.samples.iter().map(|it| it.wave.frames()).sum();
        if self.recording.is_some() || frames > MOST_FRAMES_IN_A_SONG || self.has_notes_of(&next) {
            return self;
        }
        Self {
            song: self.next(next),
            before: remembered(self.before, Before::of(&self.song, self.is_picked)),
            turned: None,
            ..self
        }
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
        Self {
            song: self.next(next),
            before: remembered(self.before, Before::of(&self.song, self.is_picked)),
            parts: self.parts,
            chosen: self.chosen,
            recording: self.recording.map(|recording| Recording {
                layer: None,
                has_begun: false,
                steps: Vec::new(),
                first: None,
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

    /// Adds what the microphone heard, as a layer of its own.
    pub fn with_take(self, take: Take) -> Self {
        let layer = Layer {
            take: Some(take),
            ..Layer::default()
        };
        let layers = self.song.layers.iter().cloned().chain([layer]).collect();
        Self {
            song: self.next(Song {
                layers,
                ..Song::clone(&self.song)
            }),
            before: remembered(self.before, Before::of(&self.song, self.is_picked)),
            recording: self.recording.map(Recording::interrupted),
            ..self
        }
    }

    /// With a kept loop as one more layer, but not while it records.
    pub fn with_kept(self, kept: Song) -> Self {
        let next = Song::clone(&self.song).with_kept(kept);
        let Some(next) = next.filter(|_| self.recording.is_none()) else {
            return self;
        };
        Self {
            song: self.next(next),
            before: remembered(self.before, Before::of(&self.song, self.is_picked)),
            turned: None,
            ..self
        }
    }

    pub fn is_recording(&self) -> bool {
        self.recording.is_some()
    }

    /// This song with the tempo, the effects, the sliders and the way the keys are played of now. It has the samples
    /// of the sounds of now too. One whose file was found in the meantime is not missing again.
    fn as_now(&self, song: &Song) -> Arc<Song> {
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

    /// Goes back one change. While it records, that is the last thing that was played.
    pub fn undone(mut self) -> Self {
        let played = self.recording.as_mut().and_then(|now| now.steps.pop());
        self.recording = self.recording.map(Recording::without_turns);
        if let Some(last) = played {
            self = self.without_lost_moves(&last.song);
            return Self {
                song: self.as_now(&last.song),
                ..self
            }
            .without_lost_layer();
        }
        let Some(last) = self.song_before().cloned() else {
            return self;
        };
        self.before.pop();
        if let Some(parts) = last.parts {
            self.parts = *parts;
            self.chosen = [None; PARTS];
        }
        self.is_picked = last.is_picked;
        self = self.without_lost_moves(&last.song);
        Self {
            song: self.as_now(&last.song),
            recording: self.recording.map(Recording::interrupted),
            ..self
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

    pub fn opened(self, song: Song) -> Self {
        Self {
            // One with something in it can have the length of its first recording.
            is_picked: song.is_empty() && song.bars != Song::default().bars,
            parts: song.parts.as_slice().try_into().unwrap_or(self.parts),
            chosen: [None; PARTS],
            song: Arc::new(song),
            before: Vec::new(),
            recording: None,
            turned: None,
            clip: self.clip,
            clip_samples: self.clip_samples,
            pull: self.pull,
            ahead: self.ahead,
        }
    }

    /// Goes back to how all of it was. What was copied since can still be put somewhere.
    pub fn back_to(self, before: Self) -> Self {
        Self {
            clip: self.clip,
            clip_samples: self.clip_samples,
            pull: self.pull,
            ..before
        }
    }

    /// Which part this place in the order plays.
    pub fn section_at(&self, place: usize) -> Option<usize> {
        self.song.order.get(place).map(|place| place.section)
    }

    /// From now on every note that a hand plays into a recording is pulled into time like this, or none is.
    pub fn pulling(self, pull: Option<Pull>) -> Self {
        Self { pull, ..self }
    }

    /// What was written by the last step, at a moment that the song still comes to.
    pub fn ahead(&self) -> &[Ahead] {
        &self.ahead
    }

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

    /// Ends the recording, with the notes that are still held.
    pub fn finished(self, now: Option<i64>) -> Self {
        Self {
            recording: None,
            ..self.let_go(now).measured().with_moves()
        }
    }

    /// With the moves as they are kept. An effect that has one goes back to where it was before, because the other
    /// parts of the song have it from there.
    fn with_moves(self) -> Self {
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

    /// What is played after this is only heard, until it goes on. What is held now ends here.
    pub fn paused(self) -> Self {
        self.with_pause(true)
    }

    /// Records again, into the same layer.
    pub fn resumed(self) -> Self {
        self.with_pause(false)
    }

    fn with_pause(self, is_paused: bool) -> Self {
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

    fn reaching(self, now: Option<i64>) -> Self {
        Self {
            recording: self.recording.map(|recording| Recording {
                reached: now.unwrap_or(recording.reached),
                ..recording
            }),
            ..self
        }
    }

    /// Follows what is played by hand. A note is written where the swing brings it back to that moment. A hand
    /// on the theremin is no note, and stays where it was.
    /// `at` is where the song was, if it was playing.
    pub fn heard(self, at: Option<i64>, event: Event) -> Self {
        self.followed(at, event, false)
    }

    /// The same for what a key or pad plays by itself while it is held. All of it is one step for undo.
    pub fn heard_again(self, at: Option<i64>, event: Event) -> Self {
        self.followed(at, event, true)
    }

    /// Follows a knob that turned by itself for one note. The song keeps it where a hand left it.
    pub fn turned_from(self, chosen: Event, at: Option<i64>, event: Event) -> Self {
        let mut next = self.heard(at, event);
        let part = chooses_word(chosen).map(usize::from);
        if let Some(place) = part.and_then(|part| next.chosen.get_mut(part)) {
            *place = Some(chosen);
        }
        next
    }

    fn followed(mut self, at: Option<i64>, event: Event, is_again: bool) -> Self {
        let part = chooses_word(event).map(usize::from);
        if let Some(chosen) = part.and_then(|part| self.chosen.get_mut(part)) {
            *chosen = None;
        }
        let effects = self.recording.as_ref().map(|now| now.effects);
        let turn = effects.and_then(|effects| turn_in(event, &self.parts, effects));
        let next = Self {
            parts: changed(self.parts, event),
            ahead: Vec::new(),
            ..self.reaching(at)
        }
        .with_effect(event);
        if next.recording.as_ref().is_some_and(|now| now.is_paused) {
            return next;
        }
        match (at, event) {
            (
                Some(at),
                Event::NoteOn {
                    part,
                    note,
                    velocity,
                },
            ) if at >= -EARLY => {
                let (key, at) = ((part, note), at.max(0));
                let next = next.released(key, at);
                // Nobody heard it, so it is not in the song either.
                if next.song.mixer.is_off(part) {
                    return next;
                }
                let next = next.holding(key, is_again);
                next.pressed(key, (velocity, at), is_again)
            }
            (Some(at), Event::NoteOff { part, note }) => next.released((part, note), at),
            (Some(at), Event::Theremin { pitch, volume }) if at >= -EARLY && volume > 0.0 => next
                .moved(Point {
                    at: at.max(0),
                    pitch,
                    volume,
                }),
            (_, Event::Theremin { .. } | Event::AllOff) => next.taken_away(at),
            (Some(at), _) if at >= 0 => match turn {
                Some((whose, dial, from, value)) => {
                    next.turned_by((whose, dial, from), SweepPoint { at, value })
                }
                None => next,
            },
            _ => next,
        }
    }

    fn with_effect(mut self, event: Event) -> Self {
        if let (Some(recording), Event::Effect { dial, value }) = (&mut self.recording, event) {
            recording.effects = with_dial(recording.effects, dial, value);
        }
        self
    }

    /// With an effect where it was before, when going back to this song takes away its move that is recorded now.
    fn without_lost_moves(mut self, before: &Song) -> Self {
        let Some(recording) = &mut self.recording else {
            return self;
        };
        let has = |song: &Song, knob: &Turning| song.sweeps(&knob.whose, knob.dial);
        let is_lost = |knob: &&Turning| has(&self.song, knob) && !has(before, knob);
        let gone: Vec<_> = recording.turning.iter().filter(is_lost).copied().collect();
        let back = |effects| gone.iter().fold(effects, put_back);
        recording.effects = back(recording.effects);
        let effects = back(self.song.effects);
        self.song = Arc::new(Song {
            effects,
            ..Song::clone(&self.song)
        });
        self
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
    fn turned_by(self, (whose, dial, from): (Whose, SweepDial, f32), now: SweepPoint) -> Self {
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

    fn with_turning(mut self, knob: Turning) -> Self {
        if let Some(recording) = &mut self.recording {
            let turning = &mut recording.turning;
            turning.retain(|it| !it.is_of(&knob.whose, knob.dial));
            recording.turning.push(knob);
        }
        self
    }

    /// Follows a hand on the theremin.
    fn moved(self, to: Point) -> Self {
        let has_begun_again = self
            .recording
            .as_ref()
            .and_then(|recording| recording.hand.last())
            .is_some_and(|last| to.at < last.at);
        let next = if has_begun_again {
            self.taken_away(None)
        } else {
            self
        };
        Self {
            recording: next.recording.map(|recording| Recording {
                hand: followed(recording.hand, to),
                ..recording
            }),
            ..next
        }
    }

    /// Writes what a hand did on the theremin into the song, now that it is gone.
    fn taken_away(mut self, at: Option<i64>) -> Self {
        let hand = self
            .recording
            .as_mut()
            .map_or_else(Vec::new, |recording| std::mem::take(&mut recording.hand));
        let Some(last) = hand.last().copied() else {
            return self;
        };
        let end = at.filter(|at| *at > last.at);
        let hand = match end {
            Some(at) => followed(hand, Point { at, ..last }),
            None => hand,
        };
        let lines = Line::played(&hand, self.song.length());
        if lines.is_empty() {
            return self;
        }
        let output = self.song.mix.theremin;
        self.written(output, None, |layer| {
            lines.iter().cloned().fold(layer, Layer::with_line)
        })
    }

    /// Changes the layer that is recorded into. The first time, it is made, and goes where the sound that was
    /// played goes.
    fn written(self, output: Output, by: Option<u64>, change: impl Fn(Layer) -> Layer) -> Self {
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
    fn recorded(self, by: Option<u64>, is_step: bool, change: impl Fn(&Song) -> Song) -> Self {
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

    /// Says which hold this key or pad is in from now on.
    fn holding(self, key: Key, is_again: bool) -> Self {
        let recording = self.recording.map(|recording| {
            let hold = recording.hold(key, is_again);
            Recording {
                holds: recording.holds.into_iter().chain([(key, hold)]).collect(),
                count: recording.count.max(hold),
                ..recording
            }
        });
        Self { recording, ..self }
    }

    fn pressed(self, key: Key, (velocity, at): (f32, i64), is_again: bool) -> Self {
        let (part, note) = key;
        let Some(voice) = self.parts.get(usize::from(part)).copied() else {
            return self;
        };
        let begun = Note {
            at: self.song.swing.written_tick(at),
            length: 0,
            part,
            note,
            velocity: velocity.clamp(0.0, 1.0),
            voice,
            extra: Extra::default(),
        };
        // What plays by itself is in time already, maybe on finer steps than these.
        let pull = self.pull.filter(|_| !is_again);
        let held = Held {
            note: begun,
            pulled: pull.map(|pull| pull.moved(begun.at)),
            is_once: self.pull.is_some(),
        };
        Self {
            recording: self.recording.map(|recording| Recording {
                held: recording.held.into_iter().chain([(key, held)]).collect(),
                ..recording
            }),
            ..self
        }
    }

    /// Writes a held note into the song, now that its length is known.
    fn released(mut self, key: Key, end: i64) -> Self {
        let Some(recording) = self.recording.as_mut() else {
            return self;
        };
        let by = recording.holds.get(&key).copied();
        let Some(held) = recording.held.remove(&key) else {
            return self;
        };
        let Held {
            note,
            pulled,
            is_once,
        } = held;
        let length = self.song.length();
        let end = self.song.swing.written_tick(end);
        let at = pulled.unwrap_or(note.at);
        let played = Note {
            at: at % length,
            length: (end - note.at).clamp(1, length),
            ..note
        };
        if at > end {
            let (part, note) = key;
            self.ahead.push(Ahead { part, note, at });
        }
        let output = self.song.mix.played(note.part);
        self.written(output, by, |layer| {
            let (layer, voice) = layer.placed_for(played.voice, output.speakers);
            let played = Note { voice, ..played };
            Layer {
                notes: if is_once {
                    with_once(layer.notes, played)
                } else {
                    layer.notes.into_iter().chain([played]).collect()
                },
                ..layer
            }
        })
    }

    /// Makes the next note begin another layer when the one that was recorded into is gone.
    fn without_lost_layer(self) -> Self {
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

#[cfg(test)]
mod tests {
    use super::*;
    use deck_core::{
        Alone, BAR, BEAT, Deck, EffectDial, Ending, EndingKind, Grid, HowFar, MixDial, MixerDial,
        NoteChange, Order, RigChange, ShapeDial, SoundGroup, Source, SpanChange, Speakers, Strip,
        StripDial, Through, When, render_sides,
    };
    use proptest::prelude::*;

    fn on(note: u8) -> Event {
        Event::NoteOn {
            part: 0,
            note,
            velocity: 1.0,
        }
    }

    fn off(note: u8) -> Event {
        Event::NoteOff { part: 0, note }
    }

    fn played(recorder: Recorder, events: &[(i64, Event)]) -> Recorder {
        events.iter().fold(recorder, |recorder, (at, event)| {
            recorder.heard(Some(*at), *event)
        })
    }

    fn recording(events: &[(i64, Event)]) -> Recorder {
        played(Recorder::default().started(), events)
    }

    /// Somebody picked the length, so it goes round while the first recording runs.
    fn in_two_bars() -> Recorder {
        Recorder::default().edited(Change::Bars { bars: 2 })
    }

    fn times(recorder: &Recorder) -> Vec<Vec<(i64, i64)>> {
        let layer = |layer: &Layer| {
            layer
                .notes
                .iter()
                .map(|note| (note.at, note.length))
                .collect()
        };
        recorder.song().layers.iter().map(layer).collect()
    }

    #[test]
    fn notes_go_round_the_loop_into_one_layer() {
        let recorder = recording(&[
            (-50, on(60)),
            (400, off(60)),
            (2 * BAR + 100, on(62)),
            (2 * BAR + 150, off(62)),
            (2 * BAR + 200, on(64)),
        ])
        .finished(Some(2 * BAR + 500));
        assert_eq!(times(&recorder), [[(0, 400), (100, 50), (200, 300)]]);
    }

    #[test]
    fn nothing_is_added_without_recording_or_during_the_count_in() {
        let before = played(Recorder::default(), &[(10, on(60)), (20, off(60))]);
        let recorder =
            played(before.started(), &[(-900, on(60)), (-700, off(60))]).finished(Some(500));
        assert!(recorder.song().is_empty());
        assert!(!recorder.can_undo());
    }

    #[test]
    fn a_note_held_when_the_song_stops_is_not_added() {
        let recorder = recording(&[(100, on(60))]).finished(None);
        assert!(recorder.song().is_empty());
    }

    #[test]
    fn a_key_pressed_twice_without_letting_go_makes_two_notes() {
        let recorder = recording(&[(0, on(60)), (100, on(60)), (250, off(60))]);
        assert_eq!(times(&recorder), [[(0, 100), (100, 150)]]);
    }

    /// A key for a moment, at each of these.
    fn taps(at: &[i64]) -> Vec<(i64, Event)> {
        at.iter()
            .flat_map(|at| [(*at, on(60)), (at + 100, off(60))])
            .collect()
    }

    #[test]
    fn the_first_recording_says_how_long_the_loop_is() {
        let begun = recording(&taps(&[0, BAR, 2 * BAR]));
        assert!(begun.is_first_loop());
        assert_eq!(begun.song().bars, LONGEST);
        let ended = begun.finished(Some(3 * BAR + 200));
        assert!(!ended.is_first_loop());
        assert_eq!(ended.song().bars, 3);
        assert_eq!(times(&ended), [[(0, 100), (BAR, 100), (2 * BAR, 100)]]);
        // The next one goes round in it.
        let next = played(ended.started(), &taps(&[4 * BAR])).finished(Some(9 * BAR));
        assert_eq!(next.song().bars, 3);
        assert_eq!(times(&next)[1], [(BAR, 100)]);
    }

    #[test]
    fn undo_takes_the_first_recording_away_and_the_next_one_can_be_another_length() {
        let ended = recording(&taps(&[0, 4 * BAR])).finished(Some(5 * BAR));
        assert_eq!(ended.song().bars, 5);
        let undone = ended.undone();
        assert!(undone.song().is_empty() && !undone.can_undo());
        assert_eq!(undone.song().bars, 2);
        let again = played(undone.started(), &taps(&[0])).finished(Some(BAR));
        assert_eq!(again.song().bars, 1);
    }

    #[test]
    fn undo_during_the_first_recording_and_after_it_never_leaves_the_longest_loop() {
        let events = taps(&[0, BAR]);
        let begun = recording(&events).edited(Change::Swing { amount: 0.5 });
        let begun = played(begun, &taps(&[2 * BAR]));
        let one_less = begun.clone().undone();
        assert_eq!(one_less.finished(Some(3 * BAR)).song().bars, 3);
        let mut now = begun.finished(Some(3 * BAR));
        while now.can_undo() {
            assert_eq!(now.song().bars, 3);
            now = now.undone();
        }
        assert_eq!(now.song().bars, 2);
    }

    #[test]
    fn what_was_done_before_the_first_recording_can_still_be_undone_after_it() {
        let step = |note| Change::Step {
            part: 3,
            step: 0,
            note,
        };
        let empty = Recorder::default()
            .edited(step(Some(40)))
            .edited(step(None));
        let ended = played(empty.started(), &taps(&[0])).finished(Some(3 * BAR));
        assert_eq!(ended.song().bars, 3);
        let before = ended.undone().undone();
        assert_eq!(before.song().steps[3][0], Some(40));
        assert_eq!(before.song().bars, 2);
    }

    #[test]
    fn a_first_recording_without_anything_changes_nothing() {
        for now in [None, Some(5 * BAR)] {
            let ended = Recorder::default().started().finished(now);
            assert_eq!(ended.song().bars, 2);
            assert!(!ended.can_undo());
        }
    }

    #[test]
    fn a_first_recording_that_ends_with_the_song_is_as_long_as_it_played() {
        let stopped = recording(&taps(&[0])).let_go(Some(4 * BAR - 50));
        assert_eq!(stopped.finished(None).song().bars, 4);
        let begun = recording(&taps(&[0, BAR + 50]));
        assert_eq!(begun.finished(None).song().bars, 1);
        assert_eq!(
            recording(&taps(&[0])).finished(Some(20 * BAR)).song().bars,
            8
        );
    }

    #[test]
    fn a_length_that_somebody_picked_stays() {
        let bars = |bars| Change::Bars { bars };
        // Also when it was that already, and also while the first recording goes on.
        for (before, during) in [
            (Some(2), None),
            (Some(5), None),
            (None, Some(3)),
            (None, Some(8)),
        ] {
            let begun = Recorder::default();
            let begun = match before {
                Some(picked) => begun.edited(bars(picked)),
                None => begun,
            };
            let begun = played(begun.started(), &taps(&[0]));
            assert_eq!(begun.is_first_loop(), before.is_none());
            let begun = match during {
                Some(picked) => begun.edited(bars(picked)),
                None => begun,
            };
            let ended = begun.finished(Some(BAR));
            assert_eq!(Some(ended.song().bars), before.or(during));
            assert_eq!(Some(ended.cleared().bars), before.or(during));
            assert!(!ended.begun().started().is_first_loop());
        }
        let taken_back = Recorder::default().edited(bars(5)).undone().started();
        assert!(taken_back.is_first_loop());
        let still = Recorder::default().edited(bars(4)).edited(bars(5));
        assert!(!still.undone().started().is_first_loop());
        // The length that a new song has anyway can be picked too.
        let step = Change::Step {
            part: 3,
            step: 0,
            note: Some(40),
        };
        for lengths in [&[2][..], &[4, 2]] {
            let begun = Recorder::default();
            let picked = lengths.iter().fold(begun, |it, to| it.edited(bars(*to)));
            assert!(!picked.edited(step).undone().started().is_first_loop());
        }
        let back = Recorder::default().edited(bars(4)).edited(bars(2));
        assert!(back.undone().undone().started().is_first_loop());
    }

    #[test]
    fn a_song_with_something_in_it_keeps_its_length() {
        let beat = Recorder::default().edited(Change::Step {
            part: 3,
            step: 0,
            note: Some(40),
        });
        assert!(!beat.started().is_first_loop());
        let saved = Song {
            bars: 4,
            ..Song::default()
        };
        assert!(!Recorder::default().opened(saved).started().is_first_loop());
        let copy = Change::Arrange { how: Arrange::Copy };
        assert!(!Recorder::default().edited(copy).started().is_first_loop());
    }

    #[test]
    fn a_new_song_after_a_first_recording_can_have_another_length() {
        let ended = recording(&taps(&[0])).finished(Some(5 * BAR));
        let song = ended.cleared();
        assert!(song.is_empty());
        assert_eq!(song.bars, 2);
        assert!(ended.opened(song).started().is_first_loop());
    }

    #[test]
    fn a_new_song_after_a_saved_one_can_have_another_length_too() {
        let saved = recording(&taps(&[0])).finished(Some(3 * BAR)).to_save();
        assert_eq!(saved.bars, 3);
        let again = Recorder::default().opened(saved);
        let song = again.cleared();
        assert_eq!(song.bars, 2);
        assert!(again.opened(song).started().is_first_loop());
        // A length that waits for its first note was picked.
        let picked = Recorder::default().edited(Change::Bars { bars: 5 });
        let again = Recorder::default().opened(picked.to_save());
        assert_eq!(again.cleared().bars, 5);
    }

    #[test]
    fn a_song_that_is_saved_during_the_first_recording_is_as_long_as_it_is_by_then() {
        let begun = recording(&taps(&[0, BAR + BAR / 2]));
        assert_eq!(begun.to_save().bars, 2);
        for (now, bars) in [(None, 2), (Some(4 * BAR), 4), (Some(30 * BAR), 8)] {
            let saved = begun.to_save_at(now);
            assert_eq!(saved.bars, bars);
            assert_eq!(saved.layers[0].notes.len(), 2);
        }
        // The recording itself goes on as before.
        assert!(begun.is_first_loop());
        assert_eq!(begun.song().bars, LONGEST);
        let moved = begun.edited(Change::Note {
            how: NoteChange::Remove { layer: 0, index: 1 },
        });
        assert_eq!(moved.song().bars, LONGEST);
        // Without anything in it there is no length yet.
        let empty = Recorder::default().started();
        assert_eq!(empty.to_save_at(Some(5 * BAR)).bars, 2);
    }

    #[test]
    fn a_note_for_a_part_that_does_not_exist_is_ignored() {
        let nowhere = Event::NoteOn {
            part: 200,
            note: 60,
            velocity: 1.0,
        };
        let recorder = recording(&[(0, nowhere)]).finished(Some(100));
        assert!(recorder.song().is_empty());
    }

    #[test]
    fn a_layer_keeps_its_sound_and_undo_takes_all_of_it_away() {
        let sound = |sound| Event::Sound { part: 0, sound };
        let recorder = recording(&[
            (0, sound(5)),
            (100, on(60)),
            (150, off(60)),
            (300, on(60)),
            (350, off(60)),
        ])
        .finished(Some(500))
        .heard(None, sound(9));
        let notes = &recorder.song().layers[0].notes;
        assert!(notes.iter().all(|note| note.voice.sound == 5));
        assert_eq!(recorder.to_save().parts[0].sound, 9);
        assert!(recorder.undone().song().is_empty());
    }

    /// A hit of its own or one that comes by itself, a sixteenth later each, with a little silence after it.
    fn roll(recorder: Recorder, note: u8, from: i64, count: i64) -> Recorder {
        (0..count).fold(recorder, |recorder, at| {
            let begin = from + at * STEP;
            let recorder = if at == 0 {
                recorder.heard(Some(begin), on(note))
            } else {
                recorder.heard_again(Some(begin), on(note))
            };
            recorder.heard_again(Some(begin + 192), off(note))
        })
    }

    #[test]
    fn a_hold_is_written_as_single_notes_and_is_one_undo() {
        let one = roll(Recorder::default().started(), 60, 0, 4);
        let two = roll(one, 62, BAR, 3).heard(Some(BAR + 700), off(62));
        let written = [0, 240, 480, 720, BAR, BAR + 240, BAR + 480].map(|at| (at, 192));
        assert_eq!(times(&two), [written]);
        let undone = two.clone().undone();
        assert_eq!(times(&undone), [&written[..4]]);
        assert!(undone.undone().song().is_empty());
        // Once the recording is over, all of it is one change, and every note can be changed.
        let done = two.finished(Some(2 * BAR));
        let fewer = done.edited(Change::Note {
            how: NoteChange::Remove { layer: 0, index: 1 },
        });
        assert_eq!(times(&fewer)[0].len(), 6);
        assert_eq!(times(&fewer.undone())[0].len(), 7);
    }

    #[test]
    fn undo_takes_back_one_of_two_holds_that_go_on_at_once() {
        let again = |recorder: Recorder, note, at| {
            recorder
                .heard_again(Some(at), on(note))
                .heard_again(Some(at + 100), off(note))
        };
        let first = |recorder: Recorder, note, at| {
            recorder
                .heard(Some(at), on(note))
                .heard_again(Some(at + 100), off(note))
        };
        let recorder = first(Recorder::default().started(), 60, 0);
        let recorder = first(recorder, 62, 10);
        let recorder = again(again(recorder, 60, 240), 62, 250);
        let recorder = again(recorder, 60, 480);
        let notes = |recorder: &Recorder| -> Vec<(i64, u8)> {
            let notes = recorder.song().layers.iter().flat_map(|layer| &layer.notes);
            notes.map(|note| (note.at, note.note)).collect()
        };
        assert_eq!(notes(&recorder).len(), 5);
        // The second one goes, with all of its notes. The first one stays, also what came later.
        let undone = recorder.undone();
        assert_eq!(notes(&undone), [(0, 60), (240, 60), (480, 60)]);
        // Whoever still holds it plays on, and that can be undone by itself.
        let more = again(again(undone, 62, 500), 60, 720);
        assert_eq!(notes(&more).len(), 5);
        let undone = more.undone();
        assert_eq!(notes(&undone), [(0, 60), (240, 60), (480, 60), (720, 60)]);
        assert_eq!(notes(&undone.undone()), []);
    }

    #[test]
    fn a_change_or_a_pause_in_the_middle_of_a_hold_keeps_every_note() {
        let begun = roll(Recorder::default().started(), 60, 0, 2);
        let changed = begun.edited(Change::Bars { bars: 4 });
        let more = changed
            .heard_again(Some(480), on(60))
            .heard_again(Some(600), off(60));
        assert_eq!(times(&more)[0].len(), 3);
        let undone = more.undone();
        assert_eq!((times(&undone)[0].len(), undone.song().bars), (2, 4));
        let paused = undone.paused();
        let silent = paused.heard_again(Some(720), on(60));
        let resumed = silent.resumed();
        let more = resumed
            .heard_again(Some(960), on(60))
            .heard(Some(1_000), off(60));
        assert_eq!(times(&more)[0].last(), Some(&(960, 40)));
        assert_eq!(times(&more)[0].len(), 3);
    }

    #[test]
    fn a_hold_across_the_end_of_the_loop_and_one_that_begins_before_the_recording_are_written() {
        let long = roll(in_two_bars().started(), 60, 2 * BAR - STEP, 3);
        assert_eq!(
            times(&long),
            [[(2 * BAR - STEP, 192), (0, 192), (STEP, 192)]]
        );
        assert!(long.undone().song().is_empty());
        let late = Recorder::default()
            .heard(Some(0), on(60))
            .started()
            .heard_again(Some(240), on(60))
            .heard_again(Some(300), off(60))
            .heard_again(Some(480), on(60))
            .finished(Some(500));
        assert_eq!(times(&late), [[(240, 60), (480, 20)]]);
        assert!(late.undone().song().is_empty());
    }

    fn pull(how_far: HowFar) -> Pull {
        Pull {
            grid: Grid::default(),
            how_far,
        }
    }

    fn pulling(how_far: HowFar) -> Recorder {
        in_two_bars().pulling(Some(pull(how_far))).started()
    }

    fn ahead(recorder: &Recorder) -> Vec<i64> {
        recorder.ahead().iter().map(|it| it.at).collect()
    }

    #[test]
    fn while_it_records_a_note_is_written_on_its_step_with_the_length_it_was_played_with() {
        let events = [
            (20, on(60)),
            (130, off(60)),
            (230, on(62)),
            (700, off(62)),
            // Just before the end it is for the begin of the next round.
            (2 * BAR - 30, on(64)),
            (2 * BAR + 100, off(64)),
        ];
        let full = played(pulling(HowFar::FULLY), &events);
        assert_eq!(times(&full), [[(0, 110), (240, 470), (0, 130)]]);
        let little = played(pulling(HowFar::LITTLE), &events);
        assert_eq!(
            times(&little),
            [[(10, 110), (235, 470), (2 * BAR - 15, 130)]]
        );
        let none = played(Recorder::default().started(), &events);
        assert_eq!(times(&none)[0][0], (20, 110));
    }

    #[test]
    fn a_note_that_comes_early_is_told_once_so_that_it_is_not_heard_twice() {
        let next = |recorder: Recorder, at, event| recorder.heard(Some(at), event);
        let early = next(next(pulling(HowFar::FULLY), 230, on(60)), 236, off(60));
        assert_eq!(ahead(&early), [240]);
        assert_eq!(ahead(&next(early.clone(), 300, on(62))), [] as [i64; 0]);
        assert_eq!(ahead(&early.clone().let_go(Some(300))), [] as [i64; 0]);
        // One that is held until then was not in the song yet when its moment came.
        let long = next(next(early.clone(), 470, on(60)), 490, off(60));
        assert_eq!(ahead(&long), [] as [i64; 0]);
        // In the next round too, counted from where the song began.
        let later = next(next(early, 2 * BAR + 230, on(60)), 2 * BAR + 239, off(60));
        assert_eq!(ahead(&later), [2 * BAR + 240]);
        // Two keys that are down when it ends.
        let both = next(next(pulling(HowFar::FULLY), 230, on(60)), 231, on(62));
        assert_eq!(ahead(&both.finished(Some(235))), [240, 240]);
        // A tap before the first beat is written there, also when nothing is pulled.
        let tap = next(
            next(Recorder::default().started(), -50, on(60)),
            -20,
            off(60),
        );
        assert_eq!(ahead(&tap), [0]);
    }

    #[test]
    fn the_same_note_on_the_same_step_is_there_once_and_one_undo_takes_back_one_press() {
        let one = played(pulling(HowFar::FULLY), &[(10, on(60)), (60, off(60))]);
        let two = played(one, &[(2 * BAR + 5, on(60)), (2 * BAR + 205, off(60))]);
        assert_eq!(times(&two), [[(0, 200)]]);
        let undone = two.undone();
        assert_eq!(times(&undone), [[(0, 50)]]);
        assert!(undone.undone().song().is_empty());
        // Without it both stay, as they were played.
        let free = played(
            in_two_bars().started(),
            &[
                (0, on(60)),
                (60, off(60)),
                (2 * BAR, on(60)),
                (2 * BAR + 9, off(60)),
            ],
        );
        assert_eq!(times(&free)[0].len(), 2);
    }

    #[test]
    fn only_the_first_hit_of_a_roll_is_pulled_because_the_others_are_in_time() {
        let recorder = pulling(HowFar::FULLY)
            .heard(Some(37), on(60))
            .heard_again(Some(110), off(60))
            .heard_again(Some(120), on(60))
            .heard_again(Some(220), off(60))
            .heard_again(Some(240), on(60))
            .heard(Some(300), off(60));
        // Every 32nd, though it pulls to 16ths.
        assert_eq!(times(&recorder), [[(0, 73), (120, 100), (240, 60)]]);
        assert!(recorder.undone().song().is_empty());
    }

    #[test]
    fn a_first_hit_that_is_pulled_onto_the_next_one_of_its_roll_is_one_note_with_it() {
        let roll = |recorder: Recorder| {
            recorder
                .heard(Some(170), on(60))
                .heard_again(Some(216), off(60))
                .heard_again(Some(240), on(60))
                .heard_again(Some(336), off(60))
                .heard_again(Some(360), on(60))
                .heard(Some(400), off(60))
        };
        let once = roll(pulling(HowFar::FULLY));
        assert_eq!(times(&once), [[(240, 96), (360, 40)]]);
        // The same roll once more, over the notes of the round before.
        assert_eq!(times(&roll(once)), [[(240, 96), (360, 40)]]);
        // Without pulling, all that was played is written.
        let free = Recorder::default().started();
        assert_eq!(times(&roll(free)), [[(170, 46), (240, 96), (360, 40)]]);
    }

    #[test]
    fn what_is_off_in_the_mixer_is_not_recorded_by_hand_or_in_a_roll() {
        let turned = |recorder: Recorder, off| recorder.edited(Change::Off { part: 0, off });
        let silent = turned(Recorder::default().started(), true)
            .heard(Some(100), on(60))
            .heard_again(Some(200), off(60))
            .heard_again(Some(240), on(60))
            .heard(Some(300), off(60));
        assert_eq!(silent.song().layers, [] as [deck_core::Layer; 0]);
        // What began before that is written, and so is what comes after it.
        let held = turned(Recorder::default().started().heard(Some(0), on(60)), true);
        let released = turned(held.heard(Some(90), off(60)), false);
        let recorder = played(released, &[(240, on(62)), (300, off(62))]);
        let notes: Vec<_> = times(&recorder).concat();
        assert_eq!(notes, [(0, 90), (240, 60)]);
    }

    #[test]
    fn with_swing_a_note_is_pulled_to_the_step_that_is_heard_late() {
        let swung = pulling(HowFar::FULLY).edited(Change::Swing { amount: 1.0 });
        // The second step is heard at 320, so 270 is nearer to it than to the first one.
        let recorder = played(swung, &[(270, on(60)), (290, off(60))]);
        assert_eq!(times(&recorder)[0][0].0, STEP);
        assert_eq!(ahead(&recorder), [STEP]);
    }

    #[test]
    fn a_hand_on_the_theremin_is_never_pulled() {
        let lines = |recorder: Recorder| {
            let done = recorder
                .heard(Some(33), hand(60.0))
                .heard(Some(77), hand(62.0))
                .heard(Some(130), hand(0.0))
                .finished(Some(130));
            lines(&done)
        };
        let pulled = lines(pulling(HowFar::FULLY));
        assert_eq!(pulled.len(), 1);
        assert_eq!(pulled, lines(Recorder::default().started()));
    }

    #[test]
    fn pulling_goes_on_in_another_song_and_after_a_show() {
        let keys = [(10, on(60)), (60, off(60))];
        let opened = pulling(HowFar::FULLY).opened(Song::default());
        assert_eq!(times(&played(opened.started(), &keys))[0][0].0, 0);
        let back = pulling(HowFar::FULLY).back_to(Recorder::default());
        assert_eq!(times(&played(back.started(), &keys))[0][0].0, 0);
    }

    #[test]
    fn a_layer_is_pulled_afterwards_as_one_change_but_not_while_it_records() {
        let change = Change::Pull {
            layer: 0,
            pull: pull(HowFar::FULLY),
        };
        let recorder = recording(&[(20, on(60)), (90, off(60)), (250, on(62)), (300, off(62))]);
        assert!(Arc::ptr_eq(
            recorder.clone().edited(change).song(),
            recorder.song()
        ));
        let done = recorder.finished(None);
        let pulled = done.clone().edited(change);
        assert_eq!(times(&pulled), [[(0, 70), (240, 50)]]);
        // What is in time already leaves nothing to undo.
        let again = pulled.clone().edited(change);
        assert!(Arc::ptr_eq(again.song(), pulled.song()));
        assert_eq!(again.undone().song(), done.song());
    }

    #[test]
    fn a_layer_is_split_as_one_change_but_not_while_it_records() {
        let change = Change::Split { layer: 0 };
        let begin = Event::Sound { part: 0, sound: 21 };
        let recorder = recording(&[(20, on(60)), (90, off(60)), (100, begin), (250, on(62))]);
        let recorder = recorder.heard(Some(300), off(62));
        assert!(recorder.song().layers[0].can_split());
        assert!(Arc::ptr_eq(
            recorder.clone().edited(change).song(),
            recorder.song()
        ));
        let done = recorder.finished(Some(300));
        let split = done.clone().edited(change);
        assert_eq!(times(&split), [[(20, 70)], [(250, 50)]]);
        // One sound leaves nothing to split, and nothing to undo.
        let again = split.clone().edited(change);
        assert!(Arc::ptr_eq(again.song(), split.song()));
        assert_eq!(again.undone().song().layers, done.song().layers);
    }

    #[test]
    fn where_a_part_is_different_a_split_layer_is_not_followed_a_second_time() {
        let add = |part, at| {
            let how = NoteChange::Add {
                layer: 0,
                at,
                length: STEP,
                part,
                note: 60,
            };
            Change::Note { how }
        };
        let song = [Change::NewLayer, add(0, 0), add(1, STEP)]
            .into_iter()
            .fold(Recorder::default(), Recorder::edited);
        let again = arrange(song, Arrange::Again { section: 0 });
        let here = arrange(again, Arrange::Here { place: 1 });
        let only_first = here.edited(Change::Note {
            how: NoteChange::Remove { layer: 0, index: 1 },
        });
        let open = arrange(only_first, Arrange::Open { section: 0 });
        let split = open.edited(Change::Split { layer: 0 });
        let there = arrange(split.clone(), Arrange::Open { section: 1 });
        assert_eq!(times(&split), [[(0, STEP)], [(STEP, STEP)]]);
        assert_eq!(times(&there), [[(0, STEP)]]);
    }

    #[test]
    fn undo_goes_back_to_the_part_that_was_changed_and_opening_one_is_no_change() {
        let arrange = |how| Change::Arrange { how };
        let bars = |recorder: &Recorder| (recorder.song().open(), recorder.song().bars);
        let both = Recorder::default()
            .edited(arrange(Arrange::Copy))
            .edited(Change::Bars { bars: 4 })
            .edited(arrange(Arrange::Open { section: 0 }));
        assert_eq!(bars(&both), (0, 2));
        let undone = both.undone();
        assert_eq!(bars(&undone), (1, 2));
        let one = undone.undone();
        assert!(!one.song().is_arranged() && !one.can_undo());
    }

    fn pitch(index: usize, note: u8) -> Change {
        let how = NoteChange::Pitch {
            layer: 0,
            index,
            note,
        };
        Change::Note { how }
    }

    fn pitches(recorder: &Recorder) -> Vec<u8> {
        let notes = recorder.song().layers[0].notes.iter();
        notes.map(|note| note.note).collect()
    }

    fn two_notes() -> Recorder {
        let events = [(0, on(60)), (10, off(60)), (20, on(62)), (30, off(62))];
        played(in_two_bars().started(), &events).finished(None)
    }

    #[test]
    fn turning_a_knob_on_one_note_is_undone_at_once() {
        let turn = |recorder, index| {
            (70..90).fold(recorder, |recorder: Recorder, note| {
                recorder.edited(pitch(index, note))
            })
        };
        let first = turn(two_notes(), 0);
        let both = turn(first, 1);
        assert_eq!(pitches(&both), [89, 89]);
        let one = both.undone();
        assert_eq!(pitches(&one), [89, 62]);
        let again = one.clone().edited(pitch(0, 40));
        assert_eq!(pitches(&again.undone()), [89, 62]);
        let none = one.undone();
        assert_eq!(pitches(&none), [60, 62]);
        assert!(none.undone().song().is_empty());
    }

    #[test]
    fn how_often_a_note_plays_and_its_sound_are_undone_at_once() {
        let note = |how| Change::Note { how };
        let (layer, index) = (0, 0);
        let sound = |part| note(NoteChange::Sound { layer, index, part });
        let chance = |chance| {
            note(NoteChange::Chance {
                layer,
                index,
                chance,
            })
        };
        let of = |recorder: &Recorder| {
            let note = recorder.song().layers[0].notes[0];
            (note.part, note.extra.chance)
        };
        let before = two_notes();
        let pitch = before.song().layers[0].notes[0].note;
        let (part, always) = of(&before);
        let turned = (1..5).map(sound).chain([90, 75, 50].map(chance));
        let both = turned.fold(before, Recorder::edited);
        assert_eq!(of(&both), (4, 50));
        let one = both.undone();
        assert_eq!(of(&one), (4, always));
        let first = one.undone();
        assert_eq!(of(&first), (part, always));
        assert_eq!(first.song().layers[0].notes[0].note, pitch);
        assert!(first.undone().song().is_empty());
    }

    #[test]
    fn how_often_a_step_of_the_beat_plays_is_undone_at_once() {
        let step = |step| Change::Step {
            part: 1,
            step,
            note: Some(33),
        };
        let chance = |at, chance| Change::Note {
            how: NoteChange::HitChance {
                part: 1,
                at,
                chance,
            },
        };
        let of = |recorder: &Recorder| -> Vec<(i64, u8)> {
            let special = recorder.song().special.iter();
            special.map(|it| (it.at, it.extra.chance)).collect()
        };
        let beat = [step(0), step(4)]
            .into_iter()
            .fold(two_notes(), Recorder::edited);
        let turned = [90, 75, 50].map(|percent| chance(0, percent));
        let first = turned.into_iter().fold(beat, Recorder::edited);
        let both = first.edited(chance(BEAT, 25));
        assert_eq!(of(&both), [(0, 50), (BEAT, 25)]);
        let one = both.undone();
        assert_eq!(of(&one), [(0, 50)]);
        assert_eq!(of(&one.clone().undone()), []);
        // Taking the note away takes this with it, and undo brings both back.
        let without = one.edited(Change::Step {
            part: 1,
            step: 0,
            note: None,
        });
        assert_eq!(of(&without), []);
        assert_eq!(of(&without.undone()), [(0, 50)]);
    }

    #[test]
    fn a_note_that_was_taken_away_or_added_is_undone_one_by_one() {
        let note = |how| Change::Note { how };
        let remove = note(NoteChange::Remove { layer: 0, index: 0 });
        let add = note(NoteChange::Add {
            layer: 0,
            at: 0,
            length: STEP,
            part: 0,
            note: 72,
        });
        let changed = two_notes().edited(remove).edited(remove).edited(add);
        assert_eq!(pitches(&changed), [72]);
        let empty = changed.undone();
        assert_eq!(pitches(&empty), [] as [u8; 0]);
        let one = empty.edited(remove).undone();
        assert_eq!(pitches(&one), [62]);
        assert_eq!(pitches(&one.undone()), [60, 62]);
    }

    #[test]
    fn every_move_of_a_note_is_undone_by_itself() {
        let to = |at| Change::Note {
            how: NoteChange::Move {
                layer: 0,
                index: 0,
                at,
            },
        };
        let at = |recorder: &Recorder| recorder.song().layers[0].notes[0].at;
        let moved = two_notes().edited(to(STEP)).edited(to(2 * STEP));
        assert_eq!(at(&moved), 2 * STEP);
        assert_eq!(at(&moved.clone().edited(to(-1)).undone()), STEP);
        assert_eq!(at(&moved.undone().undone()), 0);
    }

    #[test]
    fn a_new_layer_and_its_first_note_are_undone_one_by_one() {
        let first = Change::Note {
            how: NoteChange::Add {
                layer: 0,
                at: 0,
                length: STEP,
                part: 3,
                note: 40,
            },
        };
        let added = Recorder::default().edited(Change::NewLayer);
        assert_eq!((added.song().layers.len(), added.can_undo()), (1, true));
        let twice = added.clone().edited(Change::NewLayer);
        assert!(Arc::ptr_eq(twice.song(), added.song()));
        let played = added.edited(first);
        assert_eq!(pitches(&played), [40]);
        let second = played.edited(Change::NewLayer);
        assert_eq!(second.song().layers.len(), 2);
        let empty = second.undone().undone();
        assert_eq!(pitches(&empty), [] as [u8; 0]);
        let none = empty.undone();
        assert!(none.song().layers.is_empty() && !none.can_undo());
    }

    #[test]
    fn a_recording_goes_beside_an_empty_layer_and_adds_none_meanwhile() {
        let started = Recorder::default().edited(Change::NewLayer).started();
        assert_eq!(
            started.clone().edited(Change::NewLayer).song().layers.len(),
            1
        );
        let played = started
            .heard(Some(0), on(60))
            .heard(Some(10), off(60))
            .finished(None);
        let notes = played.song().layers.iter().map(|layer| layer.notes.len());
        assert_eq!(notes.collect::<Vec<_>>(), [0, 1]);
    }

    #[test]
    fn a_note_of_another_part_is_another_turn() {
        let arrange = |how| Change::Arrange { how };
        let turned = two_notes()
            .edited(arrange(Arrange::Copy))
            .edited(pitch(0, 70))
            .edited(arrange(Arrange::Open { section: 0 }))
            .edited(pitch(0, 71));
        assert_eq!(pitches(&turned), [71, 62]);
        let first = turned.undone();
        assert_eq!((first.song().open(), pitches(&first)), (0, vec![60, 62]));
        let second = first.edited(arrange(Arrange::Open { section: 1 }));
        assert_eq!(pitches(&second), [70, 62]);
    }

    #[test]
    fn how_long_a_layer_is_is_one_change_in_one_turn_and_waits_for_a_recording() {
        let one = recording(&[(0, on(60)), (10, off(60))]);
        let round = |bars| Change::Round {
            layer: 0,
            bars: Some(bars),
        };
        let long = one.clone().finished(None).edited(Change::Bars { bars: 8 });
        let turned = [3, 2, 1]
            .map(round)
            .into_iter()
            .fold(long.clone(), Recorder::edited);
        assert_eq!(turned.song().layers[0].bars, Some(1));
        assert_eq!(turned.clone().undone().song(), long.song());
        // Longer than the part is as the part, so nothing was changed.
        assert_eq!(
            long.clone().edited(round(8)).before.len(),
            long.before.len()
        );
        let recording = one.edited(Change::Bars { bars: 8 });
        assert_eq!(recording.clone().edited(round(1)).song(), recording.song());
    }

    #[test]
    fn how_a_place_ends_is_one_change_in_one_turn_and_waits_for_a_recording() {
        let arrange = |how| Change::Arrange { how };
        let ends = |place, beats| {
            let kind = EndingKind::Fade;
            let ending = Some(Ending { kind, beats });
            arrange(Arrange::Ending { place, ending })
        };
        let beats = |recorder: &Recorder| -> Vec<_> {
            let order = recorder.song().order.iter();
            order.map(|it| it.ending.map(|it| it.beats)).collect()
        };
        let two = two_notes().edited(arrange(Arrange::Copy));
        let turned = [ends(0, 4), ends(0, 8), ends(1, 4)]
            .into_iter()
            .fold(two.clone(), Recorder::edited);
        assert_eq!(beats(&turned), [Some(8), Some(4)]);
        let once = turned.undone();
        assert_eq!(beats(&once), [Some(8), None]);
        assert_eq!(once.undone().song(), two.song());
        let recording = two.started();
        assert_eq!(
            recording.clone().edited(ends(0, 4)).song(),
            recording.song()
        );
    }

    #[test]
    fn in_which_bars_a_layer_is_heard_is_one_change_in_one_turn() {
        let only = |layer, when| Change::When { layer, when };
        let before = two_notes();
        let turned = before
            .clone()
            .edited(only(Some(0), When::LastBar))
            .edited(only(Some(0), When::NotLastBar))
            .edited(only(None, When::LastBar));
        assert_eq!(turned.song().beat.when, When::LastBar);
        let once = turned.undone();
        assert_eq!(once.song().beat.when, When::Always);
        assert_eq!(once.song().layers[0].when, When::NotLastBar);
        assert_eq!(once.undone().song(), before.song());
    }

    #[test]
    fn all_of_one_turn_of_a_volume_is_one_change() {
        let louder = |layer, volume| Change::Loudness { layer, volume };
        let turned = two_notes()
            .edited(louder(Some(0), 0.8))
            .edited(louder(Some(0), 0.6))
            .edited(louder(None, 0.5));
        assert_eq!(turned.song().beat.volume, 0.5);
        let once = turned.undone();
        assert_eq!(
            (once.song().beat.volume, once.song().layers[0].volume),
            (1.0, 0.6)
        );
        assert_eq!(once.undone().song().layers[0].volume, 1.0);
    }

    #[test]
    fn a_volume_can_change_while_it_records() {
        let before = two_notes().started();
        let turned = before.edited(Change::Loudness {
            layer: Some(0),
            volume: 0.5,
        });
        assert_eq!(turned.song().layers[0].volume, 0.5);
        let played = turned.heard(Some(0), on(60)).heard(Some(STEP), off(60));
        assert_eq!(played.song().layers.len(), 2);
        assert_eq!(played.song().layers[0].volume, 0.5);
    }

    #[test]
    fn another_change_in_between_begins_a_new_turn() {
        let mute = |muted| Change::Mute {
            layer: Some(0),
            muted,
        };
        let turned = two_notes()
            .edited(pitch(0, 70))
            .edited(mute(true))
            .edited(pitch(0, 71));
        assert_eq!(pitches(&turned.clone().undone()), [70, 62]);
        assert_eq!(pitches(&turned.undone().undone().undone()), [60, 62]);
    }

    #[test]
    fn a_change_of_something_that_is_not_there_leaves_nothing_to_undo() {
        let step = |part, step, note| Change::Step { part, step, note };
        let one = Recorder::default().edited(step(1, 0, Some(33)));
        let nothing = [
            step(1, 99, Some(33)),
            step(99, 0, Some(33)),
            step(1, 0, Some(33)),
            step(1, 1, None),
            Change::Mute {
                layer: Some(5),
                muted: true,
            },
            Change::Bars { bars: 2 },
        ];
        for change in nothing {
            let same = one.clone().edited(change);
            assert!(Arc::ptr_eq(same.song(), one.song()), "{change:?}");
            assert!(same.undone().song().is_empty(), "{change:?}");
        }
    }

    #[test]
    fn a_turn_that_changes_nothing_leaves_nothing_to_undo() {
        let same = two_notes().edited(pitch(0, 60)).edited(pitch(9, 60));
        assert!(same.undone().song().is_empty());
    }

    #[test]
    fn adding_a_note_to_the_beat_and_turning_it_are_two_changes() {
        let step = |note| Change::Note {
            how: NoteChange::Step {
                part: 1,
                step: 2,
                note,
            },
        };
        let first = |recorder: &Recorder| recorder.song().steps[1][2];
        let turned = [33, 34, 35]
            .into_iter()
            .fold(Recorder::default(), |recorder, note| {
                recorder.edited(step(note))
            });
        assert_eq!(first(&turned), Some(35));
        let added = turned.undone();
        assert_eq!(first(&added), Some(33));
        assert_eq!(first(&added.undone()), None);
    }

    #[test]
    fn a_note_that_is_added_has_the_sound_of_now() {
        let how = NoteChange::Add {
            layer: 0,
            at: STEP,
            length: STEP,
            part: 0,
            note: 64,
        };
        let added = two_notes()
            .heard(None, Event::Sound { part: 0, sound: 9 })
            .edited(Change::Note { how });
        let notes = &added.song().layers[0].notes;
        assert_eq!((notes[2].voice.sound, notes.len()), (9, 3));
        assert_ne!(notes[0].voice.sound, 9);
    }

    fn whole(layer: usize) -> Span {
        Span {
            track: Track::Layer { layer },
            from: 0,
            to: 2 * BAR,
        }
    }

    fn higher(by: i8) -> Change {
        let span = whole(0);
        let how = SpanChange::Higher { span, by };
        Change::Notes { how }
    }

    #[test]
    fn many_notes_that_are_turned_go_back_at_once() {
        let turned = [1, 1, -3]
            .into_iter()
            .fold(two_notes(), |all, by| all.edited(higher(by)));
        assert_eq!(pitches(&turned), [59, 61]);
        let other = turned.edited(Change::Notes {
            how: SpanChange::Higher {
                span: Span { to: 20, ..whole(0) },
                by: 1,
            },
        });
        assert_eq!(pitches(&other), [60, 61]);
        assert_eq!(pitches(&other.clone().undone()), [59, 61]);
        assert_eq!(pitches(&other.undone().undone()), [60, 62]);
    }

    #[test]
    fn what_was_copied_can_be_put_in_another_part_and_another_song() {
        let copied = two_notes().copied(whole(0));
        assert_eq!(copied.clip().count(), 2);
        let track = Track::Layer { layer: 0 };
        let there = |recorder: Recorder| recorder.edited(Change::NewLayer).pasted(track, BAR);
        let part = there(
            copied
                .clone()
                .edited(Change::Arrange { how: Arrange::Copy }),
        );
        assert_eq!(times(&part)[0].len(), 4);
        assert_eq!(pitches(&part.undone()), [60, 62]);
        let song = there(copied.opened(Song::default()));
        assert_eq!(times(&song), [[(BAR, 10), (BAR + 20, 10)]]);
        assert!(song.undone().song().is_empty());
    }

    #[test]
    fn nothing_is_put_in_while_it_records_and_nothing_twice() {
        let track = Track::Layer { layer: 0 };
        let copied = two_notes().copied(whole(0));
        let same = copied.clone().pasted(track, 0);
        assert!(Arc::ptr_eq(same.song(), copied.song()));
        let recording = copied.started();
        let song = Arc::clone(recording.song());
        assert!(Arc::ptr_eq(
            recording.clone().pasted(track, BAR).song(),
            &song
        ));
        assert!(Arc::ptr_eq(recording.edited(higher(1)).song(), &song));
    }

    #[test]
    fn no_note_is_changed_while_it_records() {
        let waiting = two_notes().started();
        let song = Arc::clone(waiting.song());
        for recorder in [waiting.clone(), waiting.paused()] {
            assert!(Arc::ptr_eq(recorder.edited(pitch(0, 70)).song(), &song));
        }
    }

    #[test]
    fn undo_while_recording_never_goes_to_another_part() {
        let arrange = |how| Change::Arrange { how };
        let recording = Recorder::default()
            .edited(arrange(Arrange::Copy))
            .edited(arrange(Arrange::Open { section: 0 }))
            .edited(Change::Bars { bars: 4 })
            .edited(arrange(Arrange::Open { section: 1 }))
            .started();
        let undone = recording.clone().undone();
        assert_eq!((undone.song().open(), undone.song().bars), (1, 2));
        assert!(!recording.can_undo());
        assert_eq!(undone.finished(None).undone().song().open(), 0);
    }

    #[test]
    fn what_can_not_be_done_leaves_nothing_to_undo() {
        let arrange = |how| Change::Arrange { how };
        let full = (0..20).fold(Recorder::default(), |recorder, _| {
            recorder.edited(arrange(Arrange::Copy))
        });
        assert_eq!(full.song().sections().count(), 16);
        assert_eq!(full.before.len(), 15);
        let same = full.edited(arrange(Arrange::Move { from: 2, to: 2 }));
        assert_eq!(same.before.len(), 15);
    }

    #[test]
    fn the_part_that_is_recorded_into_stays_open() {
        let both = Recorder::default().edited(Change::Arrange { how: Arrange::Copy });
        let recorder = played(both.started(), &[(0, on(60))])
            .edited(Change::Arrange {
                how: Arrange::Open { section: 0 },
            })
            .finished(Some(100));
        assert_eq!(recorder.song().open(), 1);
        assert_eq!(times(&recorder), [[(0, 100)]]);
    }

    #[test]
    fn undo_while_recording_takes_away_the_last_note_and_then_the_one_before() {
        let three = recording(&[
            (0, on(60)),
            (10, off(60)),
            (20, on(62)),
            (30, off(62)),
            (40, on(64)),
            (50, off(64)),
        ])
        .edited(Change::Tempo { tempo: 140.0 });
        let two = three.clone().undone();
        assert_eq!(times(&two), [[(0, 10), (20, 10)]]);
        assert!((two.song().tempo - 140.0).abs() < f32::EPSILON);
        let one = two.undone();
        assert_eq!(times(&one), [[(0, 10)]]);
        assert!(one.clone().undone().song().is_empty());
        let other = played(one, &[(60, on(65)), (90, off(65))]).finished(None);
        assert_eq!(times(&other), [[(0, 10), (60, 30)]]);
        assert!(other.undone().song().is_empty());
        assert!(three.finished(None).undone().song().is_empty());
    }

    #[test]
    fn nothing_is_kept_while_it_is_paused_and_then_it_goes_on_in_the_same_layer() {
        let sound = |sound| Event::Sound { part: 0, sound };
        let paused = recording(&[(0, sound(5)), (0, on(60))])
            .let_go(Some(40))
            .paused();
        let tried = played(
            paused,
            &[
                (45, off(60)),
                (50, sound(9)),
                (60, on(62)),
                (70, off(62)),
                (80, hand(60.0)),
                (90, on(67)),
            ],
        );
        assert_eq!(times(&tried), [[(0, 40)]]);
        let on_again = played(
            tried.resumed(),
            &[(100, off(67)), (110, on(64)), (130, off(64))],
        )
        .finished(Some(200));
        assert_eq!(times(&on_again), [[(0, 40), (110, 20)]]);
        let sounds = on_again.song().layers[0].notes.iter();
        assert_eq!(
            sounds.map(|note| note.voice.sound).collect::<Vec<_>>(),
            [5, 9]
        );
        assert!(on_again.undone().song().is_empty());
    }

    #[test]
    fn a_note_is_recorded_with_the_shape_it_began_with() {
        let dark = |value| Event::Shape {
            part: 0,
            dial: ShapeDial::Cutoff,
            value,
        };
        let recorder = recording(&[
            (0, dark(0.2)),
            (100, on(60)),
            (120, dark(0.9)),
            (150, off(60)),
        ]);
        // The turn is a move, and the note is beside it.
        let notes = recorder.song().layers.iter().flat_map(|it| &it.notes);
        let cutoffs: Vec<_> = notes.map(|note| note.voice.shape.cutoff).collect();
        assert_eq!(cutoffs, [0.2]);
        assert_eq!(recorder.to_save().parts[0].shape.cutoff, 0.9);
    }

    #[test]
    fn clearing_while_recording_begins_another_layer() {
        let cleared = recording(&[(0, on(60)), (10, off(60))]).edited(Change::Clear);
        let recorder = played(cleared, &[(20, on(60)), (50, off(60))]);
        assert_eq!(times(&recorder), [[(20, 30)]]);
        assert_eq!(times(&recorder.undone().undone()), [[(0, 10)]]);
    }

    #[test]
    fn a_change_while_recording_is_undone_apart_from_the_notes_around_it() {
        let take = Take {
            id: 5,
            ticks: 100,
            sample_rate: 8_000,
            sound: vec![0.5].into(),
        };
        let first = || recording(&[(0, on(60)), (10, off(60))]);
        let step = Change::Step {
            part: 1,
            step: 0,
            note: Some(33),
        };
        for changed in [first().edited(step), first().with_take(take)] {
            let song = Arc::clone(changed.song());
            let later = played(
                changed,
                &[(20, on(62)), (50, off(62)), (60, on(64)), (70, off(64))],
            );
            assert_eq!(times(&later)[0], [(0, 10), (20, 30), (60, 10)]);
            let undone = later.undone().undone();
            assert_eq!(undone.song(), &song);
            let again = played(undone, &[(80, on(65)), (90, off(65))]).undone();
            assert_eq!(again.song(), &song);
            assert_eq!(times(&again.undone()), [[(0, 10)]]);
        }
    }

    #[test]
    fn the_last_two_hundred_changes_can_be_undone() {
        let many = (0..=MOST_UNDOS).fold(Recorder::default(), |recorder, at| {
            recorder.edited(Change::Step {
                part: 0,
                step: 0,
                note: Some(if at == 0 { 100 } else { 40 + (at % 2) as u8 }),
            })
        });
        let oldest = (0..MOST_UNDOS).fold(many, |recorder, _| {
            assert!(recorder.can_undo());
            recorder.undone()
        });
        assert_eq!(oldest.song().steps[0][0], Some(100));
        assert!(!oldest.can_undo());
    }

    #[test]
    fn a_note_in_time_with_the_swing_is_written_on_its_step_and_a_hand_stays_where_it_was() {
        let swung = in_two_bars().edited(Change::Swing { amount: 1.0 });
        let hand = |volume| Event::Theremin {
            pitch: 60.0,
            volume,
        };
        let events = [
            (320, on(60)),
            (480, off(60)),
            (800, hand(0.5)),
            (960, hand(0.0)),
            (2 * BAR + 800, on(62)),
        ];
        let recorder = played(swung.started(), &events).finished(Some(2 * BAR + 960));
        assert_eq!(times(&recorder), [[(240, 240), (720, 240)]]);
        let line = recorder.song().layers[0].lines[0].points();
        let ends = [line.first(), line.last()].map(|point| point.map(|it| it.at));
        assert_eq!(ends, [Some(800), Some(960)]);
    }

    #[test]
    fn one_turn_of_the_swing_is_one_undo_and_leaves_the_notes_alone() {
        let old = recording(&[(0, on(60)), (300, off(60))]).finished(None);
        let song = Arc::clone(old.song());
        let turned = [0.2, 0.7, 0.4].into_iter().fold(old, |recorder, amount| {
            recorder.edited(Change::Swing { amount })
        });
        assert_eq!(turned.song().swing.amount(), 0.4);
        assert_eq!(turned.song().layers, song.layers);
        // The same again is no change.
        let same = turned.edited(Change::Swing { amount: 0.4 });
        assert_eq!(same.undone().song(), &song);
        let kept = Recorder::default().edited(Change::Swing { amount: 0.0 });
        assert!(!kept.can_undo());
    }

    proptest! {
        #[test]
        fn a_recorded_note_is_heard_again_when_it_was_played(
            (at, long) in (0..2 * BAR - 1, 2_i64..BAR),
            amount in 0.0_f32..=1.0,
        ) {
            let swung = Recorder::default().edited(Change::Swing { amount });
            let recorder = played(swung.started(), &[(at, on(60)), (at + long, off(60))]);
            let song = recorder.song();
            let [note] = song.layers[0].notes[..] else {
                panic!("one note");
            };
            let again = song.swing.heard(note.at as f64);
            prop_assert!((again - at as f64).abs() < 1.0 || note.at == 0 && at > 2 * BAR - 2);
            let end = song.swing.heard((note.at + note.length) as f64);
            prop_assert!((end - (at + long) as f64).abs() < 2.5);
        }
    }

    #[test]
    fn undo_keeps_the_tempo_and_the_effects_and_does_nothing_at_the_start() {
        let recorder = Recorder::default()
            .edited(Change::Bars { bars: 4 })
            .edited(Change::Tempo { tempo: 140.0 })
            .edited(Change::Effect {
                dial: EffectDial::Echo,
                value: 1.0,
            })
            .undone();
        assert!((recorder.song().effects.echo - 1.0).abs() < f32::EPSILON);
        assert_eq!(recorder.song().bars, Song::default().bars);
        assert!((recorder.song().tempo - 140.0).abs() < f32::EPSILON);
        let song = Arc::clone(recorder.song());
        assert!(Arc::ptr_eq(&song, recorder.undone().song()));
    }

    fn to(source: Source, group: SoundGroup, speakers: Speakers) -> Change {
        let output = Output { group, speakers };
        Change::Output { source, output }
    }

    #[test]
    fn a_new_layer_goes_where_the_sound_goes_that_it_was_played_with() {
        use SoundGroup::{One, Two};
        use Speakers::{Both, Left, Right};
        let ready = Recorder::default()
            .edited(to(Source::Keys, One, Left))
            .edited(to(Source::Theremin, Two, Right));
        let pad = |velocity| Event::NoteOn {
            part: 3,
            note: 40,
            velocity,
        };
        let let_go = Event::NoteOff { part: 3, note: 40 };
        for (played_with, group, speakers) in [
            ([on(60), off(60)], One, Left),
            ([pad(0.8), let_go], One, Both),
            ([hand(60.0), AWAY], Two, Right),
        ] {
            let [begin, end] = played_with;
            let recorder = played(ready.clone().started(), &[(0, begin), (90, end)]);
            let layers = &recorder.song().layers;
            assert_eq!(layers.len(), 1);
            assert_eq!(layers[0].output, Output { group, speakers });
        }
        let take = Take {
            id: 5,
            ticks: 100,
            sample_rate: 8_000,
            sound: vec![0.5].into(),
        };
        let sung = ready.with_take(take);
        assert_eq!(sung.song().layers[0].output, Output::default());
    }

    /// How far to the right it is, from -1 to 1.
    fn side_of(sound: &[f32]) -> f32 {
        let [left, right] = [0, 1].map(|side| {
            let one = sound.iter().skip(side).step_by(2);
            one.fold(0.0_f32, |top, x| top.max(x.abs()))
        });
        assert!(left.max(right) > 0.01, "{left} {right}");
        (right - left) / left.max(right)
    }

    /// Where it is while a hand plays it, before anything is recorded.
    fn side_by_hand(recorder: &Recorder, event: Event) -> f32 {
        // Only the song that is saved says where its pads are.
        let song = Arc::new(recorder.to_save());
        let mut deck = Deck::new(48_000, song, Alone::default());
        let mut orders = vec![Order::Play(event), Order::Click(false)];
        let mut sound = vec![0.0; 28_800];
        deck.fill(&mut sound, 2, || orders.pop(), |_| {});
        side_of(&sound)
    }

    #[test]
    fn what_is_recorded_is_where_it_was_heard() {
        const KICK: (u8, u8) = (1, 33);
        const HAT: (u8, u8) = (6, 72);
        const PIANO: (u8, u8) = (0, 60);
        let place = |recorder: Recorder, part, value| {
            let dial = StripDial::Place;
            recorder.heard(None, Event::Strip { part, dial, value })
        };
        let ready = Recorder::default()
            .edited(to(Source::Beat, SoundGroup::Two, Speakers::Left))
            .edited(to(Source::Keys, SoundGroup::Two, Speakers::Right));
        // The hat follows Groups, and the others have a place of their own.
        let ready = place(place(ready, KICK.0, 1.0), PIANO.0, 0.2);
        let press = |(part, note)| Event::NoteOn {
            part,
            note,
            velocity: 0.8,
        };
        let by_hand = |key| side_by_hand(&ready, press(key));
        assert!(by_hand(KICK) > 0.99 && by_hand(HAT) < -0.99);
        for keys in [
            vec![KICK],
            vec![PIANO],
            vec![KICK, HAT, PIANO],
            vec![HAT, KICK, PIANO],
            vec![HAT, PIANO, HAT],
            vec![PIANO, HAT, KICK],
        ] {
            let recorded = (0..)
                .zip(&keys)
                .fold(ready.clone().started(), |it, (at, key)| {
                    let (part, note) = *key;
                    let end = Event::NoteOff { part, note };
                    played(it, &[(at * 480, press(*key)), (at * 480 + 200, end)])
                });
            let song = recorded.song();
            assert_eq!(song.layers[0].notes.len(), keys.len());
            for (note, key) in song.layers[0].notes.iter().zip(&keys) {
                let layer = Layer {
                    notes: vec![Note { at: 0, ..*note }],
                    ..song.layers[0].clone()
                };
                let alone = Song {
                    layers: vec![layer],
                    ..Song::clone(song)
                };
                let side = side_of(&render_sides(&Arc::new(alone), 48_000, 1));
                let hand = by_hand(*key);
                assert!(
                    (side - hand).abs() < 0.01,
                    "{key:?} of {keys:?}: {side} {hand}"
                );
            }
        }
    }

    #[test]
    fn a_recorded_pad_keeps_its_place_and_its_effect() {
        const KICK: (u8, u8) = (1, 33);
        const HAT: (u8, u8) = (6, 72);
        let ready = [(KICK.0, 1, 1.0), (HAT.0, 2, 0.0)].into_iter().fold(
            Recorder::default().edited(to(Source::Beat, SoundGroup::Two, Speakers::Left)),
            |it, (part, rig, value)| {
                let dial = StripDial::Place;
                let what = Sent::Part { part };
                let to = Through { rig, share: 0.7 };
                it.heard(None, Event::Strip { part, dial, value })
                    .edited(Change::Through { what, to })
            },
        );
        for keys in [[KICK, HAT], [HAT, KICK]] {
            let recorded = (0..)
                .zip(keys)
                .fold(ready.clone().started(), |it, (at, key)| {
                    let (part, note) = key;
                    let velocity = 0.8;
                    let press = Event::NoteOn {
                        part,
                        note,
                        velocity,
                    };
                    let end = Event::NoteOff { part, note };
                    played(it, &[(at * 480, press), (at * 480 + 200, end)])
                });
            let song = recorded.song();
            let layer = &song.layers[0];
            assert_eq!(layer.notes.len(), 2);
            for (note, key) in layer.notes.iter().zip(keys) {
                let (rig, right) = if key == KICK { (1, true) } else { (2, false) };
                let strips = [note.voice.strip, layer.strip];
                let to = strips.map(|strip| strip.through).into_iter();
                let to: Vec<_> = to.filter(|through| through.rig > 0).collect();
                assert_eq!(to, [Through { rig, share: 0.7 }], "{key:?} of {keys:?}");
                let layer = Layer {
                    notes: vec![Note { at: 0, ..*note }],
                    ..layer.clone()
                };
                let alone = Song {
                    layers: vec![layer],
                    ..Song::clone(song)
                };
                let side = side_of(&render_sides(&Arc::new(alone), 48_000, 1));
                assert!(
                    side.abs() > 0.99 && (side > 0.0) == right,
                    "{key:?}: {side}"
                );
            }
        }
    }

    #[test]
    fn a_layer_keeps_the_side_of_groups_while_no_sound_has_a_place_of_its_own() {
        let ready = Recorder::default().edited(to(Source::Keys, SoundGroup::Two, Speakers::Left));
        let recorder = played(ready.started(), &[(0, on(60)), (90, off(60))]);
        let song = recorder.song();
        assert_eq!(song.layers[0].output.speakers, Speakers::Left);
        assert_eq!(song.layers[0].notes[0].voice.strip, Strip::default());
    }

    #[test]
    fn undo_takes_back_another_group_and_leaves_the_sliders() {
        let layer = Source::Layer { layer: 0 };
        let recorded = recording(&[(0, on(60)), (10, off(60))]).finished(None);
        let moved = recorded
            .clone()
            .edited(to(layer, SoundGroup::One, Speakers::Left))
            .edited(to(Source::Beat, SoundGroup::Two, Speakers::Both))
            .edited(Change::Mix {
                dial: MixDial::Fade,
                value: 0.2,
            });
        let once = moved.undone();
        assert_eq!(once.song().mix.beat, recorded.song().mix.beat);
        assert_eq!(once.song().layers[0].output.speakers, Speakers::Left);
        let twice = once.undone();
        assert_eq!(twice.song().layers, recorded.song().layers);
        assert!((twice.song().mix.levels.fade - 0.2).abs() < f32::EPSILON);
    }

    #[test]
    fn undo_takes_back_a_strip_and_what_is_off_and_leaves_the_mixer_of_the_song() {
        let strip = |dial, value| Change::Strip {
            layer: 0,
            dial,
            value,
        };
        let recorded = recording(&[(0, on(60)), (10, off(60))]).finished(None);
        let turned = recorded
            .clone()
            .edited(strip(StripDial::Reverb, 0.6))
            .edited(strip(StripDial::Reverb, 0.8))
            .edited(strip(StripDial::Echo, 0.3))
            .edited(Change::Off { part: 1, off: true })
            .edited(Change::MakeRoom { on: true })
            .edited(Change::Mixer {
                dial: MixerDial::Room,
                value: 0.4,
            });
        let now = |recorder: &Recorder| {
            let song = recorder.song();
            assert!((song.mixer.room - 0.4).abs() < f32::EPSILON && song.mixer.is_making_room);
            let strip = song.layers[0].strip;
            (song.mixer.off, strip.echo > 0.0, strip.reverb > 0.5)
        };
        let undone = std::iter::successors(Some(turned), |now| Some(now.clone().undone()));
        let steps: Vec<_> = undone.take(4).map(|it| now(&it)).collect();
        let all = [
            (2, true, true),
            (0, true, true),
            (0, false, true),
            (0, false, false),
        ];
        assert_eq!(steps, all);
    }

    #[test]
    fn undo_takes_back_the_way_of_a_pad_and_a_whole_turn_at_once() {
        let sent = |rig, share| Change::Through {
            what: Sent::Part { part: 4 },
            to: Through { rig, share },
        };
        let ready = Change::Rig {
            rig: 0,
            how: RigChange::Ready { ready: Some(0) },
        };
        let first = Recorder::default().edited(ready);
        let turned = first.clone().edited(sent(1, 1.0));
        let turned = turned.edited(sent(1, 0.6)).edited(sent(1, 0.4));
        let way = |recorder: &Recorder| recorder.parts()[4].strip.through;
        assert_eq!(way(&turned), Through { rig: 1, share: 0.4 });
        let once = turned.undone();
        assert_eq!(way(&once), Through::default());
        assert_eq!(once.song().rigs, first.song().rigs);
        assert_eq!(once.undone().song().rigs, []);
    }

    #[test]
    fn a_sound_from_elsewhere_brings_its_effect_and_undo_takes_both_away() {
        let there = Song::default().changed(Change::Rig {
            rig: 2,
            how: RigChange::Ready { ready: Some(3) },
        });
        let mut part = first_parts()[5];
        part.strip.through = Through { rig: 3, share: 0.5 };
        let with = Recorder::default().with_parts_and_rigs(&[(5, part)], &[], &there.rigs);
        assert_eq!(
            with.parts()[5].strip.through,
            Through { rig: 1, share: 0.5 }
        );
        assert_eq!(with.song().rigs, [there.rigs[2]]);
        let undone = with.undone();
        assert_eq!(undone.song().rigs, []);
        assert_eq!(undone.parts(), &first_parts());
    }

    #[test]
    fn the_kick_is_guessed_from_the_pads_as_they_sound_now() {
        let mut parts = first_parts();
        parts.swap(1, 7);
        parts.swap(2, 8);
        let set: Vec<_> = (0..).zip(parts).collect();
        let events = set.iter().map(|(part, to)| Event::Part {
            part: *part,
            to: *to,
        });
        let recorder = events.fold(Recorder::default(), |it, event| it.heard(None, event));
        let on = recorder.edited(Change::MakeRoom { on: true });
        assert_eq!(on.song().mixer.kick, Some(7));
    }

    #[test]
    fn a_change_of_a_note_and_of_its_group_are_undone_one_by_one() {
        let layer = Source::Layer { layer: 0 };
        let changed = two_notes()
            .edited(pitch(0, 70))
            .edited(to(layer, SoundGroup::One, Speakers::Left))
            .edited(pitch(0, 71))
            .edited(Change::Mix {
                dial: MixDial::Fade,
                value: 0.2,
            })
            .edited(pitch(0, 72));
        let now = |recorder: &Recorder| {
            let first = &recorder.song().layers[0];
            (first.notes[0].note, first.output.speakers)
        };
        assert_eq!(now(&changed), (72, Speakers::Left));
        let undone: Vec<_> = std::iter::successors(Some(changed), |now| Some(now.clone().undone()))
            .take(5)
            .collect();
        let steps: Vec<_> = undone.iter().map(now).collect();
        let (left, both) = (Speakers::Left, Speakers::Both);
        assert_eq!(
            steps,
            [(72, left), (71, left), (70, left), (70, both), (60, both)]
        );
        for recorder in undone {
            assert!((recorder.song().mix.levels.fade - 0.2).abs() < f32::EPSILON);
        }
    }

    #[test]
    fn opening_a_song_ends_the_recording_and_forgets_the_undos() {
        let other = Song::default().changed(Change::Bars { bars: 8 });
        let recorder = recording(&[(0, on(60)), (10, off(60)), (20, on(62))]).opened(other.clone());
        assert!(!recorder.can_undo());
        assert_eq!(**recorder.finished(Some(500)).song(), other);
    }

    #[test]
    fn a_saved_song_opens_the_same() -> Result<(), serde_json::Error> {
        let song = recording(&[(0, on(60))])
            .edited(Change::Step {
                part: 1,
                step: 4,
                note: Some(33),
            })
            .finished(Some(100))
            .to_save();
        let read: Song = serde_json::from_str(&serde_json::to_string(&song)?)?;
        assert!(read.is_sound());
        assert_eq!(read, song);
        Ok(())
    }

    fn hand(pitch: f32) -> Event {
        Event::Theremin { pitch, volume: 0.8 }
    }

    const AWAY: Event = Event::Theremin {
        pitch: 60.0,
        volume: 0.0,
    };

    fn point(at: i64, pitch: f32) -> Point {
        Point {
            at,
            pitch,
            volume: 0.8,
        }
    }

    fn lines(recorder: &Recorder) -> Vec<Vec<(i64, f32)>> {
        let line = |line: &Line| line.points().iter().map(|at| (at.at, at.pitch)).collect();
        let layers = recorder.song().layers.iter();
        layers.flat_map(|layer| &layer.lines).map(line).collect()
    }

    #[test]
    fn the_theremin_is_recorded_as_a_line_in_the_layer_with_the_notes() {
        let recorder = recording(&[
            (0, on(60)),
            (100, hand(60.0)),
            (140, hand(64.0)),
            (300, off(60)),
            (500, AWAY),
        ])
        .finished(Some(800));
        assert_eq!(recorder.song().layers.len(), 1);
        assert_eq!(times(&recorder), [[(0, 300)]]);
        assert_eq!(lines(&recorder), [[(100, 60.0), (140, 64.0), (500, 64.0)]]);
        assert!(recorder.undone().song().is_empty());
    }

    #[test]
    fn a_hand_that_stood_still_did_not_glide() {
        let recorder = recording(&[(0, hand(60.0)), (1_000, hand(72.0)), (1_010, AWAY)]);
        let line = &recorder.song().layers[0].lines[0];
        let pitch = line.at(1_000.0 - STILL as f64).expect("a sound").pitch;
        assert!((pitch - 60.0).abs() < 0.05, "{pitch}");
    }

    #[test]
    fn a_hand_that_stays_when_the_loop_begins_again_makes_a_line_for_each_side() {
        let hands = [(2 * BAR - 500, hand(60.0))];
        let recorder = played(in_two_bars().started(), &hands).finished(Some(2 * BAR + 700));
        assert_eq!(
            lines(&recorder),
            [
                [(2 * BAR - 500, 60.0), (2 * BAR, 60.0)],
                [(0, 60.0), (700, 60.0)]
            ]
        );
    }

    #[test]
    fn a_drawing_is_heard_but_only_its_line_is_kept() {
        let drawing = Event::Drawing {
            pitch: 60.0,
            volume: 0.8,
        };
        let heard = recording(&[(0, drawing), (500, drawing)]).finished(Some(900));
        assert!(heard.song().is_empty() && !heard.can_undo());
        let drawn = heard.drawn(&[point(0, 60.0), point(500, 62.0)]);
        assert_eq!(lines(&drawn), [[(0, 60.0), (500, 62.0)]]);
    }

    #[test]
    fn undo_takes_back_the_last_line_or_brings_back_what_was_cleared() {
        let one = Recorder::default().drawn(&[point(0, 60.0), point(900, 60.0)]);
        let two = one.clone().drawn(&[point(2_000, 70.0), point(3_000, 70.0)]);
        assert_eq!(lines(&two).len(), 2);
        assert_eq!(lines(&two.clone().undone()), lines(&one));
        let cleared = two.clone().edited(Change::ClearLines);
        assert!(cleared.song().is_empty());
        assert_eq!(cleared.undone().song(), two.song());
    }

    #[test]
    fn rubbing_where_nothing_is_leaves_nothing_to_undo() {
        let nothing = Recorder::default()
            .edited(Change::Erase { from: 0, to: 500 })
            .edited(Change::ClearLines)
            .drawn(&[]);
        assert!(!nothing.can_undo());
    }

    #[test]
    fn a_song_with_lines_opens_the_same_and_a_broken_line_is_refused() {
        let song = Recorder::default()
            .drawn(&[point(0, 60.0), point(3_840, 60.0)])
            .to_save();
        let text = serde_json::to_string(&song).expect("text");
        let read = |text: &str| serde_json::from_str::<Song>(text).expect("a song");
        assert_eq!(read(&text), song);
        for (whole, broken) in [
            ("\"at\":0", "\"at\":-1"),
            ("\"at\":3840", "\"at\":0"),
            ("60.0", "500.0"),
        ] {
            assert!(text.contains(whole));
            assert!(!read(&text.replace(whole, broken)).is_sound());
        }
    }

    #[test]
    fn a_song_without_lines_is_written_as_before() {
        let song = recording(&[(0, on(60)), (10, off(60))]).to_save();
        let text = serde_json::to_string(&song).expect("text");
        assert!(!text.contains("lines"));
        assert_eq!(serde_json::from_str::<Song>(&text).expect("a song"), song);
    }

    fn arrange(recorder: Recorder, how: Arrange) -> Recorder {
        recorder.edited(Change::Arrange { how })
    }

    /// Two notes in a part that is played twice, open where it is only for the second place.
    fn only_here() -> Recorder {
        let first = recording(&[(0, on(60)), (10, off(60))]).finished(None);
        let twice = arrange(first, Arrange::Again { section: 0 });
        arrange(twice, Arrange::Here { place: 1 })
    }

    fn layers_in_each(recorder: &Recorder) -> Vec<usize> {
        let song = recorder.song();
        let after = song.after.iter().map(|section| section.layers.len());
        let before = song.before.iter().map(|section| section.layers.len());
        before.chain([song.layers.len()]).chain(after).collect()
    }

    #[test]
    fn what_is_played_drawn_or_sung_everywhere_is_in_the_different_place_too() {
        let there = arrange(only_here().edited(STEP_ON), Arrange::Everywhere);
        let played = played(
            there.started(),
            &[(0, on(70)), (10, off(70)), (20, on(72)), (30, off(72))],
        );
        assert_eq!(layers_in_each(&played), [2, 2]);
        assert_eq!(played.song().after[0].layers[1].notes.len(), 2);
        let sung = played.clone().finished(None).with_take(Take {
            id: 1,
            ticks: BAR,
            sample_rate: 48_000,
            sound: Arc::from([]),
        });
        let drawn = sung.drawn(&[point(0, 60.0), point(900, 60.0)]);
        assert_eq!(layers_in_each(&drawn), [4, 4]);
        let back = (0..3).fold(drawn, |recorder, _| recorder.undone());
        assert_eq!(layers_in_each(&back), [1, 1]);
        assert!(back.song().after[0].steps[1][0].is_some());
        assert!(back.song().steps[1][0].is_none());
    }

    #[test]
    fn what_is_recorded_only_here_is_heard_only_here_and_one_undo_takes_it_back() {
        let here = only_here();
        let recorded = played(here.clone().started(), &[(0, on(70)), (10, off(70))]).finished(None);
        assert_eq!(layers_in_each(&recorded), [1, 2]);
        assert_eq!(recorded.undone().song(), here.song());
    }

    #[test]
    fn only_here_is_undone_as_one_change_and_opening_the_usual_one_is_none() {
        let here = only_here();
        let before = here.clone().undone();
        assert!(!before.song().has_only_here());
        assert_eq!(before.song().order.len(), 2);
        let changed = here.edited(STEP_ON);
        let there = arrange(changed.clone(), Arrange::Everywhere);
        assert_eq!(there.song().open(), 0);
        assert_eq!(there.before.len(), changed.before.len());
        let as_elsewhere = arrange(changed.clone(), Arrange::AsElsewhere);
        assert!(!as_elsewhere.song().has_only_here());
        assert_eq!(as_elsewhere.undone().song(), changed.song());
    }

    #[test]
    fn while_it_records_the_place_stays_as_it_is() {
        let recording = only_here().started();
        for how in [
            Arrange::Everywhere,
            Arrange::AsElsewhere,
            Arrange::Here { place: 0 },
        ] {
            let next = arrange(recording.clone(), how);
            assert!(Arc::ptr_eq(next.song(), recording.song()));
        }
    }

    #[derive(Clone, Debug)]
    enum Act {
        Edit(Change),
        Undo,
        Start,
        Finish(i64),
        Pause(i64),
        Resume,
        Play(i64, Event),
        Draw(Vec<Point>),
        Copy(Span),
        Paste(Track, i64),
    }

    const CUTOFF: SweepDial = SweepDial::Shape {
        dial: ShapeDial::Cutoff,
    };

    fn filter(value: f32) -> Event {
        turned(0, CUTOFF, value)
    }

    fn echo(value: f32) -> Event {
        let dial = EffectDial::Echo;
        turned(0, SweepDial::Effect { dial }, value)
    }

    /// The points of every move, by the layer they are in.
    fn moves(recorder: &Recorder) -> Vec<(usize, Vec<(i64, f32)>)> {
        let layers = recorder.song().layers.iter().enumerate();
        let of = |sweep: &deck_core::Sweep| {
            let points = sweep.points().iter();
            points.map(|point| (point.at, point.value)).collect()
        };
        layers
            .filter_map(|(at, layer)| Some((at, of(layer.sweep.as_ref()?))))
            .collect()
    }

    /// Records two bars, with a layer of one note already there.
    fn with_a_note() -> Recorder {
        played(in_two_bars().started(), &[(0, on(60)), (200, off(60))])
            .finished(Some(300))
            .started()
    }

    #[test]
    fn a_move_in_the_first_recording_is_as_long_as_the_loop_and_nothing_turned_is_lost() {
        let bars = |turns: &[(i64, f32)], end| {
            let turns: Vec<_> = turns.iter().map(|&(at, v)| (at, filter(v))).collect();
            let begun = recording(&[(0, on(60)), (200, off(60))]);
            let recorder = played(begun, &turns).finished(Some(end));
            let song = recorder.song();
            let last = moves(&recorder)[0].1.last().copied().unwrap();
            assert_eq!(song.layers[1].bars.unwrap_or(song.bars), song.bars);
            (song.bars, last)
        };
        let late = BAR + BAR / 4;
        assert_eq!(bars(&[(0, 0.9), (BAR / 2, 0.3)], BAR), (1, (BAR / 2, 0.3)));
        // Record was pressed nearest to one bar, but the knob still turned after that.
        assert_eq!(bars(&[(BAR, 0.9), (late, 0.3)], late), (2, (late, 0.3)));
    }

    #[test]
    fn undo_in_the_first_recording_takes_the_move_back_before_the_note() {
        let begun = recording(&[(0, on(60)), (200, off(60))]);
        let recorder = played(begun, &[(400, filter(0.8)), (440, filter(0.3))]);
        let note = recorder.clone().undone();
        assert!(moves(&note).is_empty() && note.is_first_loop());
        assert_eq!(times(&note), [vec![(0, 200)]]);
        let recorder = recorder.finished(Some(BAR));
        assert_eq!(moves(&recorder).len(), 1);
        assert!(recorder.undone().song().is_empty());
    }

    #[test]
    fn a_knob_that_is_turned_while_recording_is_a_layer_and_one_undo() {
        // Every step of a MIDI knob is a little further.
        let turn: Vec<_> = (0..=60)
            .map(|n| (n * 100, filter(1.0 - n as f32 / 100.0)))
            .collect();
        let recorder = played(with_a_note(), &turn);
        assert_eq!(recorder.song().layers.len(), 2);
        let recorder = recorder.finished(Some(7_000));
        let all = moves(&recorder);
        assert_eq!(all.len(), 1);
        let (layer, points) = &all[0];
        assert_eq!(*layer, 1);
        assert!(points.len() < 6, "it has stairs: {points:?}");
        let last = points.last().copied().unwrap();
        assert_eq!(last.0, 6_000);
        assert!((points[0].1 - 1.0).abs() < 0.01 && (last.1 - 0.4).abs() < 0.01);
        let undone = recorder.undone();
        assert_eq!(undone.song().layers.len(), 1);
        assert_eq!(moves(&undone).len(), 0);
    }

    #[test]
    fn a_knob_is_only_kept_while_it_records() {
        let turn = [(100, filter(0.9)), (200, filter(0.5))];
        let not = vec![
            played(with_a_note().finished(None), &turn),
            played(with_a_note().paused(), &turn),
            played(with_a_note(), &[(-900, filter(0.5)), (-300, filter(0.2))]),
            // A touch, and a knob of a sound that is not in this part.
            played(with_a_note(), &[(100, filter(0.99)), (200, filter(1.0))]),
            played(with_a_note(), &[(100, turned(5, CUTOFF, 0.2))]),
            played(recording(&[]), &turn),
        ];
        for (at, recorder) in not.into_iter().enumerate() {
            let layers = recorder.song().layers.len();
            assert!(moves(&recorder).is_empty(), "number {at}");
            assert_eq!(recorder.finished(Some(400)).song().layers.len(), layers);
        }
        assert_eq!(moves(&played(with_a_note(), &turn)).len(), 1);
    }

    #[test]
    fn a_knob_that_picks_from_a_list_makes_no_move() {
        let speech = (0_u8..)
            .zip(&deck_core::SOUNDS)
            .find(|(_, sound)| sound.name == "Robot voice")
            .map(|(sound, _)| Event::Sound { part: 0, sound })
            .unwrap();
        let knob = |knob, value| turned(0, SweepDial::Knob { knob }, value);
        let turn = |knob_nr| {
            let begin = [(0, speech), (0, on(60))];
            let turn = [(100, knob(knob_nr, 0.1)), (200, knob(knob_nr, 0.9))];
            moves(&played(recording(&begin), &turn)).len()
        };
        assert_eq!([turn(0), turn(1)], [0, 1]);
    }

    #[test]
    fn a_held_note_is_enough_for_a_move_and_both_are_there_afterwards() {
        let recorder = recording(&[
            (0, on(60)),
            (100, filter(0.8)),
            (900, filter(0.3)),
            (1_000, off(60)),
        ])
        .finished(Some(1_100));
        assert_eq!(recorder.song().layers.len(), 2);
        assert_eq!(moves(&recorder).len(), 1);
        let notes = recorder.song().layers.iter().map(|it| it.notes.len());
        assert_eq!(notes.sum::<usize>(), 1);
        let undone = recorder.undone();
        assert!(undone.song().is_empty() && !undone.can_undo());
    }

    #[test]
    fn undo_while_recording_takes_back_a_whole_turn_and_not_a_step_of_it() {
        let recorder = with_a_note();
        let recorder = played(
            recorder,
            &[
                (100, filter(0.97)),
                (140, filter(0.8)),
                (180, filter(0.6)),
                // A while later, and far from there.
                (3_000, filter(0.2)),
                (3_040, filter(0.1)),
            ],
        );
        let second = moves(&recorder);
        let first = recorder.undone();
        assert_ne!(moves(&first), second);
        assert_eq!(moves(&first)[0].1.last().map(|it| it.0), Some(180));
        let none = first.undone();
        assert_eq!(moves(&none).len(), 0);
        assert_eq!(none.song().layers.len(), 1);
        // And a note after that goes into a layer of its own.
        let next = played(none, &[(4_000, on(62)), (4_100, off(62))]);
        assert_eq!(times(&next), [vec![(0, 200)], vec![(4_000, 100)]]);
    }

    #[test]
    fn a_move_goes_on_while_its_part_plays_again() {
        let times = Arrange::Times { place: 0, times: 2 };
        let twice = with_a_note().finished(None);
        let twice = twice.edited(Change::Arrange { how: times }).started();
        let bar = |n: i64| n * BAR / 2;
        let turn: Vec<_> = (0..8)
            .map(|n| (bar(n), filter(1.0 - n as f32 * 0.04)))
            .collect();
        let recorder = played(twice, &turn).finished(Some(BAR * 4));
        assert_eq!(recorder.song().layers[1].bars, Some(4));
        assert_eq!(moves(&recorder)[0].1.last().map(|it| it.0), Some(bar(7)));
    }

    #[test]
    fn an_effect_goes_back_to_where_it_was_and_only_its_part_has_the_move() {
        let edit = |value| Change::Effect {
            dial: EffectDial::Echo,
            value,
        };
        let recorder = Recorder::default().edited(edit(0.1)).started();
        // The window turns it, and the deck says a little later when that was.
        let recorder = [(0, 0.2), (400, 0.4), (800, 0.6)]
            .into_iter()
            .fold(recorder, |recorder, (at, value)| {
                recorder.edited(edit(value)).heard(Some(at), echo(value))
            });
        assert_eq!(recorder.song().effects.echo, 0.6);
        let recorder = recorder.finished(Some(1_000));
        assert_eq!(recorder.song().effects.echo, 0.1);
        let all = moves(&recorder);
        assert_eq!(all[0].1.first().map(|it| it.1), Some(0.2));
        assert_eq!(all[0].1.last().map(|it| it.1), Some(0.6));
        let undone = recorder.undone();
        assert_eq!(
            (undone.song().layers.len(), undone.song().effects.echo),
            (0, 0.1)
        );
    }

    #[test]
    fn undo_while_recording_puts_an_effect_back_when_its_move_is_gone() {
        let edit = |value| Change::Effect {
            dial: EffectDial::Echo,
            value,
        };
        let turned = |recorder: Recorder, turn: &[(i64, f32)]| {
            turn.iter().fold(recorder, |recorder, &(at, value)| {
                recorder.edited(edit(value)).heard(Some(at), echo(value))
            })
        };
        let echo_of = |recorder: &Recorder| recorder.song().effects.echo;
        let start = || Recorder::default().edited(edit(0.1)).started();
        let first = [(200, 0.2), (240, 0.4), (280, 0.6)];
        // As the first thing that is recorded, and after a note.
        for recorder in [start(), played(start(), &[(0, on(60)), (100, off(60))])] {
            let undone = turned(recorder, &first).undone();
            assert_eq!((moves(&undone).len(), echo_of(&undone)), (0, 0.1));
            assert_eq!(echo_of(&undone.clone().finished(Some(1_000))), 0.1);
            // The next turn begins there again.
            let again = turned(undone, &first).finished(Some(1_000));
            assert_eq!((moves(&again).len(), echo_of(&again)), (1, 0.1));
        }
        // Its first turn is still there after one undo.
        let twice = turned(turned(start(), &first), &[(4_000, 0.9), (4_040, 1.0)]);
        let once = twice.undone();
        assert_eq!((moves(&once).len(), echo_of(&once)), (1, 1.0));
        assert_eq!(echo_of(&once.undone()), 0.1);
    }

    #[test]
    fn a_move_from_here_to_there_waits_for_a_recording() {
        let slow = Change::Sweep {
            layer: Some(0),
            dial: CUTOFF,
            from: 0.2,
            to: 0.9,
            bars: 2,
        };
        assert_eq!(moves(&with_a_note().edited(slow)).len(), 0);
        let made = with_a_note().finished(None).edited(slow);
        assert_eq!(moves(&made), [(1, vec![(0, 0.2), (BAR * 2, 0.9)])]);
        assert_eq!(moves(&made.undone()).len(), 0);
    }

    fn dials() -> impl Strategy<Value = SweepDial> {
        prop_oneof![
            (0_u8..6).prop_map(|knob| SweepDial::Knob { knob }),
            Just(CUTOFF),
            Just(SweepDial::Effect {
                dial: EffectDial::Echo
            }),
        ]
    }

    fn turned(part: u8, dial: SweepDial, value: f32) -> Event {
        match dial {
            SweepDial::Knob { knob } => Event::Knob { part, knob, value },
            SweepDial::Shape { dial } => Event::Shape { part, dial, value },
            SweepDial::Effect { dial } => Event::Effect { dial, value },
        }
    }

    /// How loud a layer or a beat is, and taking a layer out. Some of the layers are not there.
    fn levels() -> impl Strategy<Value = Change> {
        let layer = proptest::option::of(0_usize..4);
        let value = || prop_oneof![any::<f32>(), 0.0_f32..1.0];
        let slow = (layer.clone(), dials(), value(), value(), any::<u8>());
        prop_oneof![
            slow.prop_map(|(layer, dial, from, to, bars)| Change::Sweep {
                layer,
                dial,
                from,
                to,
                bars
            }),
            any::<f32>().prop_map(|value| Change::Effect {
                dial: EffectDial::Echo,
                value
            }),
            (layer.clone(), any::<bool>()).prop_map(|(layer, muted)| Change::Mute { layer, muted }),
            layer.clone().prop_map(|layer| Change::When {
                layer,
                when: When::LastBar
            }),
            (layer.clone(), prop_oneof![any::<f32>(), 0.0_f32..2.0])
                .prop_map(|(layer, volume)| Change::Loudness { layer, volume }),
            layer.prop_map(|layer| Change::LevelEverywhere { layer }),
            (0_usize..4, prop_oneof![any::<f32>(), 0.0_f32..1.0]).prop_map(|(layer, value)| {
                let dial = StripDial::Reverb;
                Change::Strip { layer, dial, value }
            }),
            (0_usize..4).prop_map(|layer| Change::StripEverywhere { layer }),
            (0_usize..4).prop_map(|layer| Change::RemoveLayer { layer }),
            (0_usize..4).prop_map(|layer| Change::Split { layer }),
            (0_usize..4, proptest::option::of(any::<u8>()))
                .prop_map(|(layer, bars)| Change::Round { layer, bars }),
        ]
    }

    fn arranging() -> impl Strategy<Value = Arrange> {
        prop_oneof![
            Just(Arrange::Copy),
            Just(Arrange::Times { place: 0, times: 3 }),
            (0_usize..4).prop_map(|section| Arrange::Open { section }),
            (0_usize..4).prop_map(|place| Arrange::Remove { place }),
            (0_usize..4).prop_map(|place| Arrange::Here { place }),
            (0_usize..4).prop_map(|section| Arrange::Again { section }),
            Just(Arrange::Everywhere),
            Just(Arrange::AsElsewhere),
            (0_usize..4, 0_usize..4).prop_map(|(from, to)| Arrange::Move { from, to }),
        ]
    }

    fn acts() -> impl Strategy<Value = Vec<Act>> {
        let at = -2 * BAR..20 * BAR;
        let key = (0_u8..20, 0_u8..128);
        let act = prop_oneof![
            (0_u8..20, 0_u8..20, proptest::option::of(any::<u8>()))
                .prop_map(|(part, step, note)| Act::Edit(Change::Step { part, step, note })),
            any::<u8>().prop_map(|bars| Act::Edit(Change::Bars { bars })),
            any::<f32>().prop_map(|tempo| Act::Edit(Change::Tempo { tempo })),
            prop_oneof![any::<f32>(), 0.0_f32..1.0]
                .prop_map(|amount| Act::Edit(Change::Swing { amount })),
            Just(Act::Edit(Change::Clear)),
            Just(Act::Edit(Change::NewLayer)),
            levels().prop_map(Act::Edit),
            (0_usize..3, 0_usize..4, 0_u8..128).prop_map(|(layer, index, note)| {
                let how = NoteChange::Pitch { layer, index, note };
                Act::Edit(Change::Note { how })
            }),
            (0_usize..3, 0_usize..4).prop_map(|(layer, index)| {
                let how = NoteChange::Remove { layer, index };
                Act::Edit(Change::Note { how })
            }),
            (0_usize..3, at.clone(), 0_u8..20, 0_u8..128).prop_map(|(layer, at, part, note)| {
                let how = NoteChange::Add {
                    layer,
                    at,
                    length: STEP,
                    part,
                    note,
                };
                Act::Edit(Change::Note { how })
            }),
            (0_usize..3, at.clone(), at.clone(), any::<i8>()).prop_map(|(layer, from, to, by)| {
                let track = Track::Layer { layer };
                let span = Span { track, from, to };
                let how = match by {
                    100.. => SpanChange::TakeAway { span },
                    _ => SpanChange::Higher { span, by },
                };
                Act::Edit(Change::Notes { how })
            }),
            (0_u8..20, at.clone(), at.clone()).prop_map(|(part, from, to)| {
                let track = Track::Beat { part };
                Act::Copy(Span { track, from, to })
            }),
            (0_usize..3, at.clone()).prop_map(|(layer, at)| Act::Paste(Track::Layer { layer }, at)),
            any::<f32>().prop_map(|value| {
                let dial = MixDial::Fade;
                Act::Edit(Change::Mix { dial, value })
            }),
            (0_usize..4).prop_map(|layer| {
                let source = Source::Layer { layer };
                Act::Edit(to(source, SoundGroup::One, Speakers::Left))
            }),
            arranging().prop_map(|how| Act::Edit(Change::Arrange { how })),
            Just(Act::Undo),
            Just(Act::Start),
            at.clone().prop_map(Act::Finish),
            at.clone().prop_map(Act::Pause),
            Just(Act::Resume),
            (at.clone(), key.clone(), 0.0_f32..2.0).prop_map(|(at, (part, note), velocity)| {
                Act::Play(
                    at,
                    Event::NoteOn {
                        part,
                        note,
                        velocity,
                    },
                )
            }),
            (at.clone(), key)
                .prop_map(|(at, (part, note))| Act::Play(at, Event::NoteOff { part, note })),
            (
                at.clone(),
                0_u8..3,
                dials(),
                prop_oneof![any::<f32>(), 0.0_f32..1.0]
            )
                .prop_map(|(at, part, dial, value)| Act::Play(at, turned(part, dial, value))),
            (at.clone(), any::<f32>(), -0.5_f32..1.5)
                .prop_map(|(at, pitch, volume)| Act::Play(at, Event::Theremin { pitch, volume })),
            (at.clone(), at.clone()).prop_map(|(from, to)| Act::Edit(Change::Erase { from, to })),
            Just(Act::Edit(Change::ClearLines)),
            proptest::collection::vec((at, 0.0_f32..130.0, 0.0_f32..1.0), 0..9).prop_map(
                |stroke| {
                    let point = |(at, pitch, volume)| Point { at, pitch, volume };
                    Act::Draw(stroke.into_iter().map(point).collect())
                }
            ),
        ];
        proptest::collection::vec(act, 0..60)
    }

    fn done(recorder: Recorder, act: &Act) -> Recorder {
        match act {
            Act::Edit(change) => recorder.edited(*change),
            Act::Undo => recorder.undone(),
            Act::Start => recorder.started(),
            Act::Finish(at) => recorder.finished(Some(*at)),
            Act::Pause(at) => recorder.let_go(Some(*at)).paused(),
            Act::Resume => recorder.resumed(),
            Act::Play(at, event) => recorder.heard(Some(*at), *event),
            Act::Draw(stroke) => recorder.drawn(stroke),
            Act::Copy(span) => recorder.copied(*span),
            Act::Paste(track, at) => recorder.pasted(*track, *at),
        }
    }

    const STEP_ON: Change = Change::Step {
        part: 1,
        step: 0,
        note: Some(40),
    };

    proptest! {
        #[test]
        fn whatever_is_done_the_song_can_be_played_and_undone(acts in acts()) {
            let recorder = acts.iter().fold(Recorder::default(), done);
            let saved = recorder.to_save();
            prop_assert!(saved.is_sound());
            let text = serde_json::to_string(&saved).expect("text");
            prop_assert_eq!(serde_json::from_str::<Song>(&text).expect("a song"), saved);
            // While it records, undo stays in the part that is open.
            let first = (0..MOST_UNDOS).fold(recorder.finished(None), |recorder, _| recorder.undone());
            prop_assert!(first.song().is_empty());
            prop_assert!(!first.can_undo());
        }

        #[test]
        fn undo_only_goes_back_to_songs_that_were_there_and_in_their_order(acts in acts()) {
            let mut now = Recorder::default().edited(STEP_ON);
            let mut were = vec![now.song().clone()];
            for act in acts.iter().filter(|act| !matches!(act, Act::Undo | Act::Start)) {
                now = done(now, act);
                were.push(now.song().clone());
            }
            let mut left = were.as_slice();
            while now.can_undo() {
                now = now.undone();
                // The sliders and the speed stay as they are.
                let is_it = |old: &Arc<Song>| now.as_now(old) == *now.song();
                let at = left.iter().rposition(is_it);
                prop_assert!(at.is_some() || now.song().is_empty());
                left = &left[..at.unwrap_or_default()];
            }
        }
    }
}
