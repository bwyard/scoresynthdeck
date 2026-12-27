//! Turns switches and knobs into MIDI messages, and reads those messages again on the other side.
//!
//! Nothing here touches hardware, so all of it is tested on a PC.

#![no_std]

/// The name the panel has as a MIDI keyboard.
pub const NAME: &str = "Synth Deck Panel";

pub const KEYS: usize = 25;
pub const PADS: usize = 16;
pub const BUTTONS: usize = 12;
pub const KNOBS: usize = 5;
pub const SWITCHES: usize = KEYS + PADS + BUTTONS;

/// Scans per second. The times below are counted in scans.
pub const SCANS: u64 = 1_000;
/// A switch is ignored for this long after it changes, because it bounces.
const BOUNCE: u8 = 8;

const KEYS_CHANNEL: u8 = 0;
const PADS_CHANNEL: u8 = 9;
const FIRST_PAD_NOTE: u8 = 36;
const FIRST_KNOB: u8 = 20;
const FIRST_BUTTON: u8 = 30;
const LOWEST: u8 = 50;
const NO_TURN: i8 = 64;
/// These switches cannot tell how hard they are pressed.
const VELOCITY: u8 = 100;

const NOTE_OFF: u8 = 0x80;
const NOTE_ON: u8 = 0x90;
const CONTROL: u8 = 0xB0;

const FIRST_LOWEST: u8 = 48;
const LOWEST_RANGE: (u8, u8) = (24, 84);
const OCTAVE: u8 = 12;

pub type Message = [u8; 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Play,
    Record,
    Click,
    Undo,
    Sounds,
    OctaveDown,
    OctaveUp,
    Up,
    Left,
    Ok,
    Right,
    Down,
}

const ALL_BUTTONS: [Button; BUTTONS] = [
    Button::Play,
    Button::Record,
    Button::Click,
    Button::Undo,
    Button::Sounds,
    Button::OctaveDown,
    Button::OctaveUp,
    Button::Up,
    Button::Left,
    Button::Ok,
    Button::Right,
    Button::Down,
];

/// What a message that is not a note asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    /// A knob was turned this many clicks, to the right when above zero.
    Turn {
        knob: u8,
        by: i8,
    },
    Press(Button),
    /// It was let go. The octave buttons do not say so.
    Release(Button),
    /// The keys were moved. This is the note of the first one.
    Lowest(u8),
}

/// Reads a message that is not a note.
pub fn read(message: &[u8]) -> Option<Control> {
    let [CONTROL, number, value @ 0..=127] = *message else {
        return None;
    };
    if number == LOWEST {
        return Some(Control::Lowest(value));
    }
    if let Some(knob) = number.checked_sub(FIRST_KNOB)
        && usize::from(knob) < KNOBS
    {
        let by = value.cast_signed() - NO_TURN;
        return Some(Control::Turn { knob, by });
    }
    let button = *ALL_BUTTONS.get(usize::from(number.checked_sub(FIRST_BUTTON)?))?;
    Some(if value == 0 {
        Control::Release(button)
    } else {
        Control::Press(button)
    })
}

#[derive(Clone, Copy, Debug, Default)]
struct Switch {
    down: bool,
    wait: u8,
}

impl Switch {
    /// Says whether the switch changed. It reacts at once and only then waits, so a note is never late.
    fn changed(&mut self, down: bool) -> bool {
        if self.wait > 0 {
            self.wait -= 1;
            return false;
        }
        if down == self.down {
            return false;
        }
        self.down = down;
        self.wait = BOUNCE;
        true
    }
}

/// A knob without end. It gives four steps for every click that can be felt.
#[derive(Clone, Copy, Debug, Default)]
struct Knob {
    pins: u8,
    steps: i8,
}

impl Knob {
    fn turned(&mut self, pins: u8) -> i8 {
        const ORDER: [u8; 4] = [0b00, 0b01, 0b11, 0b10];
        let place = |pins: u8| {
            ORDER
                .iter()
                .position(|known| *known == pins & 0b11)
                .unwrap_or(0)
        };
        let moved = (place(pins) + 4 - place(self.pins)) % 4;
        self.pins = pins;
        self.steps += match moved {
            1 => 1,
            3 => -1,
            _ => 0,
        };
        let clicks = self.steps / 4;
        self.steps %= 4;
        clicks
    }
}

/// Everything somebody can touch, except the screen.
#[derive(Debug)]
pub struct Panel {
    switches: [Switch; SWITCHES],
    knobs: [Knob; KNOBS],
    lowest: u8,
    /// The note each key plays, so that the same one ends after the keys were moved.
    playing: [u8; KEYS],
}

impl Default for Panel {
    fn default() -> Self {
        Self {
            switches: [Switch::default(); SWITCHES],
            // Knobs rest with both contacts open, and those read as ones.
            knobs: [Knob {
                pins: 0b11,
                steps: 0,
            }; KNOBS],
            lowest: FIRST_LOWEST,
            playing: [0; KEYS],
        }
    }
}

impl Panel {
    /// Looks at everything once. Bit `n` of `down` is switch `n`: first the keys, then the pads, then
    /// the buttons. `knobs` has the two contacts of every knob.
    pub fn scan(&mut self, down: u64, knobs: [u8; KNOBS], mut send: impl FnMut(Message)) {
        for number in 0..SWITCHES {
            let is_down = down >> number & 1 == 1;
            let changed = self
                .switches
                .get_mut(number)
                .is_some_and(|switch| switch.changed(is_down));
            if changed {
                self.change(number, is_down, &mut send);
            }
        }
        for ((number, knob), pins) in (FIRST_KNOB..).zip(&mut self.knobs).zip(knobs) {
            let by = knob.turned(pins);
            if by != 0 {
                send([CONTROL, number, (NO_TURN + by).cast_unsigned()]);
            }
        }
    }

    pub fn pad_is_down(&self, pad: usize) -> bool {
        self.switches
            .get(KEYS + pad)
            .is_some_and(|switch| switch.down)
    }

    fn change(&mut self, number: usize, down: bool, send: &mut impl FnMut(Message)) {
        let kind = if down { NOTE_ON } else { NOTE_OFF };
        let velocity = if down { VELOCITY } else { 0 };
        if let Some(playing) = self.playing.get_mut(number) {
            if down {
                *playing = self.lowest + number as u8;
            }
            let note = *playing;
            if down || !self.is_held(note) {
                send([kind | KEYS_CHANNEL, note, velocity]);
            }
        } else if number < KEYS + PADS {
            let note = FIRST_PAD_NOTE + (number - KEYS) as u8;
            send([kind | PADS_CHANNEL, note, velocity]);
        } else {
            self.press(number - KEYS - PADS, down, send);
        }
    }

    /// After the keys were moved, two of them can play the same note.
    fn is_held(&self, note: u8) -> bool {
        let mut keys = self.switches.iter().zip(&self.playing);
        keys.any(|(switch, playing)| switch.down && *playing == note)
    }

    fn press(&mut self, number: usize, down: bool, send: &mut impl FnMut(Message)) {
        let (low, high) = LOWEST_RANGE;
        match ALL_BUTTONS.get(number) {
            Some(Button::OctaveDown) if down => self.lowest = (self.lowest - OCTAVE).max(low),
            Some(Button::OctaveUp) if down => self.lowest = (self.lowest + OCTAVE).min(high),
            Some(Button::OctaveDown | Button::OctaveUp) | None => return,
            Some(_) => {
                let value = if down { 127 } else { 0 };
                return send([CONTROL, FIRST_BUTTON + number as u8, value]);
            }
        }
        send([CONTROL, LOWEST, self.lowest]);
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::vec::Vec;

    const REST: [u8; KNOBS] = [0b11; KNOBS];
    const NOTHING: [Message; 0] = [];
    const PAD_3: u64 = 1 << (KEYS + 2);

    fn button(button: Button) -> u64 {
        let at = ALL_BUTTONS.iter().position(|known| *known == button);
        1 << (KEYS + PADS + at.unwrap_or_default())
    }

    fn scans(panel: &mut Panel, down: u64, times: usize) -> Vec<Message> {
        let mut sent = Vec::new();
        for _ in 0..times {
            panel.scan(down, REST, |message| sent.push(message));
        }
        sent
    }

    #[test]
    fn a_key_is_sent_at_once_and_only_once_while_it_bounces() {
        let mut panel = Panel::default();
        assert_eq!(scans(&mut panel, 1, 1), [[0x90, 48, 100]]);
        for down in [0, 1, 0, 1, 1] {
            assert_eq!(scans(&mut panel, down, 1), NOTHING);
        }
        assert_eq!(scans(&mut panel, 1, 50), NOTHING);
        assert_eq!(scans(&mut panel, 0, 20), [[0x80, 48, 0]]);
    }

    #[test]
    fn every_switch_that_goes_down_comes_up_again() {
        let mut panel = Panel::default();
        let all = (1 << (KEYS + PADS)) - 1;
        assert_eq!(scans(&mut panel, all, 20).len(), KEYS + PADS);
        assert!(panel.pad_is_down(15) && !panel.pad_is_down(16));
        let up = scans(&mut panel, 0, 20);
        assert_eq!(up.len(), KEYS + PADS);
        assert!(up.iter().all(|[kind, ..]| kind & 0xF0 == NOTE_OFF));
    }

    #[test]
    fn a_held_key_ends_its_own_note_after_the_octave_changes() {
        let mut panel = Panel::default();
        scans(&mut panel, 1, 20);
        let up = button(Button::OctaveUp);
        let sent = scans(&mut panel, 1 | up, 20);
        assert_eq!(
            sent.iter().find_map(|message| read(message)),
            Some(Control::Lowest(60))
        );
        assert_eq!(scans(&mut panel, 0, 20), [[0x80, 48, 0]]);
        assert_eq!(scans(&mut panel, 1, 20), [[0x90, 60, 100]]);
    }

    #[test]
    fn a_note_of_two_keys_goes_on_until_both_are_let_go() {
        let mut panel = Panel::default();
        let high = 1 << OCTAVE;
        assert_eq!(scans(&mut panel, high, 20), [[0x90, 60, 100]]);
        scans(&mut panel, high | button(Button::OctaveUp), 20);
        assert_eq!(scans(&mut panel, high | 1, 20), [[0x90, 60, 100]]);
        assert_eq!(scans(&mut panel, 1, 20), NOTHING);
        assert_eq!(scans(&mut panel, 0, 20), [[0x80, 60, 0]]);
    }

    #[test]
    fn a_tap_shorter_than_the_bounce_still_ends() {
        let mut panel = Panel::default();
        assert_eq!(scans(&mut panel, 1, 1), [[0x90, 48, 100]]);
        assert_eq!(scans(&mut panel, 0, usize::from(BOUNCE)), NOTHING);
        assert_eq!(scans(&mut panel, 0, 1), [[0x80, 48, 0]]);
    }

    #[test]
    fn nothing_sounds_when_all_is_let_go_whatever_was_pressed() {
        let octaves = button(Button::OctaveUp) | button(Button::OctaveDown);
        let mut panel = Panel::default();
        let mut sounding = [[false; 128]; 2];
        let mut random = 1_u64;
        let mut begun = 0;
        for scan in 0..60_000 {
            if scan % 5 == 0 {
                random = random
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
            }
            let is_rest = scan % 1_000 > 960;
            let down = if is_rest {
                0
            } else {
                (random >> 7) & (random >> 11) & (((1 << (KEYS + PADS)) - 1) | octaves)
            };
            panel.scan(down, REST, |[kind, note, _]| {
                let channel = usize::from(kind & 0x0F == PADS_CHANNEL);
                match kind & 0xF0 {
                    NOTE_ON => {
                        begun += 1;
                        sounding[channel][usize::from(note)] = true;
                    }
                    NOTE_OFF => sounding[channel][usize::from(note)] = false,
                    _ => {}
                }
            });
            if scan % 1_000 == 999 {
                assert_eq!(sounding, [[false; 128]; 2], "after {scan} scans");
            }
        }
        assert!(begun > 1_000);
    }

    #[test]
    fn the_keys_stop_at_the_lowest_and_the_highest_octave() {
        for (which, lowest) in [(Button::OctaveUp, 84), (Button::OctaveDown, 24)] {
            let mut panel = Panel::default();
            let mut last = None;
            for _ in 0..20 {
                last = scans(&mut panel, button(which), 20).pop();
                scans(&mut panel, 0, 20);
            }
            let last = last.and_then(|message| read(&message));
            assert_eq!(last, Some(Control::Lowest(lowest)));
            let notes = scans(&mut panel, (1 << KEYS) - 1, 20);
            let wanted: Vec<_> = (lowest..)
                .take(KEYS)
                .map(|note| [0x90, note, 100])
                .collect();
            assert_eq!(notes, wanted);
        }
    }

    #[test]
    fn pads_use_the_drum_channel_and_buttons_say_which_they_are() {
        let mut panel = Panel::default();
        assert_eq!(scans(&mut panel, PAD_3, 20), [[0x99, 38, 100]]);
        let sent = scans(&mut panel, PAD_3 | button(Button::Undo), 20);
        let read: Vec<_> = sent.iter().filter_map(|message| read(message)).collect();
        assert_eq!(read, [Control::Press(Button::Undo)]);
    }

    #[test]
    fn every_button_but_the_octaves_says_its_own_name_and_when_it_is_let_go() {
        let octaves = [Button::OctaveDown, Button::OctaveUp];
        for which in ALL_BUTTONS.into_iter().filter(|it| !octaves.contains(it)) {
            let mut panel = Panel::default();
            let mut told = |down| {
                let sent = scans(&mut panel, down, 20);
                let read = sent.iter().filter_map(|message| read(message));
                read.collect::<Vec<_>>()
            };
            assert_eq!(told(button(which)), [Control::Press(which)]);
            assert_eq!(told(0), [Control::Release(which)]);
        }
    }

    #[test]
    fn an_octave_button_says_nothing_when_it_is_let_go() {
        for which in [Button::OctaveDown, Button::OctaveUp] {
            let mut panel = Panel::default();
            assert_eq!(scans(&mut panel, button(which), 20).len(), 1);
            assert_eq!(scans(&mut panel, 0, 20), NOTHING);
        }
    }

    #[test]
    fn a_knob_gives_one_turn_for_every_click_both_ways() {
        let mut panel = Panel::default();
        let right = [0b10, 0b00, 0b01, 0b11];
        let left = [0b01, 0b00, 0b10, 0b11];
        let mut turn = |steps: &[u8]| {
            let mut sent = Vec::new();
            for pins in steps {
                panel.scan(0, [0b11, *pins, 0b11, 0b11, 0b11], |message| {
                    sent.push(message);
                });
            }
            sent.iter()
                .filter_map(|message| read(message))
                .collect::<Vec<_>>()
        };
        assert_eq!(turn(&right), [Control::Turn { knob: 1, by: 1 }]);
        assert_eq!(turn(&left), [Control::Turn { knob: 1, by: -1 }]);
        assert_eq!(turn(&[0b10, 0b11, 0b10, 0b11, 0b10, 0b11]), []);
        // Both contacts at once say nothing about the way it went.
        assert_eq!(turn(&[0b00, 0b11, 0b00, 0b11, 0b00, 0b11]), []);
        assert_eq!(turn(&[0b10, 0b00]), []);
        assert_eq!(turn(&[0b01, 0b11]), [Control::Turn { knob: 1, by: 1 }]);
    }

    #[test]
    fn every_knob_says_which_one_it_is() {
        let mut panel = Panel::default();
        let mut sent = Vec::new();
        for pins in [0b10, 0b00, 0b01, 0b11] {
            panel.scan(0, [pins; KNOBS], |message| sent.push(message));
        }
        let read: Vec<_> = sent.iter().filter_map(|message| read(message)).collect();
        let wanted: Vec<_> = (0..5).map(|knob| Control::Turn { knob, by: 1 }).collect();
        assert_eq!(read, wanted);
    }

    #[test]
    fn other_messages_are_not_read() {
        for message in [
            &[0x90, 60, 100][..],
            &[0xB0, 1, 5],
            &[0xB0, 19, 65],
            &[0xB0, 25, 65],
            &[0xB0, 29, 127],
            &[0xB0, 42, 127],
            &[0xB0, 45, 1],
            &[0xB0, 20, 128],
            &[0xB0, 20],
            &[0xB1, 20, 65],
            &[0xF8],
        ] {
            assert_eq!(read(message), None);
        }
    }
}
