//! Groups of sounds: their volumes, the fade between them and the speaker they come from.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use deck_core::{
    Alone, BAR, BLOCK, Change, Deck, Event, Extra, KEYS, Layer, MixDial, Note, NoteChange, Order,
    Output, Point, STEP, Song, SoundGroup, Source, Speakers, Synth, Take, first_parts, render,
    render_sides,
};
use std::collections::VecDeque;
use std::sync::Arc;

const RATE: u32 = 48_000;
const ORGAN: u8 = 9;
const KICK: u8 = 1;
const ONE: Output = Output {
    group: SoundGroup::One,
    speakers: Speakers::Both,
};
const TWO: Output = Output {
    group: SoundGroup::Two,
    speakers: Speakers::Both,
};

/// What the left and the right speaker play.
type Sides = [Vec<f32>; 2];

struct Played(Deck<Alone>);

impl Played {
    fn new(song: &Song) -> Self {
        let mut played = Self(Deck::new(RATE, Arc::new(song.clone()), Alone::default()));
        played.next(0.01, [Order::Click(false)]);
        played
    }

    /// The next seconds, after these orders.
    fn next<const N: usize>(&mut self, seconds: f32, orders: [Order; N]) -> Sides {
        let mut orders = VecDeque::from(orders);
        let mut sound = vec![0.0; (seconds * RATE as f32) as usize * 2];
        self.0.fill(&mut sound, 2, || orders.pop_front(), |_| {});
        sides(&sound)
    }
}

fn sides(sound: &[f32]) -> Sides {
    [0, 1].map(|side| sound.iter().skip(side).step_by(2).copied().collect())
}

/// Without all the numbers when it is not.
fn is_same(one: &[f32], other: &[f32]) -> bool {
    one == other
}

fn loudest(sound: &[f32]) -> f32 {
    sound.iter().fold(0.0, |top, x| top.max(x.abs()))
}

/// How far the sound jumps at most from one sample to the next.
fn steepest(sound: &[f32]) -> f32 {
    let jumps = sound.windows(2).map(|two| (two[1] - two[0]).abs());
    jumps.fold(0.0, f32::max)
}

fn press(part: u8, note: u8) -> Order {
    Order::Play(Event::NoteOn {
        part,
        note,
        velocity: 0.8,
    })
}

fn hand(pitch: f32) -> Order {
    Order::Play(Event::Theremin { pitch, volume: 1.0 })
}

const RUN: Order = Order::Run {
    count_in: false,
    whole: false,
};

fn turned(song: &Song, dial: MixDial, value: f32) -> Song {
    song.clone().changed(Change::Mix { dial, value })
}

fn sent(song: &Song, source: Source, output: Output) -> Song {
    song.clone().changed(Change::Output { source, output })
}

fn set(song: &Song) -> Order {
    Order::Song(Arc::new(song.clone()))
}

/// One bar in two seconds.
fn with(layer: Layer) -> Song {
    Song {
        tempo: 120.0,
        bars: 1,
        layers: vec![layer],
        ..Song::default()
    }
}

fn long_note() -> Layer {
    let voice = deck_core::Part {
        sound: ORGAN,
        ..first_parts()[0]
    };
    Layer {
        notes: vec![Note {
            at: 0,
            length: BAR,
            part: KEYS,
            note: 48,
            velocity: 0.8,
            voice,
            extra: Extra::default(),
        }],
        ..Layer::default()
    }
}

fn hummed() -> Layer {
    let sound: Vec<f32> = (0..RATE * 2)
        .map(|n| (n as f32 * 0.02).sin() * 0.5)
        .collect();
    Layer {
        take: Some(Take {
            id: 1,
            ticks: BAR,
            sample_rate: RATE,
            sound: sound.into(),
        }),
        ..Layer::default()
    }
}

fn line() -> Layer {
    let point = |at| Point {
        at,
        pitch: 60.0,
        volume: 0.8,
    };
    let song = Song {
        bars: 1,
        ..Song::default()
    };
    let drawn = song.drawn(&[point(0), point(BAR)]).unwrap();
    drawn.layers[0].clone()
}

fn beat(song: &Song) -> Song {
    (0..16).step_by(4).fold(song.clone(), |song, step| {
        song.changed(Change::Step {
            part: KICK,
            step,
            note: Some(33),
        })
    })
}

#[test]
fn at_the_start_every_speaker_gets_exactly_what_the_voices_make() {
    let mut deck = Played::new(&Song::default());
    let [left, right] = deck.next(1.0, [press(KEYS, 60), press(KICK, 33)]);
    let mut synth = Synth::new(RATE, first_parts());
    for (part, note) in [(KEYS, 60), (KICK, 33)] {
        synth.apply(Event::NoteOn {
            part,
            note,
            velocity: 0.8,
        });
    }
    let alone = (0..RATE as usize / BLOCK).flat_map(|_| {
        let mut mix = [0.0; BLOCK];
        synth.render(&mut mix);
        mix
    });
    let alone: Vec<f32> = alone.map(|x| (x * 0.5).tanh()).collect();
    assert!(loudest(&alone) > 0.1);
    assert!(left == alone && right == alone);
}

#[test]
fn which_group_a_sound_is_in_changes_nothing_while_the_sliders_are_where_they_begin() {
    let song = beat(&with(hummed()));
    let other = sent(&song, Source::Beat, TWO);
    let other = sent(&other, Source::Layer { layer: 0 }, ONE);
    assert!(other != song && !other.has_first_mix() && song.has_first_mix());
    let file = |song: Song| render(&Arc::new(song), RATE, 1);
    assert!(is_same(&file(song), &file(other)));
}

#[test]
fn a_slider_moves_its_own_group_only_and_the_fade_goes_between_them() {
    use MixDial::{Fade, One, Two};
    let first = Song::default();
    // How loud group 1 and group 2 are, next to how they begin.
    for (dial, value, wanted) in [
        (One, 0.0, [0.0, 1.0]),
        (Two, 0.0, [1.0, 0.0]),
        (Two, 0.5, [1.0, 0.5]),
        (Fade, 0.0, [1.0, 0.0]),
        (Fade, 0.25, [1.0, 0.5]),
        (Fade, 1.0, [0.0, 1.0]),
    ] {
        for (group, wanted) in [ONE, TWO].into_iter().zip(wanted) {
            let song = sent(&first, Source::Theremin, group);
            let heard = |song: &Song| {
                let mut deck = Played::new(song);
                deck.next(0.2, [hand(60.0)]);
                // Before the bend that keeps loud chords from crackling.
                loudest(&deck.next(0.2, [])[0]).atanh()
            };
            let share = heard(&turned(&song, dial, value)) / heard(&song);
            assert!(
                (share - wanted).abs() < 1e-3,
                "{dial:?} {value} {group:?} {share}"
            );
        }
    }
}

#[test]
fn the_beat_the_keys_and_the_layers_each_follow_their_own_group() {
    let heard = |song: &Song, orders: [Order; 1]| {
        let song = turned(song, MixDial::Two, 0.0);
        loudest(&Played::new(&song).next(1.0, orders)[0])
    };
    // The beat and the pads begin in group 1, and all the others in group 2.
    assert!(heard(&beat(&Song::default()), [RUN]) > 0.1);
    assert!(heard(&Song::default(), [press(KICK, 33)]) > 0.1);
    assert_eq!(heard(&Song::default(), [press(KEYS, 60)]), 0.0);
    for layer in [long_note(), hummed(), line()] {
        let song = with(layer);
        assert_eq!(heard(&song, [RUN]), 0.0);
        let moved = sent(&song, Source::Layer { layer: 0 }, ONE);
        assert!(heard(&moved, [RUN]) > 0.05);
    }
}

#[test]
fn a_sound_comes_from_the_speaker_it_was_given() {
    let place = |speakers| Output { speakers, ..TWO };
    let layers = [long_note(), hummed(), line()].map(|layer| (with(layer), RUN));
    let sources = [Source::Layer { layer: 0 }; 3].into_iter().zip(layers);
    let live = [
        (Source::Keys, (Song::default(), press(KEYS, 60))),
        (Source::Beat, (Song::default(), press(KICK, 33))),
        (Source::Theremin, (Song::default(), hand(60.0))),
        (Source::Beat, (beat(&Song::default()), RUN)),
    ];
    for (source, (song, order)) in sources.chain(live) {
        let heard = |speakers| {
            let song = sent(&song, source, place(speakers));
            Played::new(&song).next(0.5, [order.clone()])
        };
        let [both, same] = heard(Speakers::Both);
        assert!(loudest(&both) > 0.05 && both == same, "{source:?}");
        let [left, right] = heard(Speakers::Left);
        assert!(left == both && loudest(&right) == 0.0, "{source:?}");
        let [left, right] = heard(Speakers::Right);
        assert!(right == both && loudest(&left) == 0.0, "{source:?}");
    }
}

#[test]
fn one_speaker_alone_still_plays_every_sound() {
    let left = Output {
        speakers: Speakers::Left,
        ..TWO
    };
    let song = sent(&Song::default(), Source::Theremin, left);
    let heard = |channels: usize| {
        let mut deck = Deck::new(RATE, Arc::new(song.clone()), Alone::default());
        let mut sound = vec![0.0; 9_600 * channels];
        let mut orders = VecDeque::from([hand(60.0)]);
        deck.fill(&mut sound, channels, || orders.pop_front(), |_| {});
        sound
    };
    let two = heard(2);
    let middle: Vec<f32> = two.chunks(2).map(|x| f32::midpoint(x[0], x[1])).collect();
    assert!(loudest(&middle) > 0.05);
    assert!(is_same(&heard(1), &middle));
    let four = heard(4);
    for (at, frame) in four.chunks(4).enumerate() {
        assert_eq!(frame, [two[at * 2], 0.0, middle[at], middle[at]]);
    }
}

/// Everything that lasts, each by itself, with the order that begins it.
fn lasting() -> [(Source, Song, Order); 5] {
    let organ = Song {
        parts: vec![
            deck_core::Part {
                sound: ORGAN,
                ..first_parts()[0]
            };
            first_parts().len()
        ],
        ..Song::default()
    };
    let layer = Source::Layer { layer: 0 };
    [
        (Source::Theremin, Song::default(), hand(60.0)),
        (Source::Keys, organ, press(KEYS, 48)),
        (layer, with(long_note()), RUN),
        (layer, with(hummed()), RUN),
        (layer, with(line()), RUN),
    ]
}

#[test]
fn moving_a_slider_never_clicks_and_is_done_soon() {
    use MixDial::{Fade, One, Two};
    for (source, song, begin) in lasting() {
        for (group, dial, silent) in [(TWO, Two, 0.0), (ONE, One, 0.0), (ONE, Fade, 1.0)] {
            let song = sent(&song, source, group);
            let mut deck = Played::new(&song);
            deck.next(0.3, [begin.clone()]);
            let [before, _] = deck.next(0.2, []);
            let [down, _] = deck.next(0.1, [set(&turned(&song, dial, silent))]);
            let [off, _] = deck.next(0.1, []);
            let [up, _] = deck.next(0.2, [set(&song)]);
            let whole = [&before[..], &down, &off, &up].concat();
            assert!(loudest(&before) > 0.05, "{source:?}");
            assert_eq!(loudest(&off), 0.0, "{source:?} {dial:?}");
            assert!(
                steepest(&whole) <= steepest(&before) * 1.2 + 1e-3,
                "{source:?} {dial:?}: {} after {}",
                steepest(&whole),
                steepest(&before)
            );
        }
    }
}

#[test]
fn another_group_or_speaker_is_heard_at_once_and_without_a_click() {
    let right = Output {
        speakers: Speakers::Right,
        ..TWO
    };
    for (source, song, begin) in lasting() {
        // Group 1 is silent here.
        let song = turned(&song, MixDial::One, 0.0);
        let mut deck = Played::new(&song);
        deck.next(0.3, [begin]);
        let before = deck.next(0.2, []);
        let gone = deck.next(0.2, [set(&sent(&song, source, ONE))]);
        let back = deck.next(0.2, [set(&sent(&song, source, right))]);
        assert_eq!(loudest(&gone[0][RATE as usize / 10..]), 0.0, "{source:?}");
        assert_eq!(loudest(&back[0]), 0.0, "{source:?}");
        assert!(loudest(&back[1]) > 0.05, "{source:?}");
        for side in [0, 1] {
            let whole = [&before[side][..], &gone[side], &back[side]].concat();
            assert!(
                steepest(&whole) <= steepest(&before[side]) * 1.2 + 2e-3,
                "{source:?}: {} after {}",
                steepest(&whole),
                steepest(&before[side])
            );
        }
    }
}

#[test]
fn the_sound_file_has_the_same_mix_and_two_sides_when_they_differ() {
    let song = beat(&with(hummed()));
    assert!(!song.has_sides());
    let left = Output {
        speakers: Speakers::Left,
        ..TWO
    };
    let wide = sent(&song, Source::Layer { layer: 0 }, left);
    assert!(wide.has_sides());
    let one = render(&Arc::new(song.clone()), RATE, 1);
    let [both, same] = sides(&render_sides(&Arc::new(song.clone()), RATE, 1));
    assert!(both == one && same == one);
    let [left, right] = sides(&render_sides(&Arc::new(wide), RATE, 1));
    assert_eq!(left.len(), one.len());
    assert!(is_same(&left, &one));
    let kicks = beat(&Song {
        layers: vec![],
        ..song.clone()
    });
    let kicks = render(&Arc::new(kicks), RATE, 1);
    assert!(is_same(&right[..kicks.len()], &kicks));
    let silent = turned(&turned(&song, MixDial::One, 0.0), MixDial::Two, 0.0);
    assert_eq!(loudest(&render(&Arc::new(silent), RATE, 1)), 0.0);
}

#[test]
fn a_new_song_keeps_the_mix_and_a_drawn_line_goes_where_the_theremin_goes() {
    let song = turned(&Song::default(), MixDial::Fade, 0.3);
    let song = sent(&song, Source::Theremin, ONE);
    assert_eq!(song.clone().changed(Change::Clear).mix, song.mix);
    let point = |at| Point {
        at,
        pitch: 60.0,
        volume: 0.8,
    };
    let drawn = song.drawn(&[point(0), point(BAR)]).unwrap();
    assert_eq!(drawn.layers[0].output, ONE);
    let nowhere = Source::Layer { layer: 7 };
    assert_eq!(sent(&drawn, nowhere, ONE), drawn);
}

const LEFT: Output = Output {
    speakers: Speakers::Left,
    ..ONE
};

fn changed(song: &Song, how: NoteChange) -> Song {
    song.clone().changed(Change::Note { how })
}

fn add(layer: usize, part: u8) -> NoteChange {
    NoteChange::Add {
        layer,
        at: 0,
        length: STEP,
        part,
        note: 60,
    }
}

#[test]
fn a_new_layer_goes_where_the_piano_keys_go() {
    let first = Song::default().changed(Change::NewLayer);
    assert_eq!(first.layers[0].output, TWO);
    assert!(first.has_first_mix());
    let moved = sent(&Song::default(), Source::Keys, LEFT).changed(Change::NewLayer);
    assert_eq!(moved.layers[0].output, LEFT);
    let again = sent(&moved, Source::Keys, TWO);
    assert_eq!(again.layers[0].output, LEFT);
}

#[test]
fn a_layer_stays_in_its_group_and_place_while_its_notes_change() {
    let layer = Source::Layer { layer: 0 };
    let song = sent(&with(long_note()), layer, LEFT);
    let (layer, index) = (0, 0);
    let song = [
        NoteChange::Pitch {
            layer,
            index,
            note: 50,
        },
        NoteChange::Move {
            layer,
            index,
            at: BAR / 2,
        },
        add(layer, KEYS),
        NoteChange::Remove { layer, index },
    ]
    .into_iter()
    .fold(song, |song, how| {
        let next = changed(&song, how);
        assert_ne!(next.layers[0].notes, song.layers[0].notes, "{how:?}");
        assert_eq!(next.layers[0].output, LEFT, "{how:?}");
        next
    });
    let [left, right] = sides(&render_sides(&Arc::new(song.clone()), RATE, 1));
    assert!(loudest(&left) > 0.02);
    assert_eq!(loudest(&right), 0.0);
    let faded = turned(&song, MixDial::Fade, 1.0);
    assert_eq!(loudest(&render(&Arc::new(faded), RATE, 1)), 0.0);
}

#[test]
fn a_note_that_is_tried_comes_from_where_it_is_in_the_song() {
    let layer = Source::Layer { layer: 0 };
    let song = sent(&with(long_note()), layer, LEFT);
    let pitch = NoteChange::Pitch {
        layer: 0,
        index: 0,
        note: 52,
    };
    let song = changed(&song, pitch);
    let hear =
        |song: &Song, how| Order::Hear(song.changed_note(how).unwrap(), song.route_of_note(how));
    let mut deck = Played::new(&song);
    let [left, right] = deck.next(0.3, [hear(&song, pitch)]);
    assert!(loudest(&left) > 0.02);
    assert_eq!(loudest(&right), 0.0);
    // The keys go somewhere else than this layer, and another change of the song leaves that so.
    let [left, right] = deck.next(0.3, [set(&turned(&song, MixDial::Two, 0.5))]);
    assert!(loudest(&left) > 0.02);
    assert_eq!(loudest(&right), 0.0);

    let step = NoteChange::Step {
        part: KICK,
        step: 0,
        note: 36,
    };
    let right_beat = Output {
        speakers: Speakers::Right,
        ..ONE
    };
    let song = changed(&sent(&Song::default(), Source::Beat, right_beat), step);
    let [left, right] = Played::new(&song).next(0.3, [hear(&song, step)]);
    assert_eq!(loudest(&left), 0.0);
    assert!(loudest(&right) > 0.02);
}
