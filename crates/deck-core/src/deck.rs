use crate::easy::{NOTES, Notes};
use crate::grid::Grid;
use crate::hands::{Hands, Moment};
use crate::leaving::Leaving;
use crate::mix::{Frame, Gain, Mix, Route, SILENCE, middle};
use crate::movement::Clock;
use crate::player::{Beat, Led, Player};
use crate::pull::Ahead;
use crate::repeats::Repeats;
use crate::ringing::{Ringing, Voices};
use crate::song::{Note, Song};
use crate::span::Track;
use crate::swing::Swing;
use crate::synth::{BLOCK, Event, KEYS, PARTS, Synth};
use crate::table::{Asked, Lane, Lanes, Table};
use crate::tapping::pushed;
use crate::theremin::Theremin;
use crate::toggle::Toggled;
use crate::way::Way;
use crate::wheels::Hand;
use crate::words::{Turn, Words};
use prime_osc::{lfo_sine, osc_step};
use std::sync::Arc;

const VOLUME: f32 = 0.5;
const CLICK_VOLUME: f32 = 0.35;
const CLICK_SECONDS: f32 = 0.012;
/// Frames worked out at a time, 5 ms at 48 kHz. What is played by hand starts at the next piece.
const PIECE: usize = BLOCK * BLOCKS;
const BLOCKS: usize = 20;
/// More than a piece can bring, so that the list never has to grow while sound is worked out.
const MOST_HEARD: usize = 256;
/// More than anybody asks for at once.
const MOST_PASSED: usize = 32;

/// What the player asks of the deck. Whoever sends a song keeps a copy until the deck has let go of
/// it, so that none is ever freed while sound is worked out.
#[derive(Clone, Debug)]
pub enum Order {
    Play(Event),
    /// The same, but it never repeats, however long it is held.
    PlayOnce(Event),
    /// A pad was hit. It plays its own note. Without any velocity it is let go.
    Hit {
        part: u8,
        velocity: f32,
    },
    /// Lets a note of the song be heard once, with its own sound and where it goes in the song. Nobody
    /// played it by hand.
    Hear(Note, Route),
    /// Which part the piano keys play from now on. Keys that are down stay with the part they began.
    KeysPlay(u8),
    /// The song was changed. It keeps playing.
    Song(Arc<Song>),
    /// The same when the first recording is over, and says how long the loop is. It goes round at once.
    Closed(Arc<Song>),
    /// Another song, with its own sounds.
    Open(Arc<Song>),
    /// Plays the open part round and round, or the whole song once.
    Run {
        count_in: bool,
        whole: bool,
    },
    /// The same from a moment in the open part, or in a place of the whole song. In ticks.
    RunFrom {
        from: i64,
        place: Option<usize>,
    },
    /// Plays the end of this place of the whole song and the begin of the next one, round and round.
    Around {
        place: usize,
    },
    /// This place of the song begins at the next bar. Nothing takes that back.
    Next(Option<usize>),
    /// While the open part goes round, only this is heard. Nothing means everything again.
    Only(Option<Track>),
    Stop,
    Click(bool),
    /// How loud everything is that is heard, from 0 to 1. It is not a part of any song.
    Volume(f32),
    /// While it is on, a key that is let go sounds on, as with the pedal of a piano.
    Hold(bool),
    /// Somebody holds a button of an effect of the song, or lets go. The first one is 0. No song keeps that.
    HoldEffect {
        rig: u8,
        /// What comes in goes on into its echoes.
        throw: bool,
        /// What is in its loops goes round and round.
        freeze: bool,
    },
    /// While it is on, a key or pad that is held plays again by itself, this often.
    Repeat(Option<Grid>),
    /// While it is on, a robot voice says the next word of its list every time.
    NextWords(bool),
    /// Goes back to the words that a hand chose, as when the song begins.
    ChosenWords,
    /// Everything that sounds is quiet at once, and nothing is held any more. The song goes on.
    Panic,
    /// The song that comes after this one, with a number to know it by. It is all there already.
    Ready(Option<(u64, Arc<Song>)>),
    /// Whether that begins by itself where this one ends, without a gap.
    AtEnd(bool),
    /// It begins at the next bar, or at once when nothing plays. Nothing takes that back.
    NextSong(bool),
    /// Whoever sends the orders knows that the song with this number has begun. What they said of a song before
    /// that was about the old one, and does nothing.
    Settled(u64),
    /// Goes a little faster or slower while something is held: from -1 to 1, and 0 is as the song says.
    Push(f32),
    /// Moves the pitch of what the keys play by this many notes. It is not recorded.
    Bend(f32),
    /// How far Mod of a keyboard is moved, from 0 to 1. What it does is up to the sound. It is not recorded.
    Mod(f32),
    /// The song that comes next has a note at a moment that is still to come, and a hand played it already.
    Ahead(Ahead),
}

/// Something the deck did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Heard {
    /// A piano key was pressed. What it plays comes as `Live`.
    Key { note: u8 },
    /// What sounds or changes because of a hand, and where the song was, in ticks since it began to play.
    Live { at: Option<i64>, event: Event },
    /// A knob turned by itself for the note that comes now. `chosen` is the same knob where a hand left it.
    Turned {
        at: Option<i64>,
        event: Event,
        chosen: Event,
    },
    /// A key or pad that is held plays again by itself, or ends to do so.
    Again { at: Option<i64>, event: Event },
    /// Played by the song, with the sound that the part has now. Older sounds are not told.
    Loop { part: u8, note: u8 },
    /// The song came to a step of the part that plays. Below zero while it counts in.
    Step { step: i64 },
    /// The whole song came to this place in its order.
    Place { place: usize },
    /// This place begins at the next bar, or nothing waits any more.
    Waiting { place: Option<usize> },
    /// The place that waited has begun, so its part has to be the open one now.
    Arrived { place: usize },
    /// It played until this moment, and then somebody stopped it.
    Stopped { at: i64 },
    /// The whole song is over.
    End,
    /// It has let go of the next song from before this one, and this is the next one now.
    Ready { number: Option<u64> },
    /// The next song begins at the next bar, or nothing waits any more.
    SongWaits { on: bool },
    /// The song with this number began, and the one before rings out.
    Changed { number: u64 },
}

/// A piece of sound, and where the song was in it. It says when every beat is heard, to the sample.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Passed {
    /// The frame at which it begins, in what `fill` wrote.
    pub at: usize,
    pub frames: usize,
    /// In ticks since it began to play. Below zero while it counts in.
    pub from: Option<f64>,
    /// The next piece goes on from here, unless something else was asked for. Nothing when the song ended in it.
    pub until: Option<f64>,
    pub ticks_per_frame: f64,
}

#[derive(Debug)]
struct Click {
    on: bool,
    pitch: f32,
    phase: f32,
    loudness: f32,
    sample_rate: f32,
}

impl Click {
    fn start(&mut self, beat: Beat) {
        self.pitch = if beat == Beat::First {
            1_600.0
        } else {
            1_100.0
        };
        self.phase = 0.0;
        self.loudness = CLICK_VOLUME;
    }

    fn next(&mut self) -> f32 {
        if self.loudness < 1e-4 {
            return 0.0;
        }
        let (x, phase) = osc_step(self.phase, self.pitch, self.sample_rate, lfo_sine);
        self.phase = phase;
        self.loudness *= 1.0 - 1.0 / (CLICK_SECONDS * self.sample_rate);
        x * self.loudness
    }
}

/// The half of the deck that plays the song. It needs nothing from the other half while it works out
/// a piece, so another core can do it.
#[derive(Debug)]
pub struct SongHalf {
    player: Player,
    click: Click,
    sound: Box<[Lanes]>,
    /// The part of it that is the click, which gets no effects.
    clicks: [[f32; BLOCK]; BLOCKS],
    /// What the song asks of the effects in every block of it.
    asked: [Asked; BLOCKS],
    /// The song before, as long as it is heard. It has its effects already.
    before: Ringing,
    rung: [[Frame; BLOCK]; BLOCKS],
    frames: usize,
    heard: Vec<Heard>,
}

impl SongHalf {
    pub fn work(&mut self) {
        let Self {
            player,
            click,
            sound,
            clicks,
            asked,
            before,
            rung,
            frames,
            heard,
        } = self;
        for block in rung.iter_mut().take(*frames / BLOCK) {
            *block = before.next();
        }
        let blocks = sound.iter_mut().zip(clicks).zip(asked);
        for ((block, clicks), asked) in blocks.take(*frames / BLOCK) {
            *asked = player.asked();
            let counting_in = player.position().is_some_and(|now| now < 0);
            let (lanes, beat) = player.render(&mut |what| {
                if heard.len() < MOST_HEARD {
                    heard.push(what);
                }
            });
            if let Some(beat) = beat
                && (click.on || counting_in)
            {
                click.start(beat);
            }
            *block = lanes;
            for (out, clicked) in block.main.iter_mut().zip(clicks) {
                *clicked = click.next();
                *out = out.map(|x| x + *clicked);
            }
        }
    }
}

/// Works out the song half while the deck works out what is played by hand.
pub trait Helper {
    fn start(&mut self, half: Box<SongHalf>);
    /// Waits for the half that was started.
    fn finish(&mut self) -> Option<Box<SongHalf>>;
}

/// Does it on the same core.
#[derive(Debug, Default)]
pub struct Alone(Option<Box<SongHalf>>);

impl Helper for Alone {
    fn start(&mut self, mut half: Box<SongHalf>) {
        half.work();
        self.0 = Some(half);
    }

    fn finish(&mut self) -> Option<Box<SongHalf>> {
        self.0.take()
    }
}

/// Which part the piano keys play.
#[derive(Debug)]
struct Keys {
    part: u8,
    /// The pad that sounds because of each key. A key that plays the piano has none.
    held: [Option<u8>; NOTES as usize],
}

impl Default for Keys {
    fn default() -> Self {
        Self {
            part: KEYS,
            held: [None; NOTES as usize],
        }
    }
}

impl Keys {
    fn play(&mut self, part: u8) {
        if usize::from(part) < PARTS {
            self.part = part;
        }
    }

    /// The pad that a key plays now, unless it plays the piano.
    fn press(&mut self, note: u8) -> Option<u8> {
        let held = self.held.get_mut(usize::from(note))?;
        *held = Some(self.part).filter(|part| *part != KEYS);
        *held
    }

    /// The pad that a key was playing.
    fn lift(&mut self, note: u8) -> Option<u8> {
        self.held.get_mut(usize::from(note)).and_then(Option::take)
    }

    /// The pad that a key plays, as long as it is down.
    fn pad_of(&self, note: u8) -> Option<u8> {
        self.held.get(usize::from(note)).copied().flatten()
    }

    fn let_all_go(&mut self) {
        self.held = [None; NOTES as usize];
    }
}

/// How long it takes until everything is quiet, and to open again for what comes then.
const HUSH_SECONDS: f32 = 0.008;

/// Closes for a moment, so that all that sounds can end without a click.
#[derive(Debug)]
struct Hush {
    level: f32,
    is_closing: bool,
    step: f32,
}

impl Hush {
    fn new(sample_rate: u32) -> Self {
        Self {
            level: 1.0,
            is_closing: false,
            step: 1.0 / (HUSH_SECONDS * sample_rate as f32),
        }
    }

    fn next(&mut self) -> f32 {
        let step = if self.is_closing {
            -self.step
        } else {
            self.step
        };
        self.level = (self.level + step).clamp(0.0, 1.0);
        self.level
    }

    /// Whether nothing is heard now. From then on it opens again.
    fn turns(&mut self) -> bool {
        let is_quiet = self.is_closing && self.level <= 0.0;
        self.is_closing &= !is_quiet;
        is_quiet
    }
}

/// Everything that the piano keys do.
#[derive(Debug)]
struct Piano {
    keys: Keys,
    hands: Hands,
    is_holding: bool,
    /// The keys that were let go while it holds.
    let_go: Notes,
}

impl Piano {
    fn press(&mut self, note: u8, velocity: f32, tell: &mut impl FnMut(Event)) {
        if self.let_go.has(note) {
            self.let_go = self.let_go.without(Notes::of(note));
            self.end(note, tell);
        }
        if let Some(part) = self.keys.lift(note) {
            tell(Event::NoteOff { part, note });
        }
        match self.keys.press(note) {
            Some(part) => tell(Event::NoteOn {
                part,
                note,
                velocity,
            }),
            None => self.hands.press(note, velocity, tell),
        }
    }

    fn lift(&mut self, note: u8, tell: &mut impl FnMut(Event)) {
        if self.is_holding {
            self.let_go = self.let_go.with(Notes::of(note));
        } else {
            self.end(note, tell);
        }
    }

    /// Ends what a key plays, whatever that is.
    fn end(&mut self, note: u8, tell: &mut impl FnMut(Event)) {
        match self.keys.lift(note) {
            Some(part) => tell(Event::NoteOff { part, note }),
            None => self.hands.lift(note, tell),
        }
    }

    fn hold(&mut self, on: bool, tell: &mut impl FnMut(Event)) {
        self.is_holding = on;
        if !on {
            let let_go = std::mem::replace(&mut self.let_go, Notes::NONE);
            for note in let_go.each() {
                self.end(note, tell);
            }
        }
    }

    fn let_all_go(&mut self, tell: &mut impl FnMut(Event)) {
        self.let_go = Notes::NONE;
        self.hands.let_all_go(tell);
        self.keys.let_all_go();
    }

    /// The part that this note is heard in, at once or later.
    fn sounding(&self, order: &Order) -> Option<u8> {
        let Order::Play(Event::NoteOn { part, .. } | Event::NoteOff { part, .. }) = *order else {
            return None;
        };
        Some(if part == KEYS { self.keys.part } else { part })
    }

    /// What this order plays at once. A key that begins an arpeggio does not.
    fn part_of(&self, order: &Order) -> Option<u8> {
        let (Order::Hit { part, velocity } | Order::Play(Event::NoteOn { part, velocity, .. })) =
            *order
        else {
            return None;
        };
        let is_key = part == KEYS && matches!(order, Order::Play(_));
        let part = if is_key { self.keys.part } else { part };
        let waits = is_key && part == KEYS && self.hands.walks();
        (velocity > 0.0 && !waits).then_some(part)
    }
}

/// The whole instrument. The song has voices of its own, so somebody can play along to it.
#[derive(Debug)]
pub struct Deck<H> {
    live: Synth,
    piano: Piano,
    /// The wheels of a keyboard.
    hand: Hand,
    toggled: Toggled,
    repeats: Repeats,
    words: Words,
    block_seconds: f32,
    theremin: Theremin,
    theremin_gain: Gain,
    theremin_way: Way,
    /// Where everything goes that is played by hand.
    mix: Mix,
    /// Away only while the helper has it.
    song: Option<Box<SongHalf>>,
    helper: H,
    table: Table,
    hush: Hush,
    told_waiting: Option<usize>,
    leaving: Leaving,
    /// How loud all of it is. At 1 it changes nothing.
    volume: f32,
    volume_gain: Gain,
    /// What the hands play.
    played: Box<[Lanes]>,
    piece: [Frame; PIECE],
    frames: usize,
    used: usize,
    passed: [Passed; MOST_PASSED],
    passed_count: usize,
}

/// Keeps loud chords from crackling.
pub(crate) fn finish(x: f32) -> f32 {
    (x * VOLUME).tanh()
}

/// Whether the song begins as in a file.
fn is_from_the_start(order: &Order) -> bool {
    matches!(
        order,
        Order::Run { .. }
            | Order::RunFrom {
                from: 0,
                place: None | Some(0)
            }
    )
}

/// Begins and ends the song.
fn conduct(player: &mut Player, order: &Order, heard: &mut impl FnMut(Heard)) {
    let at = player.position();
    match *order {
        Order::Next(place) => {
            if let Some(place) = player.go_on_at(place) {
                heard(Heard::Arrived { place });
            }
        }
        Order::Run { count_in, whole } => player.run(count_in, whole),
        Order::RunFrom { from, place } => player.run_from(from, place),
        Order::Around { place } => player.run_around(place),
        Order::Only(only) => player.play_only(only),
        _ => {
            player.stop();
            if let Some(at) = at {
                heard(Heard::Stopped { at });
            }
        }
    }
}

/// Says where the whole song is now, when that is another place.
fn go_on_with(player: &mut Player, order: Order) -> Option<usize> {
    match order {
        Order::Song(song) => player.set_song(song),
        Order::Closed(song) => player.close(song),
        _ => None,
    }
}

/// What a pad plays when it is hit: its own note.
fn own_hit(live: &Synth, order: &Order) -> Option<Event> {
    let Order::Hit { part, velocity } = *order else {
        return None;
    };
    live.note_of(part).map(|note| hit(part, note, velocity))
}

/// Without any velocity it is let go.
fn hit(part: u8, note: u8, velocity: f32) -> Event {
    if velocity > 0.0 {
        Event::NoteOn {
            part,
            note,
            velocity,
        }
    } else {
        Event::NoteOff { part, note }
    }
}

/// The pad that this order may give another note.
fn pad_tuned_by(order: &Order) -> Option<u8> {
    match *order {
        Order::Play(Event::Tune { part, .. } | Event::Part { part, .. }) => {
            Some(part).filter(|part| *part != KEYS)
        }
        _ => None,
    }
}

/// A volume from outside, or nothing when it is no number.
fn level(volume: f32) -> Option<f32> {
    volume.is_finite().then(|| volume.clamp(0.0, 1.0))
}

impl<H: Helper> Deck<H> {
    pub fn new(sample_rate: u32, song: Arc<Song>, helper: H) -> Self {
        let mix = song.mix;
        let mut live = Synth::new(sample_rate, song.first());
        live.set_mix(mix);
        live.follow(&song);
        live.set_mixer(song.mixer);
        Self {
            live,
            hand: Hand::default(),
            toggled: Toggled::default(),
            repeats: Repeats::default(),
            words: Words::default(),
            piano: Piano {
                keys: Keys::default(),
                hands: Hands::new(song.easy),
                is_holding: false,
                let_go: Notes::NONE,
            },
            block_seconds: BLOCK as f32 / sample_rate as f32,
            theremin: Theremin::new(sample_rate),
            theremin_gain: Gain::default(),
            theremin_way: Way::default(),
            mix,
            song: Some(Box::new(SongHalf {
                asked: [Asked::of(song.effects, song.mixer, song.tempo); BLOCKS],
                player: Player::new(sample_rate, song),
                click: Click {
                    on: true,
                    pitch: 0.0,
                    phase: 0.0,
                    loudness: 0.0,
                    sample_rate: sample_rate as f32,
                },
                sound: vec![Lanes::default(); BLOCKS].into(),
                clicks: [[0.0; BLOCK]; BLOCKS],
                before: Ringing::new(sample_rate),
                rung: [[SILENCE; BLOCK]; BLOCKS],
                frames: 0,
                heard: Vec::with_capacity(MOST_HEARD),
            })),
            helper,
            table: Table::new(sample_rate),
            hush: Hush::new(sample_rate),
            told_waiting: None,
            leaving: Leaving::default(),
            volume: 1.0,
            volume_gain: Gain::default(),
            played: vec![Lanes::default(); BLOCKS].into(),
            piece: [SILENCE; PIECE],
            frames: 0,
            used: 0,
            passed: [Passed::default(); MOST_PASSED],
            passed_count: 0,
        }
    }

    /// Begins at this volume, without a glide from another one.
    #[must_use]
    pub fn at_volume(mut self, volume: f32) -> Self {
        self.volume = level(volume).unwrap_or(self.volume);
        self
    }

    /// Write the next frames. The first two channels are left and right. One channel alone, and those after
    /// the first two, get the middle of both.
    pub fn fill(
        &mut self,
        output: &mut [f32],
        channels: usize,
        mut orders: impl FnMut() -> Option<Order>,
        mut heard: impl FnMut(Heard),
    ) {
        let channels = channels.max(1);
        let mut wanted = output.len() / channels;
        self.passed_count = 0;
        for (at, frame) in output.chunks_mut(channels).enumerate() {
            if self.used >= self.frames {
                self.let_go(Self::goes_on, &mut heard);
                while let Some(order) = orders() {
                    if let Some(order) = self.leaving.follow(order, &mut heard) {
                        self.take(order, &mut heard);
                    }
                }
                self.change_song(&mut heard);
                self.leaving.tell(&mut heard);
                self.tell_waiting(&mut heard);
                let (from, ticks, _) = self.ticks();
                self.next_piece(wanted, &mut heard);
                self.has_passed(Passed {
                    at,
                    frames: self.frames,
                    from,
                    until: self.ticks().0,
                    ticks_per_frame: ticks / BLOCK as f64,
                });
                self.tell_waiting(&mut heard);
            }
            let sides = self.piece.get(self.used).copied().unwrap_or_default();
            match frame {
                [left, right, others @ ..] => {
                    [*left, *right] = sides;
                    others.fill(middle(sides));
                }
                alone => alone.fill(middle(sides)),
            }
            self.used += 1;
            wanted = wanted.saturating_sub(1);
        }
    }

    /// The pieces that began in what `fill` wrote last.
    pub fn passed(&self) -> &[Passed] {
        self.passed.get(..self.passed_count).unwrap_or_default()
    }

    fn has_passed(&mut self, passed: Passed) {
        if let Some(place) = self.passed.get_mut(self.passed_count) {
            *place = passed;
            self.passed_count += 1;
        }
    }

    /// Lets the song go at the speed of another device, or at its own again.
    pub fn follow(&mut self, led: Option<Led>) {
        if let Some(song) = &mut self.song {
            song.player.follow(led);
        }
    }

    fn ticks(&self) -> (Option<f64>, f64, Swing) {
        let song = self.song.as_ref();
        song.map_or_default(|song| song.player.ticks())
    }

    /// Whether the helper gave the song back. Without it there is only silence.
    pub fn is_whole(&self) -> bool {
        self.song.is_some()
    }

    /// Where the song is, in ticks since it began to play.
    pub fn position(&self) -> Option<i64> {
        self.song.as_ref().and_then(|song| song.player.position())
    }

    /// The part that a key plays now, or the pad itself.
    fn toggles(live: &Synth, keys: &Keys, part: u8) -> bool {
        live.toggles(if part == KEYS { keys.part } else { part })
    }

    /// Follows the wheels of a keyboard. They are set back when the keys play something else from now on.
    fn turn_wheels(&mut self, order: &Order) {
        let part = self.piano.keys.part;
        match *order {
            Order::Bend(notes) => self.hand.bend(notes),
            Order::Mod(how) => self.hand.modulate(how),
            Order::Panic | Order::Open(_) => self.hand.rest(),
            Order::KeysPlay(next) if next != part => self.hand.rest(),
            Order::Play(
                event @ (Event::Sound { part: of, .. }
                | Event::Ready { part: of, .. }
                | Event::Part { part: of, .. }),
            ) if of == part && self.live.is_other_sound(event) => {
                self.hand.rest();
            }
            _ => {}
        }
    }

    fn take(&mut self, order: Order, heard: &mut impl FnMut(Heard)) {
        let (order, is_once) = match order {
            Order::PlayOnce(event) => (Order::Play(event), true),
            order => (order, false),
        };
        let tried = is_once.then(|| self.piano.sounding(&order)).flatten();
        self.repeats.ignore(tried);
        self.turn_wheels(&order);
        self.words.ignore(tried);
        let is_end = matches!(
            order,
            Order::Stop | Order::Open(_) | Order::Play(Event::AllOff) | Order::Panic
        );
        if is_end {
            self.let_go(|_, _, _, _| false, heard);
        }
        let tuned = pad_tuned_by(&order).map(|part| (part, self.live.note_of(part)));
        let (live, keys) = (&self.live, &self.piano.keys);
        // What repeats ends when it is let go.
        let repeats = self.repeats.is_on() && !is_once;
        let toggles = |part| !repeats && Self::toggles(live, keys, part);
        if let Some(order) = self
            .toggled
            .meant(order, |part| live.note_of(part), toggles)
        {
            self.obey(order, heard);
        }
        self.live.set_wheels(self.piano.keys.part, self.hand.now());
        if let Some(tuned) = tuned {
            self.leave(tuned, heard);
        }
        self.let_go(Self::goes_on, heard);
    }

    /// Whether a key or pad that has to be hit again to end is still heard. Another pad, a new note or a lack of
    /// voices can have ended it.
    fn goes_on(live: &Synth, piano: &Piano, part: u8, note: u8) -> bool {
        if !Self::toggles(live, &piano.keys, part) {
            return false;
        }
        if part != KEYS {
            return live.holds(part, note);
        }
        match piano.keys.pad_of(note) {
            Some(pad) => live.holds(pad, note),
            None => piano.hands.plays(note, |note| live.holds(KEYS, note)),
        }
    }

    fn let_go(
        &mut self,
        stays: impl Fn(&Synth, &Piano, u8, u8) -> bool,
        heard: &mut impl FnMut(Heard),
    ) {
        let mut gone = [(0, 0); PARTS + NOTES as usize];
        let mut count = 0;
        let (live, piano) = (&self.live, &self.piano);
        let stays = |part, note| stays(live, piano, part, note);
        self.toggled.let_go(stays, &mut |part, note| {
            if let Some(place) = gone.get_mut(count) {
                *place = (part, note);
                count += 1;
            }
        });
        for (part, note) in gone.into_iter().take(count) {
            self.obey(Order::Play(Event::NoteOff { part, note }), heard);
        }
    }

    /// Turns to the words that come next, or back to the chosen ones, before this is done.
    fn turn_words(&mut self, order: &Order, heard: &mut impl FnMut(Heard)) {
        let Some(SongHalf { player, .. }) = self.song.as_deref_mut() else {
            return;
        };
        let at = player.position();
        let live = &mut self.live;
        let words = &mut self.words;
        let mut back = |words: &mut Words, live: &mut Synth| {
            words.back(|event| {
                live.apply(event);
                player.apply(event);
                heard(Heard::Live { at, event });
            });
        };
        match *order {
            Order::Run { .. }
            | Order::RunFrom { .. }
            | Order::Around { .. }
            | Order::ChosenWords => back(words, live),
            Order::NextWords(on) => {
                words.turn(on);
                back(words, live);
            }
            Order::Open(_) => words.forget(),
            Order::Play(event) => words.follow(event),
            _ => {}
        }
        // All that one key plays says the same word.
        if let Some(part) = self.piano.part_of(order)
            && let Some(Turn { event, chosen }) = words.before(part, live.part(part))
        {
            live.apply(event);
            player.apply(event);
            heard(Heard::Turned { at, event, chosen });
        }
    }

    fn obey(&mut self, order: Order, heard: &mut impl FnMut(Heard)) {
        self.turn_words(&order, heard);
        let Some(SongHalf { player, click, .. }) = self.song.as_deref_mut() else {
            return;
        };
        let at = player.position();
        let live = &mut self.live;
        let pad = own_hit(live, &order);
        let repeats = &mut self.repeats;
        let mut tell = |event| {
            repeats.follow(event);
            live.apply(event);
            heard(Heard::Live { at, event });
        };
        match order {
            Order::Hit { .. } => pad.into_iter().for_each(tell),
            Order::Hear(note, route) => self.live.hear(&note, route, player.ticks().1),
            Order::KeysPlay(part) => self.piano.keys.play(part),
            Order::Play(Event::NoteOn {
                part: KEYS,
                note,
                velocity,
            }) if velocity > 0.0 => {
                self.piano.press(note, velocity, &mut tell);
                heard(Heard::Key { note });
            }
            Order::Play(
                Event::NoteOn {
                    part: KEYS, note, ..
                }
                | Event::NoteOff { part: KEYS, note },
            ) => self.piano.lift(note, &mut tell),
            Order::Hold(on) => self.piano.hold(on, &mut tell),
            Order::HoldEffect { rig, throw, freeze } => self.table.hold(rig, throw, freeze),
            Order::Play(event) | Order::PlayOnce(event) => {
                match event {
                    Event::Theremin { pitch, volume } | Event::Drawing { pitch, volume } => {
                        self.theremin.follow(pitch, volume);
                    }
                    Event::AllOff => {
                        self.piano.let_all_go(&mut tell);
                        self.theremin.let_go();
                    }
                    _ => {}
                }
                tell(event);
                if event.is_setting() {
                    player.apply(event);
                }
            }
            Order::Song(ref song) | Order::Closed(ref song) => {
                self.piano.hands.set(song.easy, &mut tell);
                self.mix = song.mix;
                self.live.take_song(song);
                if let Some(place) = go_on_with(player, order) {
                    heard(Heard::Place { place });
                }
            }
            Order::Open(song) => {
                self.piano.let_all_go(&mut tell);
                self.piano.hands.set(song.easy, &mut tell);
                player.stop();
                self.live.apply(Event::AllOff);
                self.repeats.clear();
                self.theremin.let_go();
                self.mix = song.mix;
                self.live.set_parts(song.first());
                self.live.take_song(&song);
                player.set_parts(&song);
                player.set_song(song);
            }
            Order::Run { .. }
            | Order::RunFrom { .. }
            | Order::Around { .. }
            | Order::Next(_)
            | Order::Only(_)
            | Order::Stop => self.conduct(&order, heard),
            Order::Panic => {
                self.piano.let_all_go(&mut tell);
                self.theremin.let_go();
                tell(Event::AllOff);
                self.hush.is_closing = true;
            }
            Order::Repeat(grid) => {
                let toggled = &self.toggled;
                self.repeats
                    .set(grid, |part, note| toggled.goes_on(part, note));
            }
            Order::Click(on) => click.on = on,
            Order::Ahead(ahead) => player.pass_once(ahead),
            Order::Volume(volume) => self.volume = level(volume).unwrap_or(self.volume),
            Order::Push(how) => player.set_push(pushed(how)),
            Order::Bend(_)
            | Order::Mod(_)
            | Order::NextWords(_)
            | Order::ChosenWords
            | Order::Ready(_)
            | Order::AtEnd(_)
            | Order::NextSong(_)
            | Order::Settled(_) => {}
        }
    }

    fn conduct(&mut self, order: &Order, heard: &mut impl FnMut(Heard)) {
        let is_alone = self.live.is_silent() && self.theremin.is_silent();
        let last = (self.frames / BLOCK).checked_sub(1);
        let hand = last.and_then(|last| self.played.get(last)).map(Lanes::last);
        let hand = hand.filter(|_| !is_alone);
        let Some(SongHalf { player, before, .. }) = self.song.as_deref_mut() else {
            return;
        };
        let begins = match order {
            Order::RunFrom { .. } | Order::Around { .. } => player.position().is_none(),
            _ => false,
        };
        if is_from_the_start(order) || begins && self.table.has_sound_in_boxes() {
            before.begin_again(player, &mut self.table, hand);
        } else if begins {
            self.table.begin_boxes(&player.rigged());
        }
        conduct(player, order, heard);
    }

    /// How many frames can be worked out before the next song begins, up to a whole piece.
    fn frames_left(&self) -> usize {
        let song = self.song.as_ref();
        song.and_then(|song| self.leaving.blocks_left(&song.player, PIECE / BLOCK))
            .map_or(PIECE, |blocks| blocks * BLOCK)
    }

    /// Goes on with the next song, when this is the moment for it.
    fn change_song(&mut self, heard: &mut impl FnMut(Heard)) {
        if self.frames_left() > 0 {
            return;
        }
        self.take(Order::Play(Event::AllOff), heard);
        let Some((half, song)) = self.song.as_deref_mut().zip(self.leaving.take(heard)) else {
            return;
        };
        self.piano.hands.set(song.easy, &mut |_| {});
        self.words.forget();
        let now = Voices {
            player: &mut half.player,
            live: &mut self.live,
            theremin: &mut self.theremin,
            theremin_gain: &mut self.theremin_gain,
            theremin_way: &mut self.theremin_way,
            mix: &mut self.mix,
            table: &mut self.table,
        };
        half.before.change(now, song);
        // What rings out stays bent as it was.
        self.hand.rest();
        self.live.set_wheels(self.piano.keys.part, self.hand.now());
    }

    /// Lets go of what repeats on a pad that has another note now.
    fn leave(&mut self, (part, note): (u8, Option<u8>), heard: &mut impl FnMut(Heard)) {
        if self.live.note_of(part) == note {
            return;
        }
        let at = self.position();
        let live = &mut self.live;
        self.repeats.leave(part, &mut |event| {
            live.apply(event);
            heard(Heard::Live { at, event });
        });
    }

    /// Says which place waits, when that is another one now.
    fn tell_waiting(&mut self, heard: &mut impl FnMut(Heard)) {
        let place = self.song.as_ref().and_then(|song| song.player.waiting());
        if place != self.told_waiting {
            self.told_waiting = place;
            heard(Heard::Waiting { place });
        }
    }

    /// Ends everything that sounds, now that nothing is heard.
    fn cut(&mut self) {
        self.live.cut();
        self.theremin.cut();
        self.table.silence();
        if let Some(song) = &mut self.song {
            song.player.cut();
            song.before.cut();
        }
    }

    /// Works out enough whole blocks for `wanted` frames, or as many as fit in a piece.
    fn next_piece(&mut self, wanted: usize, heard: &mut impl FnMut(Heard)) {
        let most = self.frames_left().max(BLOCK);
        self.frames = wanted.next_multiple_of(BLOCK).clamp(BLOCK, most);
        self.used = 0;
        if self.hush.turns() {
            self.cut();
        }
        let origin = self.song.as_ref().map_or(0, |song| song.player.origin());
        let (now, ticks, swing) = self.ticks();
        let mut clock = self.song.as_ref().map(|song| song.player.clock());
        if let Some(mut song) = self.song.take() {
            song.frames = self.frames;
            self.helper.start(song);
        }
        let levels = self.mix.levels;
        // The song has the other half now, and gets the new words when it is back.
        let mut said = [false; PARTS];
        let blocks = self.played.iter_mut().take(self.frames / BLOCK);
        for (passed, block) in blocks.enumerate() {
            // What walks by itself keeps to the steps, also when they swing.
            let (written, passing) =
                swing.passing(now.map(|now| now + passed as f64 * ticks), ticks);
            let moment = Moment {
                now: written,
                ticks: passing,
                seconds: self.block_seconds,
            };
            let at = now.map(|now| (now + passed as f64 * ticks) as i64 - origin);
            let (live, repeats) = (&mut self.live, &mut self.repeats);
            let words = &mut self.words;
            // What is played again at the same moment says the same word.
            let mut is_new = [true; PARTS];
            let mut next = |live: &mut Synth, event, at| {
                let Event::NoteOn { part, .. } = event else {
                    return None;
                };
                let is_new = is_new.get_mut(usize::from(part))?;
                if !std::mem::take(is_new) {
                    return None;
                }
                let Turn { event, chosen } = words.before(part, live.part(part))?;
                live.apply(event);
                if let Some(said) = said.get_mut(usize::from(part)) {
                    *said = true;
                }
                Some(Heard::Turned { at, event, chosen })
            };
            // An arpeggio repeats what is held in its own way.
            let walks = self.piano.hands.walks();
            self.piano.hands.pass(moment, &mut |event| {
                if walks {
                    next(live, event, at).into_iter().for_each(&mut *heard);
                } else {
                    repeats.follow(event);
                }
                live.apply(event);
                heard(Heard::Live { at, event });
            });
            repeats.pass(moment, &mut |event, written| {
                let at = at.map(|_| swing.heard(written).round() as i64 - origin);
                next(live, event, at).into_iter().for_each(&mut *heard);
                live.apply(event);
                heard(Heard::Again { at, event });
            });
            let mut lanes = Lanes::default();
            self.live.render_at(clock, levels, &mut lanes);
            clock = clock.map(Clock::next);
            let wanted = levels.gains(self.mix.theremin.into());
            let gains = self.theremin_gain.next(wanted, self.block_seconds);
            let hand = std::array::from_fn(|_| self.theremin.next());
            let route = self.mix.theremin.into();
            let way = (self.live.way_of(route), Lane::Main);
            let none = None::<std::iter::Empty<Frame>>;
            self.theremin_way
                .add(hand, gains, none, way, self.block_seconds, &mut lanes);
            *block = lanes;
        }
        self.song = self.helper.finish();
        for (part, _) in (0..).zip(said).filter(|(_, said)| *said) {
            if let Some((song, to)) = self.song.as_mut().zip(self.live.part(part)) {
                song.player.apply(Event::Part { part, to: *to });
            }
        }
        self.come_together(heard);
    }

    /// What the hands play and what the song plays, through the effects and on to the speakers.
    fn come_together(&mut self, heard: &mut impl FnMut(Heard)) {
        if let Some(song) = &mut self.song {
            let rigged = song.player.rigged();
            let sounds = self
                .played
                .iter()
                .zip(&mut song.sound[..])
                .zip(&song.clicks);
            let sounds = sounds.zip(&song.rung).zip(&song.asked);
            let blocks = self.piece.chunks_mut(BLOCK).zip(sounds);
            for (block, ((((played, sound), clicks), rung), asked)) in
                blocks.take(self.frames / BLOCK)
            {
                sound.join(played);
                let both = self.table.next(sound, clicks, (asked, &rigged));
                let gains = self.volume_gain.next([self.volume; 2], self.block_seconds);
                let frames = block.iter_mut().zip(both).zip(rung);
                for (((out, [left, right]), rung), gain) in frames.zip(gains) {
                    let open = self.hush.next();
                    *out = [
                        finish((left + rung[0]) * gain[0]) * open,
                        finish((right + rung[1]) * gain[1]) * open,
                    ];
                }
            }
            song.heard.drain(..).for_each(heard);
        } else {
            self.piece = [SILENCE; PIECE];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 48_000;

    fn loudest(sound: &[f32]) -> f32 {
        sound.iter().fold(0.0, |top, x| top.max(x.abs()))
    }

    fn deck() -> Deck<Alone> {
        Deck::new(RATE, Arc::default(), Alone::default())
    }

    fn played(
        deck: &mut Deck<Alone>,
        orders: impl IntoIterator<Item = Order>,
        frames: usize,
    ) -> Vec<f32> {
        let mut orders = orders.into_iter();
        let mut sound = vec![0.0; frames];
        deck.fill(&mut sound, 1, || orders.next(), |_| {});
        sound
    }

    #[test]
    fn a_click_is_short_and_higher_on_the_first_beat() {
        let frames = (CLICK_SECONDS * RATE as f32) as usize;
        for (beat, pitch) in [(Beat::First, 1_600.0), (Beat::Other, 1_100.0)] {
            let mut click = Click {
                on: true,
                pitch: 0.0,
                phase: 0.3,
                loudness: 0.0,
                sample_rate: RATE as f32,
            };
            assert_eq!(click.next(), 0.0);
            click.start(beat);
            let sound: Vec<f32> = (0..frames).map(|_| click.next()).collect();
            let ups = sound.windows(2).filter(|x| x[0] < 0.0 && x[1] >= 0.0);
            let expected = pitch * CLICK_SECONDS;
            assert!((ups.count() as f32 - expected).abs() <= 1.0, "{beat:?}");
            assert!((0.3..=CLICK_VOLUME).contains(&loudest(&sound)));
            // It has come down to a third.
            assert!((click.loudness - CLICK_VOLUME * 0.367_9).abs() < 1e-3);
            for _ in 0..frames * 10 {
                click.next();
            }
            let left = click.loudness;
            assert!(left < 1e-4);
            assert_eq!([click.next(), click.loudness], [0.0, left]);
        }
    }

    #[test]
    fn the_click_is_heard_only_when_it_is_on_or_counts_in() {
        let run = |on, count_in| {
            let orders = [
                Order::Click(on),
                Order::Run {
                    count_in,
                    whole: false,
                },
            ];
            played(&mut deck(), orders, RATE as usize)
        };
        assert!(loudest(&run(true, false)) > 0.1);
        assert!(loudest(&run(false, true)) > 0.1);
        assert_eq!(loudest(&run(false, false)), 0.0);
        assert_eq!(
            loudest(&played(&mut deck(), [Order::Click(true)], 480)),
            0.0
        );
    }

    #[test]
    fn it_says_where_the_song_is() {
        let mut deck = deck();
        assert_eq!(deck.position(), None);
        // A second at 100 beats per minute.
        played(
            &mut deck,
            [Order::Run {
                count_in: false,
                whole: false,
            }],
            RATE as usize,
        );
        assert!(deck.position().is_some_and(|at| (at - 1_600).abs() <= 1));
        played(&mut deck, [Order::Stop], 1);
        assert_eq!(deck.position(), None);
    }

    #[test]
    fn it_works_ahead_no_further_than_it_has_to() {
        let mut deck = deck();
        for (asked, frames) in [(1, BLOCK), (BLOCK + 1, BLOCK * 2), (PIECE * 9, PIECE)] {
            deck.next_piece(asked, &mut |_| {});
            assert_eq!(deck.frames, frames);
        }
    }

    #[test]
    fn every_channel_gets_the_same_sound_however_it_is_asked_for() {
        let run = || {
            [Order::Run {
                count_in: false,
                whole: false,
            }]
        };
        let whole = played(&mut deck(), run(), 4_800);
        assert!(loudest(&whole) > 0.1);
        for (channels, frames) in [(1, 7), (2, 100), (3, 1_600)] {
            let mut deck = deck();
            let mut orders = run().into_iter();
            let mut wide = vec![0.0; 4_800 * channels];
            for part in wide.chunks_mut(frames * channels) {
                deck.fill(part, channels, || orders.next(), |_| {});
            }
            for (frame, x) in wide.chunks(channels).zip(&whole) {
                assert_eq!(frame, vec![*x; channels], "{channels} channels");
            }
        }
    }

    #[test]
    fn a_key_without_force_is_let_go() {
        let press = |velocity| {
            Order::Play(Event::NoteOn {
                part: KEYS,
                note: 60,
                velocity,
            })
        };
        let mut heard = Vec::new();
        let mut orders = [press(0.8), press(0.0)].into_iter();
        deck().fill(&mut [0.0; 12], 1, || orders.next(), |what| heard.push(what));
        let keys = heard
            .iter()
            .filter(|what| matches!(what, Heard::Key { .. }));
        assert_eq!(keys.count(), 1);
        let off = Event::NoteOff {
            part: KEYS,
            note: 60,
        };
        let last = Heard::Live {
            at: None,
            event: off,
        };
        assert_eq!(heard.last(), Some(&last));
    }
}
