use deck_core::{
    BLOCK, Deck, Event, Heard, KEYS, Order, PADS, SOUNDS, Synth, Take, Timed, changed, first_parts,
    render,
};
use std::collections::VecDeque;
use std::sync::Arc;

const RATE: u32 = 48_000;

fn on(part: u8, note: u8) -> Event {
    Event::NoteOn {
        part,
        note,
        velocity: 0.8,
    }
}

fn off(part: u8, note: u8) -> Event {
    Event::NoteOff { part, note }
}

fn seconds(synth: &mut Synth, seconds: f32) -> Vec<f32> {
    (0..(seconds * RATE as f32) as usize / BLOCK)
        .flat_map(|_| {
            let mut mix = [0.0; BLOCK];
            synth.render(&mut mix);
            mix
        })
        .collect()
}

fn loudest(sound: &[f32]) -> f32 {
    sound.iter().fold(0.0, |top, x| top.max(x.abs()))
}

fn listen(deck: &mut Deck, orders: Vec<Order>, frames: usize) -> (Vec<f32>, Vec<Heard>) {
    let mut orders = VecDeque::from(orders);
    let mut heard = Vec::new();
    let mut sound = vec![0.0; frames];
    deck.fill(
        &mut sound,
        1,
        || orders.pop_front(),
        |what| heard.push(what),
    );
    (sound, heard)
}

#[test]
fn every_sound_is_heard_and_ends() {
    for (number, sound) in (0_u8..).zip(&SOUNDS) {
        let mut synth = Synth::new(RATE, first_parts());
        synth.apply(Event::Sound {
            part: KEYS,
            sound: number,
        });
        synth.apply(on(KEYS, 60));
        let played = seconds(&mut synth, 1.0);
        assert!(loudest(&played) > 0.02, "{} is silent", sound.name);
        synth.apply(off(KEYS, 60));
        seconds(&mut synth, 20.0);
        assert!(synth.is_silent(), "{} never ends", sound.name);
    }
}

#[test]
fn every_pad_is_heard() {
    let parts = first_parts();
    for (part, playing) in (0_u8..).zip(&parts).skip(1).take(PADS) {
        let mut synth = Synth::new(RATE, parts);
        synth.apply(on(part, playing.note));
        assert!(loudest(&seconds(&mut synth, 0.5)) > 0.02, "pad {part}");
    }
}

#[test]
fn a_held_note_lasts_until_it_is_let_go() {
    let mut synth = Synth::new(RATE, first_parts());
    synth.apply(Event::Sound {
        part: KEYS,
        sound: 4,
    });
    synth.apply(on(KEYS, 60));
    seconds(&mut synth, 5.0);
    assert!(loudest(&seconds(&mut synth, 0.2)) > 0.02);
    synth.apply(off(KEYS, 60));
    seconds(&mut synth, 5.0);
    assert!(synth.is_silent());
}

#[test]
fn a_note_starts_within_five_milliseconds() {
    let mut synth = Synth::new(RATE, first_parts());
    synth.apply(on(1, 33));
    let sound = seconds(&mut synth, 0.1);
    let start = sound.iter().position(|x| x.abs() > 0.001);
    assert!(start.is_some_and(|start| start < 240), "{start:?}");
}

#[test]
fn many_notes_at_once_stay_in_range() {
    let mut deck = Deck::new(RATE);
    let chord = (40..80).map(|note| Order::Play(on(KEYS, note))).collect();
    let (sound, _) = listen(&mut deck, chord, 48_000);
    assert!(loudest(&sound) <= 1.0);
    assert!(loudest(&sound) > 0.1);
}

#[test]
fn a_knob_stays_in_range_and_a_sound_brings_its_own() {
    let knob = |value| Event::Knob {
        part: 0,
        knob: 1,
        value,
    };
    let parts = changed(first_parts(), knob(7.0));
    assert!((parts[0].knobs[1] - 1.0).abs() < f32::EPSILON);
    assert_eq!(changed(parts, knob(f32::NAN)), parts);
    let parts = changed(parts, Event::Sound { part: 0, sound: 5 });
    assert_eq!(parts[0].knobs, SOUNDS[5].knobs);
    assert_eq!(changed(parts, Event::Sound { part: 0, sound: 99 }), parts);
}

#[test]
fn a_recording_plays_the_same_notes_and_ends() {
    let timed = |at, event| Timed { at, event };
    let take = Arc::new(Take {
        sample_rate: RATE,
        parts: first_parts().to_vec(),
        events: vec![timed(0, on(1, 33)), timed(4_800, off(1, 33))],
        length: 9_600,
    });
    let mut deck = Deck::new(RATE);
    let (sound, heard) = listen(&mut deck, vec![Order::Start(Arc::clone(&take))], 24_000);
    assert!(loudest(&sound) > 0.02);
    assert_eq!(
        heard,
        [
            Heard::Tape { event: on(1, 33) },
            Heard::Tape { event: off(1, 33) },
            Heard::TapeEnded
        ]
    );
    let file = render(&take);
    assert!(file.len() >= 9_600);
    let mut same = file.iter().zip(&sound).take(9_600);
    assert!(same.all(|(a, b)| (a - b).abs() < 1e-6));
}
