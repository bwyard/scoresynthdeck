//! Measures what the effects do to the whole song.
#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::cast_precision_loss,
    clippy::float_cmp
)]

use deck_core::{
    Alone, Change, Deck, EffectDial, Effects, Event, GROUPS, KEYS, Order, Song, render,
};
use std::collections::VecDeque;
use std::sync::Arc;

const RATE: u32 = 48_000;
const ECHO: Effects = Effects {
    echo: 0.6,
    echo_time: 0.75,
    reverb: 0.0,
    room: 0.5,
};
const REVERB: Effects = Effects {
    echo: 0.0,
    echo_time: 0.75,
    reverb: 0.6,
    room: 0.5,
};
const MOST: Effects = Effects {
    echo: 1.0,
    echo_time: 0.0,
    reverb: 1.0,
    room: 1.0,
};
const OFF: Effects = Effects {
    echo: 0.0,
    reverb: 0.0,
    ..MOST
};

fn with(effects: Effects) -> Song {
    Song {
        effects,
        ..Song::default()
    }
}

/// One kick on the first step. The noise in other drums is different every time.
fn hit(effects: Effects) -> Song {
    with(effects).changed(Change::Step {
        part: 1,
        step: 0,
        note: Some(33),
    })
}

fn loudest(sound: &[f32]) -> f32 {
    sound.iter().fold(0.0, |top, x| top.max(x.abs()))
}

struct Played(Deck<Alone>, u32);

impl Played {
    fn new(rate: u32, effects: Effects) -> Self {
        let mut played = Self(
            Deck::new(rate, Arc::new(with(effects)), Alone::default()),
            rate,
        );
        played.next(0.1, [Order::Click(false)]);
        played
    }

    /// The next seconds, after these orders.
    fn next<const N: usize>(&mut self, seconds: f32, orders: [Order; N]) -> Vec<f32> {
        let mut orders = VecDeque::from(orders);
        let mut sound = vec![0.0; (seconds * self.1 as f32) as usize];
        self.0.fill(&mut sound, 1, || orders.pop_front(), |_| {});
        sound
    }
}

fn press(note: u8) -> Order {
    Order::Play(Event::NoteOn {
        part: KEYS,
        note,
        velocity: 0.8,
    })
}

fn pick(name: &str) -> Order {
    let presets = GROUPS.iter().flat_map(|group| group.presets.iter());
    let preset = presets
        .into_iter()
        .find(|preset| preset.name == name)
        .unwrap();
    Order::Play(Event::Ready {
        part: KEYS,
        sound: preset.sound,
        knobs: preset.knobs,
        shape: preset.shape,
    })
}

fn set(effects: Effects) -> Order {
    Order::Song(Arc::new(with(effects)))
}

const LET_GO: Order = Order::Play(Event::AllOff);

/// A short bell, and then five seconds of what it leaves behind.
fn left_behind(rate: u32, effects: Effects) -> Vec<f32> {
    let mut played = Played::new(rate, effects);
    played.next(
        0.1,
        [Order::Play(Event::Theremin {
            pitch: 72.0,
            volume: 1.0,
        })],
    );
    played.next(0.3, [LET_GO]);
    played.next(5.0, [])
}

#[test]
fn a_short_sound_is_over_without_effects_and_lasts_with_them() {
    for rate in [44_100, RATE, 96_000] {
        assert_eq!(loudest(&left_behind(rate, OFF)), 0.0);
        for effects in [ECHO, REVERB] {
            assert!(
                loudest(&left_behind(rate, effects)) > 0.01,
                "{effects:?} at {rate}"
            );
        }
    }
}

#[test]
fn echoes_come_in_time_with_the_song() {
    for rate in [44_100, RATE] {
        for (tempo, echo_time, seconds) in
            [(100.0, 0.75, 0.6), (120.0, 0.75, 0.5), (120.0, 0.4, 0.25)]
        {
            let song = Song {
                tempo,
                ..hit(Effects { echo_time, ..ECHO })
            };
            let plain = Song {
                effects: OFF,
                ..song.clone()
            };
            let [wet, dry] = [song, plain].map(|song| render(&Arc::new(song), rate, 1));
            let added = wet.iter().zip(&dry).map(|(wet, dry)| wet - dry);
            let first = added.into_iter().position(|x| x.abs() > 1e-3).unwrap();
            let expected = seconds * rate as f32;
            assert!(
                (first as f32 - expected).abs() < 0.01 * rate as f32,
                "{first} is not {expected}"
            );
        }
    }
}

#[test]
fn the_tail_dies_away_to_nothing() {
    for effects in [ECHO, REVERB] {
        let mut played = Played::new(RATE, effects);
        played.next(
            0.1,
            [Order::Play(Event::Theremin {
                pitch: 60.0,
                volume: 1.0,
            })],
        );
        played.next(12.0, [LET_GO]);
        assert!(loudest(&played.next(1.0, [])) < 1e-4, "{effects:?}");
    }
}

#[test]
fn switching_off_empties_the_effects() {
    let mut played = Played::new(RATE, MOST);
    played.next(1.0, [press(60)]);
    played.next(2.0, [LET_GO, set(OFF)]);
    assert_eq!(loudest(&played.next(6.0, [])), 0.0);
    assert!(
        loudest(&played.next(4.0, [set(MOST)])) < 1e-4,
        "something old is heard"
    );
}

#[test]
fn the_sound_itself_stays_as_loud() {
    let first = |effects| {
        let sound = render(&Arc::new(hit(effects)), RATE, 1);
        sound[..RATE as usize / 10].to_vec()
    };
    let late = Effects { echo: 1.0, ..ECHO };
    let is_same = first(late) == first(OFF);
    assert!(is_same);
}

#[test]
fn nothing_is_louder_than_full_however_much_piles_up() {
    let mut played = Played::new(RATE, MOST);
    let loud = Order::Play(Event::Volume {
        part: KEYS,
        value: 1.0,
    });
    let sound = played.next(
        20.0,
        [
            pick("Buzzy bass"),
            loud,
            press(48),
            press(52),
            press(55),
            press(60),
        ],
    );
    assert!(loudest(&sound) <= 1.0);
    assert!(loudest(&sound) > 0.5);
    let after = played.next(1.0, [LET_GO]);
    assert!(loudest(&after) <= 1.0);
}

/// The sharpest corner in a sound.
fn sharpest(sound: &[f32]) -> f32 {
    sound
        .windows(3)
        .map(|three| (three[2] - 2.0 * three[1] + three[0]).abs())
        .fold(0.0, f32::max)
}

#[test]
fn a_dial_that_jumps_does_not_click() {
    for rate in [44_100, RATE] {
        let mut played = Played::new(rate, ECHO);
        let hand = Order::Play(Event::Theremin {
            pitch: 60.0,
            volume: 0.7,
        });
        played.next(1.0, [hand]);
        let plain = sharpest(&played.next(3.0, []));
        let jumps = [
            OFF,
            MOST,
            ECHO,
            REVERB,
            OFF,
            Effects {
                echo_time: 0.0,
                ..ECHO
            },
            MOST,
            OFF,
        ];
        for to in jumps {
            let sound = played.next(0.4, [set(to)]);
            // Many voices of a room together bend more than one, but a click bends far more.
            assert!(
                sharpest(&sound) < plain * 4.0,
                "{to:?} at {rate}: {} after {plain}",
                sharpest(&sound)
            );
        }
    }
}

#[test]
fn the_click_has_no_echo() {
    let mut played = Played::new(RATE, ECHO);
    let mut plain = Played::new(RATE, OFF);
    let [heard, dry] = [&mut played, &mut plain].map(|deck| {
        deck.next(
            3.0,
            [
                Order::Click(true),
                Order::Run {
                    count_in: false,
                    whole: false,
                },
            ],
        )
    });
    let off = heard
        .iter()
        .zip(&dry)
        .fold(0.0_f32, |most, (a, b)| most.max((a - b).abs()));
    assert!(loudest(&dry) > 0.1 && off < 1e-6, "{off}");
}

#[test]
fn a_file_has_the_effects_and_ends_when_they_do() {
    let seconds = |effects| render(&Arc::new(hit(effects)), RATE, 1).len() as f32 / RATE as f32;
    let plain = seconds(OFF);
    // Half of the pattern is there again a bar later, so the last echo comes after the end.
    for effects in [ECHO, REVERB, MOST] {
        let file = render(&Arc::new(hit(effects)), RATE, 1);
        assert!(
            loudest(&file[file.len() - 100..]) < 2e-3,
            "{effects:?} is cut off"
        );
    }
    assert!(
        seconds(MOST) > plain + 1.0,
        "{} after {plain}",
        seconds(MOST)
    );
}

#[test]
fn a_tail_that_takes_too_long_is_faded_out() {
    let slow = Song {
        tempo: 40.0,
        ..hit(Effects {
            echo: 1.0,
            echo_time: 1.0,
            ..OFF
        })
    };
    let file = render(&Arc::new(slow), RATE, 1);
    assert!(loudest(&file[file.len() - 100..]) < 1e-3);
}

#[test]
fn a_dial_stays_in_range_and_nonsense_changes_nothing() {
    let turned = |dial, value| {
        Song::default()
            .changed(Change::Effect { dial, value })
            .effects
    };
    assert_eq!(turned(EffectDial::Echo, 7.0).echo, 1.0);
    assert_eq!(turned(EffectDial::EchoTime, 0.2).echo_time, 0.2);
    assert_eq!(turned(EffectDial::Reverb, -1.0).reverb, 0.0);
    assert_eq!(turned(EffectDial::Room, f32::NAN), Effects::default());
    assert!(!with(Effects { reverb: 2.0, ..OFF }).is_sound());
}
