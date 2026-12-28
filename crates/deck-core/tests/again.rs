//! A song that is played from its start sounds as its sound file, to the sample, whatever was played before.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use deck_core::{
    Alone, BEAT, BLOCK, Change, Cut, Deck, Effects, Event, KEYS, Layer, Movement, Note, Order,
    Part, Play, Point, SAMPLE, SOUNDS, Sample, Shape, Song, StripDial, Wave, first_parts,
    render_sides,
};
use std::sync::Arc;

const RATE: u32 = 48_000;
const SIDES: usize = 2;
const TEMPO: f32 = 240.0;
/// The song has one bar, and goes round after it. A file does not.
const BAR_FRAMES: usize = RATE as usize;
/// What is still heard of before when the song begins is gone after this.
const FADED: usize = RATE as usize / 10;
const WET: Effects = Effects {
    echo: 0.6,
    echo_time: 0.3,
    reverb: 0.7,
    room: 0.8,
};
const RUN: Order = Order::Run {
    count_in: false,
    whole: false,
};
const FROM_ZERO: Order = Order::RunFrom {
    from: 0,
    place: None,
};

fn sample() -> Sample {
    let sound = (0..RATE as u16 / 2)
        .map(|at| (f32::from(at) * 0.05).sin() * 0.5)
        .collect();
    Sample {
        id: 1,
        name: "Tone".to_owned(),
        wave: Arc::new(Wave::new(RATE, sound)),
        is_changed: false,
    }
}

/// With a filter that rings and a sound that moves, so that these are used too.
fn voice(sound: usize) -> Part {
    let part = first_parts()[usize::from(KEYS)];
    let cut = Cut {
        id: 1,
        root: 60,
        fine: 0.0,
        play: Play::Round,
        backwards: false,
        piece: 0,
    };
    let sound = sound as u8;
    Part {
        sound,
        knobs: SOUNDS[usize::from(sound)].knobs,
        volume: 0.6,
        shape: Shape {
            release: 0.7,
            cutoff: 0.6,
            resonance: 0.9,
            ..part.shape
        },
        movement: Movement {
            what: 0.0,
            amount: 0.5,
            speed: 0.4,
            kind: 1.0,
        },
        sample: (sound == SAMPLE).then_some(cut),
        ..part
    }
}

/// Three notes on top of each other for each of these sounds, and a drawn line.
fn song(sounds: impl IntoIterator<Item = usize>, effects: Effects) -> Song {
    let note = |sound: usize, at: i64| Note {
        at: at * BEAT / 2,
        length: BEAT,
        part: KEYS,
        note: 48 + at as u8 * 7,
        velocity: 0.9,
        voice: voice(sound),
    };
    let notes = sounds
        .into_iter()
        .flat_map(|sound| (0..3).map(move |at| note(sound, at)));
    let layer = Layer {
        notes: notes.collect(),
        ..Layer::default()
    };
    let song = Song {
        bars: 1,
        tempo: TEMPO,
        effects,
        layers: vec![layer],
        samples: vec![sample()],
        ..Song::default()
    };
    let points = [0, 1].map(|at| Point {
        at: at * BEAT * 3,
        pitch: 60.0 + at as f32 * 9.0,
        volume: 0.5,
    });
    song.drawn(&points).unwrap()
}

fn all() -> usize {
    SOUNDS.len()
}

struct Stage(Deck<Alone>);

impl Stage {
    fn new(song: Song) -> Self {
        let mut stage = Self(Deck::new(RATE, Arc::new(song), Alone::default()));
        stage.play([Order::Click(false)], 0);
        stage
    }

    fn play(&mut self, orders: impl IntoIterator<Item = Order>, frames: usize) -> Vec<f32> {
        let mut orders = orders.into_iter();
        let mut sound = vec![0.0; frames.max(BLOCK) * SIDES];
        self.0.fill(&mut sound, SIDES, || orders.next(), |_| {});
        sound
    }
}

fn loudest(sound: &[f32]) -> f32 {
    sound.iter().fold(0.0, |top, x| top.max(x.abs()))
}

/// The first frame after `from` that is not the same.
fn differs(played: &[f32], file: &[f32], from: usize) -> Option<usize> {
    let frames = BAR_FRAMES - BLOCK;
    let both = played.chunks(SIDES).zip(file.chunks(SIDES));
    both.take(frames)
        .skip(from)
        .position(|(one, other)| one != other)
        .map(|at| at + from)
}

#[test]
fn every_sound_is_as_in_the_file_whatever_was_played_before() {
    let mut wrong = Vec::new();
    for (sound, about) in SOUNDS.iter().enumerate() {
        // Other sounds and the same one, with more notes than there are voices.
        let before = (0..5).map(|step| (sound + step * 11) % all());
        let mut stage = Stage::new(song(before, WET));
        stage.play([RUN], BAR_FRAMES * 3 / 4);
        let new = Arc::new(song([sound], WET));
        let file = render_sides(&new, RATE, 1);
        assert!(loudest(&file) > 0.01, "{} is silent", about.name);
        stage.play([Order::Stop], RATE as usize / 20);
        let turns = [
            ("after another song", vec![Order::Open(new), RUN]),
            ("again", vec![Order::Stop, RUN]),
            ("without a stop", vec![RUN]),
            ("from its first step", vec![Order::Stop, FROM_ZERO]),
        ];
        for (when, orders) in turns {
            let played = stage.play(orders, BAR_FRAMES);
            if let Some(at) = differs(&played, &file, FADED) {
                wrong.push(format!("{} {when}, at {at}", about.name));
            }
        }
    }
    assert!(wrong.is_empty(), "not as in the file: {wrong:#?}");
}

#[test]
fn once_all_is_quiet_it_is_as_in_the_file_from_the_very_first_sample() {
    let new = Arc::new(song([0, 9, 17, all() - 1], WET));
    let file = render_sides(&new, RATE, 1);
    let mut stage = Stage::new(song([3, 8, 18, 24], WET));
    stage.play([RUN], BAR_FRAMES);
    stage.play([Order::Stop], RATE as usize * 30);
    for orders in [vec![Order::Open(new), RUN], vec![RUN]] {
        let played = stage.play(orders, BAR_FRAMES);
        assert_eq!(differs(&played, &file, 0), None);
        stage.play([Order::Stop], RATE as usize * 30);
    }
}

#[test]
fn the_next_song_of_a_show_is_as_in_its_file_once_the_one_before_is_over() {
    let dry = song([1, 17, 20], Effects::default());
    let new = Arc::new(song([2, 18, all() - 1], WET));
    let file = render_sides(&new, RATE, 1);
    let mut stage = Stage::new(dry);
    stage.play([RUN], BAR_FRAMES / 2);
    stage.play([Order::Stop], RATE as usize * 30);
    let ready = Order::Ready(Some((1, new)));
    let played = stage.play([ready, Order::NextSong(true)], BAR_FRAMES);
    assert_eq!(differs(&played, &file, 0), None);
}

fn key(on: bool) -> Order {
    let (part, note, velocity) = (KEYS, 48, 0.9);
    Order::Play(if on {
        Event::NoteOn {
            part,
            note,
            velocity,
        }
    } else {
        Event::NoteOff { part, note }
    })
}

fn steepest(sound: &[f32]) -> f32 {
    let steps = sound.windows(SIDES + 1).map(|x| (x[SIDES] - x[0]).abs());
    steps.fold(0.0, f32::max)
}

/// A calm sound without a note of its own after it, so that a click would be steeper than all of it.
#[test]
fn what_still_sounds_ends_without_a_click() {
    let empty = |effects| Song {
        tempo: TEMPO,
        effects,
        ..Song::default()
    };
    for effects in [Effects::default(), WET] {
        for wait in [0, 1_212, 3_000, 7_777] {
            let mut calm = empty(effects);
            calm.layers = vec![Layer {
                notes: vec![Note {
                    at: 0,
                    length: BEAT * 2,
                    part: KEYS,
                    note: 48,
                    velocity: 0.9,
                    voice: first_parts()[usize::from(KEYS)],
                }],
                ..Layer::default()
            }];
            let mut stage = Stage::new(calm);
            let before = stage.play([RUN], BAR_FRAMES / 4 + wait);
            let open = [Order::Open(Arc::new(empty(effects))), RUN];
            // The second time it comes while the fade of the first is not over.
            let after = [stage.play(open, 480), stage.play([RUN], BAR_FRAMES / 2)].concat();
            let around = [&before[before.len() - SIDES..], &after].concat();
            assert!(loudest(&before) > 0.02);
            assert!(
                steepest(&around) <= steepest(&before) * 1.1,
                "{effects:?} after {wait}: {} and {}",
                steepest(&around),
                steepest(&before)
            );
            assert!(loudest(&after[FADED * SIDES..]) < 1e-6, "it goes on");
        }
    }
}

#[test]
fn a_key_that_is_held_goes_on_with_its_echoes() {
    let empty = |effects| Song {
        tempo: TEMPO,
        effects,
        ..Song::default()
    };
    for effects in [Effects::default(), WET] {
        let [with, without] = [vec![RUN], vec![]].map(|orders| {
            let mut stage = Stage::new(empty(effects));
            stage.play([key(true)], RATE as usize / 2);
            stage.play(orders, RATE as usize)
        });
        if effects == WET {
            // The echoes come from two places for a while, and are together about as loud as from one.
            let piece = RATE as usize / 10 * SIDES;
            for (with, without) in with.chunks(piece).zip(without.chunks(piece)) {
                assert!(loudest(with) > loudest(without) * 0.7);
            }
        } else {
            assert!(with == without, "a held key changed");
        }
    }
}

/// A hit that is over long before a level could open. It is the only note, so all that comes after it is echo.
fn hit(effects: Effects) -> Song {
    let part = first_parts()[usize::from(KEYS)];
    let voice = Part {
        shape: Shape {
            attack: 0.0,
            release: 0.0,
            cutoff: 1.0,
            ..part.shape
        },
        ..part
    };
    let note = Note {
        at: 0,
        length: BEAT / 24,
        part: KEYS,
        note: 60,
        velocity: 0.9,
        voice,
    };
    let layer = Layer {
        notes: vec![note],
        ..Layer::default()
    };
    Song {
        bars: 1,
        tempo: TEMPO,
        effects,
        layers: vec![layer],
        ..Song::default()
    }
}

#[test]
fn a_hit_on_the_first_beat_has_all_of_its_echo_from_the_start() {
    let echo = Effects {
        echo: 0.6,
        echo_time: 0.5,
        reverb: 0.0,
        room: 0.5,
    };
    let reverb = Effects {
        echo: 0.0,
        reverb: 0.7,
        room: 0.0,
        ..echo
    };
    for effects in [echo, reverb] {
        let new = Arc::new(hit(effects));
        let dry = Song {
            effects: Effects::default(),
            ..hit(effects)
        };
        let played = |mut stage: Stage, orders: Vec<Order>| stage.play(orders, BAR_FRAMES * 2);
        let next = [
            Order::Ready(Some((1, Arc::clone(&new)))),
            Order::NextSong(true),
        ];
        let rounds = [
            ("the file", render_sides(&new, RATE, 2)),
            ("Play", played(Stage::new(hit(effects)), vec![RUN])),
            ("the next song", played(Stage::new(dry), next.to_vec())),
        ];
        for (what, sound) in rounds {
            // From the end of the hit until before the next one.
            let (from, to) = (BAR_FRAMES / 10, BAR_FRAMES * 9 / 10);
            let [first, second] = [0, BAR_FRAMES]
                .map(|round| loudest(&sound[(round + from) * SIDES..(round + to) * SIDES]));
            assert!(second > 0.005, "{what} has no echo at all: {second}");
            assert!(
                (first / second - 1.0).abs() < 0.15,
                "{what}: {first} and then {second} with {effects:?}"
            );
        }
    }
}

#[test]
fn the_song_before_does_not_go_on_while_a_key_is_held() {
    let empty = Arc::new(Song {
        tempo: TEMPO,
        ..Song::default()
    });
    let [with, without] = [song([1, 17, 20], Effects::default()), Song::clone(&empty)].map(|old| {
        let mut stage = Stage::new(old);
        stage.play([RUN, key(true)], BAR_FRAMES / 3);
        stage.play([Order::Open(Arc::clone(&empty)), RUN], BAR_FRAMES)
    });
    assert!(with != without, "nothing was heard of the song");
    assert_eq!(differs(&with, &without, FADED), None);
}

#[test]
fn a_held_key_has_no_click_in_its_echoes_when_the_song_begins() {
    let mut stage = Stage::new(Song {
        tempo: TEMPO,
        effects: WET,
        ..Song::default()
    });
    let before = stage.play([key(true)], RATE as usize);
    let after = stage.play([RUN], RATE as usize);
    let settled = &before[before.len() / 2..];
    assert!(steepest(&after) <= steepest(settled) * 1.1);
}

/// Two sounds in one layer that is then split. The first is on a side with an echo of its own, the second is less
/// loud and has a reverb of its own, and everything makes room for the kick.
fn mixed(effects: Effects) -> Song {
    let strip = |layer, dial, value| Change::Strip { layer, dial, value };
    let kick = Change::Step {
        part: 1,
        step: 0,
        note: Some(36),
    };
    let quieter = Change::Loudness {
        layer: Some(1),
        volume: 0.4,
    };
    let changes = [
        Change::Split { layer: 0 },
        kick,
        Change::Kick { part: 1 },
        Change::MakeRoom { on: true },
        strip(0, StripDial::Place, 0.1),
        strip(0, StripDial::Echo, 0.8),
        strip(1, StripDial::Reverb, 0.7),
        quieter,
    ];
    changes
        .into_iter()
        .fold(song([4, 9], effects), Song::changed)
}

/// Nothing of the mixer or of split layers may stay behind when a song begins.
#[test]
fn a_split_and_mixed_song_is_as_in_its_file_too() {
    for effects in [Effects::default(), WET] {
        let new = Arc::new(mixed(effects));
        assert!(new.has_layers_together(), "it is not split");
        assert!(new.has_sides(), "nothing is on a side");
        let file = render_sides(&new, RATE, 1);
        let mut stage = Stage::new(mixed(WET));
        stage.play([RUN], BAR_FRAMES * 3 / 4);
        let turns = [
            ("after another", vec![Order::Open(Arc::clone(&new)), RUN]),
            ("again", vec![Order::Stop, RUN]),
            ("without a stop", vec![RUN]),
            ("from the start", vec![FROM_ZERO]),
        ];
        for (when, orders) in turns {
            let played = stage.play(orders, BAR_FRAMES);
            assert_eq!(differs(&played, &file, FADED), None, "{when}, {effects:?}");
        }
        stage.play([Order::Stop], RATE as usize * 30);
        let played = stage.play([RUN], BAR_FRAMES);
        assert_eq!(differs(&played, &file, 0), None, "once all is quiet");
    }
}
