//! Shares the beat with other MIDI devices: the deck leads, or it follows. The maths is in `deck-clock`.
//!
//! It has a thread of its own, because the thread of the sound may not wait, and the window is far too late. The
//! sound says when every beat will be heard, and every tick goes out at that moment.

pub mod cables;
pub mod following;
pub mod leading;
mod sound_clock;

use crate::app::locked;
use crate::audio::{Piece, Wires};
use cables::{Cable, Socket, Sockets};
use crossbeam_queue::ArrayQueue;
use deck_clock::{Message, to_bytes};
use deck_core::Order;
use following::{Asks, Following, Hears};
use leading::{Leading, Stretch};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::thread::Thread;
use std::time::{Duration, Instant};
use ts_rs::TS;

/// Far more than come at once.
const WAITING: usize = 1_024;
/// The longest that it sleeps while the deck leads. The next piece of sound can come any moment.
const NAP: Duration = Duration::from_millis(2);
/// While the deck follows, a message wakes it.
const REST: Duration = Duration::from_millis(5);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub enum BeatWay {
    #[default]
    Off,
    /// The other devices follow the deck.
    Leads,
    /// The deck follows another device.
    Follows,
}

/// What somebody chose. It belongs to this computer or deck, and not to the song.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default)]
pub struct ChosenBeat {
    pub way: BeatWay,
    /// The device that the deck leads.
    pub output: Option<String>,
}

/// How it goes now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub enum BeatState {
    #[default]
    Off,
    Leads,
    /// Nothing is chosen to lead, or it is not plugged in.
    NoDevice,
    Follows,
    /// No clock comes.
    Waits,
    /// The clock stopped coming while the song played. The song goes on.
    Lost,
}

/// All of it as the window shows it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct SharedBeat {
    way: BeatWay,
    state: BeatState,
    /// The devices that the deck can lead.
    outputs: Vec<String>,
    output: Option<String>,
    /// The device that the deck follows.
    source: Option<String>,
    /// Its speed, in beats per minute.
    tempo: Option<u32>,
}

/// What another device did with the song. The window did not ask for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub enum Led {
    /// The open part goes round.
    Part,
    Whole,
    Stop,
}

/// A message that a MIDI device sent.
struct Letter {
    device: String,
    now: Instant,
    /// What the driver says, in seconds since any moment.
    stamp: f64,
    bytes: [u8; 3],
    length: usize,
}

struct Plugged {
    id: String,
    cable: Box<dyn Cable>,
}

struct Desk {
    chosen: ChosenBeat,
    outputs: Vec<String>,
    plugged: Option<Plugged>,
    leading: Leading,
    following: Following<Order>,
    told: SharedBeat,
    is_new: bool,
    /// Times are counted from here.
    since: Instant,
}

/// How long the thread may sleep.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sleep {
    /// To the moment.
    For(Duration),
    /// Or until something comes.
    Until(Duration),
    /// Until somebody wants to share the beat.
    Long,
}

/// The shared beat. Everybody can reach it, and its thread does the work.
pub struct Beat {
    letters: ArrayQueue<Letter>,
    is_following: AtomicBool,
    /// Whether Play is for the whole song.
    plays_whole: AtomicBool,
    pub news: ArrayQueue<Led>,
    thread: OnceLock<Thread>,
    sockets: Box<dyn Sockets>,
    desk: Mutex<Desk>,
}

impl Beat {
    pub fn new(chosen: ChosenBeat, sockets: Box<dyn Sockets>) -> Self {
        Self {
            letters: ArrayQueue::new(WAITING),
            is_following: AtomicBool::new(false),
            plays_whole: AtomicBool::new(false),
            news: ArrayQueue::new(WAITING),
            thread: OnceLock::new(),
            sockets,
            desk: Mutex::new(Desk {
                chosen,
                outputs: Vec::new(),
                plugged: None,
                leading: Leading::default(),
                following: Following::default(),
                told: SharedBeat::default(),
                is_new: false,
                since: Instant::now(),
            }),
        }
    }

    /// The thread that calls `turn`, which can be woken from now on.
    pub fn works_here(&self) {
        let _ = self.thread.set(std::thread::current());
    }

    fn wake(&self) {
        if let Some(thread) = self.thread.get() {
            thread.unpark();
        }
    }

    pub fn chosen(&self) -> ChosenBeat {
        locked(&self.desk).chosen.clone()
    }

    pub fn plays_whole(&self, is_whole: bool) {
        self.plays_whole.store(is_whole, Ordering::Relaxed);
    }

    pub fn is_for_whole(&self) -> bool {
        self.plays_whole.load(Ordering::Relaxed)
    }

    /// Goes on in another way. A device that the deck led stops, and the song gets its own speed back.
    pub fn choose(&self, chosen: ChosenBeat, wires: &Wires) {
        let (held, plugged) = {
            let mut desk = locked(&self.desk);
            desk.stop_the_others();
            let is_other = desk.chosen.output != chosen.output || chosen.way != BeatWay::Leads;
            desk.chosen = chosen;
            desk.leading = Leading::default();
            let old = std::mem::take(&mut desk.following);
            self.set_up(&desk, wires);
            (old.into_held(), desk.plugged.take_if(|_| is_other))
        };
        // Closing a port can take a while.
        drop(plugged);
        if let Some(order) = held {
            wires.order(order);
        }
        self.plug();
        self.wake();
    }

    /// Lets the sound say where it is, or not.
    pub fn begin(&self, wires: &Wires) {
        self.set_up(&locked(&self.desk), wires);
    }

    fn set_up(&self, desk: &Desk, wires: &Wires) {
        let way = desk.chosen.way;
        self.is_following
            .store(way == BeatWay::Follows, Ordering::Relaxed);
        while self.letters.pop().is_some() {}
        wires.lead(None);
        wires.share(way != BeatWay::Off);
    }

    /// The app closes, and the others should not play on alone.
    pub fn end(&self) {
        locked(&self.desk).stop_the_others();
    }

    /// Whether somebody wants to know which devices there are.
    pub fn needs_sockets(&self) -> bool {
        locked(&self.desk).chosen.way == BeatWay::Leads
    }

    /// Looks which devices there are, and plugs in the one that somebody chose. It opens no other one.
    pub fn plug(&self) {
        let all = self.sockets.all();
        let wanted = {
            let mut desk = locked(&self.desk);
            let outputs: Vec<_> = all.iter().map(|one| one.label.clone()).collect();
            desk.is_new |= desk.outputs != outputs;
            desk.outputs = outputs;
            let is_there = |plugged: &Plugged| all.iter().any(|one| one.id == plugged.id);
            let gone = desk.plugged.take_if(|plugged| !is_there(plugged));
            if gone.is_some() {
                desk.leading.forget();
            }
            let wanted = desk.wanted(&all).map(|one| one.id.clone());
            drop(desk);
            drop(gone);
            wanted
        };
        let Some(id) = wanted else {
            return;
        };
        let Some(cable) = self.sockets.open(&id) else {
            return;
        };
        let mut desk = locked(&self.desk);
        // Somebody may have chosen something else meanwhile.
        if desk.wanted(&all).is_some_and(|one| one.id == id) {
            desk.leading.forget();
            desk.plugged = Some(Plugged { id, cable });
        }
    }

    /// Takes a message when it is for the clock. Nothing else does anything with those.
    pub fn hear(&self, device: &str, stamp: u64, message: &[u8]) -> bool {
        let is_clock = matches!(message, [0xF2 | 0xF8 | 0xFA..=0xFC, ..]);
        if is_clock && self.is_following.load(Ordering::Relaxed) {
            self.post(device, Instant::now(), stamp, message);
            self.wake();
        }
        is_clock
    }

    /// The stamp is in millionths of a second.
    pub fn post(&self, device: &str, now: Instant, stamp: u64, message: &[u8]) {
        for part in message.chunks(3) {
            let mut bytes = [0; 3];
            bytes
                .iter_mut()
                .zip(part)
                .for_each(|(to, from)| *to = *from);
            self.letters.force_push(Letter {
                device: device.to_owned(),
                now,
                stamp: stamp as f64 / 1e6,
                bytes,
                length: part.len(),
            });
        }
    }

    /// Lets something wait for the next bar of the device that the deck follows. Gives it back when there is
    /// none. `from` is the beat at which it begins.
    pub fn hold(&self, order: Order, from: f64, now: Instant) -> Option<Order> {
        if !self.is_following.load(Ordering::Relaxed) {
            return Some(order);
        }
        let desk = &mut *locked(&self.desk);
        let now = desk.seconds(now);
        desk.following.hold(order, from, now)
    }

    /// Nothing waits for a bar any more.
    pub fn let_go(&self) {
        if self.is_following.load(Ordering::Relaxed) {
            locked(&self.desk).following.let_go();
        }
    }

    /// Says where the other device is, in beats, when the song that begins now is at 0. Gives false when the
    /// song is there already.
    pub fn begins(&self, beat: f64, base: f64, now: Instant) -> bool {
        let desk = &mut *locked(&self.desk);
        let now = desk.seconds(now);
        desk.following.begins(beat, base, now)
    }

    /// Does what has to be done now. What another device asks for is told to `ask`.
    pub fn turn(&self, wires: &Wires, now: Instant, mut ask: impl FnMut(Asks)) -> Sleep {
        let desk = &mut *locked(&self.desk);
        let sleep = match desk.chosen.way {
            BeatWay::Off => Sleep::Long,
            BeatWay::Leads => desk.lead(wires, now),
            BeatWay::Follows => {
                desk.follow(&self.letters, wires, now, &mut ask);
                Sleep::Until(REST)
            }
        };
        desk.look();
        sleep
    }

    pub fn shown(&self) -> SharedBeat {
        let mut desk = locked(&self.desk);
        desk.look();
        SharedBeat {
            outputs: desk.outputs.clone(),
            ..desk.told.clone()
        }
    }

    /// What the window has to be told, when that changed.
    pub fn told(&self) -> Option<SharedBeat> {
        let is_new = std::mem::take(&mut locked(&self.desk).is_new);
        is_new.then(|| self.shown())
    }

    #[cfg(test)]
    pub fn while_locked<T>(&self, then: impl FnOnce() -> T) -> T {
        let _desk = locked(&self.desk);
        then()
    }
}

fn stretch(piece: Piece, seconds: impl Fn(Instant) -> f64) -> Stretch {
    Stretch {
        heard: seconds(piece.heard),
        seconds: piece.seconds,
        from: piece.from,
        until: piece.until,
        beats_per_second: piece.beats_per_second,
    }
}

impl Desk {
    fn seconds(&self, at: Instant) -> f64 {
        at.saturating_duration_since(self.since).as_secs_f64()
    }

    /// The device that has to be opened, if it is there and not open yet.
    fn wanted<'a>(&self, all: &'a [Socket]) -> Option<&'a Socket> {
        let chosen = self.chosen.output.as_deref()?;
        let is_free = self.plugged.is_none() && self.chosen.way == BeatWay::Leads;
        all.iter().find(|one| is_free && one.label == chosen)
    }

    fn lead(&mut self, wires: &Wires, now: Instant) -> Sleep {
        while let Some(piece) = wires.pieces.pop() {
            let piece = stretch(piece, |at| self.seconds(at));
            // Without a device nobody waits for the beginning.
            if self.plugged.is_some() {
                self.leading.follow(piece);
            }
        }
        let now = self.seconds(now);
        self.leading.look(now);
        while let Some(message) = self.leading.due(now) {
            self.send(message);
        }
        let next = self.leading.next().map(|next| (next - now).max(0.0));
        Sleep::For(next.map_or(NAP, |next| Duration::from_secs_f64(next).min(NAP)))
    }

    /// A device that takes nothing any more is gone.
    fn send(&mut self, message: Message) {
        let bytes = to_bytes(message);
        let is_gone = |plugged: &mut Plugged| !plugged.cable.send(bytes.as_ref());
        if self.plugged.take_if(is_gone).is_some() {
            self.leading.forget();
        }
    }

    fn stop_the_others(&mut self) {
        if let Some(message) = self.leading.end() {
            self.send(message);
        }
    }

    fn follow(
        &mut self,
        letters: &ArrayQueue<Letter>,
        wires: &Wires,
        now: Instant,
        ask: &mut impl FnMut(Asks),
    ) {
        while let Some(letter) = letters.pop() {
            let times = (self.seconds(letter.now), letter.stamp);
            let bytes = letter.bytes.get(..letter.length).unwrap_or_default();
            self.following.hear(&letter.device, times, bytes, &mut *ask);
        }
        let is_playing = wires.position().is_some();
        let seconds = self.seconds(now);
        self.following.look(seconds, is_playing);
        while let Some(piece) = wires.pieces.pop() {
            let piece = stretch(piece, |at| self.seconds(at));
            self.following.follow(piece);
        }
        wires.lead(self.following.led());
        if let Some(order) = self.following.release(seconds) {
            wires.order(order);
        }
    }

    /// Sees whether the window has to hear something.
    fn look(&mut self) {
        let state = match self.chosen.way {
            BeatWay::Off => BeatState::Off,
            BeatWay::Leads if self.plugged.is_some() => BeatState::Leads,
            BeatWay::Leads => BeatState::NoDevice,
            BeatWay::Follows => match self.following.hears() {
                Hears::Nothing => BeatState::Waits,
                Hears::Clock => BeatState::Follows,
                Hears::Lost => BeatState::Lost,
            },
        };
        let tempo = self.following.led().map(|led| led.tempo.round() as u32);
        let source = self.following.device();
        let told = &self.told;
        let is_same = told.way == self.chosen.way
            && told.state == state
            && told.tempo == tempo
            && told.output == self.chosen.output
            && told.source.as_deref() == source;
        if !is_same {
            self.told = SharedBeat {
                way: self.chosen.way,
                state,
                outputs: Vec::new(),
                output: self.chosen.output.clone(),
                source: source.map(str::to_owned),
                tempo,
            };
            self.is_new = true;
        }
    }
}
