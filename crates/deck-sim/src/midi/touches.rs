//! What the knobs, buttons, pedals and wheels of a MIDI device say, for whoever knows their jobs.

use super::DRUM_CHANNEL;
use deck_controls::{Handle, HandleKind, Jobs, Touch, Usual};

/// The pedal that lets notes sound on has this number on every keyboard.
const SUSTAIN: u8 = 64;
/// The same for Mod.
const MOD: u8 = 1;
/// A keyboard says with this that Pitch and Mod are as at the start.
const ALL_BACK: u8 = 121;
/// The numbers from here on are not for knobs, but for messages such as "all notes off".
const NO_KNOB: u8 = 120;
/// The middle of the pitch, which goes from 0 to 16383.
const MIDDLE: i32 = 8_192;
/// A spring does not always come back to the exact middle.
const LOOSE: i32 = 64;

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

/// Nothing on the pads moves the keys.
fn usual(channel: u8, number: u8, value: u8) -> Option<Usual> {
    match number {
        MOD if channel != DRUM_CHANNEL => Some(Usual::Mod(f32::from(value) / 127.0)),
        SUSTAIN => Some(Usual::Sustain),
        _ => None,
    }
}

fn touch(device: &str, message: &[u8]) -> Option<Touch> {
    let [status, number, value] = *message else {
        return None;
    };
    let channel = status & 0x0F;
    let (kind, value, usual) = match status & 0xF0 {
        0x80 => (HandleKind::Note, 0, None),
        0x90 => (HandleKind::Note, value, None),
        0xB0 if number < NO_KNOB => (HandleKind::Control, value, usual(channel, number, value)),
        _ => return None,
    };
    let handle = Handle {
        device: device.to_owned(),
        kind,
        channel,
        number,
    };
    Some(Touch {
        handle,
        place: place(value),
        usual,
    })
}

/// Follows a message, and says whether it was for a job. If not, it can be played.
pub fn follow(jobs: &mut Jobs, device: &str, message: &[u8]) -> bool {
    match *message {
        [status @ 0xE0..=0xEF, low, high] => {
            let channel = status & 0x0F;
            if channel != DRUM_CHANNEL {
                jobs.bent(device, channel, bent(low, high));
            }
            true
        }
        [status @ 0xB0..=0xBF, ALL_BACK, _] => {
            jobs.all_back(device, status & 0x0F);
            true
        }
        _ => touch(device, message).is_some_and(|touch| jobs.touched(touch)),
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp)]
mod tests {
    use super::*;
    use deck_controls::Command;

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
    fn a_knob_goes_from_nothing_to_all_and_has_a_middle() {
        assert_eq!([0, 64, 127].map(place), [0.0, 0.5, 1.0]);
        assert!((1..=127).all(|value| place(value) > place(value - 1)));
    }

    #[test]
    fn mod_and_sustain_need_no_job_and_a_keyboard_can_put_pitch_and_mod_back() {
        let mut jobs = Jobs::default();
        for (message, wanted) in [
            (pitch(2, 0), (Some(-2.0), None, None)),
            ([0xB2, MOD, 127], (None, Some(1.0), None)),
            ([0xB2, SUSTAIN, 64], (None, None, Some(true))),
            ([0xB2, SUSTAIN, 63], (None, None, Some(false))),
            ([0xB3, ALL_BACK, 0], (None, None, None)),
            ([0xB2, ALL_BACK, 0], (Some(0.0), Some(0.0), None)),
        ] {
            assert!(follow(&mut jobs, "Keys", &message));
            let news = (jobs.new_bend(), jobs.new_mod(), jobs.new_hold());
            assert_eq!(news, wanted, "{message:?}");
        }
    }

    #[test]
    fn what_the_pads_send_bends_no_keys() {
        let mut jobs = Jobs::default();
        follow(&mut jobs, "Pads", &pitch(DRUM_CHANNEL, 0));
        follow(&mut jobs, "Pads", &[0xB0 | DRUM_CHANNEL, MOD, 127]);
        assert_eq!((jobs.new_bend(), jobs.new_mod()), (None, None));
    }

    #[test]
    fn a_message_that_is_not_for_a_knob_learns_nothing() {
        let mut jobs = Jobs::default();
        jobs.learn(Some("play"));
        for message in [&[0xB0, NO_KNOB + 3, 0][..], &[0xC0, 21, 90], &[0xF8]] {
            assert!(!follow(&mut jobs, "Keys", message));
        }
        assert_eq!(jobs.assigned(), []);
    }

    /// Some keyboards end a note with one that has no force.
    #[test]
    fn a_key_comes_up_in_both_ways() {
        let mut jobs = Jobs::default();
        jobs.learn(Some("play"));
        for message in [
            [0x90, 36, 100],
            [0x80, 36, 64],
            [0x90, 36, 9],
            [0x90, 36, 0],
            [0x90, 36, 1],
        ] {
            assert!(follow(&mut jobs, "Keys", &message));
        }
        assert_eq!(jobs.presses(), [Command::Play; 2]);
    }
}
