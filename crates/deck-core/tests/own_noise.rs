//! Every voice has its own row of random numbers, and nothing else can touch it.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use deck_core::{
    Alone, BEAT, BLOCK, Deck, Event, KEYS, Layer, Note, Order, SOUNDS, ShapeDial, Song, Synth,
    changed, first_parts, render,
};
use std::hint::spin_loop;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

const RATES: [u32; 2] = [48_000, 96_000];
/// Nothing is softened, so noise is at its loudest.
const OPEN: [(ShapeDial, f32); 4] = [
    (ShapeDial::Attack, 0.0),
    (ShapeDial::Release, 1.0),
    (ShapeDial::Cutoff, 1.0),
    (ShapeDial::Resonance, 0.0),
];
const BLOCKS: usize = 600;
/// After this every note is over, when its release is short.
const PAUSE: usize = 600;
/// Every note has another noise.
const NOTES: usize = 24;
/// No sound may be louder than this. The deck softens short peaks above 1.
const LOUDEST: f32 = 2.5;

fn synth(rate: u32, sound: u8) -> Synth {
    let mut synth = Synth::new(rate, first_parts());
    synth.apply(Event::Sound { part: KEYS, sound });
    for (dial, value) in OPEN {
        synth.apply(Event::Shape {
            part: KEYS,
            dial,
            value,
        });
    }
    synth
}

fn release(synth: &mut Synth, value: f32) {
    synth.apply(Event::Shape {
        part: KEYS,
        dial: ShapeDial::Release,
        value,
    });
}

/// Ends all notes. With the long release they would go on for seconds, and the next note would be heard on top of them.
fn silence(synth: &mut Synth) {
    release(synth, 0.0);
    synth.apply(Event::AllOff);
    for _ in 0..PAUSE {
        synth.render(&mut [0.0; BLOCK]);
    }
    let mut rest = [0.0; BLOCK];
    synth.render(&mut rest);
    assert!(loudest(&rest) < 1e-3, "a note goes on");
    release(synth, 1.0);
}

/// Some notes, each when the one before it is over. `beside` is done before every block of a note.
fn play(rate: u32, sound: u8, notes: usize, mut beside: impl FnMut()) -> Vec<Vec<f32>> {
    let mut synth = synth(rate, sound);
    (0..notes)
        .map(|_| {
            silence(&mut synth);
            synth.apply(Event::NoteOn {
                part: KEYS,
                note: 60,
                velocity: 0.8,
            });
            (0..BLOCKS)
                .flat_map(|_| {
                    beside();
                    let mut mix = [0.0; BLOCK];
                    synth.render(&mut mix);
                    mix
                })
                .collect()
        })
        .collect()
}

fn loudest(sound: &[f32]) -> f32 {
    sound.iter().fold(0.0, |top, x| top.max(x.abs()))
}

#[test]
fn the_noise_of_a_sound_is_its_own_and_never_far_too_loud() {
    let [rate, _] = RATES;
    let mut changed = Vec::new();
    let mut loud = Vec::new();
    for (sound, about) in (0..).zip(SOUNDS.iter()) {
        let mut other = synth(rate, sound);
        other.apply(Event::NoteOn {
            part: KEYS,
            note: 64,
            velocity: 0.8,
        });
        let alone = play(rate, sound, 2, || {});
        let together = play(rate, sound, 2, || other.render(&mut [0.0; BLOCK]));
        if alone != together {
            changed.push(about.name);
        }
        for rate in RATES {
            let notes = play(rate, sound, NOTES, || {});
            let top = notes.iter().map(|note| loudest(note)).fold(0.0, f32::max);
            if top >= LOUDEST {
                loud.push(format!("{} at {rate}: {top:.2}", about.name));
            }
        }
    }
    assert!(
        changed.is_empty(),
        "not the same beside another one: {changed:?}"
    );
    assert!(loud.is_empty(), "too loud: {loud:?}");
}

fn number(name: &str) -> u8 {
    SOUNDS.iter().position(|sound| sound.name == name).unwrap() as u8
}

#[test]
fn two_threads_at_the_same_moment_do_not_change_each_others_noise() {
    let [rate, _] = RATES;
    for names in [
        ["Wind", "Rain"],
        ["Swarm", "Plucked string"],
        ["Snare", "Hi-hat"],
    ] {
        let sounds = names.map(number);
        let alone = sounds.map(|sound| play(rate, sound, NOTES, || {}));
        let ready = AtomicUsize::new(0);
        let together = std::thread::scope(|threads| {
            let both = sounds.map(|sound| {
                let ready = &ready;
                threads.spawn(move || {
                    ready.fetch_add(1, Ordering::AcqRel);
                    while ready.load(Ordering::Acquire) < sounds.len() {
                        spin_loop();
                    }
                    play(rate, sound, NOTES, || {})
                })
            });
            both.map(|one| one.join().unwrap())
        });
        for (name, (alone, together)) in names.iter().zip(alone.iter().zip(&together)) {
            assert!(alone == together, "{name} is not the same in {names:?}");
        }
    }
}

/// Few notes, so that every one of them has a voice that was not used before.
fn noisy_song() -> Song {
    let notes = (0..).zip(["Wind", "Rain", "Plucked string"]);
    let note = |(at, name): (i64, &str)| Note {
        at: at * BEAT,
        length: BEAT,
        part: KEYS,
        note: 60,
        velocity: 0.8,
        voice: changed(
            first_parts(),
            Event::Sound {
                part: KEYS,
                sound: number(name),
            },
        )[usize::from(KEYS)],
    };
    let layer = Layer {
        notes: notes.map(note).collect(),
        ..Layer::default()
    };
    Song {
        bars: 1,
        tempo: 120.0,
        layers: vec![layer],
        ..Song::default()
    }
}

#[test]
fn a_sound_file_has_the_noise_of_every_play_from_the_start() {
    let [rate, _] = RATES;
    let second = rate as usize;
    let song = Arc::new(noisy_song());
    let file = render(&song, rate, 1);
    let mut deck = Deck::new(rate, song, Alone::default());
    let mut heard = |orders: Vec<Order>, seconds: usize| {
        let mut orders = orders.into_iter();
        let mut sound = vec![0.0; seconds * second];
        deck.fill(&mut sound, 1, || orders.next(), |_| {});
        sound
    };
    let run = Order::Run {
        count_in: false,
        whole: false,
    };
    heard(vec![Order::Click(false)], 1);
    for turn in 0..2 {
        let played = heard(vec![run.clone()], 1);
        let apart = played.iter().zip(&file).map(|(one, other)| one - other);
        let most = apart.fold(0.0, |top: f32, x| top.max(x.abs()));
        assert!(loudest(&played) > 0.02);
        assert!(most < 1e-4, "{most} apart in turn {turn}");
        heard(vec![Order::Stop], 20);
    }
}
