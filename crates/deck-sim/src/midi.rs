use crate::app::locked;
use crate::audio::Wires;
use crate::beat::Beat;
use crate::beat::cables::{NAME, is_own};
use crate::shown::Touched;
use deck_controls::{Command, Jobs};
use deck_core::{Event, KEYS, Order, PADS};
use midir::{MidiInput, MidiInputConnection};
use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread::{sleep, spawn};
use std::time::Duration;

// Only Linux has a use for it, but what it decides is tested everywhere.
#[cfg(all(test, not(target_os = "linux")))]
#[path = "pen.rs"]
mod pen;

mod touches;

pub use touches::follow;

const LOOK_AGAIN: Duration = Duration::from_secs(2);
const DRUM_CHANNEL: u8 = 9;
/// The note most pad controllers send for their first pad.
const FIRST_PAD: u8 = 36;

/// What a MIDI message asks for. The drum channel plays the pads, every other one the keys.
pub fn event(message: &[u8]) -> Option<Event> {
    let [status, note, velocity] = *message else {
        return None;
    };
    let part = if status & 0x0F == DRUM_CHANNEL {
        let pad = note.checked_sub(FIRST_PAD)?;
        (usize::from(pad) < PADS).then_some(pad + 1)?
    } else {
        KEYS
    };
    match status & 0xF0 {
        0x90 if velocity > 0 => Some(Event::NoteOn {
            part,
            note,
            velocity: f32::from(velocity) / 127.0,
        }),
        0x80 | 0x90 => Some(Event::NoteOff { part, note }),
        _ => None,
    }
}

/// Stops the song or all that sounds without waiting for the window, because that can hang. The window hears of
/// it too, and does the rest.
fn at_once(wires: &Wires, command: Option<Command>) {
    match command {
        Some(Command::Play) if wires.position().is_some() => wires.order(Order::Stop),
        Some(Command::Panic) => wires.order(Order::Panic),
        _ => {}
    }
}

/// Plays a note, or gives what else was touched.
fn hear(wires: &Wires, message: &[u8], is_panel: bool) -> Option<Touched> {
    match event(message) {
        // Every controller has its own notes for its pads. What they play is up to the pad.
        Some(Event::NoteOn { part, velocity, .. }) if part != KEYS => {
            wires.order(Order::Hit { part, velocity });
            None
        }
        Some(Event::NoteOff { part, .. }) if part != KEYS => {
            let velocity = 0.0;
            wires.order(Order::Hit { part, velocity });
            None
        }
        Some(event) => {
            wires.order(Order::Play(event));
            None
        }
        None if is_panel => deck_panel::read(message).map(Touched::from),
        None => None,
    }
}

/// What a MIDI device can reach.
#[derive(Clone)]
pub struct Reach {
    pub wires: Arc<Wires>,
    pub jobs: Arc<Mutex<Jobs>>,
    pub beat: Arc<Beat>,
}

impl Reach {
    /// Changes the jobs, and holds the notes or pushes the speed, or lets go, when that made a pedal go up or down.
    /// The pitch and Mod go to the sound in the same way.
    pub fn with_jobs<T>(&self, change: impl FnOnce(&mut Jobs) -> T) -> T {
        let mut jobs = locked(&self.jobs);
        let answer = change(&mut jobs);
        if let Some(on) = jobs.new_hold() {
            self.wires.order(Order::Hold(on));
        }
        if let Some(how) = jobs.new_push() {
            self.wires.order(Order::Push(how));
        }
        if let Some(notes) = jobs.new_bend() {
            self.wires.order(Order::Bend(notes));
        }
        if let Some(how) = jobs.new_mod() {
            self.wires.order(Order::Mod(how));
        }
        answer
    }

    /// What has a job does that, and everything else plays.
    fn hear(&self, device: &str, message: &[u8]) {
        let (is_job, pressed) =
            self.with_jobs(|jobs| (follow(jobs, device, message), jobs.just_pressed()));
        at_once(&self.wires, pressed);
        if !is_job {
            hear(&self.wires, message, false);
        }
    }

    /// The panel of the deck has its own controls.
    fn hear_panel(&self, message: &[u8]) {
        let Some(touched) = hear(&self.wires, message, true) else {
            return;
        };
        if let Touched::Press { button } = touched {
            at_once(&self.wires, locked(&self.jobs).job_of_button(button));
        }
        let _ = self.wires.controls.push(touched);
    }
}

/// A MIDI device, and what somebody holds down on it.
pub struct Device {
    /// What its jobs are kept under.
    label: String,
    is_panel: bool,
    /// The channel and the number of every key and pad that is down.
    down: Mutex<Vec<[u8; 2]>>,
}

impl Device {
    pub fn new(label: String, is_panel: bool) -> Self {
        Self {
            label,
            is_panel,
            down: Mutex::default(),
        }
    }

    pub fn hear(&self, reach: &Reach, message: &[u8]) {
        if let Some([channel, note]) = self.follow(message) {
            self.pass(reach, &[0x80 | channel, note, 0]);
        }
        self.pass(reach, message);
    }

    fn pass(&self, reach: &Reach, message: &[u8]) {
        if self.is_panel {
            reach.hear_panel(message);
        } else {
            reach.hear(&self.label, message);
        }
    }

    /// Remembers what is down. Gives a key that goes down once more without having come up. It has to be let
    /// go first, because this time it may get a job, and then nobody would end its note.
    fn follow(&self, message: &[u8]) -> Option<[u8; 2]> {
        let [status @ 0x80..=0x9F, note, velocity] = *message else {
            return None;
        };
        let key = [status & 0x0F, note];
        let is_press = status >= 0x90 && velocity > 0;
        let mut down = locked(&self.down);
        let was_down = down.contains(&key);
        down.retain(|other| *other != key);
        if is_press {
            down.push(key);
        }
        (is_press && was_down).then_some(key)
    }

    /// It was pulled out. Nobody can let go any more of what was down, so that happens here.
    pub fn unplug(&self, reach: &Reach) {
        let down = std::mem::take(&mut *locked(&self.down));
        for [channel, note] in down {
            self.pass(reach, &[0x80 | channel, note, 0]);
        }
        reach.with_jobs(|jobs| jobs.unplug(&self.label));
    }
}

struct Keyboard {
    name: String,
    device: Arc<Device>,
    _open: MidiInputConnection<()>,
}

/// The name of a device without the numbers that Linux puts after it, because those change every time.
/// The second one of the same kind gets a number that stays.
pub fn label(name: &str, taken: &[&str]) -> String {
    let is_number = |text: &str| !text.is_empty() && text.bytes().all(|x| x.is_ascii_digit());
    let is_address = |text: &str| {
        text.split_once(':')
            .is_some_and(|(client, port)| is_number(client) && is_number(port))
    };
    let name = match name.rsplit_once(' ') {
        Some((name, last)) if is_address(last) => name,
        _ => name,
    };
    let mut label = name.to_owned();
    let mut number = 1;
    while taken.contains(&label.as_str()) {
        number += 1;
        label = format!("{name} {number}");
    }
    label
}

/// Keeps them by their id, because two of the same kind have the same name.
fn connect(reach: &Reach, connected: &mut HashMap<String, Keyboard>) {
    let Ok(input) = MidiInput::new(NAME) else {
        return;
    };
    let ports: Vec<_> = input
        .ports()
        .into_iter()
        .filter_map(|port| Some((input.port_name(&port).ok()?, port)))
        .filter(|(name, _)| !is_own(name))
        .collect();
    connected.retain(|id, keyboard| {
        let is_there = ports.iter().any(|(_, port)| port.id() == *id);
        if !is_there {
            keyboard.device.unplug(reach);
        }
        is_there
    });
    for (name, port) in ports {
        let id = port.id();
        if connected.contains_key(&id) {
            continue;
        }
        let Ok(input) = MidiInput::new(NAME) else {
            continue;
        };
        let taken: Vec<&str> = connected
            .values()
            .map(|it| it.device.label.as_str())
            .collect();
        let is_panel = name.contains(deck_panel::NAME);
        let device = Arc::new(Device::new(label(&name, &taken), is_panel));
        let (within, heard_by) = (reach.clone(), Arc::clone(&device));
        let heard = move |stamp: u64, message: &[u8], (): &mut ()| {
            if !within.beat.hear(&heard_by.label, stamp, message) {
                heard_by.hear(&within, message);
            }
        };
        if let Ok(open) = input.connect(&port, "keys", heard, ()) {
            reach.with_jobs(|jobs| jobs.plug_in(&device.label));
            let keyboard = Keyboard {
                name,
                device,
                _open: open,
            };
            connected.insert(id, keyboard);
        }
    }
}

/// Connects every MIDI keyboard, also ones that are plugged in later. `names` lists them.
pub fn listen(reach: Reach, names: Arc<Mutex<Vec<String>>>) {
    spawn(move || {
        let mut connected = HashMap::new();
        loop {
            connect(&reach, &mut connected);
            if let Ok(mut names) = names.lock() {
                *names = connected.values().map(|one| one.name.clone()).collect();
            }
            sleep(LOOK_AGAIN);
        }
    });
}

/// Hears the panel through a pipe or a serial line, message after message, until it ends.
pub fn listen_to(path: PathBuf, reach: Reach) {
    spawn(move || {
        let device = Device::new("Panel".to_owned(), true);
        match File::open(&path) {
            Ok(mut line) => {
                let mut message = [0; 3];
                while line.read_exact(&mut message).is_ok() {
                    device.hear(&reach, &message);
                }
                device.unplug(&reach);
            }
            Err(problem) => eprintln!("no panel at {}: {problem}", path.display()),
        }
    });
}

#[cfg(test)]
#[allow(clippy::float_cmp)]
mod tests {
    use super::*;
    use crate::beat::ChosenBeat;
    use crate::beat::cables::pretend::NoSockets;
    use deck_core::{Alone, Deck};

    fn loudest(sound: &[f32]) -> f32 {
        sound.iter().fold(0.0, |most, x| x.abs().max(most))
    }

    #[test]
    fn everything_the_panel_plays_is_understood() {
        let mut panel = deck_panel::Panel::default();
        let mut events = Vec::new();
        let all = (1 << (deck_panel::KEYS + deck_panel::PADS)) - 1;
        panel.scan(all, [0b11; deck_panel::KNOBS], |message| {
            events.extend(event(&message));
        });
        let keys = (48..73).map(|note| (KEYS, note));
        let pads = (1..=16).map(|pad| (pad, FIRST_PAD + pad - 1));
        let wanted: Vec<_> = keys.chain(pads).collect();
        let played: Vec<_> = events
            .iter()
            .filter_map(|event| match event {
                Event::NoteOn { part, note, .. } => Some((*part, *note)),
                _ => None,
            })
            .collect();
        assert_eq!(played, wanted);
    }

    #[test]
    fn pads_are_hit_and_keys_play_and_neither_is_a_control() {
        let wires = Wires::new();
        for (message, is_down) in [
            ([0x99, FIRST_PAD + 2, 127], true),
            ([0x89, FIRST_PAD + 2, 64], false),
        ] {
            hear(&wires, &message, true);
            let hit = wires.orders.pop();
            assert!(
                matches!(hit, Some(Order::Hit { part: 3, velocity }) if (velocity > 0.0) == is_down)
            );
        }
        hear(&wires, &[0x90, 60, 100], true);
        assert!(matches!(wires.orders.pop(), Some(Order::Play(_))));
        assert_eq!(wires.controls.pop(), None);
    }

    fn reach() -> Reach {
        Reach {
            wires: Arc::new(Wires::new()),
            jobs: Arc::default(),
            beat: Arc::new(Beat::new(ChosenBeat::default(), Box::new(NoSockets))),
        }
    }

    #[test]
    fn what_is_held_on_a_device_that_is_pulled_out_is_let_go() {
        for is_panel in [false, true] {
            let (reach, device) = (reach(), Device::new("Keys".into(), is_panel));
            for message in [
                [0x90, 60, 100],
                [0x91, 60, 100],
                [0x90, 62, 100],
                [0x80, 62, 0],
                [0x90, 64, 100],
                [0x90, 64, 0],
                [0x99, FIRST_PAD, 100],
            ] {
                device.hear(&reach, &message);
            }
            while reach.wires.orders.pop().is_some() {}
            device.unplug(&reach);
            let let_go: Vec<_> = std::iter::from_fn(|| reach.wires.orders.pop()).collect();
            let key = Event::NoteOff {
                part: KEYS,
                note: 60,
            };
            assert!(
                matches!(let_go[..], [
                    Order::Play(one),
                    Order::Play(two),
                    Order::Hit { part: 1, velocity: 0.0 }
                ] if one == key && two == key),
                "{let_go:?}"
            );
            device.unplug(&reach);
            assert!(reach.wires.orders.is_empty());
        }
    }

    #[test]
    fn a_device_keeps_its_name_wherever_it_is_plugged_in() {
        for (name, taken, wanted) in [
            ("Keys MIDI 1 20:0", &[][..], "Keys MIDI 1"),
            ("Keys MIDI 1 24:0", &["Keys MIDI 1"], "Keys MIDI 1 2"),
            ("Keys", &["Keys", "Keys 3"], "Keys 2"),
            ("Keys 2", &[], "Keys 2"),
            ("Keys a:b", &[], "Keys a:b"),
            ("20:0", &[], "20:0"),
        ] {
            assert_eq!(label(name, taken), wanted);
        }
    }

    #[test]
    fn what_has_a_job_does_not_play_and_the_rest_does() {
        let reach = reach();
        reach.with_jobs(|jobs| jobs.learn(Some("play")));
        reach.hear("Keys", &[0x90, 36, 100]);
        reach.hear("Keys", &[0x80, 36, 0]);
        reach.hear("Keys", &[0xB0, 21, 5]);
        assert!(reach.wires.orders.is_empty());
        reach.hear("Keys", &[0x90, 37, 100]);
        assert!(matches!(reach.wires.orders.pop(), Some(Order::Play(_))));
        for (value, wanted) in [(127, true), (0, false)] {
            reach.hear("Keys", &[0xB0, 64, value]);
            let order = reach.wires.orders.pop();
            assert!(matches!(order, Some(Order::Hold(on)) if on == wanted));
        }
        // It is pulled out while somebody stands on the pedal.
        reach.hear("Keys", &[0xB0, 64, 127]);
        reach.with_jobs(|jobs| jobs.unplug("Keys"));
        let orders: Vec<_> = std::iter::from_fn(|| reach.wires.orders.pop()).collect();
        assert!(matches!(
            orders[..],
            [Order::Hold(true), Order::Hold(false)]
        ));
    }

    #[test]
    fn the_pitch_and_mod_reach_the_sound_and_go_back_when_it_is_pulled_out() {
        let (reach, device) = (reach(), Device::new("Keys".into(), false));
        for message in [[0xE0, 0, 0], [0xE0, 0, 0], [0xB0, 1, 127]] {
            device.hear(&reach, &message);
        }
        device.unplug(&reach);
        let orders: Vec<_> = std::iter::from_fn(|| reach.wires.orders.pop()).collect();
        let [
            Order::Bend(down),
            Order::Mod(up),
            Order::Bend(middle),
            Order::Mod(none),
        ] = orders[..]
        else {
            panic!("{orders:?}");
        };
        assert_eq!([down, up, middle, none], [-2.0, 1.0, 0.0, 0.0]);
    }

    const RATE: usize = 48_000;

    /// Messages of a device, each with the milliseconds before it, and what is heard from the last one on.
    fn played(messages: &[(usize, [u8; 3])]) -> Vec<f32> {
        let (reach, device) = (reach(), Device::new("Keys".into(), false));
        let mut deck = Deck::new(RATE as u32, Arc::default(), Alone::default());
        let mut fill = |milliseconds: usize| {
            let mut sound = vec![0.0; RATE * milliseconds / 1_000];
            deck.fill(&mut sound, 1, || reach.wires.orders.pop(), |_| {});
            sound
        };
        for (before, message) in messages {
            fill(*before);
            device.hear(&reach, message);
        }
        fill(700)
    }

    /// How many times in a second a sound repeats, looked for between `low` and `high`.
    fn pitch(sound: &[f32], (low, high): (f32, f32)) -> f32 {
        let alike =
            |lag: usize| -> f32 { sound.iter().zip(&sound[lag..]).map(|(a, b)| a * b).sum() };
        let rate = RATE as f32;
        let lags = (rate / high) as usize..=(rate / low) as usize;
        let best = lags.max_by(|a, b| alike(*a).total_cmp(&alike(*b)));
        rate / best.unwrap() as f32
    }

    /// In the numbers and at the times of a real small keyboard. Its buttons slide to the end in 100 to 150 ms.
    #[test]
    fn the_pitch_mod_and_sustain_buttons_of_a_small_keyboard_are_heard() {
        const KEY: (usize, [u8; 3]) = (10, [0x90, 48, 96]);
        const LET_GO: (usize, [u8; 3]) = (400, [0x80, 48, 64]);
        let still = played(&[KEY, (150, [0xE0, 0, 64])]);
        let hz = |low, high| pitch(&played(&[KEY, (150, [0xE0, low, high])]), (105.0, 160.0));
        for (heard, wanted) in [
            (pitch(&still, (105.0, 160.0)), 130.8),
            (hz(0, 0), 116.5),
            (hz(127, 127), 146.8),
        ] {
            assert!((heard - wanted).abs() < 1.0, "{heard} and not {wanted} Hz");
        }

        let modded = played(&[KEY, (150, [0xB0, 1, 127])]);
        let apart = still.iter().zip(&modded).map(|(a, b)| a - b);
        let apart: Vec<f32> = apart.collect();
        assert!(loudest(&apart) > loudest(&still) / 10.0);

        let held = played(&[KEY, (390, [0xB0, 64, 127]), LET_GO, (500, [0xFE, 0, 0])]);
        let ended = played(&[KEY, (390, [0xB0, 64, 0]), LET_GO, (500, [0xFE, 0, 0])]);
        assert!(
            loudest(&held) > 10.0 * loudest(&ended),
            "{} {}",
            loudest(&held),
            loudest(&ended)
        );
    }

    /// Its next release belongs to the job, so nobody else would end the note.
    #[test]
    fn a_key_that_is_down_and_gets_a_job_stops_playing() {
        let (reach, device) = (reach(), Device::new("Keys".into(), false));
        device.hear(&reach, &[0x90, 60, 100]);
        reach.with_jobs(|jobs| jobs.learn(Some("play")));
        device.hear(&reach, &[0x90, 60, 100]);
        device.hear(&reach, &[0x80, 60, 0]);
        let orders: Vec<_> = std::iter::from_fn(|| reach.wires.orders.pop()).collect();
        let is_right = matches!(
            orders[..],
            [
                Order::Play(Event::NoteOn { note: 60, .. }),
                Order::Play(Event::NoteOff { note: 60, .. })
            ]
        );
        assert!(is_right, "{orders:?}");
    }

    #[test]
    fn only_the_panel_of_the_deck_has_knobs_and_buttons() {
        let reach = reach();
        let mut panel = deck_panel::Panel::default();
        let mut turned = Vec::new();
        for turn in [0b00, 0b01, 0b11, 0b10, 0b00] {
            panel.scan(0, [turn; deck_panel::KNOBS], |message| {
                turned.push(message.to_vec());
            });
        }
        let message = turned.iter().find(|message| event(message).is_none());
        let message = message.unwrap();
        reach.hear("Keys", message);
        assert_eq!(reach.wires.controls.pop(), None);
        reach.hear_panel(message);
        let wanted = deck_panel::read(message).map(Touched::from);
        assert!(wanted.is_some());
        assert_eq!(reach.wires.controls.pop(), wanted);
        assert!(reach.wires.orders.is_empty());
    }

    #[test]
    fn a_softer_touch_is_a_softer_note_on_every_channel_but_the_drums() {
        for channel in (0..16).filter(|channel| *channel != DRUM_CHANNEL) {
            let wanted = Event::NoteOn {
                part: KEYS,
                note: 60,
                velocity: 32.0 / 127.0,
            };
            assert_eq!(event(&[0x90 | channel, 60, 32]), Some(wanted));
        }
    }

    #[test]
    fn keys_and_pads_are_told_apart() {
        let (part, note) = (KEYS, 60);
        assert_eq!(
            event(&[0x90, 60, 127]),
            Some(Event::NoteOn {
                part,
                note,
                velocity: 1.0
            })
        );
        assert_eq!(event(&[0x90, 60, 0]), Some(Event::NoteOff { part, note }));
        assert_eq!(
            event(&[0x89, 51, 0]),
            Some(Event::NoteOff { part: 16, note: 51 })
        );
        assert_eq!(event(&[0x99, 35, 90]), None);
        assert_eq!(event(&[0x99, 52, 90]), None);
        assert_eq!(event(&[0xE0, 60, 90]), None);
        assert_eq!(event(&[0xF8]), None);
    }
}
