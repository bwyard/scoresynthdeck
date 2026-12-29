//! A robot voice that says the next word of its list with every key.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use deck_core::{
    Alone, Arpeggio, BLOCK, Chord, Deck, Easy, Event, Grid, Heard, KEYS, Order, Part, SOUNDS, Song,
    Strum, first_parts,
};
use std::sync::Arc;

const RATE: u32 = 48_000;
const PAD: u8 = 3;
const WORD: usize = 2;
const ON: Order = Order::NextWords(true);
const RUN: Order = Order::Run {
    count_in: false,
    whole: false,
};

fn robot() -> usize {
    let is_it = |sound: &deck_core::Sound| sound.name == "Robot voice";
    SOUNDS.iter().position(is_it).unwrap()
}

/// The words of a list, and a part that says this one of them.
fn says(list: &str, word: usize) -> (Vec<&'static str>, Part) {
    let choices = SOUNDS[robot()].dials().next().unwrap().choices();
    let at = choices.iter().position(|it| it.name == list).unwrap();
    let words = choices[at].words.to_vec();
    let end = choices.get(at + 1).map_or(1.0, |next| next.from);
    let morph = (word as f32 + 0.5) / words.len().max(1) as f32;
    let part = Part {
        sound: robot() as u8,
        knobs: [f32::midpoint(choices[at].from, end), 0.5, morph, 0.4],
        ..first_parts()[usize::from(PAD)]
    };
    (words, part)
}

struct Rig {
    deck: Deck<Alone>,
    parts: [Part; deck_core::PARTS],
    /// What every note was that began, and which knobs its part had then.
    said: Vec<(u8, Part)>,
}

impl Rig {
    fn new(part: Part) -> Self {
        Self::with(part, Easy::default())
    }

    fn with(part: Part, easy: Easy) -> Self {
        let mut song = Song {
            easy,
            tempo: 120.0,
            ..Song::default()
        };
        song.parts[usize::from(PAD)] = part;
        song.parts[usize::from(KEYS)] = part;
        Self::of(song)
    }

    fn of(song: Song) -> Self {
        Self {
            parts: song.parts.as_slice().try_into().unwrap(),
            deck: Deck::new(RATE, Arc::new(song), Alone::default()),
            said: Vec::new(),
        }
    }

    fn after(&mut self, orders: impl IntoIterator<Item = Order>, seconds: f32) -> Vec<f32> {
        let mut orders = orders.into_iter();
        let blocks = (seconds * RATE as f32) as usize / BLOCK;
        let mut sound = vec![0.0; blocks * BLOCK];
        let (parts, said) = (&mut self.parts, &mut self.said);
        self.deck.fill(
            &mut sound,
            1,
            || orders.next(),
            |heard| {
                if let Heard::Live { event, .. }
                | Heard::Again { event, .. }
                | Heard::Turned { event, .. } = heard
                {
                    *parts = deck_core::changed(*parts, event);
                    if let Event::NoteOn { part, .. } = event {
                        said.push((part, parts[usize::from(part)]));
                    }
                }
            },
        );
        sound
    }

    fn hit(&mut self, part: u8) {
        self.after(
            [Order::Hit {
                part,
                velocity: 0.8,
            }],
            0.05,
        );
        self.after(
            [Order::Hit {
                part,
                velocity: 0.0,
            }],
            0.05,
        );
    }

    /// The words that were said since the last time, by where they are in their list.
    fn words(&mut self, count: usize) -> Vec<usize> {
        let said = std::mem::take(&mut self.said).into_iter();
        said.map(|(_, part)| (part.knobs[WORD] * count as f32) as usize)
            .collect()
    }
}

fn key(note: u8, velocity: f32) -> Order {
    Order::Play(Event::NoteOn {
        part: KEYS,
        note,
        velocity,
    })
}

fn turn(part: u8, knob: u8, value: f32) -> Order {
    Order::Play(Event::Knob { part, knob, value })
}

#[test]
fn it_is_off_at_first_and_then_one_word_is_a_tune() {
    let (words, part) = says("Numbers", 3);
    let mut rig = Rig::new(part);
    (0..4).for_each(|_| rig.hit(PAD));
    assert_eq!(rig.words(words.len()), [3; 4]);
    assert_eq!(rig.parts[usize::from(PAD)], part);
}

#[test]
fn every_list_is_said_from_the_chosen_word_on_and_begins_again_after_the_last() {
    for list in ["Colors", "Numbers", "Letters", "Radio code", "Synth words"] {
        let (words, part) = says(list, 2);
        let mut rig = Rig::new(part);
        rig.after([ON], 0.01);
        (0..=words.len()).for_each(|_| rig.hit(PAD));
        let wanted: Vec<_> = (0..=words.len()).map(|at| (at + 2) % words.len()).collect();
        assert_eq!(rig.words(words.len()), wanted, "{list}");
        // Only the word is another one.
        let now = rig.parts[usize::from(PAD)];
        let knobs = [part.knobs[0], part.knobs[1], now.knobs[WORD], part.knobs[3]];
        assert_eq!(now, Part { knobs, ..part });
    }
}

/// How loud it is in every 20 ms. The voice has noise in it, so no two times are the same to the bit.
fn loudness(sound: &[f32]) -> Vec<f32> {
    let strength = |piece: &[f32]| piece.iter().map(|x| x * x).sum::<f32>().sqrt();
    sound.chunks(RATE as usize / 50).map(strength).collect()
}

fn distance(one: &[f32], other: &[f32]) -> f32 {
    one.iter().zip(other).map(|(a, b)| (a - b).powi(2)).sum()
}

#[test]
fn it_says_the_words_that_a_hand_picks_one_by_one() {
    let (words, part) = says("Colors", 0);
    let hit = |velocity| Order::Hit {
        part: PAD,
        velocity,
    };
    let picked = |word: usize| {
        let mut rig = Rig::new(says("Colors", word).1);
        loudness(&rig.after([hit(0.8)], 0.6))
    };
    let picked: Vec<_> = (0..words.len()).map(picked).collect();
    let mut rig = Rig::new(part);
    rig.after([ON], 0.01);
    for at in 0..words.len() + 2 {
        let said = loudness(&rig.after([hit(0.8)], 0.6));
        rig.after([hit(0.0)], 0.5);
        let far: Vec<_> = picked.iter().map(|it| distance(&said, it)).collect();
        let nearest = (0..far.len()).min_by(|a, b| far[*a].total_cmp(&far[*b]));
        assert_eq!(nearest, Some(at % words.len()), "{far:?}");
    }
}

#[test]
fn the_beat_of_a_pad_says_the_word_its_pad_is_at() {
    /// The word of the step in the middle of the bar, after this many hits by hand before it.
    fn in_beat(word: usize, hits: usize) -> Vec<f32> {
        let mut song = Song {
            tempo: 120.0,
            ..Song::default()
        };
        song.parts[usize::from(PAD)] = says("Colors", word).1;
        song.steps[usize::from(PAD)][8] = Some(48);
        let mut rig = Rig::of(song);
        rig.after([RUN, ON], 0.01);
        (0..hits).for_each(|_| rig.hit(PAD));
        rig.after([], 0.99 - 0.1 * hits as f32);
        loudness(&rig.after([], 0.6))
    }
    let (words, _) = says("Colors", 0);
    let picked: Vec<_> = (0..words.len()).map(|word| in_beat(word, 0)).collect();
    // The first hit says the chosen word, and the two after it go on.
    let said = in_beat(0, 3);
    let far: Vec<_> = picked.iter().map(|it| distance(&said, it)).collect();
    let nearest = (0..far.len()).min_by(|a, b| far[*a].total_cmp(&far[*b]));
    assert_eq!(nearest, Some(2), "{far:?}");
}

#[test]
fn a_word_or_list_that_is_chosen_is_the_next_that_is_said() {
    let (words, part) = says("Numbers", 0);
    let mut rig = Rig::new(part);
    rig.after([ON], 0.01);
    (0..3).for_each(|_| rig.hit(PAD));
    rig.after([turn(PAD, 2, 7.5 / words.len() as f32)], 0.01);
    (0..2).for_each(|_| rig.hit(PAD));
    // How it speaks is not what it says.
    rig.after([turn(PAD, 1, 0.9)], 0.01);
    rig.hit(PAD);
    assert_eq!(rig.words(words.len()), [0, 1, 2, 7, 8, 9]);
    let (_, colors) = says("Colors", 4);
    rig.after(
        [Order::Play(Event::Part {
            part: PAD,
            to: colors,
        })],
        0.01,
    );
    rig.hit(PAD);
    assert_eq!(rig.words(7), [4]);
}

#[test]
fn every_part_has_a_place_of_its_own() {
    let (words, part) = says("Numbers", 5);
    let mut rig = Rig::new(part);
    rig.after([ON], 0.01);
    (0..3).for_each(|_| rig.hit(PAD));
    rig.after([key(60, 0.7)], 0.05);
    rig.after([key(64, 0.7)], 0.05);
    let parts: Vec<_> = rig.said.iter().map(|(part, _)| *part).collect();
    assert_eq!(parts, [PAD, PAD, PAD, KEYS, KEYS]);
    assert_eq!(rig.words(words.len()), [5, 6, 7, 5, 6]);
    // The keys play the pad now, and go on where that was.
    rig.after([Order::KeysPlay(PAD), key(67, 0.7)], 0.05);
    assert_eq!(rig.words(words.len()), [8]);
}

#[test]
fn it_begins_again_when_the_song_does_and_goes_back_when_it_is_turned_off() {
    let (words, part) = says("Numbers", 1);
    let begins = [
        RUN,
        Order::RunFrom {
            from: 0,
            place: None,
        },
        Order::Around { place: 0 },
        ON,
    ];
    for begin in begins {
        let mut rig = Rig::new(part);
        rig.after([ON], 0.01);
        (0..3).for_each(|_| rig.hit(PAD));
        rig.after([begin], 0.01);
        (0..2).for_each(|_| rig.hit(PAD));
        rig.after([Order::Stop], 0.01);
        rig.hit(PAD);
        assert_eq!(rig.words(words.len()), [1, 2, 3, 1, 2, 3]);
        rig.after([Order::NextWords(false)], 0.01);
        assert_eq!(rig.parts[usize::from(PAD)], part);
        rig.hit(PAD);
        rig.hit(PAD);
        assert_eq!(rig.words(words.len()), [1, 1]);
    }
}

#[test]
fn a_sound_that_is_only_tried_takes_no_word() {
    let (words, part) = says("Numbers", 1);
    let mut rig = Rig::new(part);
    rig.after([ON], 0.01);
    let once = Order::PlayOnce(Event::NoteOn {
        part: PAD,
        note: 60,
        velocity: 0.7,
    });
    rig.after([once.clone()], 0.05);
    rig.hit(PAD);
    rig.after([once], 0.05);
    rig.hit(PAD);
    assert_eq!(rig.words(words.len()), [1, 1, 1, 2]);
}

#[test]
fn a_pad_that_repeats_goes_on_with_its_words_while_another_sound_is_tried() {
    let (words, part) = says("Numbers", 0);
    let mut rig = Rig::new(part);
    let hit = Order::Hit {
        part: PAD,
        velocity: 0.8,
    };
    rig.after([ON, Order::Repeat(Some(Grid::default())), hit], 0.3);
    let once = Order::PlayOnce(Event::NoteOn {
        part: KEYS,
        note: 60,
        velocity: 0.7,
    });
    rig.after([once], 0.6);
    rig.said.retain(|(part, _)| *part == PAD);
    let said = rig.words(words.len());
    assert!(said.len() >= 6, "{said:?}");
    assert!(
        said.iter().zip(0..).all(|(word, at)| *word == at),
        "{said:?}"
    );
}

#[test]
fn a_chord_says_one_word_also_when_it_is_strummed() {
    let (words, part) = says("Numbers", 0);
    for strum in [Strum::Off, Strum::Slow] {
        let easy = Easy {
            chord: Chord::Simple,
            strum,
            ..Easy::default()
        };
        let mut rig = Rig::with(part, easy);
        rig.after([ON, key(60, 0.8)], 1.0);
        rig.after([key(60, 0.0)], 0.1);
        rig.after([key(65, 0.8)], 1.0);
        assert_eq!(rig.words(words.len()), [0, 0, 0, 1, 1, 1]);
    }
}

#[test]
fn an_arpeggio_and_a_key_that_repeats_say_a_word_with_every_note() {
    let (words, part) = says("Numbers", 0);
    let easy = Easy {
        arpeggio: Arpeggio::Up,
        ..Easy::default()
    };
    let mut rig = Rig::with(part, easy);
    rig.after([ON, key(60, 0.8), key(64, 0.8)], 1.1);
    let walked = rig.words(words.len());
    assert!(walked.len() > 3);
    let wanted: Vec<_> = (0..walked.len()).collect();
    assert_eq!(walked, wanted);

    let mut rig = Rig::new(part);
    let both = [PAD, KEYS].map(|part| Order::Hit {
        part,
        velocity: 0.8,
    });
    let begin = [ON, Order::Repeat(Some(Grid::default()))];
    rig.after(begin.into_iter().chain(both), 0.55);
    // Two parts at the same moment do not take each other's word.
    let said = rig.words(words.len());
    assert!(said.len() >= 8);
    assert!(said.chunks(2).zip(0..).all(|(two, at)| two == [at, at]));
}

#[test]
fn a_chord_that_repeats_says_one_word_each_time() {
    let (words, part) = says("Numbers", 0);
    let easy = Easy {
        chord: Chord::Simple,
        ..Easy::default()
    };
    let mut rig = Rig::with(part, easy);
    rig.after(
        [ON, Order::Repeat(Some(Grid::default())), key(60, 0.8)],
        0.55,
    );
    let said = rig.words(words.len());
    assert!(said.len() >= 12);
    assert!(
        said.chunks(3).zip(0..).all(|(all, at)| all == [at; 3]),
        "{said:?}"
    );
}

#[test]
fn what_says_no_words_is_never_turned() {
    let (_, vowels) = says("Vowels", 0);
    let others = (0..SOUNDS.len()).filter(|sound| *sound != robot());
    let others = others.map(|sound| Part {
        sound: sound as u8,
        knobs: SOUNDS[sound].knobs,
        ..vowels
    });
    for part in others.chain([vowels]) {
        let mut rig = Rig::new(part);
        rig.after([ON], 0.001);
        for _ in 0..2 {
            rig.after(
                [Order::Hit {
                    part: PAD,
                    velocity: 0.8,
                }],
                0.001,
            );
        }
        assert_eq!(rig.parts[usize::from(PAD)], part);
    }
}

#[test]
fn another_song_begins_with_its_own_word() {
    let (words, part) = says("Numbers", 6);
    let mut rig = Rig::new(part);
    rig.after([ON], 0.01);
    (0..3).for_each(|_| rig.hit(PAD));
    let mut song = Song::default();
    song.parts[usize::from(PAD)] = says("Numbers", 2).1;
    rig.parts = song.parts.as_slice().try_into().unwrap();
    rig.after([Order::Open(Arc::new(song))], 0.01);
    (0..2).for_each(|_| rig.hit(PAD));
    assert_eq!(rig.words(words.len()), [6, 7, 8, 2, 3]);
}

#[test]
fn a_song_that_follows_begins_with_its_own_word_too() {
    let (words, part) = says("Numbers", 6);
    let mut rig = Rig::new(part);
    rig.after([ON], 0.01);
    (0..3).for_each(|_| rig.hit(PAD));
    let mut song = Song::default();
    song.parts[usize::from(PAD)] = says("Numbers", 2).1;
    rig.parts = song.parts.as_slice().try_into().unwrap();
    let next = [
        Order::Ready(Some((1, Arc::new(song)))),
        Order::NextSong(true),
    ];
    rig.after(next, 0.01);
    rig.after([Order::Settled(1)], 0.01);
    (0..2).for_each(|_| rig.hit(PAD));
    assert_eq!(rig.words(words.len()), [6, 7, 8, 2, 3]);
}

#[test]
fn a_song_that_plays_can_go_back_to_the_chosen_word() {
    let (words, part) = says("Numbers", 4);
    let mut rig = Rig::new(part);
    rig.after([ON, RUN], 0.01);
    (0..3).for_each(|_| rig.hit(PAD));
    rig.after([Order::ChosenWords], 0.01);
    assert_eq!(rig.parts[usize::from(PAD)], part);
    (0..2).for_each(|_| rig.hit(PAD));
    assert_eq!(rig.words(words.len()), [4, 5, 6, 4, 5]);
}

#[test]
fn a_word_that_turned_by_itself_is_told_with_the_one_that_a_hand_chose() {
    let (_, part) = says("Numbers", 4);
    let knob = |value| Event::Knob {
        part: PAD,
        knob: WORD as u8,
        value,
    };
    let mut deck = Deck::new(RATE, Arc::new(Song::default()), Alone::default());
    let hit = || Order::Hit {
        part: PAD,
        velocity: 0.8,
    };
    let to = Order::Play(Event::Part {
        part: PAD,
        to: part,
    });
    let mut orders = [to, ON, hit(), hit(), hit()].into_iter();
    let mut told = Vec::new();
    deck.fill(
        &mut [0.0; BLOCK],
        1,
        || orders.next(),
        |heard| {
            if let Heard::Turned { event, chosen, .. } = heard {
                told.push((event, chosen));
            }
        },
    );
    let count = says("Numbers", 0).0.len();
    let word = |word: usize| knob((word as f32 + 0.5) / count as f32);
    let chosen = knob(part.knobs[WORD]);
    assert_eq!(told, [(word(5), chosen), (word(6), chosen)]);
}

#[test]
fn after_the_robot_went_on_play_sounds_as_if_nobody_had_touched_it() {
    let song = |word| {
        let mut song = Song {
            tempo: 120.0,
            ..Song::default()
        };
        song.parts[usize::from(PAD)] = says("Colors", word).1;
        song.steps[usize::from(PAD)][0] = Some(48);
        song.steps[usize::from(PAD)][8] = Some(48);
        song
    };
    let mut fresh = Rig::of(song(1));
    let wanted = fresh.after([RUN], 2.0);
    let mut rig = Rig::of(song(1));
    rig.after([RUN, ON], 1.0);
    (0..3).for_each(|_| rig.hit(PAD));
    rig.after([Order::Stop], 12.0);
    let again = rig.after([RUN], 2.0);
    assert!(wanted.iter().any(|x| x.abs() > 0.01));
    assert!(again == wanted, "it says another word, or in another way");
}
