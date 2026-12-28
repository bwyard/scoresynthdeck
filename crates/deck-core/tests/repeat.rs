//! Hold to repeat. Every hit it makes is compared with one that a hand makes in the same moment.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use deck_core::{
    Alone, Arpeggio, BAR, BEAT, BLOCK, Change, Chord, Cut, Deck, Easy, Event, Extra, Grid, Heard,
    KEYS, Layer, Note, NoteLength, Order, PARTS, Part, Play, SAMPLE, SOUNDS, STEP, Sample, Song,
    Swing, Wave, first_parts,
};
use proptest::prelude::*;
use std::sync::Arc;

const RATE: u32 = 48_000;
/// With this one nothing falls exactly between two blocks.
const TEMPO: f32 = 97.3;
const FASTEST: f32 = 240.0;
const PAD: u8 = 3;
const OTHER: u8 = 4;
const LENGTHS: [NoteLength; 4] = [
    NoteLength::Quarter,
    NoteLength::Eighth,
    NoteLength::Sixteenth,
    NoteLength::ThirtySecond,
];
const RUN: Order = Order::Run {
    count_in: false,
    whole: false,
};

fn grid(length: NoteLength, triplet: bool) -> Grid {
    Grid { length, triplet }
}

fn every(length: NoteLength) -> Order {
    Order::Repeat(Some(grid(length, false)))
}

fn sixteenths() -> Order {
    every(NoteLength::Sixteenth)
}

fn hit(part: u8, velocity: f32) -> Order {
    Order::Hit { part, velocity }
}

fn lift(part: u8) -> Order {
    hit(part, 0.0)
}

fn key(note: u8, velocity: f32) -> Order {
    Order::Play(Event::NoteOn {
        part: KEYS,
        note,
        velocity,
    })
}

fn ticks_per_block(tempo: f32) -> f64 {
    BLOCK as f64 / f64::from(RATE) * f64::from(tempo) / 60.0 * BEAT as f64
}

fn blocks(ticks: i64) -> usize {
    (ticks as f64 / ticks_per_block(TEMPO)) as usize
}

fn number(name: &str) -> u8 {
    SOUNDS.iter().position(|sound| sound.name == name).unwrap() as u8
}

/// A pad with an own synth, one with a sample that stops when it is let go, and the keys as usual.
fn song() -> Song {
    let sound = (0..RATE / 2).map(|at| (at as f32 * 0.03).sin() * 0.4);
    let mut song = Song {
        tempo: TEMPO,
        samples: vec![Sample {
            id: 1,
            name: "Tone".into(),
            wave: Arc::new(Wave::new(RATE, sound.collect())),
            is_changed: false,
        }],
        ..Song::default()
    };
    song.parts[usize::from(PAD)] = plays(Play::Held);
    song.parts[usize::from(OTHER)].sound = number("Big mono");
    song
}

fn plays(play: Play) -> Part {
    Part {
        sound: SAMPLE,
        note: 60,
        knobs: [0.0, 1.0, 0.0, 0.0],
        sample: Some(Cut {
            id: 1,
            root: 60,
            fine: 0.0,
            play,
            backwards: false,
            piece: 0,
        }),
        ..first_parts()[0]
    }
}

struct Rig {
    deck: Deck<Alone>,
    /// In which block everything was heard.
    told: Vec<(usize, Heard)>,
    block: usize,
}

impl Rig {
    fn new(song: Song) -> Self {
        Self {
            deck: Deck::new(RATE, Arc::new(song), Alone::default()),
            told: Vec::new(),
            block: 0,
        }
    }

    fn after(&mut self, orders: impl IntoIterator<Item = Order>, blocks: usize) -> Vec<f32> {
        let mut orders = orders.into_iter();
        let mut sound = vec![0.0; blocks * BLOCK];
        for block in sound.chunks_mut(BLOCK) {
            let (at, told) = (self.block, &mut self.told);
            self.deck
                .fill(block, 1, || orders.next(), |what| told.push((at, what)));
            self.block += 1;
        }
        sound
    }

    /// Every hit of a part, also the first one: in which block, how hard, and where in the song.
    fn hits(&self, of: u8) -> Vec<(usize, f32, Option<i64>)> {
        let hit = |(block, what): &(usize, Heard)| match *what {
            Heard::Live { at, event } | Heard::Again { at, event } => match event {
                Event::NoteOn { part, velocity, .. } if part == of => Some((*block, velocity, at)),
                _ => None,
            },
            _ => None,
        };
        self.told.iter().filter_map(hit).collect()
    }

    /// The same in ticks from the begin, at this tempo.
    fn ticks(&self, of: u8) -> Vec<f64> {
        let ticks =
            |(block, _, _): &(usize, f32, Option<i64>)| *block as f64 * ticks_per_block(TEMPO);
        self.hits(of).iter().map(ticks).collect()
    }

    /// What still sounds. Fails when a note begins twice by itself, or ends so without having begun.
    fn left(&self) -> usize {
        let mut sounding: Vec<(u8, u8)> = Vec::new();
        for (block, what) in &self.told {
            let is_again = matches!(what, Heard::Again { .. });
            let (Heard::Live { event, .. } | Heard::Again { event, .. }) = what else {
                continue;
            };
            match *event {
                Event::NoteOn { part, note, .. } => {
                    let is_twice = sounding.contains(&(part, note));
                    assert!(!is_twice || !is_again, "twice in block {block}");
                    if !is_twice {
                        sounding.push((part, note));
                    }
                }
                Event::NoteOff { part, note } => {
                    let place = sounding.iter().position(|one| *one == (part, note));
                    assert!(place.is_some() || !is_again, "it ends in block {block}");
                    place.map(|place| sounding.remove(place));
                }
                _ => {}
            }
        }
        sounding.len()
    }
}

fn near(told: &[f64], wanted: &[f64]) {
    assert_eq!(told.len(), wanted.len(), "{told:?} is not {wanted:?}");
    for (one, other) in told.iter().zip(wanted) {
        assert!((one - other).abs() <= 1.0, "{told:?} is not {wanted:?}");
    }
}

fn loudest(sound: &[f32]) -> f32 {
    sound.iter().fold(0.0, |most, x| most.max(x.abs()))
}

/// The same orders, and every hit of its own made by a hand in the same block, with nothing that repeats.
fn by_hand(song: Song, orders: &[(usize, Order)], rig: &Rig) -> Vec<f32> {
    let again = rig.told.iter().filter_map(|(at, what)| match what {
        Heard::Again { event, .. } => Some((*at, Order::Play(*event))),
        _ => None,
    });
    let own = orders.iter().cloned();
    let mut all: Vec<_> = own
        .filter(|(_, order)| !matches!(order, Order::Repeat(_)))
        .chain(again)
        .collect();
    all.sort_by_key(|(at, _)| *at);
    let mut hand = Rig::new(song);
    play(&mut hand, &all, rig.block)
}

/// Gives every order in its block.
fn play(rig: &mut Rig, orders: &[(usize, Order)], until: usize) -> Vec<f32> {
    (0..until)
        .flat_map(|block| {
            let now = orders.iter().filter(|(at, _)| *at == block);
            rig.after(now.map(|(_, order)| order.clone()), 1)
        })
        .collect()
}

#[test]
fn as_it_begins_nothing_repeats() {
    let mut rig = Rig::new(song());
    rig.after([RUN, hit(PAD, 0.8), key(60, 0.8)], blocks(BAR));
    assert_eq!([rig.hits(PAD).len(), rig.hits(KEYS).len()], [1, 1]);
}

#[test]
fn every_length_falls_on_its_own_beat_when_the_song_is_stopped() {
    for (length, triplet) in LENGTHS.iter().flat_map(|it| [(*it, false), (*it, true)]) {
        let grid = grid(length, triplet);
        let mut rig = Rig::new(song());
        // It begins somewhere, and that is where its beat begins.
        let wait = blocks(333);
        rig.after([Order::Repeat(Some(grid))], wait);
        rig.after([hit(PAD, 0.8)], blocks(2 * BEAT) - 4);
        let count = 2 * BEAT / grid.ticks();
        let first = wait as f64 * ticks_per_block(TEMPO);
        let wanted: Vec<_> = (0..count)
            .map(|at| first + (at * grid.ticks()) as f64)
            .collect();
        near(&rig.ticks(PAD), &wanted);
    }
}

#[test]
fn it_sounds_exactly_as_by_hand_with_every_kind_of_sound() {
    let sampled = [Play::Once, Play::Held, Play::Round, Play::Toggle].map(plays);
    let synths = ["Big mono", "Warm poly", "BeepBox FM", "Pocket chip"];
    let synths = synths.map(|name| Part {
        sound: number(name),
        ..first_parts()[0]
    });
    let drums = [first_parts()[1], first_parts()[2]];
    for voice in sampled.into_iter().chain(synths).chain(drums) {
        for part in [PAD, KEYS] {
            let mut song = song();
            song.parts[usize::from(part)] = voice;
            let press = if part == KEYS {
                [key(55, 0.63), key(55, 0.0)]
            } else {
                [hit(part, 0.63), lift(part)]
            };
            let [down, up] = press;
            let orders = [
                (0, sixteenths()),
                (100, down),
                (100 + blocks(BEAT) + 50, up),
            ];
            let mut rig = Rig::new(song.clone());
            let sound = play(&mut rig, &orders, blocks(2 * BEAT));
            assert_eq!(rig.hits(part).len(), 5);
            assert!(
                rig.hits(part)
                    .iter()
                    .all(|(_, velocity, _)| velocity.to_bits() == 0.63_f32.to_bits())
            );
            assert!(loudest(&sound) > 0.01);
            // A sample that goes on until the next hit is held by hand here, as it is while it repeats.
            if let Some(cut) = &mut song.parts[usize::from(part)].sample
                && cut.play == Play::Toggle
            {
                cut.play = Play::Round;
            }
            assert!(sound == by_hand(song, &orders, &rig), "{voice:?}");
        }
    }
}

#[test]
fn while_the_song_plays_all_but_the_first_are_on_its_beat() {
    let from = |ticks| {
        let mut rig = Rig::new(song());
        rig.after([RUN, sixteenths()], blocks(ticks));
        rig.after([hit(PAD, 0.8)], blocks(3 * STEP));
        rig.ticks(PAD)
    };
    let step = STEP as f64;
    // Late: the next one comes sooner. Early: the one that would come right after it is left out.
    near(&from(80), &[80.0, step, 2.0 * step, 3.0 * step]);
    near(&from(200), &[200.0, 2.0 * step, 3.0 * step]);
}

#[test]
fn it_swings_with_the_beat_in_the_same_block() {
    for amount in [0.4, 1.0] {
        let beat = (0..16).fold(song(), |song, step| {
            song.changed(Change::Step {
                part: OTHER,
                step,
                note: Some(40),
            })
        });
        let mut rig = Rig::new(beat.changed(Change::Swing { amount }));
        rig.after([RUN, sixteenths(), hit(PAD, 0.8)], blocks(BAR - 100));
        let played = rig
            .told
            .iter()
            .filter_map(|(at, what)| matches!(what, Heard::Loop { .. }).then_some(*at));
        let hits: Vec<_> = rig.hits(PAD).iter().map(|(at, ..)| *at).collect();
        assert_eq!(hits, played.collect::<Vec<_>>());
        // Where they are written is where a hand would have meant them.
        let swing = Swing::new(amount).unwrap();
        for (step, (.., at)) in (0_i64..).zip(rig.hits(PAD)) {
            let written = swing.written_tick(at.unwrap());
            assert_eq!(written, step * STEP);
        }
    }
}

#[test]
fn another_length_counts_from_the_next_hit() {
    let mut rig = Rig::new(song());
    rig.after(
        [every(NoteLength::Quarter), hit(PAD, 0.8)],
        blocks(BEAT + 100),
    );
    rig.after([every(NoteLength::ThirtySecond)], blocks(400));
    rig.after(
        [Order::Repeat(Some(grid(NoteLength::Eighth, true)))],
        blocks(500),
    );
    // Quarters at 0 and 960, then 32nds until 1460, then every 320.
    let wanted = [0, 960, 1080, 1200, 1320, 1440, 1600, 1920];
    near(&rig.ticks(PAD), &wanted.map(f64::from));
}

#[test]
fn it_begins_and_ends_for_what_is_held_already() {
    let mut rig = Rig::new(song());
    rig.after([hit(PAD, 0.8)], blocks(2 * STEP + 10));
    assert_eq!(rig.hits(PAD).len(), 1);
    rig.after([sixteenths()], blocks(2 * STEP));
    assert_eq!(rig.hits(PAD).len(), 3);
    rig.after([Order::Repeat(None)], blocks(4 * STEP));
    assert_eq!(rig.hits(PAD).len(), 3);
    rig.after([lift(PAD)], 1);
    assert_eq!(rig.left(), 0);
}

#[test]
fn several_pads_and_keys_keep_one_beat_and_their_own_force() {
    let mut rig = Rig::new(song());
    rig.after([sixteenths(), hit(PAD, 0.9)], blocks(STEP + 60));
    rig.after([hit(OTHER, 0.3), key(60, 0.5)], blocks(2 * STEP));
    rig.after([lift(PAD)], blocks(STEP));
    let shared = [300, 480, 720, 960].map(f64::from);
    near(&rig.ticks(PAD), &[0.0, 240.0, 480.0, 720.0]);
    near(&rig.ticks(OTHER), &shared);
    near(&rig.ticks(KEYS), &shared);
    let is = |force: f32, wanted: f32| force.to_bits() == wanted.to_bits();
    let forces = |part| rig.hits(part).into_iter().map(|(_, force, _)| force);
    assert!(forces(PAD).all(|force| is(force, 0.9)));
    assert!(forces(OTHER).all(|force| is(force, 0.3)));
    assert!(forces(KEYS).all(|force| is(force, 0.5)));
}

#[test]
fn it_goes_on_when_the_song_begins_and_stops() {
    let mut rig = Rig::new(song());
    rig.after([sixteenths(), hit(PAD, 0.8)], blocks(2 * STEP + 200));
    rig.after([RUN], blocks(2 * STEP + 100));
    rig.after([Order::Stop], blocks(2 * STEP));
    // The song begins at 680 and stops at 1260, where its own beat would come next at 1400.
    let wanted = [0, 240, 480, 680, 920, 1160, 1400, 1640];
    near(&rig.ticks(PAD), &wanted.map(f64::from));
    rig.after([lift(PAD)], 1);
    assert_eq!(rig.left(), 0);
}

#[test]
fn an_arpeggio_goes_on_as_it_was_and_the_pads_repeat() {
    let easy = Easy {
        arpeggio: Arpeggio::Up,
        chord: Chord::Simple,
        ..Easy::default()
    };
    let song = song().changed(Change::Easy { easy });
    let sound = |repeat| {
        let mut rig = Rig::new(song.clone());
        rig.after([Order::Repeat(repeat), key(60, 0.8)], blocks(2 * BEAT))
    };
    let fast = grid(NoteLength::ThirtySecond, false);
    assert_eq!(sound(None), sound(Some(fast)));

    let mut rig = Rig::new(song);
    rig.after([sixteenths(), key(60, 0.8), hit(PAD, 0.8)], blocks(BEAT));
    assert_eq!([rig.hits(PAD).len(), rig.hits(KEYS).len()], [4, 2]);
}

#[test]
fn a_chord_repeats_as_a_whole_and_a_strum_too() {
    for strum in [deck_core::Strum::Off, deck_core::Strum::Quick] {
        let easy = Easy {
            chord: Chord::Simple,
            strum,
            ..Easy::default()
        };
        let mut rig = Rig::new(song().changed(Change::Easy { easy }));
        rig.after([sixteenths(), key(60, 0.8)], blocks(BEAT) - 2);
        assert_eq!(rig.hits(KEYS).len(), 12, "{strum:?}");
        rig.after([key(60, 0.0)], blocks(BEAT));
        assert_eq!((rig.hits(KEYS).len(), rig.left()), (12, 0));
    }
}

#[test]
fn keys_that_play_a_pad_repeat_it() {
    let mut rig = Rig::new(song());
    rig.after(
        [Order::KeysPlay(PAD), sixteenths(), key(67, 0.8)],
        blocks(STEP + 20),
    );
    rig.after([Order::KeysPlay(KEYS), key(67, 0.0)], blocks(BEAT));
    assert_eq!((rig.hits(PAD).len(), rig.left()), (2, 0));
}

#[test]
fn a_pedal_holds_what_repeats_too() {
    let mut rig = Rig::new(song());
    rig.after(
        [Order::Hold(true), sixteenths(), key(60, 0.8), key(60, 0.0)],
        blocks(STEP + 20),
    );
    assert_eq!(rig.hits(KEYS).len(), 2);
    rig.after([Order::Hold(false)], blocks(BEAT));
    assert_eq!((rig.hits(KEYS).len(), rig.left()), (2, 0));
}

#[test]
fn a_sample_that_goes_on_by_itself_is_left_alone() {
    let mut song = song();
    song.parts[usize::from(PAD)] = plays(Play::Toggle);
    let mut rig = Rig::new(song);
    rig.after([hit(PAD, 0.8), lift(PAD)], blocks(STEP));
    let sound = rig.after([sixteenths()], blocks(BEAT));
    assert_eq!(rig.hits(PAD).len(), 1);
    assert!(loudest(&sound) > 0.05);
    // The next hit ends it, as always. The one after that is held, and ends with the hand.
    rig.after([hit(PAD, 0.8), lift(PAD)], blocks(STEP));
    assert_eq!((rig.hits(PAD).len(), rig.left()), (1, 0));
    rig.after([hit(PAD, 0.8)], blocks(STEP + 20));
    rig.after([lift(PAD)], blocks(BEAT));
    assert_eq!((rig.hits(PAD).len(), rig.left()), (3, 0));
}

#[test]
fn the_theremin_does_not_repeat() {
    let sound = |repeat| {
        let hand = Event::Theremin {
            pitch: 60.0,
            volume: 0.8,
        };
        let mut rig = Rig::new(song());
        let sound = rig.after([Order::Repeat(repeat), Order::Play(hand)], blocks(BEAT));
        let again = |(_, what): &(usize, Heard)| matches!(what, Heard::Again { .. });
        assert!(!rig.told.iter().any(again));
        sound
    };
    assert!(loudest(&sound(None)) > 0.05);
    assert_eq!(sound(None), sound(Some(Grid::default())));
}

#[test]
fn another_note_or_another_song_leaves_nothing_behind() {
    let tuned = Order::Play(Event::Tune {
        part: PAD,
        note: 71,
    });
    let mut other = song();
    other.parts[usize::from(PAD)].note = 48;
    let dressed = Order::Play(Event::Part {
        part: PAD,
        to: other.parts[usize::from(PAD)],
    });
    let all = [
        tuned,
        dressed,
        Order::Open(Arc::new(other)),
        Order::Play(Event::AllOff),
    ];
    for order in all {
        for is_on in [true, false] {
            let mut rig = Rig::new(song());
            let first = is_on.then(Grid::default);
            rig.after([Order::Repeat(first), hit(PAD, 0.8)], blocks(STEP + 20));
            rig.after([order.clone(), lift(PAD)], 1);
            let hits = rig.hits(PAD).len();
            rig.after([sixteenths()], blocks(BEAT));
            assert_eq!(rig.hits(PAD).len(), hits, "{order:?}");
            let silence = rig.after([], blocks(BEAT));
            assert!(loudest(&silence) < 1e-3, "{order:?}");
        }
    }
}

#[test]
fn more_than_all_hands_can_hold_ends_too() {
    let mut rig = Rig::new(song());
    let down = (20..108).map(|note| key(note, 0.5));
    let pads = (1..PARTS as u8).map(|part| hit(part, 0.5));
    rig.after(
        [sixteenths()].into_iter().chain(down).chain(pads),
        blocks(BEAT),
    );
    let up = (20..108).map(|note| key(note, 0.0));
    let pads = (1..PARTS as u8).map(lift);
    rig.after(up.chain(pads), 1);
    let count = rig.told.len();
    rig.after([], blocks(BEAT));
    assert_eq!((rig.told.len(), rig.left()), (count, 0));
}

#[test]
fn it_is_the_same_however_much_sound_is_asked_for() {
    let run = |frames: usize| {
        let song = song().changed(Change::Swing { amount: 0.7 });
        let mut deck = Deck::new(RATE, Arc::new(song), Alone::default());
        let orders = [RUN, sixteenths(), hit(PAD, 0.8), key(60, 0.6)];
        let mut orders = orders.into_iter();
        let mut sound = vec![0.0; RATE as usize * 3];
        let mut told = Vec::new();
        for part in sound.chunks_mut(frames) {
            deck.fill(part, 1, || orders.next(), |what| told.push(what));
        }
        told.retain(|what| matches!(what, Heard::Again { .. }));
        (sound, told)
    };
    let (sound, told) = run(BLOCK);
    assert!(told.len() > 50);
    for frames in [64, 240, 441, 1_024] {
        let other = run(frames);
        assert!(other.0 == sound && other.1 == told, "{frames}");
    }
}

/// What a recording would write, played by the song: every hit in the same block with the same sound.
#[test]
fn what_is_heard_can_be_written_down_and_played_by_the_song() {
    for amount in [0.0, 1.0] {
        let song = song().changed(Change::Swing { amount });
        let mut rig = Rig::new(song.clone());
        rig.after([RUN, sixteenths(), hit(PAD, 0.8)], blocks(BAR - 60));
        let swing = song.swing;
        let voice = song.parts[usize::from(PAD)];
        let ends = rig.told.iter().filter_map(|(_, what)| match *what {
            Heard::Again {
                at: Some(at),
                event: Event::NoteOff { .. },
            } => Some(at),
            _ => None,
        });
        let hits = rig.hits(PAD);
        let notes = hits
            .iter()
            .zip(ends.chain([BAR]))
            .map(|((_, velocity, at), end)| {
                let at = swing.written_tick(at.unwrap());
                Note {
                    at,
                    length: swing.written_tick(end) - at,
                    part: PAD,
                    note: voice.note,
                    velocity: *velocity,
                    voice,
                    extra: Extra::default(),
                }
            });
        let layer = Layer {
            notes: notes.collect(),
            ..Layer::default()
        };
        let lengths: Vec<_> = layer.notes.iter().map(|note| note.length).collect();
        assert!(
            lengths[..15]
                .iter()
                .all(|it| (it - STEP * 4 / 5).abs() <= 1),
            "{lengths:?}"
        );
        let written = Song {
            layers: vec![layer],
            ..song
        };
        let mut again = Rig::new(written);
        again.after([RUN], blocks(BAR - 60));
        let loops = again
            .told
            .iter()
            .filter_map(|(at, what)| matches!(what, Heard::Loop { .. }).then_some(*at));
        let hits: Vec<_> = hits.iter().map(|(at, ..)| *at).collect();
        assert_eq!(hits, loops.collect::<Vec<_>>());
    }
}

#[derive(Clone, Debug)]
enum Act {
    Press(u8),
    Lift(u8),
    Every(Option<Grid>),
    Run,
    Stop,
    Tempo(f32),
}

fn act() -> impl Strategy<Value = Act> {
    let grids = (0..4_usize, any::<bool>()).prop_map(|(at, triplet)| grid(LENGTHS[at], triplet));
    prop_oneof![
        3 => (0..3_u8).prop_map(Act::Press),
        2 => (0..3_u8).prop_map(Act::Lift),
        3 => prop::option::weighted(0.9, grids).prop_map(Act::Every),
        1 => Just(Act::Run),
        1 => Just(Act::Stop),
        1 => (40.0..FASTEST).prop_map(Act::Tempo),
    ]
}

/// How many ticks have gone by at the begin of each block, also when the speed changes.
struct Ticks(Vec<f64>);

impl Ticks {
    fn go_on(&mut self, until: usize, tempo: f32) {
        while self.0.len() <= until {
            let last = self.0.last().copied().unwrap_or(-ticks_per_block(tempo));
            self.0.push(last + ticks_per_block(tempo));
        }
    }

    fn between(&self, one: usize, other: usize) -> f64 {
        self.0[other] - self.0[one]
    }
}

/// No hit comes too soon after the last one, none is missing, and nothing goes on after the hands are gone. The time
/// between two hits is counted in ticks, because a beat takes longer when the song gets slower in the middle of it.
fn check_rolls(acts: Vec<(Act, usize)>, amount: f32) -> Result<(), TestCaseError> {
    let what = [(PAD, 60), (OTHER, 0), (KEYS, 64)];
    let press = |at: u8, force| match what[usize::from(at)] {
        (KEYS, note) => key(note, force),
        (part, _) => hit(part, force),
    };
    let mut now = song().changed(Change::Swing { amount });
    let mut rig = Rig::new(now.clone());
    rig.after([Order::Click(false)], 1);
    let mut ticks = Ticks(Vec::new());
    ticks.go_on(rig.block, now.tempo);
    // Until here everything was as it is now, but for the speed.
    let mut began = rig.block;
    let mut grid = None;
    let mut is_held = [false; 3];
    for (act, wait) in acts {
        if !matches!(act, Act::Tempo(_)) {
            began = rig.block;
        }
        let order = match act {
            Act::Press(at) => {
                is_held[usize::from(at)] = true;
                press(at, 0.7)
            }
            Act::Lift(at) => {
                is_held[usize::from(at)] = false;
                press(at, 0.0)
            }
            Act::Every(next) => {
                grid = next;
                Order::Repeat(next)
            }
            Act::Run => RUN,
            Act::Stop => Order::Stop,
            Act::Tempo(tempo) => {
                now = now.changed(Change::Tempo { tempo });
                Order::Song(Arc::new(now.clone()))
            }
        };
        rig.after([order], wait);
        ticks.go_on(rig.block, now.tempo);
        let Some(grid) = grid else { continue };
        let every = grid.ticks() as f64;
        // A hit is told with its block, and not where in it.
        let near = 2.0 * ticks_per_block(FASTEST);
        // The swing makes some shorter and some longer, by up to a third.
        let (least, most) = (every / 2.0 * 0.66 - near, every * 1.5 * 1.34 + near);
        for ((part, _), is_held) in what.into_iter().zip(is_held) {
            let hits: Vec<_> = rig.hits(part).iter().map(|(at, ..)| *at).collect();
            for pair in hits.windows(2).filter(|pair| pair[1] > began) {
                let apart = ticks.between(pair[0], pair[1]);
                prop_assert!(apart >= least, "{apart} of {every}");
                prop_assert!(pair[0] < began || apart <= most, "{apart} of {every}");
            }
            if let Some(last) = hits.last().filter(|_| is_held) {
                let silent = ticks.between(began.max(*last), rig.block);
                prop_assert!(silent <= most, "nothing for {silent} of {every}");
            }
        }
    }
    let hands_up = (0..3).map(|at| press(at, 0.0));
    rig.after(hands_up.chain([Order::Stop]), 1);
    prop_assert_eq!(rig.left(), 0);
    let count = rig.told.len();
    rig.after([], blocks(BAR));
    prop_assert_eq!(rig.told.len(), count);
    prop_assert!(loudest(&rig.after([], 40)) < 1e-3);
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    #[test]
    fn there_is_never_a_gap_a_double_or_a_note_that_stays(
        acts in prop::collection::vec((act(), 1..2_500_usize), 1..14),
        amount in 0.0..1.0_f32,
    ) {
        check_rolls(acts, amount)?;
    }
}

/// The song gets much slower just before a hit. That one is still on its beat, however soon it seems at the new speed.
#[test]
fn a_roll_stays_on_the_beat_when_the_speed_changes() {
    let quarter = grid(NoteLength::Quarter, false);
    let acts = vec![
        (Act::Tempo(69.70046), 1),
        (Act::Press(0), 592),
        (Act::Tempo(236.447_74), 2_236),
        (Act::Every(None), 1_562),
        (Act::Every(Some(quarter)), 2_037),
        (Act::Tempo(40.0), 477),
    ];
    check_rolls(acts, 0.0).unwrap();

    let mut rig = Rig::new(song());
    let mut ticks = Ticks(Vec::new());
    let mut now = song();
    let mut order = vec![Order::Repeat(Some(quarter)), hit(PAD, 0.8)];
    for tempo in [240.0, 40.0, 171.0, 63.0, 240.0, 40.0] {
        now = now.changed(Change::Tempo { tempo });
        order.push(Order::Song(Arc::new(now.clone())));
        rig.after(order.drain(..), 1_300);
        ticks.go_on(rig.block, tempo);
    }
    let hits: Vec<_> = rig.hits(PAD).iter().map(|(at, ..)| *at).collect();
    assert!(hits.len() > 4, "{hits:?}");
    for (beat, at) in hits.iter().enumerate() {
        let late = ticks.between(0, *at) - beat as f64 * BEAT as f64;
        assert!(late.abs() <= 2.0, "{late} ticks late at beat {beat}");
    }
}
