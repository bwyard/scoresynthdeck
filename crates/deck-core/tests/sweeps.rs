//! Slow moves: the song turns a knob by itself, and that is measured in the sound.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use deck_core::{
    Alone, Arrange, BAR, BEAT, BLOCK, Change, Deck, EffectDial, Event, Extra, Layer, Note,
    NoteChange, Order, Part, STEP, ShapeDial, Song, SweepDial, SweepPoint, Track, Turn, When,
    Whose, changed, first_parts, render,
};
use std::sync::Arc;

const RATE: u32 = 48_000;
/// The sound that most slow filters are made with. It has as much above as below.
const SUPERSAW: u8 = 24;
const CALM: u8 = 1;
/// At 240 beats in a minute.
const BAR_FRAMES: usize = RATE as usize;
const CUTOFF: SweepDial = SweepDial::Shape {
    dial: ShapeDial::Cutoff,
};
const ECHO: SweepDial = SweepDial::Effect {
    dial: EffectDial::Echo,
};

fn voice(sound: u8) -> Part {
    changed(first_parts(), Event::Sound { part: 0, sound })[0]
}

/// A chord in every bar that is held to its end.
fn chords(bars: u8, sound: u8) -> Layer {
    let note = |bar: u8, note: u8| Note {
        at: i64::from(bar) * BAR,
        length: BAR - 10,
        part: 0,
        note,
        velocity: 0.8,
        voice: voice(sound),
        extra: Extra::default(),
    };
    let notes = (0..bars).flat_map(|bar| [48, 55].map(|key| note(bar, key)));
    Layer {
        notes: notes.collect(),
        ..Layer::default()
    }
}

fn song(bars: u8, sound: u8) -> Song {
    Song {
        tempo: 240.0,
        bars,
        layers: vec![chords(bars, sound)],
        ..Song::default()
    }
}

fn arranged(song: Song, how: Arrange) -> Song {
    song.changed(Change::Arrange { how })
}

fn swept(song: Song, dial: SweepDial, (from, to): (f32, f32), bars: u8) -> Song {
    song.changed(Change::Sweep {
        layer: Some(0),
        dial,
        from,
        to,
        bars,
    })
}

fn sound(song: &Song) -> Vec<f32> {
    render(&Arc::new(song.clone()), RATE, 1)
}

fn power(sound: &[f32]) -> f64 {
    sound.iter().map(|x| f64::from(*x).powi(2)).sum::<f64>() / sound.len().max(1) as f64
}

/// How much of the sound is high. It is about the middle of what is in it, in parts of the sample rate.
fn brightness(sound: &[f32]) -> f64 {
    let steps: Vec<f32> = sound.windows(2).map(|x| x[1] - x[0]).collect();
    (power(&steps) / power(sound).max(1e-12)).sqrt()
}

fn steepest(sound: &[f32]) -> f32 {
    let steps = sound.windows(2).map(|x| (x[1] - x[0]).abs());
    steps.fold(0.0, f32::max)
}

fn bits(sound: &[f32]) -> Vec<u32> {
    sound.iter().map(|x| x.to_bits()).collect()
}

/// How bright each bar is, without its first and last moment, where notes begin and end.
fn bars_of(sound: &[f32], frames: usize) -> Vec<f64> {
    let inner = |bar: &[f32]| brightness(&bar[frames / 4..frames * 7 / 8]);
    sound.chunks_exact(frames).map(inner).collect()
}

/// A part of 8 bars that plays twice, at the speed of most dance music.
fn twice(sound: u8) -> Song {
    let song = Song {
        tempo: 128.0,
        ..song(8, sound)
    };
    arranged(song, Arrange::Times { place: 0, times: 2 })
}

#[test]
fn a_filter_opens_steadily_over_sixteen_bars_of_a_part_that_plays_twice() {
    let song = swept(twice(SUPERSAW), CUTOFF, (0.2, 0.95), 16);
    assert_eq!(song.layers[1].bars, Some(16));
    let sound = sound(&song);
    let frames = RATE as usize * 60 * 4 / 128;
    let bars = &bars_of(&sound, frames)[..16];
    for (at, pair) in bars.windows(2).enumerate() {
        assert!(pair[1] > pair[0] * 1.02, "bar {at} does not rise: {bars:?}");
        assert!(pair[1] < pair[0] * 1.3, "bar {at} jumps: {bars:?}");
    }
    assert!(bars[15] > bars[0] * 4.0, "it hardly opens: {bars:?}");
    // Inside a bar too it never jumps, not where the part goes round and not anywhere else. The voices of that sound
    // beat against each other, which alone is more than this, so it is a calm one here.
    let sound = self::sound(&swept(twice(CALM), CUTOFF, (0.2, 0.95), 16));
    let small = |bar: usize| {
        let bar = &sound[bar * frames..(bar + 1) * frames];
        let inner = &bar[frames / 4..frames * 7 / 8];
        inner
            .chunks_exact(frames / 16)
            .map(brightness)
            .collect::<Vec<_>>()
    };
    for bar in 0..16 {
        let all = small(bar);
        let calm = all
            .windows(2)
            .all(|pair| (0.8..1.25).contains(&(pair[1] / pair[0])));
        assert!(calm, "bar {bar}: {all:?}");
    }
    let open = sound_of_steepest(&twice(CALM));
    assert!(steepest(&sound) <= open * 1.05, "it clicks");
}

fn sound_of_steepest(song: &Song) -> f32 {
    steepest(&sound(song))
}

#[test]
fn it_is_the_same_every_time_and_live_as_in_the_file() {
    let song = swept(song(2, 1), CUTOFF, (0.1, 0.9), 2);
    let song = swept(song, SweepDial::Knob { knob: 1 }, (0.1, 0.9), 2);
    let song = swept(song, ECHO, (0.0, 0.8), 2);
    let file = sound(&song);
    assert_eq!(bits(&file), bits(&sound(&song)));
    let live = |most: usize| {
        let mut deck = Deck::new(RATE, Arc::new(song.clone()), Alone::default());
        let run = Order::Run {
            count_in: false,
            whole: false,
        };
        let mut orders = [Order::Click(false), run].into_iter();
        let mut sound = vec![0.0; BAR_FRAMES * 2 - BLOCK * 20];
        for piece in sound.chunks_mut(most) {
            deck.fill(piece, 1, || orders.next(), |_| {});
        }
        sound
    };
    let one = live(480);
    assert_eq!(bits(&one), bits(&live(12 * 7)), "another sound card");
    let far = one
        .iter()
        .zip(&file)
        .map(|(live, file)| (live - file).abs());
    assert!(far.fold(0.0, f32::max) < 1e-6);
}

#[test]
fn a_move_that_is_off_changes_nothing_and_on_it_changes_only_its_own_sound() {
    let plain = song(1, 1);
    let moved = swept(plain.clone(), CUTOFF, (0.1, 0.3), 1);
    assert_ne!(bits(&sound(&moved)), bits(&sound(&plain)));
    let off = moved.clone().changed(Change::Mute {
        layer: Some(1),
        muted: true,
    });
    assert_eq!(bits(&sound(&off)), bits(&sound(&plain)));
    let other = Song {
        layers: vec![chords(1, 5), moved.layers[1].clone()],
        ..plain
    };
    let without = Song {
        layers: vec![other.layers[0].clone()],
        ..other.clone()
    };
    assert_eq!(bits(&sound(&other)), bits(&sound(&without)));
}

#[test]
fn a_knob_stays_where_the_move_has_it_also_while_a_note_is_held() {
    // Between two equal ends it is as if the notes had been played with that knob.
    let still = swept(song(1, 1), CUTOFF, (0.4, 0.4), 1);
    let mut played = song(1, 1);
    for note in &mut played.layers[0].notes {
        note.voice.shape.cutoff = 0.4;
    }
    assert_eq!(bits(&sound(&still)), bits(&sound(&played)));
    let still = swept(song(1, 1), SweepDial::Knob { knob: 1 }, (0.8, 0.8), 1);
    let mut played = song(1, 1);
    for note in &mut played.layers[0].notes {
        note.voice.knobs[1] = 0.8;
    }
    assert_eq!(bits(&sound(&still)), bits(&sound(&played)));
}

#[test]
fn a_knob_that_moves_fast_does_not_click() {
    for sound_number in [0, 1, 2, 3, 5, 9] {
        let plain = |value| {
            let still = swept(
                song(1, sound_number),
                SweepDial::Knob { knob: 1 },
                (value, value),
                1,
            );
            sound_of_steepest(&still)
        };
        let loudest = [0.0, 0.25, 0.5, 0.75, 1.0]
            .map(plain)
            .into_iter()
            .fold(0.0, f32::max);
        let long = song(2, sound_number);
        let whose = long.whose(Some(0))[0];
        let jump = Turn {
            from: SweepPoint { at: 0, value: 0.0 },
            to: SweepPoint {
                at: BEAT * 2,
                value: 1.0,
            },
            goes_on: false,
        };
        let jumped = long.turned(whose, SweepDial::Knob { knob: 1 }, jump);
        let steepest = sound_of_steepest(&jumped);
        assert!(
            steepest < loudest * 1.5 + 0.02,
            "{sound_number}: {steepest} {loudest}"
        );
    }
}

/// A jump would be heard at once, whatever the sound does with it.
#[test]
fn a_knob_glides_to_the_hand_that_grabs_it() {
    let dial = SweepDial::Knob { knob: 1 };
    let mut parts = first_parts().to_vec();
    parts[0] = voice(1);
    let still = Song {
        parts,
        ..swept(song(1, 1), dial, (0.1, 0.1), 1)
    };
    let of = |hand: Option<f32>| {
        let mut stage = Stage::new(&still, []);
        stage.pass(BAR_FRAMES / 2, []);
        let turn = |value| Event::Knob {
            part: 0,
            knob: 1,
            value,
        };
        let orders = hand.map(|value| Order::Play(turn(value)));
        stage.pass(BAR_FRAMES / 4, orders)
    };
    let (stays, grabbed) = (of(None), of(Some(1.0)));
    let apart = |from: usize| {
        let pairs = stays.iter().zip(&grabbed).skip(from).take(480);
        power(&pairs.map(|(one, other)| one - other).collect::<Vec<_>>()).sqrt()
    };
    // The first hundredth of a second, and one when the knob is there.
    let (first, there) = (apart(0), apart(BAR_FRAMES / 8));
    assert!(there > 0.01, "the hand does nothing: {there}");
    assert!(first < there * 0.4, "it jumps: {first} {there}");
}

#[test]
fn heard_only_in_the_last_bar_it_leaves_the_others_alone() {
    let plain = song(2, 1);
    let moved = swept(plain.clone(), CUTOFF, (0.1, 0.3), 2);
    let last = moved.changed(Change::When {
        layer: Some(1),
        when: When::LastBar,
    });
    let [plain, last] = [plain, last].map(|song| sound(&song));
    assert_eq!(
        bits(&plain[..BAR_FRAMES - 100]),
        bits(&last[..BAR_FRAMES - 100])
    );
    let second = BAR_FRAMES + 4_800..BAR_FRAMES * 2 - 4_800;
    assert!(brightness(&last[second.clone()]) < brightness(&plain[second]) * 0.7);
}

#[test]
fn a_shorter_move_begins_again_and_a_longer_one_is_slower() {
    let open = swept(song(4, 1), CUTOFF, (0.2, 0.9), 4);
    let brightness = |song: &Song| bars_of(&sound(song), BAR_FRAMES)[..4].to_vec();
    let long = brightness(&open);
    assert!(long.is_sorted(), "{long:?}");
    let short = open.changed(Change::Round {
        layer: 1,
        bars: Some(2),
    });
    let two = brightness(&short);
    assert!(
        two[1] > two[0] && two[2] < two[1] && two[3] > two[2],
        "{two:?}"
    );
    assert!((two[0] / two[2] - 1.0).abs() < 0.05, "{two:?}");
    // It is never longer than its part plays in a row.
    let layer = |bars| {
        short
            .clone()
            .changed(Change::Round { layer: 1, bars })
            .layers[1]
            .bars
    };
    assert_eq!(
        [layer(None), layer(Some(9)), layer(Some(0))],
        [Some(4), Some(4), Some(1)]
    );
}

#[test]
fn it_follows_the_speed_and_not_the_swing() {
    let song = swept(song(4, SUPERSAW), CUTOFF, (0.2, 0.9), 4);
    let slow = Song {
        tempo: 120.0,
        ..song.clone()
    };
    let fast = bars_of(&sound(&song), BAR_FRAMES);
    let half = bars_of(&sound(&slow), BAR_FRAMES * 2);
    for (fast, slow) in fast.iter().zip(&half).take(4) {
        assert!((fast / slow - 1.0).abs() < 0.15, "{fast} {slow}");
    }
    // These notes all begin on a beat, so the swing moves none of them.
    let swung = song.clone().changed(Change::Swing { amount: 1.0 });
    let swung = bars_of(&sound(&swung), BAR_FRAMES);
    for (even, swung) in fast.iter().zip(&swung).take(4) {
        assert!((even / swung - 1.0).abs() < 0.02, "{even} {swung}");
    }
}

#[test]
fn only_here_it_can_be_another_one() {
    let usual = swept(song(1, 1), CUTOFF, (0.3, 0.3), 1);
    let song = arranged(usual, Arrange::Again { section: 0 });
    let here = arranged(song, Arrange::Here { place: 1 });
    let changed = swept(here.clone(), CUTOFF, (0.6, 0.6), 1).followed_from(&here);
    let brightness = |song: &Song| bars_of(&sound(song), BAR_FRAMES);
    let two = brightness(&changed);
    assert!(two[1] > two[0] * 1.5, "{two:?}");
    assert!(changed.is_different(Some(1)) && !here.is_different(Some(1)));
    // A change of the usual one is heard here too, until it is different here.
    let usual = arranged(here, Arrange::Open { section: 0 });
    let new = swept(usual.clone(), CUTOFF, (0.7, 0.7), 1).followed_from(&usual);
    let two = brightness(&new);
    assert!((two[1] / two[0] - 1.0).abs() < 0.02, "{two:?}");
}

#[test]
fn it_opens_the_filter_of_the_whole_beat() {
    let steps = [(1, 0), (9, 4), (9, 12)].map(|(part, step)| Change::Step {
        part,
        step,
        note: Some(60),
    });
    let beat = steps.into_iter().fold(
        Song {
            layers: Vec::new(),
            ..song(1, 1)
        },
        Song::changed,
    );
    let dark = beat.clone().changed(Change::Sweep {
        layer: None,
        dial: CUTOFF,
        from: 0.2,
        to: 0.2,
        bars: 1,
    });
    assert_eq!(dark.layers.len(), 1);
    assert!(brightness(&sound(&dark)) < brightness(&sound(&beat)) * 0.6);
}

#[test]
fn a_move_of_the_beat_is_in_its_file_and_not_in_a_layer() {
    let beat = Change::Step {
        part: 1,
        step: 0,
        note: Some(60),
    };
    let both = song(1, SUPERSAW).changed(beat);
    let moved = both.clone().changed(Change::Sweep {
        layer: None,
        dial: CUTOFF,
        from: 0.2,
        to: 0.2,
        bars: 1,
    });
    let files = |song: &Song| {
        song.stems()
            .iter()
            .map(|it| sound(&it.song))
            .collect::<Vec<_>>()
    };
    let (plain, dark) = (files(&both), files(&moved));
    assert_eq!([plain.len(), dark.len()], [2, 2]);
    assert_eq!(bits(&plain[0]), bits(&dark[0]));
    assert!(brightness(&dark[1]) < brightness(&plain[1]) * 0.8);
}

#[test]
fn an_echo_that_rises_adds_nothing_at_first() {
    let short = |at: i64| Note {
        at: at * STEP,
        length: STEP,
        ..chords(1, 1).notes[0]
    };
    let hits = Song {
        layers: vec![Layer {
            notes: (0..32).step_by(4).map(short).collect(),
            ..Layer::default()
        }],
        ..song(2, 1)
    };
    let rising = swept(hits.clone(), ECHO, (0.0, 1.0), 1);
    let [plain, echo] = [hits, rising].map(|song| sound(&song));
    assert_eq!(bits(&plain[..BAR_FRAMES]), bits(&echo[..BAR_FRAMES]));
    let added = |from: usize| {
        let of = from..from + BAR_FRAMES / 4;
        let pairs = plain[of.clone()].iter().zip(&echo[of]);
        power(&pairs.map(|(plain, echo)| echo - plain).collect::<Vec<_>>())
    };
    assert!(added(BAR_FRAMES * 7 / 4) > added(BAR_FRAMES * 5 / 4) * 2.0);
    assert!(echo.len() > plain.len(), "the last echo is cut off");
}

struct Stage {
    deck: Deck<Alone>,
}

impl Stage {
    fn new(song: &Song, orders: impl IntoIterator<Item = Order>) -> Self {
        let deck = Deck::new(RATE, Arc::new(song.clone()), Alone::default());
        let mut stage = Self { deck };
        let run = Order::Run {
            count_in: false,
            whole: false,
        };
        stage.pass(
            0,
            [Order::Click(false)].into_iter().chain(orders).chain([run]),
        );
        stage
    }

    fn pass(&mut self, frames: usize, orders: impl IntoIterator<Item = Order>) -> Vec<f32> {
        let mut orders = orders.into_iter();
        let mut sound = vec![0.0; frames.max(BLOCK * 20)];
        self.deck.fill(&mut sound, 1, || orders.next(), |_| {});
        sound
    }
}

fn turn(value: f32) -> Order {
    Order::Play(Event::Shape {
        part: 0,
        dial: ShapeDial::Cutoff,
        value,
    })
}

#[test]
fn a_hand_keeps_the_knob_until_the_move_begins_again() {
    let song = Song {
        parts: {
            let mut parts = first_parts().to_vec();
            parts[0] = voice(1);
            parts
        },
        ..swept(song(2, 1), CUTOFF, (0.25, 0.25), 2)
    };
    let bar = |stage: &mut Stage, orders: Vec<Order>| {
        brightness(&stage.pass(BAR_FRAMES, orders)[BAR_FRAMES / 4..BAR_FRAMES * 3 / 4])
    };
    let mut stage = Stage::new(&song, []);
    let dark = bar(&mut stage, vec![]);
    let hand = bar(&mut stage, vec![turn(0.9)]);
    let again = bar(&mut stage, vec![]);
    assert!(hand > dark * 2.0, "the hand does nothing: {dark} {hand}");
    assert!(
        (again / dark - 1.0).abs() < 0.05,
        "it does not come back: {dark} {again}"
    );
    // A knob of another sound on the same keys is not the one of the move.
    let mut stage = Stage::new(&song, [Order::Play(Event::Sound { part: 0, sound: 5 })]);
    bar(&mut stage, vec![]);
    let other = bar(&mut stage, vec![turn(0.9)]);
    assert!((other / dark - 1.0).abs() < 0.05, "{dark} {other}");
}

#[test]
fn a_hand_on_one_pad_leaves_the_others_to_the_move_of_the_beat() {
    let beat = |pads: &[u8]| {
        let steps = pads.iter().map(|part| Change::Step {
            part: *part,
            step: 8,
            note: Some(60),
        });
        let empty = Song {
            layers: Vec::new(),
            parts: vec![voice(SUPERSAW); first_parts().len()],
            ..song(1, 1)
        };
        steps.fold(empty, Song::changed).changed(Change::Sweep {
            layer: None,
            dial: CUTOFF,
            from: 0.2,
            to: 0.2,
            bars: 1,
        })
    };
    let turn = || {
        Order::Play(Event::Shape {
            part: 1,
            dial: ShapeDial::Cutoff,
            value: 0.9,
        })
    };
    let of = |pads: &[u8], hand: bool| {
        let mut stage = Stage::new(&beat(pads), []);
        stage.pass(BLOCK, []);
        let orders = hand.then(turn).into_iter().collect::<Vec<_>>();
        brightness(&stage.pass(BAR_FRAMES * 3 / 4, orders)[BAR_FRAMES / 2..])
    };
    assert!(of(&[1], true) > of(&[1], false) * 2.0);
    assert!((of(&[2], true) / of(&[2], false) - 1.0).abs() < 1e-6);
}

#[test]
fn a_layer_alone_is_heard_with_its_move() {
    let song = swept(song(1, 1), CUTOFF, (0.2, 0.2), 1);
    let only = Order::Only(Some(Track::Layer { layer: 0 }));
    let of = |orders: Vec<Order>| Stage::new(&song, orders).pass(BAR_FRAMES / 2, []);
    assert_eq!(bits(&of(vec![only])), bits(&of(vec![])));
}

#[test]
fn every_file_of_a_layer_has_the_moves_and_they_have_none_of_their_own() {
    let two = Song {
        layers: vec![chords(1, 1), chords(1, 5)],
        ..song(1, 1)
    };
    let moved = swept(
        swept(two.clone(), CUTOFF, (0.2, 0.6), 1),
        ECHO,
        (0.1, 0.6),
        1,
    );
    assert_eq!(moved.layers.len(), 4);
    let stems = moved.stems();
    assert_eq!(stems.len(), 2);
    let alone = swept(
        swept(song(1, 1), CUTOFF, (0.2, 0.6), 1),
        ECHO,
        (0.1, 0.6),
        1,
    );
    assert_eq!(bits(&sound(&stems[0].song)), bits(&sound(&alone)));
}

#[test]
fn a_song_that_changes_part_lets_a_note_ring_out_as_it_was() {
    let long = |sound| {
        let mut layer = chords(1, sound);
        for note in &mut layer.notes {
            note.voice.shape.release = 0.9;
        }
        layer
    };
    let dark = swept(
        Song {
            layers: vec![long(1)],
            ..song(1, 1)
        },
        CUTOFF,
        (0.2, 0.2),
        1,
    );
    let copy = arranged(dark, Arrange::Copy);
    let next = Song {
        layers: Vec::new(),
        ..copy
    };
    let sound = sound(&next);
    let before = brightness(&sound[BAR_FRAMES / 2..BAR_FRAMES * 3 / 4]);
    let after = brightness(&sound[BAR_FRAMES + 2_400..BAR_FRAMES + 12_000]);
    assert!(after < before * 1.3, "it opens: {before} {after}");
}

#[test]
fn no_note_goes_into_a_move() {
    let song = swept(song(1, 1), CUTOFF, (0.2, 0.6), 1);
    let add = NoteChange::Add {
        layer: 1,
        at: 0,
        length: 240,
        part: 0,
        note: 60,
    };
    assert_eq!(song.clone().changed(Change::Note { how: add }), song);
    assert!(song.is_sound());
}

#[test]
fn the_same_knob_again_takes_the_place_of_its_move() {
    let once = swept(song(1, 1), CUTOFF, (0.2, 0.6), 1);
    let again = swept(once.clone(), CUTOFF, (0.6, 0.2), 1);
    assert_eq!((once.layers.len(), again.layers.len()), (2, 2));
    assert_ne!(once, again);
    let other = swept(again, ECHO, (0.0, 1.0), 1);
    assert_eq!(other.layers.len(), 3);
    assert!(other.sweeps(&Whose::Song, ECHO));
    let none = song(1, 1).changed(Change::Sweep {
        layer: Some(7),
        dial: CUTOFF,
        from: 0.0,
        to: 1.0,
        bars: 1,
    });
    assert_eq!(none.layers.len(), 1);
}
