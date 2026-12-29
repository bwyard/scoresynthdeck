//! What the knobs, sliders, buttons and pedals of a MIDI device do. Nothing here is on the sound thread.

use deck_core::{EffectDial, MixDial, ShapeDial};
use serde::{Deserialize, Serialize};
use std::time::Instant;
use ts_rs::TS;

/// The pedal that lets notes sound on has this number on every keyboard.
const SUSTAIN: u8 = 64;
/// The same for Mod.
const MOD: u8 = 1;
/// The pads have this channel, and nothing there bends the keys.
const DRUM_CHANNEL: u8 = 9;
/// A keyboard says with this that Pitch and Mod are as at the start.
const ALL_BACK: u8 = 121;
/// The middle of the pitch, which goes from 0 to 16383.
const MIDDLE: i32 = 8_192;
/// A spring does not always come back to the exact middle.
const LOOSE: i32 = 64;
/// How many half steps the pitch can be bent at most, and how many when nobody chose.
const MOST_BEND: u8 = 12;
pub const USUAL_BEND: u8 = 2;
/// The numbers from here on are not for knobs, but for messages such as "all notes off".
const NO_KNOB: u8 = 120;
/// Half of the way down. From here on a pedal or button is pressed.
const PRESSED: u8 = 64;
/// About one step of a MIDI knob, on a dial from 0 to 1.
const NEAR: f32 = 0.01;
/// How many places of a knob can be on their way to the sound at once.
const ON_THEIR_WAY: usize = 64;

/// What a job does. The first ones are for something that turns, and those from `Hold` on for something that is
/// pressed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Does {
    Volume,
    Level(MixDial),
    ThisSound,
    Knob(usize),
    /// How this sound starts and fades, and its filter.
    Shape(ShapeDial),
    /// One of the effects over everything.
    Effect(EffectDial),
    Speed,
    Hold,
    /// One beat of the speed.
    Tap,
    /// While it is down, the song goes a little faster, or slower below zero.
    Push(f32),
    /// What the window calls it.
    Command(&'static str),
}

#[derive(Debug)]
pub struct Job {
    /// It is in the settings of somebody, so it never changes.
    id: &'static str,
    name: &'static str,
    does: Does,
}

const fn job(id: &'static str, name: &'static str, does: Does) -> Job {
    Job { id, name, does }
}

/// Everything there is to give away. A new job is one line here.
const JOBS: [Job; 31] = [
    job("volume", "Volume", Does::Volume),
    job("one", "Group 1", Does::Level(MixDial::One)),
    job("two", "Group 2", Does::Level(MixDial::Two)),
    job("fade", "Fade", Does::Level(MixDial::Fade)),
    job("thisSound", "This sound", Does::ThisSound),
    job("knob1", "Sound knob 1", Does::Knob(0)),
    job("knob2", "Sound knob 2", Does::Knob(1)),
    job("knob3", "Sound knob 3", Does::Knob(2)),
    job("knob4", "Sound knob 4", Does::Knob(3)),
    job("start", "Sound start", Does::Shape(ShapeDial::Attack)),
    job("soundFade", "Sound fade", Does::Shape(ShapeDial::Release)),
    job("filter", "Sound filter", Does::Shape(ShapeDial::Cutoff)),
    job("edge", "Sound edge", Does::Shape(ShapeDial::Resonance)),
    job("echo", "Echo", Does::Effect(EffectDial::Echo)),
    job("echoTime", "Echo time", Does::Effect(EffectDial::EchoTime)),
    job("reverb", "Reverb", Does::Effect(EffectDial::Reverb)),
    job("room", "Room size", Does::Effect(EffectDial::Room)),
    job("speed", "Speed", Does::Speed),
    job("hold", "Hold notes", Does::Hold),
    job("play", "Play", Does::Command("play")),
    job("record", "Record", Does::Command("record")),
    job("undo", "Undo", Does::Command("undo")),
    job("repeat", "Hold to repeat", Does::Command("repeat")),
    job("nextSound", "Next sound", Does::Command("nextSound")),
    job(
        "previousSound",
        "Previous sound",
        Does::Command("previousSound"),
    ),
    job("nextPart", "Next part", Does::Command("nextPart")),
    job("nextSong", "Next song", Does::Command("nextSong")),
    job("tap", "Tap the speed", Does::Tap),
    job("push", "Faster while held", Does::Push(1.0)),
    job("pull", "Slower while held", Does::Push(-1.0)),
    job("panic", "Panic", Does::Command("panic")),
];

impl Job {
    fn is_press(&self) -> bool {
        matches!(
            self.does,
            Does::Hold | Does::Tap | Does::Push(_) | Does::Command(_)
        )
    }
}

fn job_of(id: &str) -> Option<&'static Job> {
    JOBS.iter().find(|job| job.id == id)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub enum HandleKind {
    Control,
    /// A key or a pad.
    Note,
}

/// One thing on a MIDI device that can be turned or pressed.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[ts(export)]
pub struct Handle {
    pub device: String,
    pub kind: HandleKind,
    pub channel: u8,
    pub number: u8,
}

/// Which job somebody gave to what. It belongs to this computer or deck, and not to the song.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Assigned {
    pub handle: Handle,
    pub job: String,
    /// Some pedals send their highest number when nobody stands on them.
    #[serde(default)]
    pub is_reversed: bool,
}

#[derive(Clone, Debug, Serialize, TS)]
#[ts(export, rename = "Job")]
#[serde(rename_all = "camelCase")]
struct ShownJob {
    id: &'static str,
    name: &'static str,
    /// Whether it is for a button, key or pedal, and not for a knob.
    is_press: bool,
}

#[derive(Clone, Debug, Serialize, TS)]
#[ts(export, rename = "Assigned")]
#[serde(rename_all = "camelCase")]
struct ShownAssigned {
    handle: Handle,
    job: String,
    is_reversed: bool,
    is_plugged: bool,
}

/// All of it as the window shows it.
#[derive(Clone, Debug, Serialize, TS)]
#[ts(export)]
pub struct Midi {
    jobs: Vec<ShownJob>,
    assigned: Vec<ShownAssigned>,
    /// The job that goes to whatever is touched next.
    learning: Option<&'static str>,
    /// How many half steps the pitch goes up and down.
    bend: u8,
}

/// Where a knob is, from 0 to 1. Its middle is the exact middle.
fn place(value: u8) -> f32 {
    let value = f32::from(value);
    if value <= 64.0 {
        value / 128.0
    } else {
        0.5 + (value - 64.0) / 126.0
    }
}

/// Where the pitch is, from -1 to 1. Both ends and the middle are exact.
fn bent(low: u8, high: u8) -> f32 {
    let away = ((i32::from(high) << 7) | i32::from(low)) - MIDDLE;
    let most = if away > 0 { MIDDLE - 1 } else { MIDDLE };
    if away.abs() <= LOOSE {
        0.0
    } else {
        (away as f32 / most as f32).clamp(-1.0, 1.0)
    }
}

/// Pitch or Mod of whatever moved it last. Some keyboards bend each note on a channel of its own, and leave it bent
/// when the note ends. So the last message counts, also when it is the middle, and older ones are forgotten.
#[derive(Debug, Default)]
struct Wheel {
    last: Option<(String, u8, f32)>,
    was: f32,
}

impl Wheel {
    fn turn(&mut self, device: &str, channel: u8, to: f32) {
        self.last = Some((device.to_owned(), channel, to));
    }

    /// Back to the middle, if this channel moved it last.
    fn let_go(&mut self, device: &str, channel: u8) {
        self.last
            .take_if(|(name, at, _)| (name.as_str(), *at) == (device, channel));
    }

    fn unplug(&mut self, device: &str) {
        self.last.take_if(|(name, ..)| name == device);
    }

    /// Where it is now, if that is new. It goes this far.
    fn news(&mut self, far: f32) -> Option<f32> {
        let now = self.last.as_ref().map_or(0.0, |(.., to)| to * far);
        let before = std::mem::replace(&mut self.was, now);
        (now.to_bits() != before.to_bits()).then_some(now)
    }
}

/// Lets a knob change something only once it has come to where that is now, so nothing jumps.
#[derive(Clone, Debug, Default)]
struct Grip {
    last: Option<f32>,
    /// What the knob asked for lately. The sound answers a moment later, with one of these.
    asked: Vec<f32>,
}

impl Grip {
    fn takes(&mut self, value: f32, now: f32) -> bool {
        let last = self.last.replace(value);
        let answer = self.asked.iter().position(|at| (at - now).abs() <= NEAR);
        if let Some(answer) = answer {
            self.asked.drain(..answer);
        } else {
            // It never had it, or something else has moved it since.
            self.asked.clear();
            let is_near = (value - now).abs() <= NEAR;
            let has_passed = last.is_some_and(|last| (last - now) * (value - now) <= 0.0);
            if !is_near && !has_passed {
                return false;
            }
            self.asked.push(now);
        }
        if self.asked.len() == ON_THEIR_WAY {
            self.asked.remove(1);
        }
        self.asked.push(value);
        true
    }
}

/// Something that has a job, and how it is now.
#[derive(Debug)]
struct Worker {
    assigned: Assigned,
    does: Does,
    grip: Grip,
    is_down: bool,
    /// Where it was turned to, until that is done.
    turned: Option<f32>,
}

impl Worker {
    fn new(assigned: Assigned) -> Option<Self> {
        let does = job_of(&assigned.job)?.does;
        Some(Self {
            assigned,
            does,
            grip: Grip::default(),
            is_down: false,
            turned: None,
        })
    }
}

/// What was touched, and how far it is.
struct Touch {
    handle: Handle,
    value: u8,
}

fn touch(device: &str, message: &[u8]) -> Option<Touch> {
    let [status, number, value] = *message else {
        return None;
    };
    let (kind, value) = match status & 0xF0 {
        0x80 => (HandleKind::Note, 0),
        0x90 => (HandleKind::Note, value),
        0xB0 if number < NO_KNOB => (HandleKind::Control, value),
        _ => return None,
    };
    let handle = Handle {
        device: device.to_owned(),
        kind,
        channel: status & 0x0F,
        number,
    };
    Some(Touch { handle, value })
}

/// Who has which job, and what they were asked to do since the last time.
#[derive(Debug)]
pub struct Jobs {
    workers: Vec<Worker>,
    plugged: Vec<String>,
    learning: Option<&'static Job>,
    /// The pedals that let notes sound on now.
    holding: Vec<Handle>,
    was_holding: bool,
    /// What makes the song faster or slower now, and how. The last one counts.
    pushing: Vec<(Handle, f32)>,
    was_pushing: f32,
    pitch: Wheel,
    modulation: Wheel,
    /// How many half steps the pitch goes up and down.
    bend: u8,
    /// The seconds since `begun` at which the speed was tapped.
    taps: Vec<f64>,
    begun: Instant,
    pressed: Vec<&'static str>,
    /// What was pressed just now, for what can't wait for the window.
    just_pressed: Option<&'static str>,
    /// What the buttons of the deck do.
    buttons: Vec<(String, String)>,
    is_new: bool,
}

impl Default for Jobs {
    fn default() -> Self {
        Self {
            workers: Vec::new(),
            plugged: Vec::new(),
            learning: None,
            holding: Vec::new(),
            was_holding: false,
            pushing: Vec::new(),
            was_pushing: 0.0,
            pitch: Wheel::default(),
            modulation: Wheel::default(),
            bend: USUAL_BEND,
            taps: Vec::new(),
            begun: Instant::now(),
            pressed: Vec::new(),
            just_pressed: None,
            buttons: Vec::new(),
            is_new: false,
        }
    }
}

impl Jobs {
    pub fn new(assigned: Vec<Assigned>, bend: u8) -> Self {
        Self {
            workers: assigned.into_iter().filter_map(Worker::new).collect(),
            bend: bend.clamp(1, MOST_BEND),
            ..Self::default()
        }
    }

    pub fn assigned(&self) -> Vec<Assigned> {
        self.workers.iter().map(|it| it.assigned.clone()).collect()
    }

    pub fn shown(&self) -> Midi {
        let jobs = JOBS.iter().map(|job| ShownJob {
            id: job.id,
            name: job.name,
            is_press: job.is_press(),
        });
        let assigned = self.assigned().into_iter().map(|it| ShownAssigned {
            is_plugged: self.plugged.contains(&it.handle.device),
            handle: it.handle,
            job: it.job,
            is_reversed: it.is_reversed,
        });
        Midi {
            jobs: jobs.collect(),
            assigned: assigned.collect(),
            learning: self.learning.map(|job| job.id),
            bend: self.bend,
        }
    }

    pub fn bend(&self) -> u8 {
        self.bend
    }

    /// Changes how many half steps the pitch goes up and down.
    pub fn set_bend(&mut self, notes: u8) {
        self.bend = notes.clamp(1, MOST_BEND);
        self.is_new = true;
    }

    /// Whether the window has to be told again.
    pub fn is_new(&mut self) -> bool {
        std::mem::take(&mut self.is_new)
    }

    /// Gives this job to whatever is touched next. Without a job it stops waiting for that.
    pub fn learn(&mut self, job: Option<&str>) {
        self.learning = job.and_then(job_of);
        self.is_new = true;
    }

    /// Takes the job of one of them away, or of all.
    pub fn forget(&mut self, handle: Option<&Handle>) {
        let is_it = |it: &Handle| handle.is_none_or(|handle| handle == it);
        self.workers.retain(|it| !is_it(&it.assigned.handle));
        self.holding.retain(|it| !is_it(it));
        self.pushing.retain(|(it, _)| !is_it(it));
        self.is_new = true;
    }

    /// Changes which way round a pedal works.
    pub fn reverse(&mut self, handle: &Handle) {
        self.holding.retain(|it| it != handle);
        self.pushing.retain(|(it, _)| it != handle);
        for worker in &mut self.workers {
            if worker.assigned.handle == *handle {
                worker.assigned.is_reversed = !worker.assigned.is_reversed;
                worker.is_down = false;
            }
        }
        self.is_new = true;
    }

    /// Nobody knows where the knobs of a device are that was just plugged in.
    pub fn plug_in(&mut self, device: &str) {
        self.plugged.push(device.to_owned());
        for worker in &mut self.workers {
            if worker.assigned.handle.device == device {
                worker.grip = Grip::default();
                worker.is_down = false;
                worker.turned = None;
            }
        }
        self.is_new = true;
    }

    pub fn unplug(&mut self, device: &str) {
        self.plugged.retain(|it| it != device);
        self.holding.retain(|it| it.device != device);
        self.pushing.retain(|(it, _)| it.device != device);
        self.pitch.unplug(device);
        self.modulation.unplug(device);
        self.is_new = true;
    }

    /// Follows a message, and says whether it was for a job. If not, it can be played.
    pub fn hear(&mut self, device: &str, message: &[u8]) -> bool {
        if let [status @ 0xE0..=0xEF, low, high] = *message {
            let channel = status & 0x0F;
            if channel != DRUM_CHANNEL {
                self.pitch.turn(device, channel, bent(low, high));
            }
            return true;
        }
        if let [status @ 0xB0..=0xBF, ALL_BACK, _] = *message {
            self.pitch.let_go(device, status & 0x0F);
            self.modulation.let_go(device, status & 0x0F);
            return true;
        }
        let Some(touch) = touch(device, message) else {
            return false;
        };
        if self.has_learned(&touch) {
            return true;
        }
        let is_it = |worker: &&mut Worker| worker.assigned.handle == touch.handle;
        let Some(worker) = self.workers.iter_mut().find(is_it) else {
            return self.is_mod(&touch) || self.is_sustain(&touch);
        };
        let is_down = match touch.handle.kind {
            HandleKind::Note => touch.value > 0,
            HandleKind::Control => (touch.value >= PRESSED) != worker.assigned.is_reversed,
        };
        let was_down = std::mem::replace(&mut worker.is_down, is_down);
        match worker.does {
            Does::Hold => self.hold(&touch.handle, is_down),
            Does::Tap => {
                if is_down && !was_down {
                    self.taps.push(self.begun.elapsed().as_secs_f64());
                }
            }
            Does::Push(how) => {
                self.pushing.retain(|(it, _)| *it != touch.handle);
                if is_down {
                    self.pushing.push((touch.handle, how));
                }
            }
            Does::Command(command) => {
                if is_down && !was_down {
                    self.pressed.push(command);
                    self.just_pressed = Some(command);
                }
            }
            _ => worker.turned = Some(place(touch.value)),
        }
        true
    }

    fn is_mod(&mut self, Touch { handle, value }: &Touch) -> bool {
        let is_it = handle.kind == HandleKind::Control
            && handle.number == MOD
            && handle.channel != DRUM_CHANNEL;
        if is_it {
            let to = f32::from(*value) / 127.0;
            self.modulation.turn(&handle.device, handle.channel, to);
        }
        is_it
    }

    fn is_sustain(&mut self, Touch { handle, value }: &Touch) -> bool {
        let is_it = handle.kind == HandleKind::Control && handle.number == SUSTAIN;
        if is_it {
            self.hold(handle, *value >= PRESSED);
        }
        is_it
    }

    fn hold(&mut self, handle: &Handle, is_down: bool) {
        self.holding.retain(|it| it != handle);
        if is_down {
            self.holding.push(handle.clone());
        }
    }

    /// Gives the job away that somebody chose. What teaches it does nothing else yet.
    fn has_learned(&mut self, Touch { handle, value }: &Touch) -> bool {
        let Some(job) = self.learning else {
            return false;
        };
        let is_right = match handle.kind {
            HandleKind::Note => job.is_press() && *value > 0,
            HandleKind::Control => true,
        };
        let assigned = Assigned {
            handle: handle.clone(),
            job: job.id.to_owned(),
            is_reversed: job.is_press() && *value == 0,
        };
        let Some(worker) = Worker::new(assigned).filter(|_| is_right) else {
            return false;
        };
        self.forget(Some(handle));
        if handle.kind == HandleKind::Control && handle.number == MOD {
            self.modulation.let_go(&handle.device, handle.channel);
        }
        self.workers.push(Worker {
            is_down: true,
            grip: Grip {
                last: Some(place(*value)),
                ..Grip::default()
            },
            ..worker
        });
        self.learning = None;
        true
    }

    /// Whether notes sound on from now on, if that changed.
    pub fn new_hold(&mut self) -> Option<bool> {
        let is_holding = !self.holding.is_empty();
        let was_holding = std::mem::replace(&mut self.was_holding, is_holding);
        (is_holding != was_holding).then_some(is_holding)
    }

    /// How the song is pushed from now on, if that changed.
    pub fn new_push(&mut self) -> Option<f32> {
        let now = self.pushing.last().map_or(0.0, |(_, how)| *how);
        let before = std::mem::replace(&mut self.was_pushing, now);
        (now.to_bits() != before.to_bits()).then_some(now)
    }

    /// How many notes the pitch is moved from now on, if that changed.
    pub fn new_bend(&mut self) -> Option<f32> {
        self.pitch.news(f32::from(self.bend))
    }

    /// Where Mod is from now on, if that changed.
    pub fn new_mod(&mut self) -> Option<f32> {
        self.modulation.news(1.0)
    }

    /// When the speed was tapped since the last time.
    pub fn taps(&mut self) -> Vec<f64> {
        std::mem::take(&mut self.taps)
    }

    /// What the message before this one pressed.
    pub fn just_pressed(&mut self) -> Option<&'static str> {
        self.just_pressed.take()
    }

    pub fn set_buttons(&mut self, jobs: Vec<(String, String)>) {
        self.buttons = jobs;
    }

    /// What a button of the deck does. Until the window has said it, Play plays.
    pub fn job_of_button(&self, button: &str) -> Option<&str> {
        let known = self.buttons.iter().find(|(name, _)| name == button);
        let first = self.buttons.is_empty().then_some("play");
        known
            .map(|(_, job)| job.as_str())
            .or(first.filter(|name| *name == button))
    }

    /// The buttons and pedals that were pressed since the last time.
    pub fn presses(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.pressed)
    }

    /// What was turned since the last time, and where to. `now` says where that is now.
    pub fn turns(&mut self, now: impl Fn(Does) -> f32) -> Vec<(Does, f32)> {
        self.workers
            .iter_mut()
            .filter_map(|worker| {
                let to = worker.turned.take()?;
                let takes = worker.grip.takes(to, now(worker.does));
                takes.then_some((worker.does, to))
            })
            .collect()
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp)]
mod tests {
    use super::*;

    const KNOB: u8 = 21;
    const PEDAL: u8 = 66;

    fn turn(number: u8, value: u8) -> [u8; 3] {
        [0xB0, number, value]
    }

    fn pitch(channel: u8, to: u16) -> [u8; 3] {
        [0xE0 | channel, (to & 0x7F) as u8, (to >> 7) as u8]
    }

    #[test]
    fn the_pitch_has_an_exact_middle_and_exact_ends_and_only_grows_between() {
        let of = |to: u16| {
            let [_, low, high] = pitch(0, to);
            bent(low, high)
        };
        assert_eq!([of(0), of(8_192), of(16_383)], [-1.0, 0.0, 1.0]);
        // An old spring stops a little beside the middle.
        assert_eq!([of(8_150), of(8_250)], [0.0, 0.0]);
        let all: Vec<f32> = (0..=16_383).map(of).collect();
        assert!(
            all.windows(2)
                .all(|two| (0.0..0.01).contains(&(two[1] - two[0])))
        );
        // All 14 bits count.
        assert!(of(12_000) < of(12_001));
        // What is no MIDI does not go further.
        assert_eq!(bent(255, 255), 1.0);
    }

    #[test]
    fn the_pitch_goes_as_far_as_somebody_chose_also_while_it_is_bent() {
        let mut jobs = Jobs::default();
        assert_eq!(jobs.new_bend(), None);
        assert!(jobs.hear("Keys", &pitch(0, 16_383)));
        assert_eq!([jobs.new_bend(), jobs.new_bend()], [Some(2.0), None]);
        for (asked, wanted) in [(7, 7), (0, 1), (99, MOST_BEND)] {
            jobs.set_bend(asked);
            assert!(jobs.is_new());
            assert_eq!([jobs.bend(), jobs.shown().bend], [wanted; 2]);
            assert_eq!(jobs.new_bend(), Some(f32::from(wanted)));
        }
        jobs.hear("Keys", &pitch(0, 8_192));
        assert_eq!(jobs.new_bend(), Some(0.0));
        assert_eq!(Jobs::new(Vec::new(), 5).bend(), 5);
    }

    #[test]
    fn a_keyboard_that_is_pulled_out_lets_go_of_the_pitch_and_mod() {
        let mut jobs = Jobs::default();
        for device in ["Keys", "Other"] {
            jobs.hear(device, &pitch(0, 0));
            jobs.hear(device, &turn(MOD, 127));
        }
        assert_eq!((jobs.new_bend(), jobs.new_mod()), (Some(-2.0), Some(1.0)));
        // The other one moved them last.
        jobs.unplug("Keys");
        assert_eq!((jobs.new_bend(), jobs.new_mod()), (None, None));
        jobs.unplug("Other");
        assert_eq!((jobs.new_bend(), jobs.new_mod()), (Some(0.0), Some(0.0)));
    }

    #[test]
    fn a_note_that_ends_bent_on_its_own_channel_leaves_the_next_one_in_tune() {
        let mut jobs = Jobs::default();
        for channel in 1..6 {
            jobs.hear("Keys", &[0x90 | channel, 60, 100]);
            jobs.hear("Keys", &pitch(channel, 16_383));
            assert_eq!(jobs.new_bend(), Some(2.0));
            jobs.hear("Keys", &[0x80 | channel, 60, 0]);
            // The next note begins on another channel, in the middle.
            jobs.hear("Keys", &pitch(channel + 1, 8_192));
            jobs.hear("Keys", &[0x91 + channel, 62, 100]);
            assert_eq!(jobs.new_bend(), Some(0.0));
        }
    }

    #[test]
    fn a_keyboard_can_say_that_all_is_as_at_the_start() {
        let mut jobs = Jobs::default();
        jobs.hear("Keys", &pitch(2, 0));
        jobs.hear("Keys", &[0xB2, MOD, 127]);
        assert_eq!((jobs.new_bend(), jobs.new_mod()), (Some(-2.0), Some(1.0)));
        // Another channel and another keyboard have no say in it.
        jobs.hear("Keys", &[0xB3, ALL_BACK, 0]);
        jobs.hear("Other", &[0xB2, ALL_BACK, 0]);
        assert_eq!((jobs.new_bend(), jobs.new_mod()), (None, None));
        assert!(jobs.hear("Keys", &[0xB2, ALL_BACK, 0]));
        assert_eq!((jobs.new_bend(), jobs.new_mod()), (Some(0.0), Some(0.0)));
    }

    #[test]
    fn mod_has_its_own_use_until_it_gets_a_job() {
        let mut jobs = Jobs::default();
        assert!(jobs.hear("Keys", &turn(MOD, 127)));
        assert_eq!(jobs.new_mod(), Some(1.0));
        jobs.learn(Some("knob1"));
        assert!(jobs.hear("Keys", &turn(MOD, 64)));
        assert_eq!(jobs.new_mod(), Some(0.0));
        jobs.hear("Keys", &turn(MOD, 65));
        assert_eq!(jobs.turns(|_| 0.5), [(Does::Knob(0), place(65))]);
        assert_eq!(jobs.new_mod(), None);
        // Another keyboard keeps its own.
        jobs.hear("Other", &turn(MOD, 127));
        assert_eq!(jobs.new_mod(), Some(1.0));
        jobs.unplug("Other");
        jobs.new_mod();
        jobs.forget(None);
        jobs.hear("Keys", &turn(MOD, 127));
        assert_eq!(jobs.new_mod(), Some(1.0));
    }

    #[test]
    fn what_the_pads_send_bends_no_keys() {
        let mut jobs = Jobs::default();
        jobs.hear("Pads", &pitch(DRUM_CHANNEL, 0));
        jobs.hear("Pads", &[0xB0 | DRUM_CHANNEL, MOD, 127]);
        assert_eq!((jobs.new_bend(), jobs.new_mod()), (None, None));
    }

    /// With this job given to that number of the device "Keys".
    fn with(jobs: &[(&str, u8, bool)]) -> Jobs {
        let assigned = jobs.iter().map(|(job, number, is_reversed)| Assigned {
            handle: Handle {
                device: "Keys".into(),
                kind: HandleKind::Control,
                channel: 0,
                number: *number,
            },
            job: (*job).into(),
            is_reversed: *is_reversed,
        });
        let mut jobs = Jobs::new(assigned.collect(), USUAL_BEND);
        jobs.plug_in("Keys");
        jobs
    }

    /// Turns the knob for the volume through these places. The volume follows, as in the app.
    fn volume_after(jobs: &mut Jobs, mut volume: f32, places: &[u8]) -> Vec<f32> {
        places
            .iter()
            .map(|value| {
                assert!(jobs.hear("Keys", &turn(KNOB, *value)));
                for (does, to) in jobs.turns(|_| volume) {
                    assert_eq!(does, Does::Volume);
                    volume = to;
                }
                volume
            })
            .collect()
    }

    #[test]
    fn every_job_has_a_name_of_its_own() {
        for (at, job) in JOBS.iter().enumerate() {
            assert!(JOBS.iter().skip(at + 1).all(|it| it.id != job.id));
            assert!(JOBS.iter().skip(at + 1).all(|it| it.name != job.name));
        }
    }

    #[test]
    fn a_knob_goes_from_nothing_to_all_and_has_a_middle() {
        assert_eq!([0, 64, 127].map(place), [0.0, 0.5, 1.0]);
        assert!((1..=127).all(|value| place(value) > place(value - 1)));
    }

    #[test]
    fn a_knob_takes_over_when_it_passes_the_place_of_now() {
        for (places, wanted) in [
            // From below, from above, and never.
            ([10, 40, 70, 80], [0.5, 0.5, place(70), place(80)]),
            ([120, 90, 50, 60], [0.5, 0.5, place(50), place(60)]),
            ([10, 40, 50, 20], [0.5; 4]),
        ] {
            let mut jobs = with(&[("volume", KNOB, false)]);
            assert_eq!(volume_after(&mut jobs, 0.5, &places), wanted);
        }
    }

    #[test]
    fn a_knob_that_is_already_there_goes_on_at_once() {
        let mut jobs = with(&[("volume", KNOB, false)]);
        let wanted = [place(64), place(80), place(127)];
        assert_eq!(volume_after(&mut jobs, 0.5, &[64, 80, 127]), wanted);
    }

    #[test]
    fn after_the_mouse_moved_it_the_knob_has_to_come_back_to_it() {
        let mut jobs = with(&[("volume", KNOB, false)]);
        volume_after(&mut jobs, 0.5, &[64, 100]);
        let after = volume_after(&mut jobs, 0.1, &[101, 110, 60, 10, 20]);
        assert_eq!(after, [0.1, 0.1, 0.1, place(10), place(20)]);
    }

    #[test]
    fn a_fast_knob_is_not_lost_while_the_sound_answers_late() {
        let mut jobs = with(&[("knob1", KNOB, false)]);
        let mut sent = vec![0.5];
        for value in 64..=127 {
            jobs.hear("Keys", &turn(KNOB, value));
            // The sound is still five steps back.
            let now = sent[sent.len().saturating_sub(5)];
            let turns = jobs.turns(|_| now);
            assert_eq!(turns, [(Does::Knob(0), place(value))]);
            sent.push(place(value));
        }
        // Without any answer it goes on too, and does not remember more and more.
        for value in (0..127).rev().chain(0..127) {
            jobs.hear("Keys", &turn(KNOB, value));
            assert_eq!(jobs.turns(|_| 1.0).len(), 1);
        }
        assert!(jobs.workers[0].grip.asked.len() <= ON_THEIR_WAY);
    }

    #[test]
    fn only_the_last_place_counts_when_it_turned_many_times() {
        let mut jobs = with(&[("volume", KNOB, false)]);
        for value in 0..=90 {
            jobs.hear("Keys", &turn(KNOB, value));
        }
        assert_eq!(jobs.turns(|_| 0.0), []);
        jobs.hear("Keys", &turn(KNOB, 91));
        assert_eq!(jobs.turns(|_| place(90)), [(Does::Volume, place(91))]);
        assert_eq!(jobs.turns(|_| 0.0), []);
    }

    #[test]
    fn a_pedal_works_once_for_every_time_it_goes_down_whichever_way_round() {
        for is_reversed in [false, true] {
            let mut jobs = with(&[("play", PEDAL, is_reversed)]);
            let mut press = |values: &[u8]| {
                for value in values {
                    let value = if is_reversed { 127 - value } else { *value };
                    assert!(jobs.hear("Keys", &turn(PEDAL, value)));
                }
                jobs.presses()
            };
            assert_eq!(press(&[127]), ["play"]);
            assert_eq!(press(&[127, 100]), [""; 0]);
            assert_eq!(press(&[0]), [""; 0]);
            // One that also knows how far it is down.
            assert_eq!(press(&[20, 50, 80, 127, 90, 30, 0]), ["play"]);
        }
    }

    #[test]
    fn hold_ends_with_the_last_pedal_that_is_down() {
        let mut jobs = with(&[("hold", PEDAL, true)]);
        jobs.hear("Keys", &turn(PEDAL, 0));
        assert_eq!(jobs.new_hold(), Some(true));
        // Number 64 needs no learning, on any device.
        assert!(jobs.hear("Other keys", &turn(SUSTAIN, 127)));
        jobs.hear("Keys", &turn(PEDAL, 127));
        assert_eq!(jobs.new_hold(), None);
        jobs.unplug("Other keys");
        assert_eq!(jobs.new_hold(), Some(false));
        assert_eq!(jobs.new_hold(), None);
    }

    #[test]
    fn the_sustain_pedal_can_get_another_job() {
        let mut jobs = with(&[("record", SUSTAIN, false)]);
        assert!(jobs.hear("Keys", &turn(SUSTAIN, 127)));
        assert_eq!(jobs.new_hold(), None);
        assert_eq!(jobs.presses(), ["record"]);
    }

    #[test]
    fn a_job_goes_to_whatever_is_touched_next() {
        let mut jobs = with(&[]);
        jobs.learn(Some("volume"));
        assert_eq!(jobs.shown().learning, Some("volume"));
        // A key can not be turned, so it plays.
        assert!(!jobs.hear("Keys", &[0x90, 60, 100]));
        assert!(!jobs.hear("Keys", &turn(NO_KNOB + 3, 0)));
        assert!(jobs.hear("Keys", &turn(KNOB, 90)));
        assert_eq!(jobs.shown().learning, None);
        assert_eq!(jobs.assigned()[0].handle.number, KNOB);
        assert_eq!(jobs.turns(|_| 0.1), []);
        // The next one takes it from the first job.
        jobs.learn(Some("fade"));
        jobs.hear("Keys", &turn(KNOB, 91));
        assert_eq!(jobs.assigned().len(), 1);
        assert_eq!(jobs.assigned()[0].job, "fade");
    }

    #[test]
    fn a_key_with_a_job_no_longer_plays() {
        let mut jobs = with(&[]);
        let (down, up) = ([0x90, 36, 100], [0x80, 36, 0]);
        jobs.learn(Some("play"));
        assert!(!jobs.hear("Keys", &up));
        assert!(jobs.hear("Keys", &down));
        assert!(jobs.hear("Keys", &up));
        assert_eq!(jobs.presses(), [""; 0]);
        // Also when it ends with a note without any force, and however softly it is hit.
        for message in [[0x90, 36, 9], [0x90, 36, 0]] {
            assert!(jobs.hear("Keys", &message));
        }
        assert_eq!(jobs.presses(), ["play"]);
        for (device, message) in [
            ("Keys", [0x90, 37, 100]),
            ("Keys", [0x91, 36, 100]),
            ("Other keys", down),
        ] {
            assert!(!jobs.hear(device, &message));
        }
        jobs.forget(None);
        assert!(!jobs.hear("Keys", &down));
    }

    #[test]
    fn the_way_round_of_a_pedal_is_learned_and_can_be_changed() {
        let mut jobs = with(&[]);
        jobs.learn(Some("record"));
        jobs.hear("Keys", &turn(PEDAL, 0));
        assert!(jobs.assigned()[0].is_reversed);
        jobs.hear("Keys", &turn(PEDAL, 127));
        assert_eq!(jobs.presses(), [""; 0]);
        jobs.hear("Keys", &turn(PEDAL, 0));
        assert_eq!(jobs.presses(), ["record"]);
        let handle = jobs.assigned()[0].handle.clone();
        jobs.reverse(&handle);
        assert!(!jobs.assigned()[0].is_reversed);
        jobs.hear("Keys", &turn(PEDAL, 127));
        assert_eq!(jobs.presses(), ["record"]);
    }

    #[test]
    fn notes_do_not_sound_on_for_a_pedal_that_lost_its_job() {
        for lose in [
            (|jobs, _| jobs.forget(None)) as fn(&mut Jobs, &Handle),
            |jobs, handle| jobs.forget(Some(handle)),
            Jobs::reverse,
        ] {
            let mut jobs = with(&[("hold", PEDAL, false)]);
            jobs.hear("Keys", &turn(PEDAL, 127));
            assert_eq!(jobs.new_hold(), Some(true));
            let handle = jobs.assigned()[0].handle.clone();
            lose(&mut jobs, &handle);
            assert_eq!(jobs.new_hold(), Some(false));
        }
    }

    #[test]
    fn a_device_that_comes_back_still_has_its_jobs_and_nothing_jumps() {
        let mut jobs = with(&[("volume", KNOB, false), ("play", PEDAL, false)]);
        volume_after(&mut jobs, 0.5, &[64, 80]);
        jobs.hear("Keys", &turn(PEDAL, 127));
        assert_eq!(jobs.presses(), ["play"]);
        jobs.unplug("Keys");
        assert!(jobs.shown().assigned.iter().all(|it| !it.is_plugged));
        jobs.plug_in("Keys");
        assert!(jobs.shown().assigned.iter().all(|it| it.is_plugged));
        // The knob was turned meanwhile.
        let after = volume_after(&mut jobs, place(80), &[10, 11, 90]);
        assert_eq!(after, [place(80), place(80), place(90)]);
        // The pedal went up meanwhile.
        jobs.hear("Keys", &turn(PEDAL, 127));
        assert_eq!(jobs.presses(), ["play"]);
    }

    #[test]
    fn two_devices_have_jobs_of_their_own() {
        let mut jobs = with(&[("volume", KNOB, false)]);
        jobs.plug_in("Keys 2");
        jobs.learn(Some("speed"));
        jobs.hear("Keys 2", &turn(KNOB, 64));
        jobs.hear("Keys", &turn(KNOB, 64));
        jobs.hear("Keys 2", &turn(KNOB, 65));
        let wanted = [(Does::Volume, place(64)), (Does::Speed, place(65))];
        assert_eq!(jobs.turns(|_| 0.5), wanted);
    }

    #[test]
    fn a_job_of_a_later_version_is_left_out() {
        let jobs = with(&[("makeCoffee", KNOB, false), ("fade", PEDAL, false)]);
        assert_eq!(jobs.assigned().len(), 1);
    }
}
