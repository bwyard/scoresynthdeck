use crate::deck::{Heard, finish};
use crate::effects::{Effects, SILENT};
use crate::ending::{Closing, Door, EndingKind, Riser};
use crate::mix::{Frame, Gain, GroupGains, Route, add, middle};
use crate::mixer::has;
use crate::movement::Clock;
use crate::pull::Ahead;
use crate::racks::Rigged;
use crate::sections::Round;
use crate::song::{BAR, BEAT, Layer, Note, STEP, Song};
use crate::span::Track;
use crate::strand::{Seams, Strand, Strands};
use crate::sweep::{Grabs, Sounding, SweepDial, Turning};
use crate::swing::Swing;
use crate::synth::{BLOCK, Event, PARTS, Part, Press, Synth};
use crate::table::{Asked, Lanes, Table};
use crate::theremin::Theremin;
use std::sync::Arc;

const LONGEST_TAIL_SECONDS: usize = 8;
/// Echoes of a slow song take longer to die away.
const LONGEST_EFFECT_SECONDS: usize = 30;
/// A loop of boxes can hold on for longer still.
const LONGEST_RIG_SECONDS: usize = 60;
/// What still sounds at the end of those is faded out.
const LAST_FADE_SECONDS: usize = 3;

/// After a song stopped, its effects stay where a move had them for so long, because its echoes are still heard.
const EFFECTS_STAY_SECONDS: f32 = 10.0;

/// How much is heard of both places around a change. After the last place comes one empty bar.
const AROUND: i64 = 2 * BAR;
const REST: i64 = BAR;
/// More than two hands play within one step.
const MOST_AHEAD: usize = 32;

/// What a beat of the click sounds like.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Beat {
    First,
    Other,
}

/// What goes round, so that it is known again in a song that was changed.
#[derive(Clone, Copy, Debug, PartialEq)]
enum What {
    /// Its number in the order. A song that is only one loop has none.
    Place(Option<u32>),
    Section(usize),
}

#[derive(Clone, Copy, Debug)]
struct Going {
    what: What,
    length: i64,
    began: i64,
}

/// The speed of another device, in beats per minute. It is heard instead of the one of the song, which stays.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Led {
    /// How fast it goes now, so that both stay together.
    pub speed: f64,
    /// The speed without that. An echo keeps to this one.
    pub tempo: f32,
}

/// Where it is in the whole song.
#[derive(Clone, Copy, Debug)]
struct Spot {
    place: usize,
    /// The tick at which this place began.
    began: i64,
}

/// The loop was made shorter while it played further on. Until the end of that bar it goes on as it was.
#[derive(Clone, Copy, Debug)]
struct Tail {
    /// The tick at which it goes round.
    until: i64,
    bars: u8,
    /// How often it went round by then, in the place where it is.
    rounds: i64,
}

impl Tail {
    fn length(self) -> i64 {
        i64::from(self.bars) * BAR
    }

    fn began(self) -> i64 {
        self.until - self.rounds * self.length()
    }
}

/// Plays the open part of a song round and round, or the whole song once, with voices of its own.
#[derive(Debug)]
pub(crate) struct Player {
    synth: Synth,
    /// Plays the lines.
    theremin: Theremin,
    /// Where the line goes that played last.
    line: Route,
    line_gain: Gain,
    line_strand: Strand,
    takes: GroupGains,
    strands: Strands,
    song: Arc<Song>,
    /// Ticks since the loop first began. Below zero while it counts in.
    now: Option<f64>,
    /// The next tick that something can begin at, as it is written in the song. With swing that is not when it
    /// is heard. It only goes on, so that no note is lost or comes twice when the swing changes meanwhile.
    due: i64,
    /// Nothing while the open part goes round.
    spot: Option<Spot>,
    /// The place whose end goes round, together with the begin of the next one.
    around: Option<usize>,
    /// The place that begins at the next bar.
    waiting: Option<usize>,
    /// The part that goes round since that, until the song has it open too.
    section: Option<usize>,
    /// The tick at which it began to go round.
    origin: i64,
    tail: Option<Tail>,
    /// The tick at which it began to play.
    first: i64,
    /// The only thing that is heard of the open part, while that goes round.
    only: Option<Track>,
    /// Notes that a hand played already, a little before the song comes to them.
    ahead: [Option<Ahead>; MOST_AHEAD],
    /// The tick from which nothing begins any more. A file has one.
    end: i64,
    block_seconds: f32,
    blocks_per_minute: f64,
    /// How much faster it goes than the song says. At 1 it changes nothing.
    push: f32,
    seams: Seams,
    /// Closes for a silence or a fade at the end of a place.
    door: Door,
    /// How it was when it stopped. What went away does not come back then.
    stopped_at: Option<Closing>,
    riser: Riser,
    riser_gain: Gain,
    led: Option<Led>,
    /// The knobs that somebody turned while it played.
    grabs: Grabs,
    /// Where moves had the effects when it stopped, and for how many seconds more they stay there.
    left: Option<(Effects, f32)>,
}

impl Player {
    pub fn new(sample_rate: u32, song: Arc<Song>) -> Self {
        let mut synth = Synth::new(sample_rate, song.first());
        synth.follow(&song);
        synth.set_mixer(song.mixer);
        Self {
            synth,
            theremin: Theremin::new(sample_rate),
            line: Route::default(),
            line_gain: Gain::default(),
            line_strand: Strand::default(),
            takes: GroupGains::default(),
            strands: Strands::new(),
            song,
            now: None,
            due: 0,
            spot: None,
            around: None,
            waiting: None,
            section: None,
            origin: 0,
            tail: None,
            first: 0,
            only: None,
            ahead: [None; MOST_AHEAD],
            end: i64::MAX,
            block_seconds: BLOCK as f32 / sample_rate as f32,
            blocks_per_minute: f64::from(sample_rate) * 60.0 / BLOCK as f64,
            push: 1.0,
            seams: Seams::default(),
            door: Door::new(sample_rate),
            stopped_at: None,
            riser: Riser::new(sample_rate),
            riser_gain: Gain::default(),
            led: None,
            grabs: Grabs::NONE,
            left: None,
        }
    }

    /// Goes at the speed of another device from now on, or at its own. It goes on from where it is.
    pub fn follow(&mut self, led: Option<Led>) {
        self.led = led.filter(|led| led.speed.is_finite() && led.speed > 0.0);
    }

    pub fn led(&self) -> Option<Led> {
        self.led
    }

    /// Where it is, in ticks since the open part first began to go round.
    pub fn position(&self) -> Option<i64> {
        self.now.map(|now| now as i64 - self.origin)
    }

    /// Leaves this note out when the song comes to it for the first time.
    pub fn pass_once(&mut self, ahead: Ahead) {
        let now = self.position().unwrap_or(i64::MAX);
        let is_free = |place: &&mut Option<Ahead>| place.is_none_or(|it| it.at < now);
        if let Some(place) = self.ahead.iter_mut().find(is_free) {
            *place = Some(ahead);
        }
    }

    pub fn origin(&self) -> i64 {
        self.origin
    }

    pub fn waiting(&self) -> Option<usize> {
        self.waiting
    }

    pub fn push(&self) -> f32 {
        self.push
    }

    /// Goes a little faster or slower than the song says, unless another device leads. Echoes stay as they are.
    pub fn set_push(&mut self, push: f32) {
        self.push = push;
    }

    /// The tick of the next bar, while it plays.
    pub fn next_bar(&self) -> Option<i64> {
        self.now.map(|_| bar_from(self.due.max(0)))
    }

    /// The tick at which the whole song is over, once it is at its last place. A part that goes round has no end,
    /// and neither has a place that another one waits for.
    pub fn end_of_song(&self) -> Option<i64> {
        let Spot { place, began } = self.spot?;
        let goes_on = self.song.place(place + 1).is_some();
        if goes_on || self.around.is_some() || self.waiting.is_some() {
            return None;
        }
        Some(began + bar_from(self.heard_of(place).max(self.due - began)))
    }

    /// How many whole blocks come before the one with this tick, when they are fewer than `most`.
    pub fn blocks_before(&self, tick: i64, most: usize) -> Option<usize> {
        let ticks = self.ticks_per_block();
        let blocks = std::iter::successors(self.now, |now| Some(now + ticks));
        blocks
            .take(most)
            .position(|now| self.song.swing.written(now + ticks).ceil() as i64 > tick)
    }

    /// Forgets the song and all that sounds of it, and is as good as new.
    pub fn rest(&mut self, nobody: &Arc<Song>) {
        self.stop();
        self.synth.clear();
        self.theremin.clear();
        self.riser.clear();
        self.door.open();
        self.line = Route::default();
        self.line_gain = Gain::default();
        self.riser_gain = Gain::default();
        self.takes = GroupGains::default();
        self.stopped_at = None;
        self.only = None;
        self.push = 1.0;
        self.led = None;
        self.seams = Seams::default();
        self.line_strand = Strand::default();
        self.strands.clear();
        self.set_song(Arc::clone(nobody));
    }

    /// Takes the song of another one, and how that is played. It takes nothing that sounds.
    pub fn play_as(&mut self, other: &Self) {
        self.synth.play_parts_of(&other.synth);
        self.set_song(Arc::clone(&other.song));
        self.only = other.only;
        self.push = other.push;
        self.led = other.led;
    }

    /// Lets this place begin at the next bar, or takes that back. While nothing plays it is there at once, and
    /// then this gives it.
    pub fn go_on_at(&mut self, place: Option<usize>) -> Option<usize> {
        let place = place.filter(|place| self.song.place(*place).is_some());
        if place.is_none() {
            self.section = None;
        }
        self.waiting = place.filter(|_| self.now.is_some());
        place.filter(|_| self.now.is_none())
    }

    /// Goes on with the place that waited, when a bar begins.
    fn arrive(&mut self, tick: i64, heard: &mut impl FnMut(Heard)) {
        if tick < 0 || tick % BAR != 0 {
            return;
        }
        let Some(place) = self.waiting.take() else {
            return;
        };
        self.seams.cut();
        if self.around.is_some() {
            self.around = Some(place);
            self.synth.apply(Event::AllOff);
            self.go_to(self.before_end(place, tick), heard);
        } else if self.spot.is_some() {
            self.go_to(Spot { place, began: tick }, heard);
        } else {
            self.section = self.song.place(place).map(|place| place.section);
            self.origin = tick;
        }
        heard(Heard::Arrived { place });
    }

    /// Ends all that sounds. What comes next in the song still plays.
    pub fn cut(&mut self) {
        self.synth.cut();
        self.theremin.cut();
    }

    pub fn asked(&self) -> Asked {
        let tempo = self.led.map_or(self.song.tempo, |led| led.tempo);
        let left = || self.left.map_or(self.song.effects, |(effects, _)| effects);
        let effects = self.swept_effects().unwrap_or_else(left);
        Asked::of(effects, self.song.mixer, tempo)
    }

    /// The effects made of boxes, as the song has them. They are large, so this is not for every block.
    pub fn rigged(&self) -> Rigged {
        let tempo = self.led.map_or(self.song.tempo, |led| led.tempo);
        Rigged::of(&self.song, tempo)
    }

    /// Where the moves have the effects now, if there are any.
    fn swept_effects(&self) -> Option<Effects> {
        let hand = (&self.grabs, self.synth.parts());
        let turning = turning(self.round()?, self.now?, hand);
        let mut all = turning.effects().peekable();
        all.peek()?;
        Some(all.fold(self.song.effects, |now, (dial, value)| {
            now.with(dial, value)
        }))
    }

    /// Lets the effects stay a while where a move had them.
    fn keep_effects(&mut self) {
        self.left = if self.now.is_some() {
            self.swept_effects()
                .map(|effects| (effects, EFFECTS_STAY_SECONDS))
        } else {
            self.left
                .map(|(effects, seconds)| (effects, seconds - self.block_seconds))
                .filter(|(_, seconds)| *seconds > 0.0)
        };
    }

    /// Turns the knobs of what sounds. What rings out of another part stays as it was.
    fn sweep(&mut self, now: f64) {
        let (own, parts) = (self.own(), *self.synth.parts());
        let Some(round) = round_at(&self.song, (self.spot, self.tail), self.only, own) else {
            return;
        };
        let place = self.spot.and_then(|spot| self.song.place(spot.place));
        let section = place.map_or(own.0, |place| place.section);
        let turning = turning(round, now, (&self.grabs, &parts));
        self.synth.sweep(|press, voice| {
            let (_, layer) = press.from.filter(|(from, _)| *from == section)?;
            Some(turning.of(Sounding {
                part: press.part,
                voice,
                is_step: layer.is_none(),
            }))
        });
    }

    /// A hand keeps its knob for a while, and a stopped song gives its effects back to it.
    fn grab(&mut self, event: Event) {
        let (part, dial, value) = match event {
            Event::Knob { part, knob, value } => (part, SweepDial::Knob { knob }, value),
            Event::Shape { part, dial, value } => (part, SweepDial::Shape { dial }, value),
            Event::Effect { dial, value } => (0, SweepDial::Effect { dial }, value),
            _ => return,
        };
        match self.now {
            Some(now) => self.grabs.grab(part, dial, value, now),
            None if matches!(event, Event::Effect { .. }) => self.left = None,
            None => {}
        }
    }

    /// Where the song is now, how much of it goes by in a block, and how it swings.
    pub fn ticks(&self) -> (Option<f64>, f64, Swing) {
        (self.now, self.ticks_per_block(), self.song.swing)
    }

    /// The same in beats, for what moves by itself.
    pub fn clock(&self) -> Clock {
        let (now, ticks, _) = self.ticks();
        Clock {
            beat: now.map(|now| now / BEAT as f64),
            beats_per_block: ticks / BEAT as f64,
        }
    }

    /// Goes on with a song that was changed. When what goes round has another length now, it does not jump: it
    /// goes on from the same moment of it, or plays the bar to its end when that moment is outside.
    pub fn set_song(&mut self, song: Arc<Song>) -> Option<usize> {
        let was = self.going(self.tail);
        let place = self.close(song);
        if let Some((was, now)) = was.zip(self.going(None)) {
            self.keep_moment(was, now);
        }
        place
    }

    /// What goes round, how long that is, and since when.
    fn going(&self, tail: Option<Tail>) -> Option<Going> {
        self.now?;
        let (round, began) = round_at(&self.song, (self.spot, tail), self.only, self.own())?;
        let what = match self.spot {
            Some(spot) => What::Place(self.song.order.get(spot.place).map(|place| place.id)),
            None => What::Section(self.own().0),
        };
        Some(Going {
            what,
            length: round.length(),
            began,
        })
    }

    fn keep_moment(&mut self, was: Going, now: Going) {
        // It can be as long as its tail again.
        let is_same = self.tail.is_none() && now.length == was.length;
        if now.what != was.what || is_same {
            return;
        }
        let passed = self.due - was.began;
        let (rounds, moment) = (passed / was.length, passed % was.length);
        self.tail = None;
        if moment < now.length {
            self.begin_again_from(self.due - rounds * now.length - moment);
            return;
        }
        let until = bar_from(self.due);
        let rounds = rounds + 1;
        self.begin_again_from(until - rounds * now.length);
        self.tail = (until > self.due).then_some(Tail {
            until,
            bars: (bar_from(moment) / BAR) as u8,
            rounds,
        });
    }

    /// Counts from this tick on, as if what goes round had always been as long as it is now.
    fn begin_again_from(&mut self, tick: i64) {
        if let Some(spot) = &mut self.spot {
            spot.began = tick;
            return;
        }
        let later = tick - self.origin;
        self.origin = tick;
        for ahead in self.ahead.iter_mut().flatten() {
            ahead.at -= later;
        }
    }

    /// Goes on with a song that was changed, and goes round at once where that is over. Says where the whole song
    /// is in its order now, when that is another place. When the place that played is gone, the next one goes on
    /// in time from its start.
    pub fn close(&mut self, song: Arc<Song>) -> Option<usize> {
        let old = std::mem::replace(&mut self.song, song);
        self.seams.cut();
        let song = &self.song;
        self.synth.follow(song);
        self.synth.set_mixer(song.mixer);
        if self.section == Some(song.open()) || song.open() != old.open() {
            self.section = None;
        }
        self.waiting = self.waiting.and_then(|place| {
            let (place, is_same) = song.place_from(&old, place);
            is_same.then_some(place)
        });
        let last = song.order.len().saturating_sub(1);
        self.around = self
            .around
            .map(|place| song.place_from(&old, place).0.min(last));
        self.synth
            .send(|press| moved(press, &old, song).unwrap_or(press));
        let (now, spot) = self.now.zip(self.spot)?;
        let (place, is_same) = self.song.place_from(&old, spot.place);
        let bar = (now as i64).div_euclid(BAR) * BAR;
        let began = if is_same { spot.began } else { bar };
        self.spot = Some(Spot { place, began });
        let is_there = self.song.place(place).is_some() || self.around.is_none();
        (is_there && (place != spot.place || !is_same)).then_some(place)
    }

    pub fn set_parts(&mut self, song: &Song) {
        self.synth.set_parts(song.first());
    }

    pub fn apply(&mut self, event: Event) {
        self.grab(event);
        self.synth.apply(event);
    }

    /// Begins, with the whole song or with only the part that is open.
    pub fn run(&mut self, count_in: bool, is_whole: bool) {
        self.stop();
        self.begin_anew();
        self.around = None;
        self.spot = is_whole.then_some(Spot { place: 0, began: 0 });
        self.first = 0;
        self.begin_at(if count_in { -BAR } else { 0 });
    }

    /// Begins somewhere in the open part, or in a place of the whole song. Notes that began before it are
    /// not heard.
    pub fn run_from(&mut self, from: i64, place: Option<usize>) {
        self.stop();
        self.begin_anew();
        self.around = None;
        self.spot = place
            .filter(|place| self.song.place(*place).is_some())
            .map(|place| Spot {
                place,
                began: self.song.began(place),
            });
        let (length, began) = self
            .round()
            .map_or((1, 0), |(round, began)| (round.whole(), began));
        self.first = began + from.clamp(0, length - 1);
        self.begin_at(self.first);
    }

    /// This is where it is written, and not where it is heard.
    fn begin_at(&mut self, tick: i64) {
        self.grabs = Grabs::NONE;
        self.synth.begin_song();
        self.due = tick;
        self.now = Some(self.song.swing.heard(tick as f64));
    }

    /// Begins a little before the end of this place, and comes back there after the begin of the next one.
    pub fn run_around(&mut self, place: usize) {
        self.stop();
        self.begin_anew();
        let place = place.min(self.song.order.len().saturating_sub(1));
        self.around = Some(place);
        self.spot = Some(self.before_end(place, 0));
        self.first = 0;
        self.begin_at(0);
    }

    /// At this tick it is a little before the end of the place.
    fn before_end(&self, place: usize, tick: i64) -> Spot {
        let span = self.song.place(place).map_or(0, |it| self.song.span(it));
        let began = tick - (span - AROUND).max(0);
        Spot { place, began }
    }

    /// Plays only one layer or one beat of the open part from now on, or everything again.
    pub fn play_only(&mut self, only: Option<Track>) {
        self.only = only;
        self.seams.cut();
    }

    /// After a silence or a fade, nothing of what went away comes back.
    fn begin_anew(&mut self) {
        self.stopped_at = None;
        if self.door.open() {
            self.synth.cut();
            self.theremin.cut();
            self.seams.forget();
        }
    }

    /// Where the ending of this place is, at a moment of the whole song.
    fn closing(&self, now: f64) -> Option<Closing> {
        let Spot { place, began } = self.spot?;
        self.song.closing(place, now - began as f64)
    }

    pub fn stop(&mut self) {
        if let Some(now) = self.now {
            self.stopped_at = self.closing(now);
        }
        self.now = None;
        self.waiting = None;
        self.section = None;
        self.origin = 0;
        self.tail = None;
        self.ahead = [None; MOST_AHEAD];
        self.seams.cut();
        self.synth.apply(Event::AllOff);
    }

    /// The next block, and whether a beat began.
    pub fn render(&mut self, heard: &mut impl FnMut(Heard)) -> (Lanes, Option<Beat>) {
        let levels = self.song.mix.levels;
        let now = self.now;
        let clock = self.clock();
        self.keep_effects();
        let beat = now.and_then(|now| self.advance(now, heard));
        if let Some(now) = now.filter(|_| self.now.is_some()) {
            self.sweep(now);
        }
        let mut song = Lanes {
            beat: now.map(|now| now / BEAT as f64),
            ..Lanes::default()
        };
        self.synth.render_at(Some(clock), levels, &mut song);
        let mut lines = self.takes(now);
        self.follow_the_lines(now);
        let line = self
            .line_gain
            .next(levels.gains(self.line), self.block_seconds);
        let hand = std::array::from_fn(|_| self.theremin.next());
        let mixer = self.song.mixer;
        let strip = (self.line.strip, mixer.way_of(self.line));
        self.line_strand
            .add(hand, line, strip, self.block_seconds, &mut lines);
        let closing = self.now.and_then(|now| self.closing(now));
        let mut door = [0.0; BLOCK];
        let opens = self.door.next(closing.or(self.stopped_at));
        door.iter_mut()
            .zip(opens)
            .for_each(|(door, open)| *door = open);
        song.join(&lines);
        let mut both = song;
        both.opened(&door);
        self.add_rise(closing, &mut both.main);
        (both, beat)
    }

    /// What the microphone recorded.
    fn takes(&mut self, now: Option<f64>) -> Lanes {
        let mut takes = Lanes::default();
        let seconds = self.block_seconds;
        let gain = self.takes.next(self.song.mix.levels, seconds);
        let ticks_per_frame = self.ticks_per_block() / BLOCK as f64;
        let round = round_at(&self.song, (self.spot, self.tail), self.only, self.own());
        if let Some((now, (round, began))) = now.zip(round) {
            let strands = &mut self.strands;
            let mixer = self.song.mixer;
            round.each_take((now - began as f64, ticks_per_frame), |at, route, sound| {
                let gains = (0..BLOCK).map(|frame| gain(route, frame));
                let strip = (route.strip, mixer.way_of(route));
                strands.add(at, sound, gains, strip, seconds, &mut takes);
            });
        }
        self.strands.end();
        self.seams.close(&mut takes);
        takes
    }

    fn add_rise(&mut self, closing: Option<Closing>, mix: &mut [Frame; BLOCK]) {
        let rise = closing.filter(|it| it.kind == EndingKind::Rise);
        if rise.is_none() && self.riser.is_silent() {
            self.riser_gain.restart();
        }
        let mix_now = self.song.mix;
        let gain = self.riser_gain.next(
            mix_now.levels.gains(mix_now.beat.into()),
            self.block_seconds,
        );
        add(mix, self.riser.next(rise.map(|it| it.passed)), gain);
    }

    fn follow_the_lines(&mut self, now: Option<f64>) {
        let hand = now.zip(self.round()).and_then(|(now, (round, began))| {
            let passed = now - began as f64;
            (passed >= 0.0).then(|| round.hand_at(passed))?
        });
        match hand {
            Some((hand, route)) => {
                if self.theremin.is_silent() {
                    self.line_gain.restart();
                    self.line_strand.restart();
                }
                self.line = route;
                self.theremin.follow(hand.pitch, hand.volume);
            }
            None => self.theremin.let_go(),
        }
    }

    /// What goes round now, and the tick at which it began.
    fn round(&self) -> Option<(Round<'_>, i64)> {
        round_at(&self.song, (self.spot, self.tail), self.only, self.own())
    }

    /// What goes round without a spot: which part, and since when.
    fn own(&self) -> (usize, i64) {
        (self.section.unwrap_or(self.song.open()), self.origin)
    }

    /// Goes on to the next place of the whole song when this one is over. After the last one it stops.
    fn walk(&mut self, tick: i64, heard: &mut impl FnMut(Heard)) {
        let Some(spot) = self.spot else {
            return;
        };
        if tick == self.first {
            heard(Heard::Place { place: spot.place });
        }
        // A part that was made shorter still ends with a whole bar.
        if tick < spot.began + self.heard_of(spot.place) || (tick - spot.began) % BAR != 0 {
            return;
        }
        let place = spot.place + 1;
        self.seams.cut();
        if let Some(around) = self.around.filter(|around| *around != spot.place) {
            self.synth.apply(Event::AllOff);
            self.go_to(self.before_end(around, tick), heard);
        } else if self.song.place(place).is_some() {
            self.go_to(Spot { place, began: tick }, heard);
        } else if self.around.is_some() {
            self.stopped_at = self.closing(tick as f64);
            self.synth.apply(Event::AllOff);
            self.spot = Some(Spot { place, began: tick });
        } else {
            // A long note does not sound on after the end.
            self.stop();
            heard(Heard::End);
        }
    }

    fn go_to(&mut self, spot: Spot, heard: &mut impl FnMut(Heard)) {
        self.begin_anew();
        self.spot = Some(spot);
        heard(Heard::Place { place: spot.place });
    }

    /// How long it stays in a place before it goes on, in ticks.
    fn heard_of(&self, place: usize) -> i64 {
        let span = self.song.place(place).map(|place| self.song.span(place));
        match self.around {
            None => span.unwrap_or(0),
            Some(around) if around == place => span.unwrap_or(0),
            Some(_) => span.map_or(REST, |span| span.min(AROUND)),
        }
    }

    pub fn is_silent(&self) -> bool {
        let is_quiet = self.synth.is_silent() && self.theremin.is_silent();
        self.riser.is_silent() && (is_quiet || self.now.is_none() && self.door.is_closed())
    }

    fn ticks_per_block(&self) -> f64 {
        let own = || f64::from(self.song.tempo) * f64::from(self.push);
        let speed = self.led.map_or_else(own, |led| led.speed);
        speed * BEAT as f64 / self.blocks_per_minute
    }

    /// Moves on by one block, and starts what begins in it.
    fn advance(&mut self, now: f64, heard: &mut impl FnMut(Heard)) -> Option<Beat> {
        let ticks_per_block = self.ticks_per_block();
        let next = now + ticks_per_block;
        let until = self.song.swing.written(next).ceil() as i64;
        let ticks = self.due..self.end.min(until);
        self.due = self.due.max(until);
        self.now = Some(next);
        for tick in ticks.clone() {
            self.tail = self.tail.filter(|tail| tick < tail.until);
            self.arrive(tick, heard);
            self.walk(tick, heard);
            self.now?;
            self.begin(tick, ticks_per_block, heard);
        }
        ticks.filter_map(beat_at).next_back()
    }

    /// Starts every note that begins at this tick. Nothing does while it counts in.
    fn begin(&mut self, tick: i64, ticks_per_block: f64, heard: &mut impl FnMut(Heard)) {
        let own = self.own();
        let Some((round, began)) = round_at(&self.song, (self.spot, self.tail), self.only, own)
        else {
            return;
        };
        let in_loop = if tick < 0 {
            tick
        } else {
            (tick - began) % round.length()
        };
        if in_loop % STEP == 0 {
            heard(Heard::Step {
                step: in_loop / STEP,
            });
        }
        let closing = self.closing(tick as f64);
        if tick < 0 || closing.is_some_and(|it| it.kind == EndingKind::Silence) {
            return;
        }
        let section = self.spot.and_then(|spot| self.song.place(spot.place));
        let section = section.map_or(own.0, |place| place.section);
        let off = self.song.mixer.off;
        let due = round.due(tick - began, self.song.mix.beat);
        for due in due.filter(|due| due.layer.is_some() || !has(off, due.part)) {
            let was_played = |ahead: &Ahead| {
                (ahead.part, ahead.note, ahead.at) == (due.part, due.note, tick - self.origin)
            };
            let mut ahead = self.ahead.iter_mut();
            if due.layer.is_some() && ahead.any(|it| it.take_if(|it| was_played(it)).is_some()) {
                continue;
            }
            let length = self.song.swing.heard_length(tick, due.length);
            // A late step is shorter, but that takes nothing off a recording.
            let least = if self.synth.plays_sample(due.part, due.own) {
                due.length as f64
            } else {
                1.0
            };
            let blocks = length.max(least) / ticks_per_block;
            self.synth.start(Press {
                part: due.part,
                note: due.note,
                velocity: due.velocity,
                own: due.own,
                blocks: Some(blocks.max(1.0) as u32),
                route: due.route,
                from: Some((section, due.layer)),
                line: due.line,
            });
            // A note that keeps an older sound would light a key that sounds different now.
            if due
                .own
                .is_none_or(|own| self.synth.has_sound_of(due.part, &own))
            {
                heard(Heard::Loop {
                    part: due.part,
                    note: due.note,
                });
            }
        }
    }
}

fn turning<'a>(
    (round, began): (Round<'a>, i64),
    now: f64,
    (grabs, parts): (&'a Grabs, &'a [Part; PARTS]),
) -> Turning<'a, impl Iterator<Item = &'a Layer> + Clone> {
    let passed = now - began as f64;
    Turning {
        layers: round.sweeping(passed),
        passed,
        now,
        grabs,
        parts,
    }
}

/// A note that sounds, after the song was changed. Without a layer it stays where it is.
fn moved(press: Press, old: &Song, song: &Song) -> Option<Press> {
    let (section, layer) = press.from?;
    let round = song.round(section)?;
    let Some(layer) = layer else {
        let route = round.beat_route(song.mix.beat);
        return Some(Press { route, ..press });
    };
    let is_it = |note: &Note| note.part == press.part && Some(note.voice) == press.own;
    let layer = round.layer_since(old.round(section)?, layer, is_it)?;
    Some(Press {
        route: round.route(layer)?,
        from: Some((section, Some(layer))),
        line: Some(round.line(layer)),
        ..press
    })
}

fn round_at(
    song: &Song,
    (spot, tail): (Option<Spot>, Option<Tail>),
    only: Option<Track>,
    (section, origin): (usize, i64),
) -> Option<(Round<'_>, i64)> {
    let (round, began) = if let Some(Spot { place, began }) = spot {
        let place = song.place(place)?;
        (song.round(place.section)?.in_place(place), began)
    } else {
        let round = song.round(section).unwrap_or_else(|| song.open_round());
        (round.only(only), origin)
    };
    Some(match tail {
        Some(tail) => (round.bars(tail.bars), tail.began()),
        None => (round, began),
    })
}

/// This tick, or the first one after it with which a bar begins.
fn bar_from(tick: i64) -> i64 {
    (tick + BAR - 1).div_euclid(BAR) * BAR
}

fn beat_at(tick: i64) -> Option<Beat> {
    let is_beat = tick.rem_euclid(BEAT) == 0;
    let is_first = tick.rem_euclid(BAR) == 0;
    is_beat.then_some(if is_first { Beat::First } else { Beat::Other })
}

/// The sound of the whole song, or of a single loop a number of times, with everything ringing out at
/// the end.
pub fn render(song: &Arc<Song>, sample_rate: u32, times: u16) -> Vec<f32> {
    rendered(song, (sample_rate, times), |frame| [middle(frame)])
}

/// The same for two speakers: a sample for the left one, then one for the right one, and so on.
pub fn render_sides(song: &Arc<Song>, sample_rate: u32, times: u16) -> Vec<f32> {
    rendered(song, (sample_rate, times), |frame| frame)
}

fn rendered<const CHANNELS: usize>(
    song: &Arc<Song>,
    (sample_rate, times): (u32, u16),
    channels: impl Fn(Frame) -> [f32; CHANNELS],
) -> Vec<f32> {
    let mut player = Player::new(sample_rate, Arc::clone(song));
    // Something can still say that it goes through an effect that is gone.
    let has_rigs = !song.has_no_rigs();
    let mut table = if has_rigs {
        Table::new(sample_rate)
    } else {
        Table::without_racks(sample_rate)
    };
    let rigged = player.rigged();
    table.begin(&player.asked(), &rigged);
    let is_whole = song.is_arranged();
    let end = if is_whole {
        song.whole_length()
    } else {
        song.length() * i64::from(times)
    };
    let mut sound = Vec::new();
    let mut block = |player: &mut Player, table: &mut Table| {
        let asked = player.asked();
        let (lanes, _) = player.render(&mut |_| {});
        for frame in table.next(&lanes, &[0.0; BLOCK], (&asked, &rigged)) {
            sound.extend(channels(frame.map(finish)));
        }
    };
    player.end = end;
    player.run(false, is_whole);
    // To the nearest block, so that the file goes round in time.
    let last = end as f64 - player.ticks_per_block() / 2.0;
    let mut loops = 0;
    while player.now.is_some_and(|now| now < last) {
        block(&mut player, &mut table);
        loops += BLOCK;
    }
    player.stop();
    let has_effects = song.effects.is_on() || song.has_sends() || song.sweeps_effects() || has_rigs;
    let longest = if has_rigs {
        LONGEST_RIG_SECONDS
    } else if has_effects {
        LONGEST_EFFECT_SECONDS
    } else {
        LONGEST_TAIL_SECONDS
    };
    let is_over =
        |player: &Player, table: &Table| player.is_silent() && table.is_silent(&player.asked());
    for _ in 0..longest * sample_rate as usize / BLOCK {
        if is_over(&player, &table) {
            break;
        }
        block(&mut player, &mut table);
    }
    if !is_over(&player, &table) {
        return faded_out(sound, LAST_FADE_SECONDS * sample_rate as usize, CHANNELS);
    }
    if has_effects {
        without_silent_end(sound, loops, CHANNELS)
    } else {
        sound
    }
}

/// Without the wait for an echo that did not come. The loops themselves stay whole.
fn without_silent_end(mut sound: Vec<f32>, loops: usize, channels: usize) -> Vec<f32> {
    let last = sound.iter().rposition(|x| x.abs() > SILENT);
    let frames = last.map_or(loops, |last| loops.max(last / channels + 1));
    sound.truncate(frames * channels);
    sound
}

fn faded_out(mut sound: Vec<f32>, frames: usize, channels: usize) -> Vec<f32> {
    for (left, frame) in sound.chunks_mut(channels).rev().take(frames).enumerate() {
        for x in frame {
            *x *= left as f32 / frames as f32;
        }
    }
    sound
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 48_000;
    /// At 120 beats a minute.
    const BLOCKS_IN_A_BEAT: usize = RATE as usize / 2 / BLOCK;

    fn player(tempo: f32) -> Player {
        let song = Song {
            tempo,
            bars: 1,
            ..Song::default()
        };
        Player::new(RATE, Arc::new(song))
    }

    fn pass(player: &mut Player, blocks: usize) -> Vec<Beat> {
        (0..blocks)
            .filter_map(|_| player.render(&mut |_| {}).1)
            .collect()
    }

    fn is_at(player: &Player, beat: f64) {
        let clock = player.clock();
        let now = clock.beat.expect("it runs");
        assert!((now - beat).abs() < 1e-6, "{now} and not {beat}");
        let (ticks, ticks_per_block, _) = player.ticks();
        assert!((ticks.expect("it runs") - beat * 960.0).abs() < 1e-3);
        assert!((ticks_per_block - clock.beats_per_block * 960.0).abs() < 1e-9);
    }

    #[test]
    fn the_clock_counts_beats_from_the_first_loop_on() {
        let mut player = player(120.0);
        assert_eq!(player.clock().beat, None);
        assert_eq!(player.position(), None);
        player.run(true, false);
        is_at(&player, -4.0);
        assert_eq!(player.position(), Some(-BAR));
        pass(&mut player, BLOCKS_IN_A_BEAT);
        is_at(&player, -3.0);
        pass(&mut player, BLOCKS_IN_A_BEAT * 8);
        is_at(&player, 5.0);
        player.stop();
        assert_eq!(player.clock().beat, None);
        assert_eq!(player.ticks().0, None);
    }

    #[test]
    fn another_tempo_changes_the_speed_and_not_the_place() {
        let mut player = player(120.0);
        player.run(false, false);
        pass(&mut player, BLOCKS_IN_A_BEAT);
        player.set_song(Arc::new(Song {
            tempo: 60.0,
            ..Song::default()
        }));
        is_at(&player, 1.0);
        pass(&mut player, BLOCKS_IN_A_BEAT);
        is_at(&player, 1.5);
        player.stop();
        // What moves by itself keeps the tempo of a song that stands still.
        let beats = player.clock().beats_per_block * BLOCKS_IN_A_BEAT as f64;
        assert!((beats - 0.5).abs() < 1e-9);
    }

    #[test]
    fn a_shorter_loop_goes_round_at_once_where_its_last_bar_just_ended() {
        let mut player = player(120.0);
        let with = |bars| {
            Arc::new(Song {
                bars,
                ..Song::default()
            })
        };
        player.set_song(with(4));
        player.run(false, false);
        player.begin_at(3 * BAR);
        player.set_song(with(2));
        assert!(player.tail.is_none());
        assert_eq!(player.position(), Some(2 * BAR));
        player.begin_at(2 * BAR + 1);
        player.set_song(with(1));
        assert_eq!(player.tail.map(|tail| tail.until), Some(3 * BAR));
        player.stop();
        assert!(player.tail.is_none());
    }

    #[test]
    fn the_first_beat_of_every_bar_is_another_one() {
        use Beat::{First, Other};
        let mut player = player(120.0);
        player.run(true, false);
        let beats = pass(&mut player, BLOCKS_IN_A_BEAT * 12 - 1);
        assert_eq!(beats, [First, Other, Other, Other].repeat(3));
    }
}
