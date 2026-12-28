mod one_by_one;

use deck_core::{
    Alone, BAR, BLOCK, Change, Deck, EffectDial, Event, GROUPS, Heard, KEYS, KNOBS, Layer,
    MovementDial, Note, Order, PADS, SOUNDS, STEP, Shape, ShapeDial, Song, Synth, Take, changed,
    first_parts, name_of, render,
};
use one_by_one::my_turn;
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

fn listen(deck: &mut Deck<Alone>, orders: Vec<Order>, frames: usize) -> (Vec<f32>, Vec<Heard>) {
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
    let _turn = my_turn();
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
        let ends = (0..40).any(|_| {
            seconds(&mut synth, 0.5);
            synth.is_silent()
        });
        assert!(ends, "{} never ends", sound.name);
    }
}

#[test]
fn every_pad_is_heard() {
    let _turn = my_turn();
    let parts = first_parts();
    for (part, playing) in (0_u8..).zip(&parts).skip(1).take(PADS) {
        let mut synth = Synth::new(RATE, parts);
        synth.apply(on(part, playing.note));
        assert!(loudest(&seconds(&mut synth, 0.5)) > 0.02, "pad {part}");
    }
}

#[test]
fn a_held_note_lasts_until_it_is_let_go() {
    let _turn = my_turn();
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
    let _turn = my_turn();
    let mut synth = Synth::new(RATE, first_parts());
    synth.apply(on(1, 33));
    let sound = seconds(&mut synth, 0.1);
    let start = sound.iter().position(|x| x.abs() > 0.001);
    assert!(start.is_some_and(|start| start < 240), "{start:?}");
}

#[test]
fn many_notes_at_once_stay_in_range() {
    let _turn = my_turn();
    let mut deck = Deck::new(RATE, Arc::default(), Alone::default());
    let chord = (40..80).map(|note| Order::Play(on(KEYS, note))).collect();
    let (sound, _) = listen(&mut deck, chord, 48_000);
    assert!(loudest(&sound) <= 1.0);
    assert!(loudest(&sound) > 0.1);
}

#[test]
fn a_knob_stays_in_range_and_a_sound_brings_its_own() {
    let _turn = my_turn();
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
    let mut deck = Deck::new(RATE, Arc::new(song), Alone::default());
    let run = vec![
        Order::Click(false),
        Order::Run {
            count_in: false,
            whole: false,
        },
    ];
    listen(&mut deck, run, frames)
}

#[test]
fn steps_are_played_in_time_and_go_round() {
    let _turn = my_turn();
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
fn a_recorded_note_lights_its_key_only_while_the_key_has_that_sound() {
    let _turn = my_turn();
    let layer = Layer {
        notes: vec![note(0, 4)],
        ..Layer::default()
    };
    let sound = |sound| Order::Play(Event::Sound { part: KEYS, sound });
    let turned = Order::Play(Event::Knob {
        part: KEYS,
        knob: 1,
        value: 0.123,
    });
    let lights = |orders: Vec<Order>| {
        let song = Arc::new(song(vec![layer.clone()]));
        let mut deck = Deck::new(RATE, song, Alone::default());
        let run = [
            Order::Click(false),
            Order::Run {
                count_in: false,
                whole: false,
            },
        ];
        let (played, heard) = listen(&mut deck, orders.into_iter().chain(run).collect(), 9_600);
        assert!(loudest(&played) > 0.02);
        heard.contains(&Heard::Loop {
            part: KEYS,
            note: 60,
        })
    };
    assert!(lights(vec![sound(4)]));
    assert!(!lights(vec![sound(9)]));
    // Its name is still the same.
    assert!(lights(vec![sound(4), turned]));
    assert!(lights(vec![sound(9), sound(4)]));
}

#[test]
fn a_recorded_note_lights_its_key_again_when_its_sound_is_picked_from_the_list() {
    let _turn = my_turn();
    let first = first_parts()[usize::from(KEYS)];
    let recorded = Note {
        voice: first,
        ..note(0, 4)
    };
    let song = song(vec![Layer {
        notes: vec![recorded],
        ..Layer::default()
    }]);
    let mut presets = GROUPS.iter().flat_map(|group| group.presets);
    let picked = presets.find(|it| it.name == name_of(&first)).unwrap();
    // Its knobs are not in exactly the same places as when the deck is turned on.
    assert_ne!(picked.knobs, first.knobs);
    let orders = vec![
        Order::Click(false),
        Order::Play(Event::Ready {
            part: KEYS,
            sound: picked.sound,
            knobs: picked.knobs,
            shape: picked.shape,
        }),
        Order::Run {
            count_in: false,
            whole: false,
        },
    ];
    let mut deck = Deck::new(RATE, Arc::new(song), Alone::default());
    let (_, heard) = listen(&mut deck, orders, 9_600);
    assert!(heard.contains(&Heard::Loop {
        part: KEYS,
        note: 60
    }));
}

#[test]
fn a_muted_layer_is_silent() {
    let _turn = my_turn();
    let layer = |muted| Layer {
        muted,
        notes: vec![note(0, 4)],
        ..Layer::default()
    };
    assert!(loudest(&play(song(vec![layer(false)]), 24_000).0) > 0.02);
    assert!(loudest(&play(song(vec![layer(true)]), 24_000).0) < 1e-6);
}

/// One bar from the microphone, with a knock halfway.
fn knock(muted: bool) -> Layer {
    let samples = 2 * RATE as usize;
    let take = Take {
        id: 1,
        ticks: BAR,
        sample_rate: RATE,
        sound: (0..samples)
            .map(|at| {
                if at.abs_diff(samples / 2) < 50 {
                    0.5
                } else {
                    0.0
                }
            })
            .collect(),
    };
    Layer {
        muted,
        notes: vec![],
        take: Some(take),
        ..Layer::default()
    }
}

fn quiet_until(sound: &[f32]) -> usize {
    sound.iter().take_while(|x| x.abs() < 0.1).count()
}

#[test]
fn what_the_microphone_heard_goes_round_in_time_at_every_tempo() {
    let _turn = my_turn();
    for (tempo, wanted) in [(120.0, 48_000), (60.0, 96_000)] {
        let song = Song {
            tempo,
            ..song(vec![knock(false)])
        };
        let sound = render(&Arc::new(song), RATE, 2);
        let round = wanted * 2;
        let (one, two) = sound.split_at(round);
        assert!(quiet_until(one).abs_diff(wanted) <= 120);
        assert!(quiet_until(two).abs_diff(wanted) <= 120);
    }
}

#[test]
fn what_the_microphone_heard_can_be_muted_and_is_not_heard_in_the_count_in() {
    let _turn = my_turn();
    assert!(loudest(&render(&Arc::new(song(vec![knock(true)])), RATE, 1)) < 1e-6);
    let mut deck = Deck::new(RATE, Arc::new(song(vec![knock(false)])), Alone::default());
    let orders = vec![
        Order::Click(false),
        Order::Run {
            count_in: true,
            whole: false,
        },
    ];
    let (sound, _) = listen(&mut deck, orders, 3 * RATE as usize + 480);
    // Between two clicks of the count-in.
    let quiet = RATE as usize + 4_800..RATE as usize + 20_000;
    assert!(loudest(&sound[quiet]) < 1e-3);
    assert!(loudest(&sound[3 * RATE as usize - 480..]) > 0.1);
}

/// The biggest step from one sample to the next.
fn roughest(sound: &[f32]) -> f32 {
    sound
        .iter()
        .zip(sound.iter().skip(1))
        .map(|(one, next)| (next - one).abs())
        .fold(0.0, f32::max)
}

#[test]
fn a_recording_stops_and_is_muted_without_a_click() {
    let _turn = my_turn();
    let hum = |muted| {
        let mut layer = knock(muted);
        layer.take = layer.take.map(|take| Take {
            sound: vec![0.5; take.sound.len()].into(),
            ..take
        });
        Arc::new(song(vec![layer]))
    };
    for order in [Order::Stop, Order::Song(hum(true))] {
        let mut deck = Deck::new(RATE, hum(false), Alone::default());
        let orders = vec![
            Order::Click(false),
            Order::Run {
                count_in: false,
                whole: false,
            },
        ];
        let (before, _) = listen(&mut deck, orders, 4_800);
        let (after, _) = listen(&mut deck, vec![order], 4_800);
        let sound = [before, after].concat();
        assert!(loudest(&sound) > 0.2);
        assert!(roughest(&sound) < 0.02, "{}", roughest(&sound));
        assert!(loudest(&sound[8_000..]) < 1e-3);
    }
}

#[test]
fn a_recording_with_impossible_sizes_is_refused() {
    let _turn = my_turn();
    let with = |ticks, sample_rate| {
        let mut layer = knock(false);
        layer.take = layer.take.map(|take| Take {
            ticks,
            sample_rate,
            ..take
        });
        song(vec![layer])
    };
    assert!(with(BAR, RATE).is_sound());
    assert!(!with(0, RATE).is_sound());
    assert!(!with(BAR * 9, RATE).is_sound());
    assert!(!with(BAR, 0).is_sound());
}

#[test]
fn a_layer_keeps_its_sound_when_the_part_gets_another() {
    let _turn = my_turn();
    let layers = vec![Layer {
        muted: false,
        notes: vec![note(0, 4)],
        ..Layer::default()
    }];
    let plain = render(&Arc::new(song(layers.clone())), RATE, 1);
    let mut other = song(layers);
    other.parts[0].sound = 9;
    assert_eq!(render(&Arc::new(other), RATE, 1), plain);
}

#[test]
fn it_counts_in_with_a_click_even_when_the_click_is_off() {
    let _turn = my_turn();
    let mut deck = Deck::new(RATE, Arc::new(song(vec![])), Alone::default());
    let orders = vec![
        Order::Click(false),
        Order::Run {
            count_in: true,
            whole: false,
        },
    ];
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
    let _turn = my_turn();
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
fn turning_the_volume_down_does_not_make_the_sound_jump() {
    let _turn = my_turn();
    let jump = |sound: &[f32]| {
        sound
            .windows(2)
            .fold(0.0_f32, |most, pair| most.max((pair[1] - pair[0]).abs()))
    };
    let mut synth = Synth::new(RATE, first_parts());
    synth.apply(on(KEYS, 48));
    seconds(&mut synth, 0.3);
    let before = seconds(&mut synth, 0.1);
    synth.apply(Event::Volume {
        part: KEYS,
        value: 0.0,
    });
    let after = seconds(&mut synth, 0.2);
    assert!(jump(&after) <= jump(&before) * 1.5);
    assert!(loudest(&after[after.len() / 2..]) < 1e-3);
}

#[test]
fn a_file_lasts_as_long_as_the_loops_in_it() {
    let _turn = my_turn();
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
    let _turn = my_turn();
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
        ..Layer::default()
    }];
    assert!(!song(layers).is_sound());
}

#[test]
fn a_sound_has_no_dial_for_fading_where_that_does_nothing() {
    let _turn = my_turn();
    let played = |sound: u8, value: f32| {
        let part = KEYS;
        let mut synth = Synth::new(RATE, first_parts());
        synth.apply(Event::Sound { part, sound });
        synth.apply(Event::Knob {
            part,
            knob: 3,
            value,
        });
        // The knob can also be for the way from one note to the next.
        synth.apply(on(part, 48));
        (0..2_000)
            .flat_map(|block| {
                if block == 100 {
                    synth.apply(on(part, 60));
                }
                if block == 500 {
                    synth.apply(off(part, 48));
                    synth.apply(off(part, 60));
                }
                let mut sound = [0.0; BLOCK];
                synth.render(&mut sound);
                sound
            })
            .collect::<Vec<_>>()
    };
    // Sounds made of noise are different every time, so they can't be compared.
    let noisy = ["Swarm", "Wind", "Rain", "Plucked string", "Snare", "Hi-hat"];
    for (number, sound) in (0_u8..).zip(&SOUNDS) {
        if noisy.contains(&sound.name) {
            continue;
        }
        let does_something = played(number, 0.1) != played(number, 0.9);
        assert_eq!(sound.dials().count() == 4, does_something, "{}", sound.name);
    }
}

#[test]
fn a_tap_that_is_over_at_once_is_heard() {
    let _turn = my_turn();
    let mut synth = Synth::new(RATE, first_parts());
    synth.apply(on(1, 33));
    synth.apply(off(1, 33));
    assert!(loudest(&seconds(&mut synth, 0.1)) > 0.02);

    let mut full = Synth::new(RATE, first_parts());
    for event in [
        Event::Sound {
            part: KEYS,
            sound: 4,
        },
        Event::Volume {
            part: KEYS,
            value: 0.0,
        },
    ] {
        full.apply(event);
    }
    (40..60).for_each(|note| full.apply(on(KEYS, note)));
    assert!(loudest(&seconds(&mut full, 0.2)) < 1e-6);
    full.apply(on(1, 33));
    full.apply(off(1, 33));
    assert!(loudest(&seconds(&mut full, 0.1)) > 0.02, "taken over");
}

#[test]
fn the_shortest_note_is_heard_at_every_tempo() {
    let _turn = my_turn();
    for tempo in [40.0, 120.0, 240.0] {
        let layer = Layer {
            notes: vec![Note {
                length: 1,
                ..note(0, 21)
            }],
            ..Layer::default()
        };
        let song = Song {
            tempo,
            ..song(vec![layer])
        };
        assert!(loudest(&play(song, 4_800).0) > 0.02, "{tempo}");
    }
}

#[test]
fn a_file_does_not_begin_the_loop_once_more() {
    let _turn = my_turn();
    for rate in [8_000, 11_025, 22_050, 44_100, 48_000] {
        for bars in 1..=8 {
            let fast = Song {
                tempo: 240.0,
                bars,
                ..step(song(vec![]), 1, 0, 33)
            };
            let sound = render(&Arc::new(fast), rate, 1);
            // One bar lasts a second.
            let end = usize::from(bars) * rate as usize;
            let after = sound.get(end - rate as usize / 20..).unwrap_or_default();
            assert!(loudest(after) < 0.02, "{bars} bars at {rate}");
        }
    }
}

/// When every step was heard, in frames.
fn steps(rate: u32, tempo: f32, count_in: bool, frames: usize) -> Vec<(i64, usize)> {
    let song = Song {
        tempo,
        ..song(vec![])
    };
    let mut deck = Deck::new(rate, Arc::new(song), Alone::default());
    let mut orders = vec![Order::Run {
        count_in,
        whole: false,
    }];
    (0..frames / BLOCK)
        .flat_map(|block| {
            let (_, heard) = listen(&mut deck, std::mem::take(&mut orders), BLOCK);
            heard.into_iter().filter_map(move |what| match what {
                Heard::Step { step } => Some((step, block * BLOCK)),
                _ => None,
            })
        })
        .collect()
}

#[test]
fn every_step_comes_in_time_round_after_round() {
    let _turn = my_turn();
    for (rate, tempo) in [(48_000, 120.0), (44_100, 97.0), (44_100, 240.0)] {
        for count_in in [false, true] {
            let step_frames = f64::from(rate) * 60.0 / f64::from(tempo) / 4.0;
            let wanted = 16 * 5 + 3;
            let frames = (step_frames * (f64::from(wanted) - 0.5)) as usize;
            let heard = steps(rate, tempo, count_in, frames);
            assert_eq!(heard.len(), wanted as usize);
            let first = if count_in { -16 } else { 0 };
            for ((step, at), number) in heard.into_iter().zip(0_i64..) {
                let since = number + first;
                assert_eq!(step, if since < 0 { since } else { since % 16 });
                let late = at as f64 - number as f64 * step_frames;
                assert!(late.abs() <= BLOCK as f64 + 1.0, "step {number}: {late}");
            }
        }
    }
}

#[test]
fn nothing_of_the_song_is_played_while_it_counts_in() {
    let _turn = my_turn();
    let layer = Layer {
        notes: vec![note(BAR - STEP, 4)],
        ..Layer::default()
    };
    let song = Arc::new(step(song(vec![layer]), 1, 0, 33));
    let mut deck = Deck::new(RATE, song, Alone::default());
    let (_, heard) = listen(
        &mut deck,
        vec![
            Order::Play(Event::Sound {
                part: KEYS,
                sound: 4,
            }),
            Order::Run {
                count_in: true,
                whole: false,
            },
        ],
        4 * 48_000 - 480,
    );
    let begins = heard
        .iter()
        .position(|what| *what == Heard::Step { step: 0 });
    let notes: Vec<_> = heard
        .iter()
        .enumerate()
        .filter(|(_, what)| matches!(what, Heard::Loop { .. }))
        .collect();
    assert_eq!(notes.len(), 2);
    assert!(notes.iter().all(|(at, _)| Some(*at) > begins));
}

#[test]
fn a_drum_is_heard_every_time_however_long_its_key_is_held_on() {
    let _turn = my_turn();
    // Kick, snare and hi-hat, more often than there are voices.
    for (pad, note) in [(1, 33), (3, 48), (5, 72)] {
        for (release, held) in [(1.0, 0.05), (0.5, 0.05), (0.5, 3.0)] {
            let mut synth = Synth::new(RATE, first_parts());
            synth.apply(Event::Shape {
                part: pad,
                dial: ShapeDial::Release,
                value: release,
            });
            for time in 0..30 {
                synth.apply(on(pad, note));
                let heard = loudest(&seconds(&mut synth, held));
                assert!(heard > 0.02, "pad {pad}, {release}, {held}: hit {time}");
                synth.apply(off(pad, note));
                seconds(&mut synth, 1.0);
            }
        }
    }
}

#[test]
fn a_file_with_effects_is_never_shorter_than_its_loops() {
    let _turn = my_turn();
    let echo = |value| Change::Effect {
        dial: EffectDial::Echo,
        value,
    };
    for times in [1, 2] {
        for value in [0.0, 0.05, 0.3] {
            let song = step(song(vec![]), 1, 0, 33).changed(echo(value));
            let file = render(&Arc::new(song), RATE, times);
            let loops = usize::from(times) * 2 * RATE as usize;
            assert!(
                file.len() + BLOCK >= loops,
                "{times} times, {value}: {}",
                file.len()
            );
        }
    }
}

#[test]
fn a_held_note_that_moves_comes_back_after_it_was_quiet() {
    let _turn = my_turn();
    for name in ["Wind", "Swarm"] {
        let number = SOUNDS.iter().position(|sound| sound.name == name);
        for what in (0_u8..10).map(|at| f32::from(at) / 9.0) {
            let mut synth = Synth::new(RATE, first_parts());
            synth.apply(Event::Sound {
                part: KEYS,
                sound: number.expect("there is one") as u8,
            });
            for (dial, value) in [(MovementDial::What, what), (MovementDial::Amount, 1.0)] {
                synth.apply(Event::Movement {
                    part: KEYS,
                    dial,
                    value,
                });
            }
            synth.apply(on(KEYS, 60));
            seconds(&mut synth, 6.0);
            assert!(loudest(&seconds(&mut synth, 6.0)) > 0.02, "{name}, {what}");
            synth.apply(off(KEYS, 60));
            seconds(&mut synth, 10.0);
            assert!(synth.is_silent(), "{name}, {what} never ends");
        }
    }
}

mod anything {
    use super::*;
    use proptest::prelude::*;

    fn dials() -> impl Strategy<Value = ShapeDial> {
        prop_oneof![
            Just(ShapeDial::Attack),
            Just(ShapeDial::Release),
            Just(ShapeDial::Cutoff),
            Just(ShapeDial::Resonance),
        ]
    }

    fn movements() -> impl Strategy<Value = MovementDial> {
        prop_oneof![
            Just(MovementDial::What),
            Just(MovementDial::Amount),
            Just(MovementDial::Speed),
            Just(MovementDial::Kind),
        ]
    }

    fn effects() -> impl Strategy<Value = EffectDial> {
        prop_oneof![
            Just(EffectDial::Echo),
            Just(EffectDial::EchoTime),
            Just(EffectDial::Reverb),
            Just(EffectDial::Room),
        ]
    }

    fn events() -> impl Strategy<Value = Event> {
        let part = 0_u8..20;
        prop_oneof![
            (part.clone(), any::<u8>()).prop_map(|(part, sound)| Event::Sound { part, sound }),
            (part.clone(), 0_u8..6, any::<f32>()).prop_map(|(part, knob, value)| Event::Knob {
                part,
                knob,
                value
            }),
            (part.clone(), any::<f32>()).prop_map(|(part, value)| Event::Volume { part, value }),
            (part.clone(), dials(), any::<f32>()).prop_map(|(part, dial, value)| Event::Shape {
                part,
                dial,
                value
            }),
            (part.clone(), dials(), 0.0..=1.0_f32).prop_map(|(part, dial, value)| Event::Shape {
                part,
                dial,
                value
            }),
            (part.clone(), movements(), any::<f32>())
                .prop_map(|(part, dial, value)| Event::Movement { part, dial, value }),
            (part.clone(), movements(), 0.0..=1.0_f32)
                .prop_map(|(part, dial, value)| Event::Movement { part, dial, value }),
            (part.clone(), 0_u8..40, any::<[f32; KNOBS]>(), any::<f32>()).prop_map(
                |(part, sound, knobs, cutoff)| Event::Ready {
                    part,
                    sound,
                    knobs,
                    shape: Shape {
                        cutoff,
                        ..Shape::default()
                    },
                }
            ),
            (part.clone(), any::<u8>()).prop_map(|(part, note)| on(part, note)),
            (part, any::<u8>()).prop_map(|(part, note)| off(part, note)),
            Just(Event::AllOff),
            (any::<f32>(), any::<f32>())
                .prop_map(|(pitch, volume)| Event::Theremin { pitch, volume }),
            (any::<f32>(), any::<f32>())
                .prop_map(|(pitch, volume)| Event::Drawing { pitch, volume }),
        ]
    }

    fn changes() -> impl Strategy<Value = Change> {
        prop_oneof![
            any::<f32>().prop_map(|tempo| Change::Tempo { tempo }),
            any::<u8>().prop_map(|bars| Change::Bars { bars }),
            (any::<u8>(), any::<u8>(), any::<Option<u8>>())
                .prop_map(|(part, step, note)| Change::Step { part, step, note }),
            (proptest::option::of(0_usize..5), any::<bool>())
                .prop_map(|(layer, muted)| Change::Mute { layer, muted }),
            (proptest::option::of(0_usize..5), any::<f32>())
                .prop_map(|(layer, volume)| Change::Loudness { layer, volume }),
            (proptest::option::of(0_usize..5), 0.0..=2.0_f32)
                .prop_map(|(layer, volume)| Change::Loudness { layer, volume }),
            proptest::option::of(0_usize..5).prop_map(|layer| Change::LevelEverywhere { layer }),
            (effects(), any::<f32>()).prop_map(|(dial, value)| Change::Effect { dial, value }),
            (effects(), 0.0..=1.0_f32).prop_map(|(dial, value)| Change::Effect { dial, value }),
            Just(Change::Clear),
            (any::<i64>(), any::<i64>()).prop_map(|(from, to)| Change::Erase { from, to }),
            Just(Change::ClearLines),
        ]
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(24))]

        #[test]
        fn changes_and_events_leave_a_song_that_can_be_played(
            events in proptest::collection::vec(events(), 0..40),
            changes in proptest::collection::vec(changes(), 0..40),
        ) {
            let _turn = my_turn();
            let parts = events.into_iter().fold(first_parts(), changed).to_vec();
            let song = Song { parts, ..Song::default() };
            prop_assert!(changes.into_iter().fold(song, Song::changed).is_sound());
        }

        #[test]
        fn whatever_is_played_never_goes_out_of_range(
            events in proptest::collection::vec(events(), 0..40),
            changes in proptest::collection::vec(changes(), 0..10),
        ) {
            let _turn = my_turn();
            let song = changes.into_iter().fold(Song::default(), Song::changed);
            let mut deck = Deck::new(RATE, Arc::new(song), Alone::default());
            let (sound, _) = listen(&mut deck, events.into_iter().map(Order::Play).collect(), 9_600);
            prop_assert!(sound.iter().all(|x| x.abs() <= 1.0));
        }
    }
}
