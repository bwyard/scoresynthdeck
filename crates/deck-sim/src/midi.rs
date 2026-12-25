use crate::audio::Wires;
use deck_core::{Event, KEYS, Order, PADS};
use midir::{MidiInput, MidiInputConnection};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::thread::{sleep, spawn};
use std::time::Duration;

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

fn connect(wires: &Arc<Wires>, connected: &mut HashMap<String, MidiInputConnection<()>>) {
    let Ok(input) = MidiInput::new("synth deck") else {
        return;
    };
    let ports: Vec<_> = input
        .ports()
        .into_iter()
        .filter_map(|port| Some((input.port_name(&port).ok()?, port)))
        .collect();
    connected.retain(|name, _| ports.iter().any(|(there, _)| there == name));
    for (name, port) in ports {
        if connected.contains_key(&name) {
            continue;
        }
        let Ok(input) = MidiInput::new("synth deck") else {
            continue;
        };
        let wires = Arc::clone(wires);
        let heard = move |_: u64, message: &[u8], (): &mut ()| {
            if let Some(event) = event(message) {
                let _ = wires.orders.push(Order::Play(event));
            }
        };
        if let Ok(connection) = input.connect(&port, "keys", heard, ()) {
            connected.insert(name, connection);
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
                *names = connected.keys().cloned().collect();
            }
            sleep(LOOK_AGAIN);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert_eq!(event(&[0xF8]), None);
    }
}
