//! Measures what the movement of a part does to its sound.
#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::cast_precision_loss,
    clippy::float_cmp
)]

use deck_core::{
    Alone, BLOCK, Deck, Event, Extra, KEYS, Layer, Movement, MovementDial, Note, Order, Part,
    SOUNDS, STEP, Shape, Song, Synth, changed, first_parts, render,
};
use std::collections::VecDeque;
use std::sync::Arc;

const RATE: u32 = 48_000;
const DIALS: [MovementDial; 4] = [
    MovementDial::What,
    MovementDial::Amount,
    MovementDial::Speed,
    MovementDial::Kind,
];
const CLASSIC: u8 = 4;
/// Where the dials are in the middle of a choice. The classic synth has three knobs to move.
const PITCH: f32 = 0.5 / 6.0;
const FILTER: f32 = 1.5 / 6.0;
const LOUDNESS: f32 = 2.5 / 6.0;
const FAST: f32 = 3.5 / 11.0;
const ONE_BEAT: f32 = 8.5 / 11.0;
const SMOOTH: f32 = 0.125;
const ZIGZAG: f32 = 0.375;
const JUMP: f32 = 0.625;
const DRIFT: f32 = 0.875;

fn moving(what: f32, amount: f32, speed: f32, kind: f32) -> Movement {
    Movement {
        what,
        amount,
        speed,
        kind,
    }
}

fn turn(dial: MovementDial, value: f32) -> Event {
    Event::Movement {
        part: KEYS,
        dial,
        value,
    }
}

fn press(note: u8) -> Event {
    Event::NoteOn {
        part: KEYS,
        note,
        velocity: 0.8,
    }
}

fn synth(rate: u32, sound: u8, movement: Movement) -> Synth {
    let mut parts = first_parts();
    parts[0] = Part {
        sound,
        knobs: SOUNDS[usize::from(sound)].knobs,
        movement,
        ..parts[0]
    };
    Synth::new(rate, parts)
}

fn listen(synth: &mut Synth, seconds: f32) -> Vec<f32> {
    (0..(seconds * RATE as f32) as usize / BLOCK)
        .flat_map(|_| {
            let mut mix = [0.0; BLOCK];
            synth.render(&mut mix);
            mix
        })
        .collect()
}

fn held(sound: u8, movement: Movement, note: u8, seconds: f32) -> Vec<f32> {
    let mut synth = synth(RATE, sound, movement);
    synth.apply(press(note));
    listen(&mut synth, seconds)
}

fn loudest(sound: &[f32]) -> f32 {
    sound.iter().fold(0.0, |top, x| top.max(x.abs()))
}

fn roughest(sound: &[f32]) -> f32 {
    sound
        .windows(2)
        .fold(0.0, |most, two| most.max((two[1] - two[0]).powi(2)))
}

fn loudness(sound: &[f32]) -> f32 {
    (sound.iter().map(|x| x * x).sum::<f32>() / sound.len() as f32).sqrt()
}

/// How many notes a short piece is above C5, from how well it fits on itself a little later.
fn notes_above(piece: &[f32]) -> f32 {
    let fit = |lag: usize| -> f32 {
        let pairs = piece.iter().zip(&piece[lag..]).take(piece.len() - 140);
        pairs.map(|(a, b)| -(a - b).powi(2)).sum()
    };
    let best = (60..135)
        .max_by(|a, b| fit(*a).total_cmp(&fit(*b)))
        .unwrap();
    let [before, at, after] = [best - 1, best, best + 1].map(fit);
    let lag = best as f32 + (before - after) / (2.0 * (before - 2.0 * at + after));
    12.0 * (RATE as f32 / lag / 523.251).log2()
}

/// The pitch, a hundred times a second.
fn pitches(sound: &[f32]) -> Vec<f32> {
    let starts = (4_800..sound.len() - 480).step_by(480);
    starts.map(|at| notes_above(&sound[at..at + 480])).collect()
}

#[test]
fn without_an_amount_nothing_moves() {
    let plain = held(CLASSIC, Movement::default(), 60, 0.5);
    for what in [PITCH, FILTER, LOUDNESS, 1.0] {
        assert_eq!(plain, held(CLASSIC, moving(what, 0.0, 1.0, JUMP), 60, 0.5));
    }
}

#[test]
fn the_pitch_wobbles_as_far_and_as_fast_as_it_should() {
    for (amount, notes) in [(0.2, 0.2), (0.6, 1.8), (1.0, 5.0)] {
        let sound = held(CLASSIC, moving(PITCH, amount, FAST, SMOOTH), 72, 1.2);
        let track = pitches(&sound);
        let high = track.iter().copied().fold(f32::MIN, f32::max);
        let low = track.iter().copied().fold(f32::MAX, f32::min);
        assert!((high - notes).abs() < notes * 0.12 + 0.03, "{high} {notes}");
        assert!((low + notes).abs() < notes * 0.12 + 0.03, "{low} {notes}");
        let ups = track
            .windows(2)
            .filter(|two| two[0] < 0.0 && two[1] >= 0.0)
            .count();
        assert!((5..=6).contains(&ups), "{ups} rounds");
    }
}

/// The loudness of every eighth of a beat at 120 beats a minute, for a key that is pressed later.
fn eighths(run: bool, pressed_after: usize) -> Vec<f32> {
    let mut parts = first_parts();
    parts[0] = Part {
        sound: CLASSIC,
        knobs: SOUNDS[usize::from(CLASSIC)].knobs,
        movement: moving(LOUDNESS, 0.9, ONE_BEAT, JUMP),
        ..parts[0]
    };
    let song = Song {
        tempo: 120.0,
        parts: parts.to_vec(),
        ..Song::default()
    };
    let mut deck = Deck::new(RATE, Arc::new(song), Alone::default());
    let mut orders = VecDeque::from([Order::Click(false)]);
    if run {
        orders.push_back(Order::Run {
            count_in: false,
            whole: false,
        });
    }
    let mut sound = vec![0.0; 3_000 * 24];
    for (at, eighth) in sound.chunks_mut(3_000).enumerate() {
        if at == pressed_after {
            orders.push_back(Order::Play(press(48)));
        }
        deck.fill(eighth, 1, || orders.pop_front(), |_| {});
    }
    sound.chunks(3_000).map(loudness).collect()
}

#[test]
fn it_keeps_time_with_the_song_whenever_the_key_is_pressed() {
    for pressed in [1, 3, 6] {
        for (at, now) in eighths(true, pressed).iter().enumerate().skip(9) {
            let is_loud = at % 8 < 4;
            assert_eq!(*now > 0.05, is_loud, "{pressed} {at} {now}");
        }
    }
}

#[test]
fn without_a_song_the_beat_begins_with_the_note() {
    for (at, now) in eighths(false, 3).iter().enumerate().skip(4) {
        let is_loud = (at - 3) % 8 < 4;
        assert_eq!(*now > 0.05, is_loud, "{at} {now}");
    }
}

#[test]
fn a_filter_that_moves_makes_it_darker_and_open_again() {
    let bright = |piece: &[f32]| {
        let steps = piece.windows(2).map(|two| (two[1] - two[0]).powi(2));
        steps.sum::<f32>() / piece.iter().map(|x| x * x).sum::<f32>()
    };
    let mut synth = synth(RATE, CLASSIC, moving(FILTER, 1.0, FAST, SMOOTH));
    synth.apply(Event::Knob {
        part: KEYS,
        knob: 1,
        value: 1.0,
    });
    synth.apply(press(48));
    let sound = listen(&mut synth, 1.0);
    let all: Vec<f32> = sound[4_800..].chunks(960).map(bright).collect();
    let most = all.iter().copied().fold(0.0, f32::max);
    let least = all.iter().copied().fold(f32::MAX, f32::min);
    assert!(most > least * 2.5, "{most} {least}");
}

/// A low, round tone, so that a click stands out.
fn hum(movement: Movement) -> Synth {
    let mut synth = synth(RATE, CLASSIC, movement);
    synth.apply(Event::Knob {
        part: KEYS,
        knob: 1,
        value: 0.3,
    });
    synth
}

#[test]
fn neither_a_jump_nor_a_dial_that_is_turned_clicks() {
    let mut plain = hum(Movement::default());
    // As high as the most the pitch is moved.
    plain.apply(press(41));
    let usual = roughest(&listen(&mut plain, 1.0)[4_800..]);
    for what in [PITCH, FILTER, LOUDNESS] {
        for dial in DIALS {
            for (from, to) in [(0.0, 1.0), (1.0, 0.0)] {
                let mut synth = hum(moving(what, 1.0, FAST, JUMP));
                if dial != MovementDial::What {
                    synth.apply(turn(dial, from));
                }
                synth.apply(press(36));
                listen(&mut synth, 0.27);
                if dial != MovementDial::What {
                    synth.apply(turn(dial, to));
                } else if to > from {
                    synth.apply(turn(dial, LOUDNESS));
                }
                let rough = roughest(&listen(&mut synth, 0.5));
                assert!(rough < usual * 1.6, "{what} {dial:?} {to}: {rough} {usual}");
            }
        }
    }
}

#[test]
fn a_moving_voice_that_is_taken_over_does_not_click() {
    let rough = |movement| {
        let mut synth = hum(movement);
        let sound: Vec<f32> = (0..40_u8)
            .flat_map(|at| {
                synth.apply(press(30 + at % 14));
                listen(&mut synth, 0.05)
            })
            .collect();
        roughest(&sound[RATE as usize..])
    };
    let plain = rough(Movement::default());
    let moved = rough(moving(LOUDNESS, 1.0, FAST, JUMP));
    assert!(moved < plain * 1.2, "{plain} {moved}");
}

#[test]
fn drifting_is_the_same_in_every_file_but_not_for_every_note() {
    let song = |notes: &[i64]| {
        let mut parts = first_parts();
        parts[0].sound = CLASSIC;
        parts[0].movement = moving(PITCH, 0.8, FAST, DRIFT);
        let note = |at: &i64| Note {
            at: *at,
            length: STEP * 4,
            part: KEYS,
            note: 60,
            velocity: 0.8,
            voice: parts[0],
            extra: Extra::default(),
        };
        let layer = Layer {
            notes: notes.iter().map(note).collect(),
            ..Layer::default()
        };
        Arc::new(Song {
            bars: 1,
            parts: parts.to_vec(),
            layers: vec![layer],
            ..Song::default()
        })
    };
    let two = song(&[0, STEP * 8]);
    let sound = render(&two, RATE, 1);
    assert_eq!(sound, render(&two, RATE, 1));
    let bar = RATE as usize * 60 * 4 / 100;
    let [first, second] = [0, bar / 2].map(|at| pitches_of_c4(&sound[at..at + 24_000]));
    let apart = first.iter().zip(&second).map(|(a, b)| (a - b).abs());
    assert!(apart.fold(0.0, f32::max) > 0.3);
}

/// An octave lower, by reading every second sample.
fn pitches_of_c4(sound: &[f32]) -> Vec<f32> {
    pitches(&sound.iter().copied().step_by(2).collect::<Vec<_>>())
}

#[test]
fn every_sound_is_safe_at_every_corner_and_rate() {
    for rate in [44_100, 48_000, 96_000] {
        for sound in 0..SOUNDS.len() as u8 {
            for corner in 0..16_u8 {
                let at = |bit: u8, low: f32| if corner & bit == 0 { low } else { 1.0 };
                let movement = moving(at(1, 0.0), at(2, 0.4), at(4, 0.4), at(8, JUMP));
                for note in [0, 127] {
                    let mut synth = synth(rate, sound, movement);
                    synth.apply(press(note));
                    let heard = listen(&mut synth, 0.05);
                    let name = SOUNDS[usize::from(sound)].name;
                    assert!(heard.iter().all(|x| x.is_finite()), "{name} {movement:?}");
                }
            }
        }
    }
}

/// Chords thump when they go from one kind of tone to another, which their last dial does in its middle.
#[test]
fn moving_chords_do_not_thump() {
    let chords = SOUNDS.iter().position(|sound| sound.name == "Chords");
    let chords = chords.unwrap() as u8;
    for wave in [0.0, 0.4, 0.5, 0.6, 1.0] {
        let loud = |movement| {
            let mut synth = synth(RATE, chords, movement);
            synth.apply(Event::Knob {
                part: KEYS,
                knob: 2,
                value: wave,
            });
            synth.apply(press(60));
            loudest(&listen(&mut synth, 1.0)[4_800..])
        };
        let still = loud(Movement::default());
        let moved = loud(moving(1.0, 1.0, FAST, JUMP));
        assert!(moved < still.max(0.7) * 1.5, "{wave}: {still} {moved}");
    }
}

#[test]
fn a_moving_sound_still_ends() {
    for what in [PITCH, FILTER, LOUDNESS, 1.0] {
        let mut synth = synth(RATE, CLASSIC, moving(what, 1.0, FAST, SMOOTH));
        synth.apply(press(60));
        listen(&mut synth, 0.3);
        synth.apply(Event::AllOff);
        listen(&mut synth, 3.0);
        assert!(synth.is_silent());
    }
}

#[test]
fn a_picked_sound_loses_the_movement_of_the_one_before() {
    let moved = DIALS
        .into_iter()
        .fold(first_parts(), |parts, dial| changed(parts, turn(dial, 0.3)));
    assert_eq!(moved[0].movement, moving(0.3, 0.3, 0.3, 0.3));
    let ready = Event::Ready {
        part: KEYS,
        sound: 1,
        knobs: [0.5; 4],
        shape: Shape::default(),
    };
    let sound = Event::Sound {
        part: KEYS,
        sound: 1,
    };
    for event in [ready, sound] {
        assert_eq!(changed(moved, event)[0].movement, Movement::default());
    }
}

#[test]
fn a_movement_stays_in_range() {
    let parts = first_parts();
    for dial in DIALS {
        assert_eq!(changed(parts, turn(dial, f32::NAN)), parts);
    }
    let high = changed(parts, turn(MovementDial::Amount, 7.0));
    assert_eq!(high[0].movement.amount, 1.0);
    let mut song = Song::default();
    song.parts[3].movement.speed = 1.5;
    assert!(!song.is_sound());
}

#[test]
fn a_layer_keeps_the_movement_it_was_recorded_with() {
    let song = |recorded: Movement, now: Movement| {
        let mut parts = first_parts();
        parts[0].sound = CLASSIC;
        let voice = Part {
            movement: recorded,
            ..parts[0]
        };
        parts[0].movement = now;
        let note = Note {
            at: 0,
            length: STEP * 4,
            part: KEYS,
            note: 60,
            velocity: 0.8,
            voice,
            extra: Extra::default(),
        };
        let song = Song {
            bars: 1,
            parts: parts.to_vec(),
            layers: vec![Layer {
                notes: vec![note],
                ..Layer::default()
            }],
            ..Song::default()
        };
        render(&Arc::new(song), RATE, 1)
    };
    let still = Movement::default();
    let wobbly = moving(PITCH, 0.8, FAST, SMOOTH);
    assert_eq!(song(wobbly, still), song(wobbly, wobbly));
    assert_ne!(song(wobbly, still), song(still, still));
}

/// Where the pitch should be, a hundred times a second, for a round of a fifth of a second.
fn follows(kind: f32, way: impl Fn(f32) -> f32) -> f32 {
    let sound = held(CLASSIC, moving(PITCH, 0.6, FAST, kind), 72, 1.2);
    let track = pitches(&sound);
    let near = track.iter().enumerate().filter(|(at, note)| {
        // A piece is a hundredth of a second long, and heard in its middle.
        let seconds = 0.1 + (*at as f32 + 0.4) / 100.0;
        (*note - 1.8 * way((seconds * 5.0).fract())).abs() < 0.25
    });
    near.count() as f32 / track.len() as f32
}

#[test]
fn a_zigzag_goes_in_straight_lines_and_a_jump_stays_at_the_ends() {
    let zigzag = |phase: f32| match phase {
        up if up < 0.25 => 4.0 * up,
        down if down < 0.75 => 2.0 - 4.0 * down,
        up => 4.0 * up - 4.0,
    };
    let jump = |phase: f32| if phase < 0.5 { 1.0 } else { -1.0 };
    assert!(follows(ZIGZAG, zigzag) > 0.95);
    // It takes a moment to arrive.
    assert!(follows(JUMP, jump) > 0.75);
    assert!(follows(SMOOTH, zigzag) < 0.9);
    assert!(follows(ZIGZAG, jump) < 0.4);
}

#[test]
fn a_drift_is_slow_and_stays_near_its_note() {
    let track = pitches(&held(CLASSIC, moving(PITCH, 0.6, FAST, DRIFT), 72, 3.0));
    assert!(track.iter().all(|note| note.abs() < 1.9));
    let high = track.iter().copied().fold(f32::MIN, f32::max);
    let low = track.iter().copied().fold(f32::MAX, f32::min);
    assert!(high - low > 1.2, "{low} {high}");
    let step = track
        .windows(2)
        .fold(0.0_f32, |most, two| most.max((two[1] - two[0]).abs()));
    assert!(step < 0.45, "{step}");
}

/// The top of a slow jump, against the same dial turned there by hand.
#[test]
fn a_moved_dial_sounds_as_if_it_was_turned_there_by_hand() {
    let play = |part: Part| {
        let mut parts = first_parts();
        parts[0] = part;
        let mut synth = Synth::new(RATE, parts);
        synth.apply(press(48));
        listen(&mut synth, 0.5)
    };
    let slow_jump = |what| moving(what, 0.4, 1.5 / 11.0, JUMP);
    let still = |sound: u8| Part {
        sound,
        knobs: SOUNDS[usize::from(sound)].knobs.map(|_| 0.5),
        ..first_parts()[0]
    };
    let same = |a: &[f32], b: &[f32]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-3);

    let mut dark = still(CLASSIC);
    dark.shape.cutoff = 0.5;
    let mut open = dark;
    open.shape.cutoff = 0.66;
    let moved = Part {
        movement: slow_jump(FILTER),
        ..dark
    };
    assert!(same(&play(moved), &play(open)));
    assert!(!same(&play(moved), &play(dark)));

    for (name, knob) in [
        ("Classic synth", 0),
        ("Classic synth", 1),
        ("Classic synth", 2),
        ("Kick", 1),
        ("Strings", 1),
    ] {
        let sound = SOUNDS.iter().position(|sound| sound.name == name).unwrap() as u8;
        let dials = SOUNDS[usize::from(sound)].dials().take(3);
        let lists = dials
            .take(knob + 1)
            .filter(|dial| !dial.choices().is_empty())
            .count();
        let movable = SOUNDS[usize::from(sound)].dials().take(3);
        let count = 3 + movable.filter(|dial| dial.choices().is_empty()).count();
        let what = (3 + knob - lists) as f32 + 0.5;
        let before = still(sound);
        let mut after = before;
        after.knobs[knob] = 0.7;
        let moved = Part {
            movement: slow_jump(what / count as f32),
            ..before
        };
        assert!(same(&play(moved), &play(after)), "{name} {knob}");
        assert!(!same(&play(moved), &play(before)), "{name} {knob}");
    }
}

/// The ones with noise in them are left out, because they are louder or softer every time.
const NOISY: [&str; 6] = ["Swarm", "Wind", "Rain", "Plucked string", "Snare", "Hi-hat"];

#[test]
fn a_moving_dial_is_no_louder_than_the_same_dial_turned_by_hand() {
    for (at, sound) in SOUNDS.iter().enumerate() {
        if NOISY.contains(&sound.name) {
            continue;
        }
        let peak = |knobs, movement| {
            let mut parts = first_parts();
            parts[0] = Part {
                sound: at as u8,
                knobs,
                movement,
                ..parts[0]
            };
            let mut synth = Synth::new(RATE, parts);
            synth.apply(press(60));
            loudest(&listen(&mut synth, 0.3))
        };
        let knobs: Vec<usize> = (0..)
            .zip(sound.dials().take(3))
            .filter(|(_, dial)| dial.choices().is_empty())
            .map(|(knob, _)| knob)
            .collect();
        for (place, knob) in knobs.iter().enumerate() {
            let by_hand = (0..=10_u8).map(|step| {
                let mut turned = sound.knobs;
                turned[*knob] = f32::from(step) / 10.0;
                peak(turned, Movement::default())
            });
            let most = by_hand.fold(0.0, f32::max);
            let what = (3 + place) as f32 + 0.5;
            for kind in [SMOOTH, JUMP] {
                let movement = moving(what / (3 + knobs.len()) as f32, 1.0, 4.5 / 11.0, kind);
                let moved = peak(sound.knobs, movement);
                let name = sound.name;
                assert!(moved < most * 1.15, "{name} {knob}: {moved} {most}");
            }
        }
    }
}
