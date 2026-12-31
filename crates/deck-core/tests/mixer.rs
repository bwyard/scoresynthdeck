//! The mixer: what it does to each sound and to the whole song, and that it does nothing at rest.
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::float_cmp)]

#[path = "../../deck-synths/tests/ear/mod.rs"]
mod ear;

use deck_core::{
    Alone, Arrange, BAR, Change, Deck, Event, KEYS, Layer, MixerDial, Note, Order, Output, PADS,
    STEP, Solo, Song, SoundGroup, Source, Speakers, Strip, StripDial, Take, loudest, render_sides,
};
use ear::{later, sharpest, steepest};
use proptest::prelude::*;
use std::collections::VecDeque;
use std::f64::consts::TAU;
use std::sync::Arc;

const RATE: u32 = 48_000;
const ORGAN: u8 = 9;
const KICK: u8 = 1;
/// The noise in it is different every time, and in these two there is none.
const HAT: u8 = 6;
const LOW: u8 = 2;
const DIALS: [StripDial; 3] = [StripDial::Place, StripDial::Echo, StripDial::Reverb];
const RUN: Order = Order::Run {
    count_in: false,
    whole: false,
};

type Sides = [Vec<f32>; 2];

struct Played(Deck<Alone>);

impl Played {
    fn new(song: &Song) -> Self {
        let mut played = Self(Deck::new(RATE, Arc::new(song.clone()), Alone::default()));
        played.next(0.01, [Order::Click(false)]);
        played
    }

    fn next(&mut self, seconds: f32, orders: impl IntoIterator<Item = Order>) -> Sides {
        let mut orders: VecDeque<_> = orders.into_iter().collect();
        let mut sound = vec![0.0; (seconds * RATE as f32) as usize * 2];
        self.0.fill(&mut sound, 2, || orders.pop_front(), |_| {});
        sides(&sound)
    }
}

fn sides(sound: &[f32]) -> Sides {
    [0, 1].map(|side| sound.iter().skip(side).step_by(2).copied().collect())
}

fn strength(sound: &[f32]) -> f32 {
    (sound.iter().map(|x| x * x).sum::<f32>() / sound.len() as f32).sqrt()
}

fn decibels(sound: &[f32], than: &[f32]) -> f32 {
    20.0 * (strength(sound) / strength(than)).log10()
}

fn send(song: &Song) -> Order {
    Order::Song(Arc::new(song.clone()))
}

fn hit(part: u8, note: u8) -> Order {
    Order::Play(Event::NoteOn {
        part,
        note,
        velocity: 0.8,
    })
}

fn step(part: u8, step: u8, note: u8) -> Change {
    Change::Step {
        part,
        step,
        note: Some(note),
    }
}

/// The second of three notes in the time of two steps.
fn between(part: u8, note: u8) -> Change {
    Change::Hit {
        part,
        at: STEP * 2 / 3,
        note: Some(note),
    }
}

fn strip(layer: usize, dial: StripDial, value: f32) -> Change {
    Change::Strip { layer, dial, value }
}

fn mixer(dial: MixerDial, value: f32) -> Change {
    Change::Mixer { dial, value }
}

fn changed(song: &Song, changes: &[Change]) -> Song {
    changes.iter().fold(song.clone(), |song, change| {
        song.clone().changed(*change).followed_from(&song)
    })
}

/// A recording of a pure sound, which goes round without a step.
fn hum(id: u64, hertz: f64, loud: f32) -> Layer {
    let frames = 48_000 * 24 / 5;
    let turns = (hertz * 4.8).round();
    let sound = (0..frames).map(|n| {
        let at = f64::from(n) * turns / f64::from(frames);
        (at.fract() * TAU).sin() as f32 * loud
    });
    Layer {
        take: Some(Take {
            id,
            ticks: BAR * 2,
            sample_rate: RATE,
            sound: sound.collect(),
        }),
        ..Layer::default()
    }
}

/// An organ that is held through both bars.
fn organ(note: u8) -> Layer {
    let voice = Song::default().parts[0];
    Layer {
        notes: vec![Note {
            at: 0,
            length: BAR * 2,
            part: KEYS,
            note,
            velocity: 0.8,
            voice: deck_core::Part {
                sound: ORGAN,
                ..voice
            },
            extra: deck_core::Extra::default(),
        }],
        ..Layer::default()
    }
}

fn with(layers: Vec<Layer>) -> Song {
    Song {
        layers,
        ..Song::default()
    }
}

/// A sound file, from this second for so long.
fn heard(song: &Song, from: f32, seconds: f32) -> Sides {
    let sound = render_sides(&Arc::new(song.clone()), RATE, 1);
    let [from, to] = [from, from + seconds].map(|at| (at * RATE as f32) as usize * 2);
    sides(&sound[from..to.min(sound.len())])
}

/// Beat, organ and recordings, to have something of every kind.
fn everything() -> Song {
    let song = with(vec![organ(60), hum(1, 200.0, 0.2), hum(2, 1_000.0, 0.1)]);
    let steps = (0..4).flat_map(|at| [step(KICK, at * 4, 33), step(LOW, at * 4 + 2, 28)]);
    changed(&song, &steps.collect::<Vec<_>>())
}

#[test]
fn what_was_turned_and_turned_back_is_the_same_to_the_last_bit() {
    let song = everything();
    let away = [
        strip(0, StripDial::Place, 0.9),
        strip(1, StripDial::Echo, 0.4),
        mixer(MixerDial::Room, 0.7),
    ];
    let back = [
        strip(0, StripDial::Place, 0.5),
        strip(1, StripDial::Echo, 0.0),
        mixer(MixerDial::Room, 0.5),
    ];
    let turned = changed(&song, &away);
    assert!(!turned.has_first_mixer());
    let again = changed(&turned, &back);
    assert_eq!(again, song);
    assert_eq!(
        render_sides(&Arc::new(again), RATE, 1),
        render_sides(&Arc::new(song), RATE, 1)
    );
}

#[test]
fn the_long_way_through_the_mixer_adds_nothing_of_its_own() {
    let song = everything();
    // The slider for the room is up, but the pad that is the kick is never hit.
    let long = changed(
        &song,
        &[Change::Kick { part: 9 }, Change::MakeRoom { on: true }],
    );
    // An echo that is as good as nothing sends everything the long way.
    let long = changed(&long, &[strip(1, StripDial::Echo, 1e-7)]);
    let [one, _] = heard(&song, 0.0, 4.8);
    let [other, _] = heard(&long, 0.0, 4.8);
    let apart = one.iter().zip(&other).map(|(a, b)| (a - b).abs());
    assert!(apart.fold(0.0, f32::max) < 1e-5);
}

#[test]
fn a_layer_goes_to_a_side_and_is_never_silent() {
    for layer in [hum(1, 300.0, 0.3), organ(60)] {
        let song = with(vec![layer]);
        let [middle, _] = heard(&song, 1.0, 1.0);
        for (place, wanted) in [(0.0, [1.0, 0.0]), (0.25, [1.0, 0.5]), (1.0, [0.0, 1.0])] {
            let song = changed(&song, &[strip(0, StripDial::Place, place)]);
            assert!(song.has_sides());
            let sides = heard(&song, 1.0, 1.0).map(|side| strength(&side) / strength(&middle));
            for (is, wanted) in sides.iter().zip(wanted) {
                assert!((is - wanted).abs() < 0.03, "{place}: {sides:?}");
            }
        }
    }
}

#[test]
fn a_place_and_a_speaker_take_the_place_of_each_other() {
    let left = Change::Output {
        source: Source::Layer { layer: 0 },
        output: Output {
            group: SoundGroup::Two,
            speakers: Speakers::Left,
        },
    };
    let song = changed(
        &with(vec![organ(60)]),
        &[strip(0, StripDial::Place, 0.9), left],
    );
    assert_eq!(song.layers[0].strip, Strip::default());
    let song = changed(&song, &[strip(0, StripDial::Place, 0.9)]);
    assert_eq!(song.layers[0].output, Output::default());
}

#[test]
fn only_the_sound_that_has_an_echo_gets_one() {
    let song = changed(&Song::default(), &[step(KICK, 0, 33), step(HAT, 8, 72)]);
    let sends = |part, dial| {
        let mut song = song.clone();
        song.parts = deck_core::changed(
            song.parts.clone().try_into().unwrap(),
            Event::Strip {
                part,
                dial,
                value: 0.8,
            },
        )
        .to_vec();
        song
    };
    // Half a bar is 1.2 seconds, and an echo comes after half a beat.
    let more = |song: &Song, at| {
        let [with, _] = heard(song, at, 0.4);
        let [without, _] = heard(&with_nothing(song), at, 0.4);
        let added: Vec<_> = with.iter().zip(&without).map(|(a, b)| a - b).collect();
        loudest(&added)
    };
    for dial in [StripDial::Echo, StripDial::Reverb] {
        let kick = sends(KICK, dial);
        let hat = sends(HAT, dial);
        assert!(more(&kick, 0.2) > 0.01, "{dial:?} {}", more(&kick, 0.2));
        assert!(more(&hat, 0.2) == 0.0, "{dial:?}");
        assert!(more(&hat, 1.4) > 0.003, "{dial:?} {}", more(&hat, 1.4));
    }
}

fn with_nothing(song: &Song) -> Song {
    Song {
        parts: Song::default().parts,
        ..song.clone()
    }
}

#[test]
fn an_echo_rings_out_at_the_end_of_a_file() {
    let song = changed(&Song::default(), &[step(HAT, 15, 72)]);
    let plain = render_sides(&Arc::new(song.clone()), RATE, 1).len();
    let mut echoes = song;
    echoes.parts[usize::from(HAT)].strip.echo = 1.0;
    let sound = render_sides(&Arc::new(echoes), RATE, 1);
    assert!(
        sound.len() > plain + RATE as usize,
        "{} {plain}",
        sound.len()
    );
    assert!(loudest(&sound[sound.len() - 20..]) < 1e-3);
}

#[test]
fn everything_makes_room_for_the_kick_and_the_kick_stays_as_it_is() {
    let song = with(vec![hum(1, 1_000.0, 0.2)]);
    let song = changed(&song, &[step(KICK, 4, 33)]);
    let on = changed(
        &song,
        &[mixer(MixerDial::Room, 1.0), Change::MakeRoom { on: true }],
    );
    assert_eq!(on.mixer.kick, Some(KICK));
    // The kick is hit after 0.6 seconds, and has nothing at 1 kHz after a moment.
    let hum = |song: &Song, at| {
        let [sound, _] = heard(song, at, 0.01);
        let last = sound
            .iter()
            .enumerate()
            .fold([0.0_f64; 2], |[a, b], (n, x)| {
                let turn = n as f64 * 1_000.0 / f64::from(RATE) * TAU;
                [
                    a + f64::from(*x) * turn.sin(),
                    b + f64::from(*x) * turn.cos(),
                ]
            });
        last[0].hypot(last[1])
    };
    let share = |at| hum(&on, at) / hum(&song, at);
    assert!((share(0.5) - 1.0).abs() < 0.01);
    assert!(share(0.625) < 0.25, "{}", share(0.625));
    assert!(
        share(0.72) > share(0.65) && share(0.72) < 0.8,
        "{}",
        share(0.72)
    );
    assert!((share(1.7) - 1.0).abs() < 0.02, "{}", share(1.7));
    // Alone it is the same with and without.
    let alone = |song: &Song| {
        heard(
            &Song {
                layers: Vec::new(),
                ..song.clone()
            },
            0.5,
            0.5,
        )
    };
    let [[one, _], [other, _]] = [alone(&song), alone(&on)];
    let apart = one.iter().zip(&other).map(|(a, b)| (a - b).abs());
    assert!(apart.fold(0.0, f32::max) < 1e-6);
}

#[test]
fn a_kick_that_nobody_hears_moves_nothing() {
    let song = with(vec![hum(1, 1_000.0, 0.2)]);
    let song = changed(
        &song,
        &[
            step(KICK, 4, 33),
            mixer(MixerDial::Room, 1.0),
            Change::MakeRoom { on: true },
        ],
    );
    let silent = |song: Song| {
        let [sound, _] = heard(&song, 0.55, 0.3);
        let [before, _] = heard(&song, 0.2, 0.3);
        assert!(decibels(&sound, &before).abs() < 0.05);
    };
    silent(changed(
        &song,
        &[Change::Off {
            part: KICK,
            off: true,
        }],
    ));
    silent(changed(
        &song,
        &[Change::Loudness {
            layer: None,
            volume: 0.0,
        }],
    ));
    let mut soft = song;
    soft.parts[usize::from(KICK)].volume = 0.0;
    silent(soft);
}

#[test]
fn the_first_guess_for_the_kick_is_a_pad_that_is_called_so() {
    let song = Song::default();
    assert_eq!(song.kick(), 1);
    assert_eq!(changed(&song, &[step(2, 0, 28)]).kick(), 2);
    assert_eq!(changed(&song, &[step(HAT, 0, 72)]).kick(), 1);
    assert_eq!(changed(&song, &[between(2, 28)]).kick(), 2);
    let mut swapped = song.clone();
    swapped.parts.swap(1, 7);
    swapped.parts.swap(2, 8);
    assert_eq!(swapped.kick(), 7);
    let chosen = changed(&swapped, &[Change::Kick { part: 3 }]);
    assert_eq!(chosen.kick(), 3);
    assert_eq!(changed(&chosen, &[Change::Kick { part: KEYS }]).kick(), 3);
    let none = PADS as u8 + 1;
    assert_eq!(changed(&chosen, &[Change::Kick { part: none }]).kick(), 3);
}

#[test]
fn a_pad_that_is_off_is_silent_in_the_beat_and_by_hand_but_not_in_a_layer() {
    let off = Change::Off {
        part: KICK,
        off: true,
    };
    let song = changed(&Song::default(), &[step(KICK, 0, 33), off]);
    assert_eq!(loudest(&heard(&song, 0.0, 1.0)[0]), 0.0);
    let mut played = Played::new(&song);
    assert_eq!(loudest(&played.next(0.3, [hit(KICK, 33)])[0]), 0.0);
    let on = Change::Off {
        part: KICK,
        off: false,
    };
    let song = changed(&song, &[on]);
    assert!(loudest(&played.next(0.3, [send(&song), hit(KICK, 33)])[0]) > 0.05);
    let kick = Layer {
        notes: vec![Note {
            at: 0,
            length: STEP,
            part: KICK,
            note: 33,
            velocity: 0.8,
            voice: song.parts[1],
            extra: deck_core::Extra::default(),
        }],
        ..Layer::default()
    };
    let song = changed(&with(vec![kick]), &[off]);
    assert!(loudest(&heard(&song, 0.0, 0.3)[0]) > 0.05);
}

#[test]
fn solo_lets_one_be_heard_with_what_hands_play_and_leaves_the_song_alone() {
    let song = everything();
    let only = |song: &Song, layers: &[usize], parts: &[u8]| {
        let mut only = song.clone();
        only.layers = layers.iter().map(|at| song.layers[*at].clone()).collect();
        for (part, steps) in only.steps.iter_mut().enumerate() {
            if !parts.contains(&(part as u8)) {
                *steps = [None; 16];
            }
        }
        only
    };
    let is_same = |one: &Song, other: &Song| {
        let [one, other] = [one, other].map(|song| heard(song, 0.0, 2.4)[0].clone());
        let apart = one.iter().zip(&other).map(|(a, b)| (a - b).abs());
        apart.fold(0.0, f32::max) < 1e-6
    };
    let solo = |solo| song.clone().soloed(solo);
    let layer = |layer| Solo::Layer { layer };
    assert!(is_same(&solo(layer(1)), &only(&song, &[1], &[])));
    assert!(is_same(
        &solo(Solo::Part { part: KICK }),
        &only(&song, &[], &[KICK])
    ));
    assert!(is_same(&solo(Solo::Part { part: KEYS }), &Song::default()));
    // One that is off can be heard so too.
    let muted = song.clone().changed(Change::Mute {
        layer: Some(2),
        muted: true,
    });
    assert!(is_same(&muted.soloed(layer(2)), &only(&song, &[2], &[])));
    let silent = song.clone().soloed(Solo::Part { part: LOW });
    let mut played = Played::new(&silent);
    assert!(loudest(&played.next(0.3, [hit(KICK, 33)])[0]) > 0.05);
}

#[test]
fn a_long_note_comes_back_in_its_middle_after_solo() {
    let song = with(vec![organ(60), hum(1, 300.0, 0.1)]);
    let solo = song.clone().soloed(Solo::Layer { layer: 1 });
    let mut played = Played::new(&solo);
    let [without, _] = played.next(1.0, [RUN]);
    let [with, _] = played.next(1.0, [send(&song)]);
    assert!(strength(&with) > strength(&without) * 1.2);
}

#[test]
fn solo_finds_the_same_layer_in_the_other_parts() {
    let song = with(vec![organ(60), hum(1, 300.0, 0.1)])
        .changed(Change::Arrange { how: Arrange::Copy })
        .soloed(Solo::Layer { layer: 1 });
    let volumes: Vec<_> = song.all_layers().map(|layer| layer.volume).collect();
    assert_eq!(volumes, [0.0, 1.0, 0.0, 1.0]);
}

#[test]
fn everywhere_moves_the_same_layer_of_every_part() {
    let song =
        with(vec![organ(60), hum(1, 300.0, 0.1)]).changed(Change::Arrange { how: Arrange::Copy });
    let song = changed(
        &song,
        &[
            strip(1, StripDial::Reverb, 0.3),
            Change::Loudness {
                layer: Some(1),
                volume: 0.7,
            },
            Change::StripEverywhere { layer: 1 },
        ],
    );
    let strips: Vec<_> = song
        .all_layers()
        .map(|layer| (layer.strip.reverb, layer.volume))
        .collect();
    assert_eq!(strips, [(0.0, 1.0), (0.3, 0.7), (0.0, 1.0), (0.3, 0.7)]);
}

fn group(source: Source, speakers: Speakers) -> Change {
    let output = Output {
        group: SoundGroup::Two,
        speakers,
    };
    Change::Output { source, output }
}

#[test]
fn everywhere_brings_the_side_along_whether_it_is_from_place_or_from_groups() {
    let two = |song: Song| song.changed(Change::Arrange { how: Arrange::Copy });
    let left = group(Source::Layer { layer: 0 }, Speakers::Left);
    let same = Change::StripEverywhere { layer: 0 };
    let layers = |song: &Song| -> Vec<_> {
        let all = song.all_layers();
        all.map(|layer| (layer.output.speakers, layer.strip.place, layer.output.group))
            .collect()
    };
    let first = Output::default().group;

    // Left in both parts, and then all the way to the right in the open one.
    let song = two(changed(&with(vec![organ(60)]), &[left]));
    let song = changed(&song, &[strip(0, StripDial::Place, 1.0), same]);
    assert_eq!(layers(&song), [(Speakers::Both, 1.0, SoundGroup::Two); 2]);

    // Left in the open one only, and never touched in the mixer. The group is not a place.
    let song = changed(&two(with(vec![organ(60)])), &[left, same]);
    let mut all = layers(&song);
    all.sort_by_key(|(_, _, group)| *group == first);
    assert_eq!(
        all,
        [
            (Speakers::Left, 0.5, SoundGroup::Two),
            (Speakers::Left, 0.5, first)
        ]
    );
}

#[test]
fn a_pad_is_where_its_own_place_says_and_in_the_middle_where_groups_says() {
    let song = changed(
        &Song::default(),
        &[step(KICK, 0, 33), group(Source::Beat, Speakers::Left)],
    );
    let [left, right] = heard(&song, 0.0, 0.3);
    assert!(loudest(&left) > 0.05 && loudest(&right) == 0.0);
    let mut placed = song.clone();
    placed.parts[usize::from(KICK)].strip.place = 1.0;
    let [left, right] = heard(&placed, 0.0, 0.3);
    assert!(loudest(&left) == 0.0 && loudest(&right) > 0.05);
    // By hand too.
    let [left, right] = Played::new(&placed).next(0.3, [hit(KICK, 33)]);
    assert!(loudest(&left) == 0.0 && loudest(&right) > 0.05);
}

#[test]
fn another_side_in_groups_takes_the_place_of_what_the_mixer_said_before() {
    let mut song = Song::default();
    song.parts[usize::from(KICK)].strip.place = 0.9;
    song.parts[usize::from(LOW)].strip.echo = 0.4;
    song.parts[usize::from(KEYS)].strip.place = 0.2;
    let back = |change| {
        let events = song.placed_anew(&song.parts, change);
        let parts = events.iter().map(|event| match *event {
            Event::Strip { part, dial, value } => (part, dial, value),
            _ => unreachable!("{event:?}"),
        });
        parts.collect::<Vec<_>>()
    };
    let middle = |part| vec![(part, StripDial::Place, 0.5)];
    assert_eq!(back(group(Source::Beat, Speakers::Left)), middle(KICK));
    assert_eq!(back(group(Source::Keys, Speakers::Right)), middle(KEYS));
    // Only another group, or something else that goes there.
    let none = Vec::new();
    assert_eq!(back(group(Source::Beat, Speakers::Both)), none);
    assert_eq!(back(group(Source::Theremin, Speakers::Left)), none);
    assert_eq!(back(Change::Clear), none);
}

#[test]
fn panic_ends_every_echo() {
    let mut song = with(vec![organ(60)]);
    song.layers[0].strip = Strip {
        echo: 1.0,
        reverb: 1.0,
        ..Strip::default()
    };
    let mut played = Played::new(&song);
    let [before, _] = played.next(2.0, [RUN]);
    assert!(loudest(&before) > 0.05);
    let [end, _] = played.next(0.05, [Order::Stop, Order::Panic]);
    assert!(steepest(&end, 1) < steepest(&before, 1) * 1.1);
    let [after, _] = played.next(3.0, []);
    assert!(loudest(&after) < 1e-3, "{}", loudest(&after));
}

#[test]
fn an_echo_goes_on_when_its_slider_goes_down_and_between_the_notes() {
    let mut song = changed(&Song::default(), &[step(HAT, 0, 72)]);
    song.parts[usize::from(HAT)].strip.echo = 1.0;
    let mut played = Played::new(&song);
    played.next(0.2, [RUN]);
    song.parts[usize::from(HAT)].strip.echo = 0.0;
    let down = Order::Play(Event::Strip {
        part: HAT,
        dial: StripDial::Echo,
        value: 0.0,
    });
    let [after, _] = played.next(0.8, [down]);
    assert!(loudest(&after[4_800..]) > 0.005);
}

/// Everything that a player can turn while it plays.
fn turns() -> impl Strategy<Value = Vec<Change>> {
    let value = 0.0_f32..=1.0;
    let layer = (
        0_usize..2,
        prop::sample::select(DIALS.to_vec()),
        value.clone(),
    )
        .prop_map(|(layer, dial, value)| strip(layer, dial, value));
    let whole = value.prop_map(|value| mixer(MixerDial::Room, value));
    let room = any::<bool>().prop_map(|on| Change::MakeRoom { on });
    prop::collection::vec(prop_oneof![4 => layer, 3 => whole, 1 => room], 1..12)
}

/// Fails when what a turn adds has a click in it. That is the difference with the same song that gets every turn a
/// moment later. The song by itself is no measure: while its reverb comes and goes, it is not equally steep.
fn turned(turns: &[Change]) -> Result<(), TestCaseError> {
    // At every turn this hum is somewhere else in its wave. One that is always at zero there never clicks.
    let mut song = with(vec![hum(1, 83.125, 0.1), organ(36)]);
    let (mut now, mut behind) = (Played::new(&song), Played::new(&song));
    let [plain, _] = now.next(1.0, [RUN]);
    behind.next(1.0, [RUN]);
    // How sharp the corners of this song are for how loud it is, after the note began.
    let own = sharpest(later(&plain)) / loudest(&plain);
    for turn in turns {
        song = song.changed(*turn);
        let with = now.next(0.05, [send(&song)]);
        let without = behind.next(0.05, []);
        now.next(0.05, []);
        behind.next(0.05, [send(&song)]);
        for (with, without) in with.iter().zip(&without) {
            prop_assert!(with.iter().all(|x| x.is_finite() && x.abs() <= 1.0));
            let added: Vec<_> = with.iter().zip(without).map(|(a, b)| a - b).collect();
            let (corner, most) = (sharpest(&added), own * loudest(&added) * 2.0 + 0.001);
            prop_assert!(corner < most, "{turn:?} {corner} {most}");
        }
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    #[test]
    fn nothing_clicks_while_the_mixer_is_turned(turns in turns()) {
        turned(&turns)?;
    }
}

#[test]
fn a_reverb_that_still_fades_is_no_click() {
    let turns = [
        mixer(MixerDial::Room, 0.0),
        strip(0, StripDial::Place, 0.0),
        strip(1, StripDial::Place, 0.0),
        strip(0, StripDial::Place, 0.0),
        strip(1, StripDial::Reverb, 0.919_957_1),
        mixer(MixerDial::Room, 0.0),
        strip(1, StripDial::Place, 0.826_837_3),
        // It is there already.
        strip(0, StripDial::Place, 0.0),
    ];
    turned(&turns).unwrap();
}

#[test]
fn a_switch_that_is_turned_while_the_kick_sounds_does_not_click() {
    let song = changed(
        &with(vec![hum(1, 100.0, 0.2)]),
        &[mixer(MixerDial::Room, 1.0)],
    );
    let mut played = Played::new(&song);
    played.next(0.5, [RUN]);
    let [plain, _] = played.next(0.3, [hit(KICK, 33)]);
    for on in [true, false, true, false] {
        let turned = changed(&song, &[Change::MakeRoom { on }]);
        let [one, _] = played.next(0.05, [hit(KICK, 33), send(&turned)]);
        let [two, _] = played.next(0.25, [hit(KICK, 33)]);
        let most = steepest(&plain, 1) * 1.3 + 0.01;
        assert!(steepest(&one, 1) < most && steepest(&two, 1) < most, "{on}");
    }
}

#[test]
fn the_layer_files_together_are_the_song_and_say_what_they_leave_out() {
    let quiet = |mut layer: Layer| {
        layer.volume = 0.2;
        layer
    };
    let mut song = with(vec![quiet(organ(60)), quiet(hum(1, 200.0, 0.2))]);
    song = changed(
        &song,
        &[
            strip(0, StripDial::Echo, 0.5),
            strip(1, StripDial::Reverb, 0.5),
            strip(1, StripDial::Place, 0.2),
        ],
    );
    let sum = |song: &Song| {
        let stems = song
            .stems()
            .into_iter()
            .map(|stem| heard(&stem.song, 0.0, 4.8));
        stems.fold([vec![0.0; 230_400], vec![0.0; 230_400]], |sum, stem| {
            let add = |sum: &[f32], one: &[f32]| sum.iter().zip(one).map(|(a, b)| a + b).collect();
            [add(&sum[0], &stem[0]), add(&sum[1], &stem[1])]
        })
    };
    let together = sum(&song);
    let whole = heard(&song, 0.0, 4.8);
    for (together, whole) in together.iter().zip(&whole) {
        let apart: Vec<_> = together.iter().zip(whole).map(|(a, b)| a - b).collect();
        assert!(strength(&apart) < strength(whole) * 0.01);
    }
    let more = changed(
        &song,
        &[mixer(MixerDial::Room, 1.0), Change::MakeRoom { on: true }],
    );
    assert_eq!(sum(&more), together);
}

#[test]
fn a_recording_has_its_echo_and_reverb_however_many_layers_come_before_it() {
    let mut sung = hum(1, 300.0, 0.2);
    let dry = heard(&with(vec![sung.clone()]), 0.0, 2.0);
    sung.strip.reverb = 0.8;
    let alone = heard(&with(vec![sung.clone()]), 0.0, 2.0);
    let is_dry = alone == dry;
    assert!(!is_dry);
    let mut layers = vec![Layer::default(); 40];
    layers.push(sung);
    let is_same = heard(&with(layers), 0.0, 2.0) == alone;
    assert!(is_same);
}

#[test]
fn a_kept_loop_takes_its_strips_along_and_leaves_out_what_is_off() {
    let mut song = changed(
        &with(vec![organ(60)]),
        &[
            strip(0, StripDial::Echo, 0.3),
            step(KICK, 0, 33),
            between(KICK, 33),
            step(HAT, 0, 72),
            between(HAT, 72),
            Change::Off {
                part: HAT,
                off: true,
            },
        ],
    );
    song.parts[usize::from(KICK)].strip.reverb = 0.8;
    let (_, kept) = song.kept(Some(0)).unwrap();
    assert_eq!(kept.layers[0].strip.echo, 0.3);
    let (_, beat) = song.kept(None).unwrap();
    let notes = &beat.layers[0].notes;
    let kicks: Vec<_> = notes.iter().map(|note| (note.at, note.part)).collect();
    assert_eq!(kicks, [(0, KICK), (STEP * 2 / 3, KICK)]);
    assert_eq!(notes[0].voice.strip.reverb, 0.8);
}

#[test]
fn clear_keeps_the_mixer_and_a_part_that_is_different_follows_the_strip() {
    let song = changed(
        &with(vec![organ(60)]),
        &[
            mixer(MixerDial::Room, 0.7),
            Change::Arrange { how: Arrange::Copy },
            Change::Arrange {
                how: Arrange::Again { section: 0 },
            },
            Change::Arrange {
                how: Arrange::Here { place: 0 },
            },
            Change::Arrange {
                how: Arrange::Open { section: 0 },
            },
            strip(0, StripDial::Reverb, 0.9),
        ],
    );
    let same = song.all_layers().filter(|layer| layer.strip.reverb == 0.9);
    assert_eq!(same.count(), 2);
    assert_eq!(song.changed(Change::Clear).mixer.room, 0.7);
}
