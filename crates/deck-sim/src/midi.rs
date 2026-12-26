use crate::audio::Wires;
use crate::shown::Touched;
use deck_core::{Event, KEYS, Order, PADS};
use midir::{MidiInput, MidiInputConnection};
use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::thread::{sleep, spawn};
use std::time::Duration;

// Only Linux has a use for it, but what it decides is tested everywhere.
#[cfg(all(test, not(target_os = "linux")))]
#[path = "pen.rs"]
mod pen;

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

/// Plays a note, or passes on what else was touched. Letting go of a pad always reaches the sound, so
/// that a pad that was held when the beat was opened does not go on.
fn hear(wires: &Wires, message: &[u8], is_panel: bool) {
    let touched = match event(message) {
        Some(Event::NoteOn { part, .. })
            if part != KEYS && wires.pads_make_beat.load(Ordering::Relaxed) =>
        {
            Some(Touched::Pad { pad: part })
        }
        Some(event) => {
            wires.order(Order::Play(event));
            None
        }
        None if is_panel => deck_panel::read(message).map(Touched::from),
        None => None,
    };
    if let Some(touched) = touched {
        let _ = wires.controls.push(touched);
    }
}

struct Keyboard {
    name: String,
    _open: MidiInputConnection<()>,
}

/// Keeps them by their id, because two of the same kind have the same name.
fn connect(wires: &Arc<Wires>, connected: &mut HashMap<String, Keyboard>) {
    let Ok(input) = MidiInput::new("synth deck") else {
        return;
    };
    let ports: Vec<_> = input
        .ports()
        .into_iter()
        .filter_map(|port| Some((input.port_name(&port).ok()?, port)))
        .collect();
    connected.retain(|id, _| ports.iter().any(|(_, port)| port.id() == *id));
    for (name, port) in ports {
        let id = port.id();
        if connected.contains_key(&id) {
            continue;
        }
        let Ok(input) = MidiInput::new("synth deck") else {
            continue;
        };
        let wires = Arc::clone(wires);
        let is_panel = name.contains(deck_panel::NAME);
        let heard = move |_: u64, message: &[u8], (): &mut ()| {
            hear(&wires, message, is_panel);
        };
        if let Ok(open) = input.connect(&port, "keys", heard, ()) {
            connected.insert(id, Keyboard { name, _open: open });
        }
    }
}

/// Connects every MIDI keyboard, also ones that are plugged in later. `names` lists them.
pub fn listen(wires: Arc<Wires>, names: Arc<Mutex<Vec<String>>>) {
    spawn(move || {
        let mut connected = HashMap::new();
        loop {
            connect(&wires, &mut connected);
            if let Ok(mut names) = names.lock() {
                *names = connected.values().map(|one| one.name.clone()).collect();
            }
            sleep(LOOK_AGAIN);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn pads_that_make_the_beat_are_silent_and_the_keys_still_play() {
        let wires = Wires::new();
        let pad_three = [0x99, FIRST_PAD + 2, 100];
        hear(&wires, &pad_three, true);
        assert!(matches!(wires.orders.pop(), Some(Order::Play(_))));
        assert_eq!(wires.controls.pop(), None);

        wires.pads_make_beat.store(true, Ordering::Relaxed);
        hear(&wires, &pad_three, true);
        assert!(wires.orders.is_empty());
        assert_eq!(wires.controls.pop(), Some(Touched::Pad { pad: 3 }));

        for still_played in [[0x89, FIRST_PAD + 2, 0], [0x90, 60, 100]] {
            hear(&wires, &still_played, true);
            assert!(matches!(wires.orders.pop(), Some(Order::Play(_))));
        }
        assert_eq!(wires.controls.pop(), None);
    }

    #[test]
    fn only_the_panel_of_the_deck_has_knobs_and_buttons() {
        let wires = Wires::new();
        let mut panel = deck_panel::Panel::default();
        let mut turned = Vec::new();
        for turn in [0b00, 0b01, 0b11, 0b10, 0b00] {
            panel.scan(0, [turn; deck_panel::KNOBS], |message| {
                turned.push(message.to_vec());
            });
        }
        let message = turned.iter().find(|message| event(message).is_none());
        let message = message.unwrap();
        hear(&wires, message, false);
        assert_eq!(wires.controls.pop(), None);
        hear(&wires, message, true);
        let wanted = deck_panel::read(message).map(Touched::from);
        assert!(wanted.is_some());
        assert_eq!(wires.controls.pop(), wanted);
        assert!(wires.orders.is_empty());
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
