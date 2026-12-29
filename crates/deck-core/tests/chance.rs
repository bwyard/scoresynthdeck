//! How often a step plays. It is never really random: the same song from the same start is always the same, also in
//! its sound file.
#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::cast_precision_loss
)]

use deck_core::{
    Alone, Arrange, BAR, BLOCK, Change, Deck, Extra, Heard, KEYS, Layer, Note, NoteChange, Order,
    Part, SOUNDS, STEP, Song, Span, SpanChange, Speakers, Special, Track, When, first_parts,
    render,
};
use proptest::prelude::*;
use std::sync::Arc;

const RATE: u32 = 48_000;
/// At 240 beats in a minute.
const BAR_BLOCKS: usize = RATE as usize / BLOCK;
/// Its sound has no noise, so it is the same every time.
const PAD: u8 = 0;

fn note(at: i64, note: u8, chance: u8) -> Note {
    Note {
        at,
        length: STEP,
        part: 0,
        note,
        velocity: 0.8,
        voice: first_parts()[0],
        extra: Extra {
            chance,
            ..Extra::default()
        },
    }
}

/// One bar that goes round, with these notes in a layer.
fn layer(notes: &[Note]) -> Song {
    Song {
        tempo: 240.0,
        bars: 1,
        layers: vec![Layer {
            notes: notes.to_vec(),
            ..Layer::default()
        }],
        ..Song::default()
    }
}

fn after(song: Song, changes: impl IntoIterator<Item = Change>) -> Song {
    changes.into_iter().fold(song, Song::changed)
}

fn step(part: u8, step: u8, note: u8) -> Change {
    Change::Step {
        part,
        step,
        note: Some(note),
    }
}

fn rare(part: u8, at: i64, chance: u8) -> Change {
    let how = NoteChange::HitChance { part, at, chance };
    Change::Note { how }
}

fn arrange(how: Arrange) -> Change {
    Change::Arrange { how }
}

fn run(whole: bool) -> Order {
    Order::Run {
        count_in: false,
        whole,
    }
}

/// Which notes the song plays in how many bars, and in which bar.
fn heard(song: &Song, order: Order, bars: usize) -> Vec<(usize, u8)> {
    heard_after(song, vec![order], bars)
}

/// The same after more orders, of which the last one comes first.
fn heard_after(song: &Song, mut orders: Vec<Order>, bars: usize) -> Vec<(usize, u8)> {
    let mut deck = Deck::new(RATE, Arc::new(song.clone()), Alone::default());
    let mut notes = Vec::new();
    for block in 0..bars * BAR_BLOCKS {
        deck.fill(
            &mut [0.0; BLOCK],
            1,
            || orders.pop(),
            |what| {
                if let Heard::Loop { note, .. } = what {
                    // What begins on a bar begins in the piece before it.
                    notes.push(((block + 1) / BAR_BLOCKS, note));
                }
            },
        );
    }
    notes
}

fn bars_with(all: &[(usize, u8)], note: u8) -> Vec<usize> {
    let mine = all.iter().filter(|(_, other)| *other == note);
    mine.map(|(bar, _)| *bar).collect()
}

fn sound(song: &Song, times: u16) -> Vec<f32> {
    render(&Arc::new(song.clone()), RATE, times)
}

fn special(song: &Song) -> Vec<(u8, i64, u8)> {
    let all = song.special.iter();
    all.map(|it| (it.part, it.at, it.extra.chance)).collect()
}

#[test]
fn a_note_plays_as_often_as_it_says() {
    const BARS: usize = 200;
    for chance in [1, 25, 50, 75, 99] {
        let written = layer(&[note(STEP, 60, chance)]);
        let in_beat = after(layer(&[]), [step(PAD, 1, 60), rare(PAD, STEP, chance)]);
        for song in [written, in_beat] {
            let count = heard(&song, run(false), BARS).len() as f64;
            let wanted = f64::from(chance) / 100.0 * BARS as f64;
            assert!((count - wanted).abs() < 22.0, "{chance}: {count}");
        }
    }
    let always = layer(&[note(STEP, 60, 100)]);
    assert_eq!(heard(&always, run(false), BARS).len(), BARS);
}

#[test]
fn it_plays_in_the_same_bars_forever() {
    // When this fails, songs that somebody saved sound different from now on.
    let song = layer(&[note(0, 60, 50)]);
    let bars = bars_with(&heard(&song, run(false), 24), 60);
    assert_eq!(bars, KNOWN);
}
const KNOWN: [usize; 9] = [0, 1, 2, 12, 15, 17, 18, 19, 23];

#[test]
fn it_is_the_same_every_time_and_in_the_sound_file() {
    let song = after(
        layer(&[note(0, 60, 50), note(2 * STEP, 64, 25), note(STEP, 67, 75)]),
        [step(PAD, 4, 48), rare(PAD, 4 * STEP, 50)],
    );
    assert_eq!(heard(&song, run(false), 16), heard(&song, run(false), 16));
    assert!(sound(&song, 8) == sound(&song, 8), "another sound");
    // Every bar of the file is as if only the notes that were heard were written there.
    let played = heard(&song, run(false), 8);
    assert!(played.len() > 8 && played.len() < 32, "{played:?}");
    let mut only = layer(&[]);
    only.bars = 8;
    only.layers[0].notes = (0_i64..8)
        .flat_map(|bar| [(0, 60), (STEP, 67), (2 * STEP, 64)].map(|(at, key)| (bar, at, key)))
        .filter(|(bar, _, key)| played.contains(&(usize::try_from(*bar).unwrap(), *key)))
        .map(|(bar, at, key)| note(bar * BAR + at, key, 100))
        .collect();
    let beat = (0_u8..8).filter(|bar| played.contains(&(usize::from(*bar), 48)));
    only.layers.push(Layer {
        notes: beat
            .map(|bar| Note {
                length: STEP * 9 / 10,
                ..note(i64::from(bar) * BAR + 4 * STEP, 48, 100)
            })
            .collect(),
        output: only.mix.beat,
        ..Layer::default()
    });
    let (file, wanted) = (sound(&song, 8), sound(&only, 1));
    let far = file
        .iter()
        .zip(&wanted)
        .map(|(one, other)| (one - other).abs());
    assert!(far.fold(0.0, f32::max) < 1e-4);
}

#[test]
fn a_chord_plays_whole_or_not_at_all_and_other_steps_and_sounds_go_their_own_way() {
    let organ = Note {
        voice: deck_core::Part {
            sound: 9,
            ..first_parts()[0]
        },
        ..note(0, 50, 50)
    };
    let song = after(
        layer(&[
            note(0, 60, 50),
            note(0, 64, 50),
            note(0, 67, 25),
            note(STEP, 72, 50),
        ]),
        [
            step(3, 0, 40),
            rare(3, 0, 50),
            step(4, 0, 41),
            rare(4, 0, 50),
        ],
    );
    let all = heard(&song, run(false), 200);
    let of = |key| bars_with(&all, key);
    assert_eq!(of(60), of(64));
    // What plays less often plays only together with the rest.
    assert!(of(67).iter().all(|bar| of(60).contains(bar)));
    for other in [72, 40] {
        let both = of(60).iter().filter(|bar| of(other).contains(bar)).count();
        assert!((30..70).contains(&both), "{other}: {both}");
    }
    // Two pads do not wait for each other either.
    let both = of(40).iter().filter(|bar| of(41).contains(bar)).count();
    assert!((30..70).contains(&both), "two pads: {both}");
    let with_organ = layer(&[note(0, 60, 50), organ]);
    // Its sound is not the one of the keys now, so only what is heard tells.
    let without = after(
        with_organ.clone(),
        [Change::Note {
            how: NoteChange::Remove { layer: 0, index: 1 },
        }],
    );
    assert_ne!(sound(&with_organ, 8), sound(&without, 8));
}

#[test]
fn a_place_sounds_the_same_from_wherever_the_song_begins() {
    let song = after(
        layer(&[note(0, 60, 50), note(STEP * 4, 62, 50)]),
        [
            arrange(Arrange::Times { place: 0, times: 6 }),
            arrange(Arrange::Again { section: 0 }),
            arrange(Arrange::Times { place: 1, times: 6 }),
        ],
    );
    let whole = heard(&song, run(true), 12);
    let since = |from: usize| -> Vec<_> {
        let rest = whole.iter().filter(|(bar, _)| *bar >= from);
        rest.map(|(bar, key)| (bar - from, *key)).collect()
    };
    let second = Order::RunFrom {
        from: 0,
        place: Some(1),
    };
    assert_eq!(heard(&song, second, 6), since(6));
    let later = Order::RunFrom {
        from: 0,
        place: Some(0),
    };
    assert_eq!(heard(&song, later, 12), whole);
    // Around the end of the first place come its last two bars and the first two of the next one.
    let around = heard(&song, Order::Around { place: 0 }, 4);
    let wanted: Vec<_> = since(4).into_iter().filter(|(bar, _)| *bar < 4).collect();
    assert_eq!(around, wanted);
    // The same part in another place is not the same again.
    assert_ne!(
        since(6),
        since(0)
            .into_iter()
            .filter(|(bar, _)| *bar < 6)
            .collect::<Vec<_>>()
    );
}

#[test]
fn the_files_of_the_layers_have_the_same_notes_as_the_song() {
    let mut song = after(
        layer(&[note(0, 60, 50), note(STEP * 3, 62, 50)]),
        [step(PAD, 0, 48), rare(PAD, 0, 50)],
    );
    song.layers.push(Layer {
        notes: vec![note(STEP * 6, 72, 33)],
        when: When::Always,
        ..Layer::default()
    });
    let stems = song.stems();
    assert_eq!(stems.len(), 3);
    let whole = heard(&song, run(false), 16);
    let mut apart: Vec<_> = stems
        .iter()
        .flat_map(|stem| heard(&stem.song, run(false), 16))
        .collect();
    let mut whole_sorted = whole;
    whole_sorted.sort_unstable();
    apart.sort_unstable();
    assert_eq!(apart, whole_sorted);
}

#[test]
fn alone_a_layer_plays_the_same_notes() {
    let mut song = layer(&[note(0, 60, 50)]);
    song.layers.push(Layer {
        notes: vec![note(STEP, 72, 100)],
        ..Layer::default()
    });
    let all = heard(&song, run(false), 16);
    let only = Order::Only(Some(Track::Layer { layer: 0 }));
    let alone = heard_after(&song, vec![only, run(false)], 16);
    assert!(all.len() > alone.len() && !alone.is_empty());
    assert_eq!(bars_with(&all, 60), bars_with(&alone, 60));
}

#[test]
fn in_the_beat_it_stays_with_its_step_and_goes_with_it() {
    let song = after(
        Song::default(),
        [
            step(3, 0, 40),
            step(3, 4, 41),
            Change::Hit {
                part: 3,
                at: 160,
                note: Some(42),
            },
            rare(3, 0, 50),
            rare(3, 160, 25),
        ],
    );
    assert_eq!(special(&song), [(3, 0, 50), (3, 160, 25)]);
    assert!(song.is_sound() && song.has_extras());
    // Another note on the same step plays as often.
    assert_eq!(
        special(&after(song.clone(), [step(3, 0, 45)])),
        special(&song)
    );
    let moved = NoteChange::MoveHit {
        part: 3,
        from: 0,
        to: 80,
    };
    let moved = after(song.clone(), [Change::Note { how: moved }]);
    assert_eq!(special(&moved), [(3, 80, 50), (3, 160, 25)]);
    // Taken away, it takes that along. A new note there always plays.
    let gone = Change::Step {
        part: 3,
        step: 0,
        note: None,
    };
    let new = after(song.clone(), [gone, step(3, 0, 40)]);
    assert_eq!(special(&new), [(3, 160, 25)]);
    let gone = Change::Hit {
        part: 3,
        at: 160,
        note: None,
    };
    assert_eq!(special(&after(song.clone(), [gone])), [(3, 0, 50)]);
    // Without a note there is nothing to say, and always is nothing special.
    let wrong = [rare(3, STEP, 50), rare(3, 7, 50), rare(30, 0, 50)];
    assert_eq!(after(song.clone(), wrong), song);
    let always = after(song.clone(), [rare(3, 0, 100), rare(3, 160, 200)]);
    assert!(always.special.is_empty() && !always.has_extras());
    assert_eq!(special(&after(song.clone(), [rare(3, 0, 0)]))[0], (3, 0, 1));
    assert_eq!(after(song, [Change::Clear]).special, []);
}

#[test]
fn it_is_copied_pasted_kept_and_changed_together_with_its_note() {
    let track = Track::Beat { part: 3 };
    let song = after(
        Song::default(),
        [step(3, 0, 40), step(3, 1, 41), rare(3, STEP, 50)],
    );
    let span = Span {
        track,
        from: 0,
        to: 4 * STEP,
    };
    let twice = song.clone().pasted(&song.copied(span), track, 8 * STEP);
    assert_eq!(special(&twice), [(3, STEP, 50), (3, 9 * STEP, 50)]);
    let higher = Change::Notes {
        how: SpanChange::Higher { span, by: 2 },
    };
    assert_eq!(special(&after(song.clone(), [higher])), special(&song));
    let less = Change::Notes {
        how: SpanChange::TakeAway { span },
    };
    assert_eq!(after(song.clone(), [less]).special, []);
    let (_, kept) = song.kept(None).unwrap();
    let chances: Vec<_> = kept.layers[0]
        .notes
        .iter()
        .map(|it| it.extra.chance)
        .collect();
    assert_eq!(chances, [100, 50]);
    let in_layer = Track::Layer { layer: 0 };
    let pasted = layer(&[]).pasted(&song.copied(span), in_layer, 0);
    let chances: Vec<_> = pasted.layers[0]
        .notes
        .iter()
        .map(|it| it.extra.chance)
        .collect();
    assert_eq!(chances, [100, 50]);
}

#[test]
fn every_part_has_its_own_and_one_that_is_different_in_one_place_follows_the_others() {
    let song = after(
        Song::default(),
        [
            step(3, 0, 40),
            step(5, 0, 41),
            arrange(Arrange::Again { section: 0 }),
            arrange(Arrange::Here { place: 1 }),
            rare(3, 0, 50),
        ],
    );
    assert!(song.is_different(None) && song.has_extras());
    let usual = after(song, [arrange(Arrange::Open { section: 0 })]);
    assert_eq!(usual.special, []);
    // It is found in a part that is not open too.
    assert!(usual.has_extras());
    let changed = after(usual.clone(), [rare(3, 0, 25), rare(5, 0, 25)]).followed_from(&usual);
    let here = after(changed, [arrange(Arrange::Open { section: 1 })]);
    assert_eq!(special(&here), [(3, 0, 50), (5, 0, 25)]);
    let copy = after(here.clone(), [arrange(Arrange::Copy)]);
    assert_eq!(special(&copy), special(&here));
}

#[test]
fn a_note_of_a_layer_changes_its_chance_and_a_double_one_plays_as_often_as_the_other() {
    let chance = |layer, index, chance| Change::Note {
        how: NoteChange::Chance {
            layer,
            index,
            chance,
        },
    };
    let song = layer(&[note(0, 60, 100), note(STEP, 62, 100)]);
    let changed = after(song.clone(), [chance(0, 1, 50)]);
    let chances = |song: &Song| -> Vec<u8> {
        let notes = song.layers[0].notes.iter();
        notes.map(|it| it.extra.chance).collect()
    };
    assert_eq!(chances(&changed), [100, 50]);
    assert!(changed.has_extras() && changed.is_sound() && !song.has_extras());
    assert_eq!(
        after(song.clone(), [chance(0, 2, 50), chance(1, 0, 50)]),
        song
    );
    assert_eq!(
        chances(&after(song, [chance(0, 0, 0), chance(0, 1, 255)])),
        [1, 100]
    );
    let twice = deck_core::with_once(vec![note(0, 60, 25)], note(0, 60, 75));
    assert_eq!(twice[0].extra.chance, 75);
}

#[test]
fn a_file_with_a_chance_that_can_not_be_is_not_opened() {
    let good = after(Song::default(), [step(3, 0, 40), step(3, 1, 40)]);
    let with = |all: &[(u8, i64, u8)]| Song {
        special: (all.iter())
            .map(|(part, at, chance)| Special {
                part: *part,
                at: *at,
                extra: Extra {
                    chance: *chance,
                    ..Extra::default()
                },
            })
            .collect(),
        ..good.clone()
    };
    assert!(with(&[(3, 0, 50), (3, STEP, 1)]).is_sound());
    let wrong: [&[(u8, i64, u8)]; 6] = [
        &[(3, 0, 0)],
        &[(3, 0, 100)],
        &[(17, 0, 50)],
        &[(3, 7, 50)],
        &[(3, 0, 50), (3, 0, 50)],
        &[(3, STEP, 50), (3, 0, 50)],
    ];
    for all in wrong {
        assert!(!with(all).is_sound(), "{all:?}");
    }
    assert!(!layer(&[note(0, 60, 0)]).is_sound());
    assert!(!layer(&[note(0, 60, 101)]).is_sound());
}

#[test]
fn a_note_of_a_layer_gets_the_sound_that_a_pad_has_now() {
    let song = layer(&[note(0, 60, 50), note(STEP, 62, 100)]);
    let how = NoteChange::Sound {
        layer: 0,
        index: 0,
        part: 3,
    };
    assert!(how.is_turn(&song) && how.goes_on_from(how));
    let changed = after(song.clone(), [Change::Note { how }]);
    let [first, second] = changed.layers[0].notes[..] else {
        panic!("another number of notes");
    };
    let pad = song.parts[3];
    assert_eq!((first.part, first.voice), (3, pad));
    assert_eq!((first.at, first.extra.chance), (0, 50));
    assert_eq!(second, song.layers[0].notes[1]);
    assert_eq!(changed.changed_note(how), Some(first));
    assert!(changed.is_sound());
    assert_ne!(pad.sound, song.parts[0].sound);
    // It sounds as if the pad had played it, and stays that way when the pad gets another sound.
    let hit = Note {
        part: 3,
        voice: pad,
        note: pad.note,
        ..song.layers[0].notes[0]
    };
    let played = |note| Note {
        extra: Extra::default(),
        ..note
    };
    assert_ne!(pad.note, 60);
    assert_eq!(played(first), played(hit));
    for (layer, index, part) in [(0, 9, 3), (9, 0, 3), (0, 0, 17)] {
        let how = NoteChange::Sound { layer, index, part };
        assert_eq!(after(song.clone(), [Change::Note { how }]), song);
    }
}

fn with_sound(song: &Song, index: usize, part: u8) -> Song {
    let how = NoteChange::Sound {
        layer: 0,
        index,
        part,
    };
    after(song.clone(), [Change::Note { how }])
}

fn places(song: &Song) -> Vec<f32> {
    let notes = song.layers[0].notes.iter();
    notes.map(|note| note.voice.strip.place).collect()
}

/// A pad with a place of its own is heard from there, and the other notes of the layer from where they were.
#[test]
fn a_note_that_gets_the_sound_of_a_pad_is_heard_from_the_place_of_that_pad() {
    let mut song = layer(&[note(0, 60, 100), note(STEP, 62, 100)]);
    song.layers[0].output.speakers = Speakers::Left;
    song.parts[3].strip.place = 0.8;
    let changed = with_sound(&song, 0, 3);
    assert!(changed.is_sound());
    assert_eq!(places(&changed), [0.8, 0.0]);
    assert_eq!(changed.layers[0].output.speakers, Speakers::Both);
    // The keys have no place of their own, so it is that of their speakers.
    song.mix.keys.speakers = Speakers::Right;
    let keys = after(with_sound(&song, 0, 3), []);
    assert_eq!(places(&with_sound(&keys, 0, KEYS)), [1.0, 0.0]);
    // Without any place of its own, a layer stays on its side.
    let plain = with_sound(&song, 0, 4);
    assert_eq!(places(&plain), [0.5, 0.5]);
    assert_eq!(plain.layers[0].output.speakers, Speakers::Left);
    // A note that is not there changes nothing.
    assert_eq!(with_sound(&song, 9, 3), song);
}

/// Notes of split layers take turns. One that does not play now must not change the turn of another.
#[test]
fn a_layer_with_chances_sounds_the_same_after_it_was_split() {
    let chord = |at: i64| {
        let of = move |part: u8, key, chance| Note {
            part,
            voice: first_parts()[usize::from(part)],
            ..note(at, key, chance)
        };
        [of(0, 60, 50), of(3, 40, 30), of(0, 64, 70), of(4, 42, 60)]
    };
    let song = layer(&[chord(0), chord(STEP * 3)].concat());
    let split = after(song.clone(), [Change::Split { layer: 0 }]);
    assert!(split.has_layers_together() && split.layers.len() == 3);
    let played = heard(&song, run(false), 24);
    assert!(
        played.len() > 40 && played.len() < 24 * 7,
        "{}",
        played.len()
    );
    assert_eq!(heard(&split, run(false), 24), played);
    assert!(sound(&split, 6) == sound(&song, 6), "it sounds different");
}

/// The next word of a robot voice and the pitch wheel are for what a hand plays, and not for a note that has the
/// same sound as its own.
#[test]
fn a_note_with_the_sound_of_a_pad_keeps_its_word_and_its_pitch() {
    let robot = SOUNDS.iter().position(|sound| sound.name == "Robot voice");
    let robot = robot.unwrap();
    let mut song = layer(&[note(0, 60, 100)]);
    let voice = Part {
        sound: u8::try_from(robot).unwrap(),
        knobs: [0.7, 0.5, 0.1, 0.4],
        ..song.parts[3]
    };
    song.parts[3] = voice;
    let mut song = with_sound(&song, 0, 3);
    assert_eq!(song.layers[0].notes[0].voice, voice);
    // Only the note is heard, and not the hits that choose the next word.
    song.parts[3].volume = 0.0;
    let song = Arc::new(song);
    let played = |orders: Vec<Order>| {
        let mut deck = Deck::new(RATE, Arc::clone(&song), Alone::default());
        let mut words = 0;
        let mut orders = orders.into_iter();
        let mut all = vec![0.0; RATE as usize * 3];
        deck.fill(
            &mut all,
            1,
            || orders.next(),
            |what| {
                words += usize::from(matches!(what, Heard::Turned { .. }));
            },
        );
        (all, words)
    };
    let hit = Order::Hit {
        part: 3,
        velocity: 0.9,
    };
    let start = [Order::Click(false), Order::KeysPlay(3)];
    let hits = [hit.clone(), hit.clone(), hit];
    let with =
        |more: Vec<Order>| played([&start[..], &more[..], &hits[..], &[run(false)]].concat());
    let (calm, _) = with(vec![]);
    let (turned, words) = with(vec![Order::NextWords(true), Order::Bend(2.0)]);
    assert!(calm.iter().any(|x| x.abs() > 0.01));
    assert!(words > 1, "it always says the same word");
    assert!(turned == calm, "the note changes");
}

/// The pitch of the first note after it got the sound of these parts, one after the other.
fn pitch_after(song: &Song, parts: &[u8]) -> u8 {
    let sounds = parts.iter().map(|part| Change::Note {
        how: NoteChange::Sound {
            layer: 0,
            index: 0,
            part: *part,
        },
    });
    let changed = after(song.clone(), sounds);
    assert!(changed.is_sound());
    changed.layers[0].notes[0].note
}

#[test]
fn a_note_of_the_piano_plays_the_note_of_the_pad_and_gets_its_own_back() {
    let song = layer(&[note(0, 60, 50)]);
    let own = |pad: usize| song.parts[pad].note;
    assert_eq!(pitch_after(&song, &[3]), own(3));
    assert_eq!(pitch_after(&song, &[3, 5]), own(5));
    assert_eq!(pitch_after(&song, &[3, 5, 0]), 60);
    let all: Vec<u8> = (1..17).chain([0]).collect();
    assert_eq!(pitch_after(&song, &all), 60);
    // What a hand turns in between stays turned.
    let how = NoteChange::Sound {
        layer: 0,
        index: 0,
        part: 3,
    };
    let higher = NoteChange::Pitch {
        layer: 0,
        index: 0,
        note: own(3) + 2,
    };
    let rarer = NoteChange::Chance {
        layer: 0,
        index: 0,
        chance: 25,
    };
    let changes = [how, higher, rarer].map(|how| Change::Note { how });
    let turned = after(song.clone(), changes);
    assert_eq!(pitch_after(&turned, &[3]), own(3) + 2);
    assert_eq!(pitch_after(&turned, &[0]), 62);
}

#[test]
fn a_hit_of_a_pad_goes_to_the_note_of_another_pad_and_a_tune_stays() {
    let mut song = layer(&[note(0, 60, 100)]);
    let voice = Part {
        note: 40,
        ..song.parts[3]
    };
    let play = |at, song: &mut Song| {
        song.layers[0].notes[0] = Note {
            part: 3,
            voice,
            note: at,
            ..note(0, 60, 100)
        };
    };
    play(40, &mut song);
    let other = song.parts[5].note;
    assert_eq!(pitch_after(&song, &[5]), other);
    assert_eq!(pitch_after(&song, &[5, 0]), 40);
    play(52, &mut song);
    assert_eq!(pitch_after(&song, &[5]), 52);
    assert_eq!(pitch_after(&song, &[5, 0]), 52);
}

proptest! {
    /// Whatever sounds a note gets, the song can be opened again, and the piano has the old pitch.
    #[test]
    fn a_note_can_always_go_back_to_the_piano(
        key in 0_u8..128,
        parts in prop::collection::vec(0_u8..17, 0..12),
        own in 0_u8..128,
    ) {
        let mut song = layer(&[note(0, key, 100)]);
        song.parts[4].note = own;
        let back: Vec<_> = parts.iter().copied().chain([0]).collect();
        pitch_after(&song, &parts);
        prop_assert_eq!(pitch_after(&song, &back), key);
    }

    /// Whatever is done, the song can be opened again, and nothing is special where nothing is.
    #[test]
    fn whatever_is_touched_the_song_can_be_opened_again(
        touched in prop::collection::vec((0_u8..18, 0_i64..52, prop::option::of(0_u8..130), 0_u8..=255, 0_i64..52), 0..40),
    ) {
        let changes = touched.iter().flat_map(|(part, at, note, chance, to)| {
            let (part, at) = (*part, at * 80);
            let how = NoteChange::MoveHit { part, from: at, to: to * 80 };
            [Change::Hit { part, at, note: *note }, rare(part, at, *chance), Change::Note { how }]
        });
        let song = after(Song::default(), changes);
        prop_assert!(song.is_sound());
        for it in &song.special {
            let step = song.steps[usize::from(it.part)][(it.at / STEP) as usize];
            let is_there = if it.at % STEP == 0 {
                step.is_some()
            } else {
                song.between.iter().any(|hit| (hit.part, hit.at) == (it.part, it.at))
            };
            prop_assert!(is_there);
        }
        let emptied = touched.iter().flat_map(|(part, ..)| {
            (0..48).map(|at| Change::Hit { part: *part, at: at * 80, note: None })
        });
        prop_assert!(after(song, emptied).special.is_empty());
    }
}
