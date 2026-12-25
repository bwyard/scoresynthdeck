use deck_core::{
    BAR, BLOCK, Change, Deck, Event, Heard, KEYS, Layer, Note, Order, PADS, SOUNDS, STEP, Song,
    Synth, changed, first_parts, render,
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
    let mut deck = Deck::new(RATE, Arc::default());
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

/// At this tempo one bar lasts two seconds.
fn song(layers: Vec<Layer>) -> Song {
    Song {
        tempo: 120.0,
        bars: 1,
        layers,
        ..Song::default()
    }
}

fn step(song: Song, part: u8, step: u8, note: u8) -> Song {
    song.changed(Change::Step {
        part,
        step,
        note: Some(note),
    })
}

fn note(at: i64, voice: u8) -> Note {
    Note {
        at,
        length: STEP,
        part: KEYS,
        note: 60,
        velocity: 0.8,
        voice: changed(
            first_parts(),
            Event::Sound {
                part: KEYS,
                sound: voice,
            },
        )[0],
    }
}

fn play(song: Song, frames: usize) -> (Vec<f32>, Vec<Heard>) {
    let mut deck = Deck::new(RATE, Arc::new(song));
    let run = vec![Order::Click(false), Order::Run { count_in: false }];
    listen(&mut deck, run, frames)
}

#[test]
fn steps_are_played_in_time_and_go_round() {
    let song = step(step(song(vec![]), 1, 0, 33), 1, 8, 33);
    let (sound, heard) = play(song, 5 * RATE as usize);
    let hits = heard
        .iter()
        .filter(|what| **what == Heard::Loop { part: 1, note: 33 });
    assert_eq!(hits.count(), 5);
    let second = RATE as usize;
    assert!(loudest(&sound[..480]) > 0.02);
    assert!(loudest(&sound[second - 480..second - 24]) < 0.02);
    assert!(loudest(&sound[second..second + 480]) > 0.02);
}

#[test]
fn a_muted_layer_is_silent() {
    let layer = |muted| Layer {
        muted,
        notes: vec![note(0, 4)],
    };
    assert!(loudest(&play(song(vec![layer(false)]), 24_000).0) > 0.02);
    assert!(loudest(&play(song(vec![layer(true)]), 24_000).0) < 1e-6);
}

#[test]
fn a_layer_keeps_its_sound_when_the_part_gets_another() {
    let layers = vec![Layer {
        muted: false,
        notes: vec![note(0, 4)],
    }];
    let plain = render(&Arc::new(song(layers.clone())), RATE, 1);
    let mut other = song(layers);
    other.parts[0].sound = 9;
    assert_eq!(render(&Arc::new(other), RATE, 1), plain);
}

#[test]
fn it_counts_in_with_a_click_even_when_the_click_is_off() {
    let mut deck = Deck::new(RATE, Arc::new(song(vec![])));
    let orders = vec![Order::Click(false), Order::Run { count_in: true }];
    let (counted, heard) = listen(&mut deck, orders, 2 * RATE as usize - 48);
    assert!(loudest(&counted) > 0.02);
    assert_eq!(heard.len(), 16);
    assert_eq!(heard.first(), Some(&Heard::Step { step: -16 }));
    let (after, heard) = listen(&mut deck, vec![], RATE as usize);
    assert!(loudest(&after[480..]) < 1e-3);
    assert!(heard.contains(&Heard::Step { step: 0 }));
}

#[test]
fn volume_makes_a_part_louder_and_silent() {
    let at = |value| {
        let mut synth = Synth::new(RATE, first_parts());
        synth.apply(Event::Volume { part: 1, value });
        synth.apply(on(1, 33));
        loudest(&seconds(&mut synth, 0.3))
    };
    assert!(at(0.0) < 1e-6);
    assert!(at(1.0) > at(0.5) * 1.5);
}

#[test]
fn a_file_lasts_as_long_as_the_loops_in_it() {
    let file = render(&Arc::new(step(song(vec![]), 1, 0, 33)), RATE, 2);
    let loops = 4 * RATE as usize;
    // The last tick can be cut short.
    let tick = 100 + BLOCK;
    assert!(file.len() >= loops - tick && file.len() < loops + 3 * RATE as usize);
    let quiet = render(&Arc::new(song(vec![])), RATE, 1);
    assert!(quiet.len().abs_diff(2 * RATE as usize) <= tick);
}

#[test]
fn a_damaged_song_is_refused() {
    assert!(Song::default().is_sound());
    assert_eq!(song(vec![]).length(), BAR);
    let mut few = Song::default();
    few.parts.pop();
    assert!(!few.is_sound());
    let far = Note {
        at: -1,
        ..note(0, 4)
    };
    let layers = vec![Layer {
        muted: false,
        notes: vec![far],
    }];
    assert!(!song(layers).is_sound());
}
