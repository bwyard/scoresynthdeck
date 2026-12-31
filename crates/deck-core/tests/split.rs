//! Splitting a layer by sound. Nobody may hear that it was done.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use deck_core::{
    Alone, Arrange, BAR, BEAT, BLOCK, Change, Deck, GROUPS, Group, KEYS, Layer, Line, Note,
    NoteChange, Order, Output, Part, Play, Point, Preset, SAMPLE, STEP, Sample, Song, SoundGroup,
    Speakers, Strip, Take, Wave, When, first_parts, name_of, render_sides,
};
use proptest::prelude::*;
use std::collections::BTreeSet;
use std::sync::Arc;

const RATE: u32 = 48_000;
const PAD: u8 = 1;

fn preset(name: &str) -> &'static Preset {
    let mut presets = GROUPS.iter().flat_map(Group::presets);
    presets.find(|preset| preset.name == name).unwrap()
}

/// What a ready-made sound plays on the keys or a pad.
fn voice(name: &str) -> Part {
    let Preset {
        sound,
        knobs,
        shape,
        ..
    } = *preset(name);
    Part {
        sound,
        knobs,
        shape,
        ..first_parts()[0]
    }
}

fn note(at: i64, (part, voice): (u8, Part), note: u8) -> Note {
    Note {
        at,
        length: STEP,
        part,
        note,
        velocity: 0.8,
        voice,
        extra: deck_core::Extra::default(),
    }
}

fn song(notes: Vec<Note>) -> Song {
    Song {
        tempo: 240.0,
        bars: 1,
        layers: vec![Layer {
            notes,
            ..Layer::default()
        }],
        ..Song::default()
    }
}

fn split(song: &Song, layer: usize) -> Song {
    song.clone().changed(Change::Split { layer })
}

fn bits(song: &Song, times: u16) -> Vec<u32> {
    let sound = render_sides(&Arc::new(song.clone()), RATE, times);
    sound.into_iter().map(f32::to_bits).collect()
}

/// Where they begin to be different, which is never when all is well.
fn differ(one: &[u32], other: &[u32]) -> Option<usize> {
    let shorter = (one.len() != other.len()).then_some(one.len().min(other.len()));
    let at = one.iter().zip(other).position(|(one, other)| one != other);
    at.or(shorter)
}

fn names(song: &Song) -> Vec<String> {
    let names = song.layers.iter().map(|layer| {
        let sounds: Vec<_> = layer.sounds(&song.samples).into_iter().collect();
        sounds.join(", ")
    });
    names.collect()
}

fn kinds(song: &Song) -> Vec<BTreeSet<&'static str>> {
    let names = |layer: &Layer| layer.notes.iter().map(|it| name_of(&it.voice)).collect();
    song.layers.iter().map(names).collect()
}

/// Eleven sounds that were picked for the keys one after the other, and two pads. None has noise in it, because that
/// is different every time.
const PICKED: [&str; 11] = [
    "Kick",
    "Deep kick",
    "Machine kick",
    "Cowbell",
    "Grand piano",
    "Marimba",
    "Big bass",
    "Smooth bass",
    "Velvet pad",
    "Happy chord",
    "Laser",
];

/// A song that somebody clicked together: 80 notes and 13 sounds in one layer. Some begin at the same moment, and
/// were not played in the order in which their sounds are first heard.
fn clicked() -> Song {
    let own = first_parts();
    let sounds: Vec<(u8, Part)> = PICKED
        .iter()
        .map(|name| (KEYS, voice(name)))
        .chain([(PAD, own[1]), (7, own[7])])
        .collect();
    let notes = (0..80_i64).map(|nth| {
        let sound = sounds[(nth as usize * 5) % sounds.len()];
        let at = (nth * 7 * STEP / 2) % (4 * BAR);
        Note {
            length: STEP * (1 + nth % 9),
            velocity: 0.4 + (nth % 5) as f32 * 0.1,
            ..note(at, sound, 36 + (nth * 5 % 40) as u8)
        }
    });
    let layer = Layer {
        volume: 0.7,
        output: Output {
            group: SoundGroup::One,
            speakers: Speakers::Left,
        },
        strip: Strip {
            place: 0.3,
            echo: 0.4,
            reverb: 0.2,
            ..Strip::default()
        },
        ..Layer::default()
    };
    Song {
        bars: 4,
        layers: vec![Layer {
            notes: notes.collect(),
            ..layer
        }],
        ..song(Vec::new())
    }
    .changed(Change::Swing { amount: 0.4 })
}

#[test]
fn a_song_of_many_sounds_in_one_layer_is_heard_as_before_to_the_last_bit() {
    let before = clicked();
    let after = split(&before, 0);
    assert_eq!((before.layers.len(), before.layers[0].notes.len()), (1, 80));
    assert_eq!(after.layers.len(), 13);
    assert!(after.is_sound());
    assert!(kinds(&after).iter().all(|names| names.len() == 1));
    assert_eq!(
        after.layers.iter().map(|it| it.notes.len()).sum::<usize>(),
        80
    );
    let first = |layer: &Layer| layer.notes.iter().map(|it| it.at).min();
    let firsts: Vec<_> = after.layers.iter().map(first).collect();
    assert!(firsts.is_sorted(), "{firsts:?}");
    assert_eq!(differ(&bits(&before, 2), &bits(&after, 2)), None);
}

#[test]
fn every_new_layer_is_as_the_old_one_was() {
    let old = Layer {
        muted: true,
        volume: 1.3,
        output: Output {
            group: SoundGroup::One,
            speakers: Speakers::Right,
        },
        bars: Some(1),
        when: When::LastBar,
        ..song(vec![
            note(0, (KEYS, voice("Kick")), 40),
            note(STEP, (KEYS, voice("Snare")), 40),
        ])
        .layers[0]
            .clone()
    };
    let other = song(vec![note(0, (KEYS, voice("Kick")), 50)]).layers[0].clone();
    let before = Song {
        bars: 2,
        layers: vec![other.clone(), old.clone(), other.clone()],
        ..Song::default()
    };
    let after = split(&before, 1);
    let of = |at: usize| Layer {
        notes: vec![old.notes[at]],
        ..old.clone()
    };
    assert_eq!(after.layers, [other.clone(), of(0), of(1), other]);
    assert_eq!(after.parts, before.parts);
}

fn turned(name: &str, brightness: f32) -> Part {
    let voice = voice(name);
    let [first, _, third, fourth] = voice.knobs;
    Part {
        knobs: [first, brightness, third, fourth],
        ..voice
    }
}

fn keys(voices: &[Part]) -> Song {
    let notes = (0..).zip(voices);
    song(
        notes
            .map(|(nth, voice)| note(nth * STEP, (KEYS, *voice), 40))
            .collect(),
    )
}

#[test]
fn hats_of_one_synth_are_two_sounds_and_a_knob_that_is_turned_makes_no_new_one() {
    let [closed, open] = ["Closed hat", "Open hat"].map(voice);
    assert_eq!(closed.sound, open.sound);
    let hats = keys(&[
        closed,
        open,
        turned("Open hat", 0.31),
        closed,
        turned("Closed hat", 0.32),
        turned("Closed hat", 0.33),
    ]);
    let after = split(&hats, 0);
    let times = |layer: &Layer| {
        layer
            .notes
            .iter()
            .map(|it| it.at / STEP)
            .collect::<Vec<_>>()
    };
    let layers: Vec<_> = after.layers.iter().map(times).collect();
    assert_eq!(layers, [vec![0, 3, 4, 5], vec![1, 2]]);
    // Only a knob was turned, so there is nothing to split.
    let one = keys(&[
        closed,
        turned("Closed hat", 0.31),
        turned("Closed hat", 0.9),
    ]);
    assert!(!one.layers[0].can_split());
    assert_eq!(split(&one, 0), one);
}

#[test]
fn the_same_sound_on_two_pads_gets_two_layers_and_so_does_every_piece_of_a_sample() {
    let own = first_parts()[1];
    let pads = song(vec![note(0, (3, own), 40), note(0, (2, own), 40)]);
    let after = split(&pads, 0);
    let parts: Vec<_> = after.layers.iter().map(|it| it.notes[0].part).collect();
    assert_eq!(parts, [3, 2]);
    assert_eq!(names(&after)[0], names(&after)[1]);
    let piece = |piece| Part {
        sound: SAMPLE,
        sample: Some(deck_core::Cut {
            id: 7,
            root: 60,
            fine: 0.0,
            play: Play::default(),
            backwards: false,
            piece,
        }),
        ..own
    };
    let sample = Sample {
        id: 7,
        name: "Tone".into(),
        wave: Arc::new(Wave::new(RATE, vec![0.1; 4800])),
        is_changed: false,
    };
    let pieces = Song {
        samples: vec![sample],
        ..keys(&[piece(1), piece(2), piece(1)])
    };
    let after = split(&pieces, 0);
    assert!(pieces.is_sound() && after.is_sound());
    assert_eq!(names(&after), ["Tone 1", "Tone 2"]);
    assert_eq!(differ(&bits(&pieces, 1), &bits(&after, 1)), None);
}

fn line() -> Line {
    let point = |at| Point {
        at,
        pitch: 60.0,
        volume: 0.5,
    };
    Line::drawn(&[point(0), point(BEAT)], BAR).unwrap()
}

fn take() -> Take {
    Take {
        id: 1,
        ticks: BAR,
        sample_rate: RATE,
        sound: (0..RATE as i16)
            .map(|x| f32::from(x % 100) / 200.0)
            .collect(),
    }
}

#[test]
fn what_the_microphone_and_the_theremin_have_stays_together_and_is_not_lost() {
    let sung = Layer {
        take: Some(take()),
        ..Layer::default()
    };
    for layer in [
        Layer::default(),
        sung.clone(),
        Layer::default().with_line(line()),
        Layer {
            take: Some(take()),
            ..Layer::default().with_line(line())
        },
    ] {
        let before = Song {
            layers: vec![layer.clone()],
            ..song(Vec::new())
        };
        assert!(!layer.can_split());
        assert_eq!(split(&before, 0), before);
        assert_eq!(split(&before, 1), before);
    }
    let both = keys(&[voice("Kick"), voice("Marimba")]).layers[0].clone();
    let before = Song {
        layers: vec![
            sung,
            Layer {
                take: Some(take()),
                ..both.with_line(line())
            },
        ],
        ..song(Vec::new())
    };
    let after = split(&before, 1);
    assert_eq!(
        names(&after),
        ["Microphone", "Kick", "Marimba", "Microphone, Theremin"]
    );
    assert_eq!(differ(&bits(&before, 2), &bits(&after, 2)), None);
}

#[test]
fn a_synth_that_plays_one_note_at_a_time_still_does_when_two_of_its_sounds_are_split() {
    let bass = |at, name, key| Note {
        length: BEAT,
        ..note(at, (KEYS, voice(name)), key)
    };
    let before = song(vec![
        bass(0, "Sliding bass", 36),
        bass(3 * STEP, "Singing solo", 48),
        bass(6 * STEP, "Sliding bass", 40),
    ]);
    let after = split(&before, 0);
    assert_eq!(
        kinds(&after),
        [["Sliding bass"], ["Singing solo"]].map(BTreeSet::from)
    );
    assert_eq!(differ(&bits(&before, 2), &bits(&after, 2)), None);
    // Another layer with such a sound has a voice of its own, as before.
    let two = Song {
        layers: vec![
            song(vec![bass(0, "Sliding bass", 36)]).layers[0].clone(),
            song(vec![bass(3 * STEP, "Singing solo", 48)]).layers[0].clone(),
        ],
        ..before
    };
    assert_ne!(differ(&bits(&two, 2), &bits(&after, 2)), None);
}

#[test]
fn the_files_of_the_layers_are_still_the_whole_song_when_they_end_each_others_notes() {
    let solo = |at, name, key| Note {
        length: BAR - at,
        ..note(at, (KEYS, voice(name)), key)
    };
    let mut before = song(vec![
        solo(0, "Sliding bass", 36),
        solo(3 * STEP, "Singing solo", 48),
        solo(6 * STEP, "Sliding bass", 40),
        solo(9 * STEP, "Singing solo", 52),
    ]);
    before.layers[0].volume = 0.2;
    let after = split(&before, 0);
    let stems = after.stems();
    assert_eq!(stems.len(), 2);
    let whole = render_sides(&Arc::new(after), RATE, 1);
    let files: Vec<_> = stems
        .into_iter()
        .map(|stem| render_sides(&Arc::new(stem.song), RATE, 1))
        .collect();
    assert!(files.iter().all(|file| file.len() == whole.len()));
    let strength = |sound: &[f32]| sound.iter().map(|x| x * x).sum::<f32>().sqrt();
    let apart: Vec<_> = (0..whole.len())
        .map(|at| files.iter().map(|file| file[at]).sum::<f32>() - whole[at])
        .collect();
    assert!(files.iter().all(|file| strength(file) > 0.0));
    assert!(strength(&apart) < strength(&whole) * 0.01);
}

#[test]
fn a_recording_behind_many_sounds_is_heard_as_before_too() {
    let mut many = clicked();
    let sung = Layer {
        take: Some(take()),
        volume: 0.3,
        strip: Strip {
            place: 0.7,
            echo: 0.3,
            reverb: 0.8,
            ..Strip::default()
        },
        ..Layer::default()
    };
    let mut layer = many.layers[0].clone();
    layer.volume = 0.2;
    many.layers = vec![layer.clone(), layer.clone(), layer, sung];
    let after = [2, 1, 0]
        .iter()
        .fold(many.clone(), |song, at| split(&song, *at));
    assert_eq!(after.layers.len(), 40);
    assert_eq!(differ(&bits(&many, 1), &bits(&after, 1)), None);
}

/// What a deck plays that gets these songs at these ticks.
fn live(first: &Song, songs: &[(i64, &Song)], until: i64) -> Vec<u32> {
    let mut deck = Deck::new(RATE, Arc::new(first.clone()), Alone::default());
    let mut songs = songs.iter().peekable();
    let run = Order::Run {
        count_in: false,
        whole: false,
    };
    let mut begin = [Order::Click(false), run].into_iter();
    let mut sound = Vec::new();
    while deck.position().is_none_or(|now| now < until) {
        let now = deck.position().unwrap_or(0);
        let mut block = [0.0; 2 * BLOCK];
        let mut next = || {
            let mut song = || songs.next_if(|(at, _)| *at <= now);
            begin
                .next()
                .or_else(|| song().map(|(_, song)| Order::Song(Arc::new((*song).clone()))))
        };
        deck.fill(&mut block, 2, &mut next, |_| {});
        sound.extend(block.map(f32::to_bits));
    }
    sound
}

/// The clicked song, between two layers that go somewhere else.
fn with_neighbors() -> Song {
    let neighbor = |name, speakers| Layer {
        output: Output {
            group: SoundGroup::Two,
            speakers,
        },
        volume: 0.4,
        notes: (0..8)
            .map(|nth| Note {
                length: 2 * BEAT,
                ..note(nth * 2 * BEAT, (KEYS, voice(name)), 50 + nth as u8)
            })
            .collect(),
        ..Layer::default()
    };
    let song = clicked();
    Song {
        layers: vec![
            neighbor("Velvet pad", Speakers::Both),
            song.layers[0].clone(),
            neighbor("Big bass", Speakers::Right),
        ],
        ..song
    }
}

#[test]
fn while_it_plays_nobody_hears_that_it_is_split_or_that_it_is_undone() {
    let before = with_neighbors();
    let after = split(&before, 1);
    assert_eq!(after.layers.len(), 15);
    let until = 5 * BAR;
    let plain = live(&before, &[], until);
    for at in [1, STEP / 2, 3 * STEP + 7, 2 * BAR - 1, 2 * BAR + 333] {
        let same = live(&before, &[(at, &before), (at + BAR, &before)], until);
        assert_eq!(differ(&plain, &same), None);
        let changed = live(&before, &[(at, &after), (at + BAR, &before)], until);
        assert_eq!(differ(&plain, &changed), None, "split at {at}");
    }
}

#[test]
fn a_note_that_sounds_while_its_layer_is_split_follows_the_new_one() {
    let long = |at, name| Note {
        length: 2 * BAR,
        ..note(at, (KEYS, voice(name)), 50)
    };
    let before = song(vec![long(0, "Big bass"), long(0, "Velvet pad")]);
    let before = Song { bars: 4, ..before };
    let after = split(&before, 0);
    let quiet = |song: &Song, layer| {
        song.clone().changed(Change::Loudness {
            layer: Some(layer),
            volume: 0.0,
        })
    };
    let loudest = |sound: &[u32]| {
        let last = &sound[sound.len() - 2000..];
        let loud = last.iter().map(|x| f32::from_bits(*x).abs());
        loud.fold(0.0, f32::max)
    };
    let no_pad = quiet(&after, 1);
    let none = quiet(&no_pad, 0);
    let of = |last: &Song| live(&before, &[(STEP, &after), (2 * STEP, last)], BAR + BEAT);
    let [all, bass, silence] = [&after, &no_pad, &none].map(|last| loudest(&of(last)));
    assert!(
        silence < 1e-3 && bass > 0.02 && all > bass,
        "{all} {bass} {silence}"
    );
}

#[test]
fn a_song_that_needs_nothing_keeps_nothing_and_one_that_does_says_so() {
    let plain = split(&keys(&[voice("Kick"), voice("Snare")]), 0);
    assert!(plain.layers.iter().all(|layer| layer.together.is_none()));
    let needed = split(&clicked(), 0);
    assert!(needed.layers.iter().all(|layer| layer.together.is_some()));
    // A kept loop is one layer, and belongs to nothing in the song that it comes into.
    let (_, kept) = needed.kept(Some(3)).unwrap();
    assert_eq!(kept.layers[0].together, None);
}

fn edit(song: &Song, change: Change) -> Song {
    song.clone().changed(change).followed_from(song)
}

/// A part that is played three times, and the last time only here.
fn in_two_places(notes: Vec<Note>, here: Change) -> Song {
    layer_in_two_places(song(notes).layers[0].clone(), here)
}

fn layer_in_two_places(layer: Layer, here: Change) -> Song {
    let song = Song {
        layers: vec![keys(&[voice("Marimba")]).layers[0].clone(), layer],
        ..song(Vec::new())
    };
    let arrange = |how| Change::Arrange { how };
    [
        arrange(Arrange::Again { section: 0 }),
        arrange(Arrange::Again { section: 0 }),
        arrange(Arrange::Here { place: 2 }),
        here,
        arrange(Arrange::Open { section: 0 }),
    ]
    .iter()
    .fold(song, |song, change| edit(&song, *change))
}

fn ids(song: &Song, section: usize) -> Vec<(String, u32)> {
    let how = Arrange::Open { section };
    let open = song.clone().changed(Change::Arrange { how });
    let ids = open.layers.iter().map(|layer| layer.id);
    names(&open).into_iter().zip(ids).collect()
}

fn three() -> Vec<Note> {
    keys(&["Kick", "Grand piano", "Laser", "Kick"].map(voice)).layers[0]
        .notes
        .clone()
}

#[test]
fn where_the_part_is_different_it_is_split_too_and_nothing_is_heard_twice() {
    let remove = |index| Change::Note {
        how: NoteChange::Remove { layer: 1, index },
    };
    let add = Change::Note {
        how: NoteChange::Add {
            layer: 1,
            at: 9 * STEP,
            length: STEP,
            part: 7,
            note: 70,
        },
    };
    let quiet = Change::Loudness {
        layer: Some(1),
        volume: 0.3,
    };
    for here in [remove(1), remove(0), add, quiet] {
        let before = in_two_places(three(), here);
        assert_eq!(before.of(1), Some(0));
        let after = split(&before, 1);
        assert!(after.is_sound());
        assert_eq!(
            differ(&bits(&before, 1), &bits(&after, 1)),
            None,
            "{here:?}"
        );
        // The same sound is the same layer in both places.
        let (usual, there) = (ids(&after, 0), ids(&after, 1));
        assert_eq!(usual.len(), 4);
        let shared: Vec<_> = there.iter().filter(|it| usual.contains(it)).collect();
        let known = there
            .iter()
            .filter(|(name, _)| usual.iter().any(|it| it.0 == *name));
        assert_eq!(shared, known.collect::<Vec<_>>(), "{here:?}");
        let all: BTreeSet<_> = there.iter().map(|(_, id)| id).collect();
        assert_eq!(all.len(), there.len());
        // A change of one of them goes to the other place, if nothing is different there.
        let louder = edit(
            &after,
            Change::Mute {
                layer: Some(2),
                muted: true,
            },
        );
        let there = louder.changed(Change::Arrange {
            how: Arrange::Open { section: 1 },
        });
        let piano = names(&there).iter().position(|it| it == "Grand piano");
        assert!(piano.is_none_or(|at| there.layers[at].muted), "{here:?}");
    }
}

#[test]
fn a_change_somewhere_else_does_not_take_the_order_from_a_place_that_is_different() {
    let bass = |at, name, key| Note {
        length: BEAT,
        ..note(at, (KEYS, voice(name)), key)
    };
    // Two sounds of a synth that has one voice. After the split they still take turns.
    let layer = vec![
        bass(0, "Sliding bass", 36),
        bass(3 * STEP, "Singing solo", 48),
        bass(6 * STEP, "Sliding bass", 40),
    ];
    let level = |layer, volume| Change::Loudness {
        layer: Some(layer),
        volume,
    };
    let before = in_two_places(layer, level(1, 0.3));
    let edited = |song: &Song| edit(song, level(0, 0.9));
    let (whole, parts) = (edited(&before), edited(&split(&before, 1)));
    assert_eq!(ids(&parts, 1).len(), 3);
    assert_eq!(differ(&bits(&whole, 1), &bits(&parts, 1)), None);
}

#[test]
fn a_theremin_that_was_cleared_in_one_place_does_not_come_back_there() {
    let chord = keys(&[voice("Dreamy chord")]).layers[0].clone();
    let before = layer_in_two_places(chord.with_line(line()), Change::ClearLines);
    let after = split(&before, 1);
    let usual = ids(&after, 0);
    let named: Vec<_> = usual.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(named, ["Marimba", "Dreamy chord", "Theremin"]);
    assert_eq!(ids(&after, 1), usual[..2]);
    assert_eq!(differ(&bits(&before, 1), &bits(&after, 1)), None);
}

#[test]
fn where_the_part_is_different_in_many_places_each_of_them_is_split_once() {
    let quiet = |volume| Change::Loudness {
        layer: Some(1),
        volume,
    };
    let arrange = |how| Change::Arrange { how };
    let different = |place| arrange(Arrange::Here { place });
    let open = arrange(Arrange::Open { section: 0 });
    let changes = [
        arrange(Arrange::Again { section: 0 }),
        different(1),
        quiet(0.6),
        open,
        arrange(Arrange::Again { section: 0 }),
        different(3),
        quiet(0.1),
        open,
    ];
    let first = in_two_places(three(), quiet(0.3));
    let before = changes.iter().fold(first, |song, it| edit(&song, *it));
    let after = split(&before, 1);
    assert_eq!(before.sections().count(), 4);
    assert_eq!(differ(&bits(&before, 1), &bits(&after, 1)), None);
    let usual = ids(&after, 0);
    assert_eq!(usual.len(), 4);
    for section in 1..4 {
        assert_eq!(after.of(section), Some(0));
        assert_eq!(ids(&after, section), usual);
    }
}

#[test]
fn a_layer_that_is_split_only_here_stays_whole_everywhere_else() {
    let song = in_two_places(three(), Change::Bars { bars: 1 });
    let here = edit(
        &song,
        Change::Arrange {
            how: Arrange::Open { section: 1 },
        },
    );
    let after = split(&here, 1);
    assert_eq!(names(&after), ["Marimba", "Kick", "Grand piano", "Laser"]);
    assert_eq!(ids(&after, 0), ids(&here, 0));
    assert_eq!(differ(&bits(&here, 1), &bits(&after, 1)), None);
}

#[test]
fn one_sound_that_was_played_with_the_theremin_or_the_microphone_gets_a_layer_of_its_own() {
    let chord = keys(&[voice("Dreamy chord")]).layers[0].clone();
    let sung = Layer {
        take: Some(take()),
        ..chord.clone()
    };
    for layer in [
        chord.clone().with_line(line()),
        sung.clone(),
        sung.with_line(line()),
    ] {
        let before = Song {
            layers: vec![layer.clone()],
            ..song(Vec::new())
        };
        assert!(layer.can_split());
        let after = split(&before, 0);
        assert_eq!(after.layers.len(), 2);
        assert_eq!(after.layers[0].notes, chord.notes);
        assert!(after.layers[0].lines.is_empty() && after.layers[0].take.is_none());
        assert_eq!(after.layers[1].notes, []);
        assert_eq!(after.layers[1].lines, layer.lines);
        assert_eq!(after.layers[1].take, layer.take);
        assert!(after.layers.iter().all(|it| !it.can_split()));
        assert_eq!(differ(&bits(&before, 1), &bits(&after, 1)), None);
    }
}

/// Pads that end each other, synths with one voice, sounds of one synth, and a knob that was turned.
fn any_sound() -> impl Strategy<Value = (u8, Part)> {
    let stopping = Part {
        stops: 0b1111,
        ..first_parts()[1]
    };
    let own = |part: u8| (part, first_parts()[usize::from(part)]);
    let keys = |name| (KEYS, voice(name));
    prop::sample::select(vec![
        keys("Sliding bass"),
        keys("Singing solo"),
        keys("Bouncy bass"),
        keys("Kick"),
        keys("Deep kick"),
        (KEYS, turned("Deep kick", 0.3)),
        keys("Velvet pad"),
        keys("Grand piano"),
        (2, voice("Big bass")),
        (2, stopping),
        (3, stopping),
        own(0),
        own(7),
    ])
}

fn any_notes() -> impl Strategy<Value = Vec<Note>> {
    // Few moments, so that many begin together, and long ones, so that there are not enough voices.
    let one =
        (0_i64..12, 1_i64..12, any_sound(), 30_u8..80).prop_map(|(at, length, sound, key)| Note {
            length: length * STEP,
            ..note(at * 2 * STEP, sound, key)
        });
    proptest::collection::vec(one, 0..40)
}

fn any_layer() -> impl Strategy<Value = Layer> {
    let when = prop::sample::select(vec![When::Always, When::LastBar, When::NotLastBar]);
    let bars = proptest::option::of(1_u8..3);
    let muted = proptest::bool::weighted(0.1);
    let strip = prop::array::uniform3(0.0_f32..1.0);
    let all = (any_notes(), bars, when, muted, 0.0_f32..2.0, strip);
    all.prop_map(
        |(notes, bars, when, muted, volume, [place, echo, reverb])| Layer {
            strip: Strip {
                place,
                echo,
                reverb,
                ..Strip::default()
            },
            notes,
            bars,
            when,
            muted,
            volume,
            ..Layer::default()
        },
    )
}

fn any_song() -> impl Strategy<Value = Song> {
    let layers = proptest::collection::vec(any_layer(), 1..4);
    let all = (layers, 0.0_f32..1.0, proptest::bool::ANY);
    all.prop_map(|(layers, amount, on)| {
        Song {
            bars: 2,
            layers,
            ..song(Vec::new())
        }
        .changed(Change::Swing { amount })
        .changed(Change::MakeRoom { on })
    })
}

fn all_notes(song: &Song) -> Vec<String> {
    let notes = song.layers.iter().flat_map(|layer| &layer.notes);
    let mut all: Vec<_> = notes.map(|note| format!("{note:?}")).collect();
    all.sort();
    all
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(40))]

    #[test]
    fn whatever_is_split_is_heard_as_before(before in any_song(), layer in 0_usize..4) {
        let after = split(&before, layer);
        prop_assert!(after.is_sound());
        prop_assert_eq!(all_notes(&after), all_notes(&before));
        let could = before.layers.get(layer).is_some_and(Layer::can_split);
        prop_assert_eq!(after != before, could);
        prop_assert_eq!(differ(&bits(&before, 2), &bits(&after, 2)), None);
        // All that is new has one sound.
        let new = after.layers.len() - before.layers.len();
        prop_assert!(!could || after.layers[layer..=layer + new].iter().all(|it| !it.can_split()));
    }

    #[test]
    fn a_new_layer_that_got_more_sounds_and_other_bars_can_be_split_again(
        before in any_song(),
        more in any_notes(),
        which in 0_usize..6,
        bars in proptest::option::of(1_u8..3),
    ) {
        let mut song = split(&before, 0);
        let at = which % song.layers.len();
        song.layers[at].notes.extend(more);
        let song = song.changed(Change::Round { layer: at, bars });
        let after = split(&song, at);
        prop_assert_eq!(all_notes(&after), all_notes(&song));
        prop_assert_eq!(differ(&bits(&song, 2), &bits(&after, 2)), None);
    }

    #[test]
    fn it_is_heard_as_before_while_it_plays_too(before in any_song(), at in 0..2 * BAR, back in 0..BAR) {
        let after = split(&before, 0);
        let songs = [(at, &before), (at + back, &before)];
        let split_songs = [(at, &after), (at + back, &before)];
        let [plain, changed] = [songs, split_songs].map(|songs| live(&before, &songs, 3 * BAR));
        prop_assert_eq!(differ(&plain, &changed), None);
    }
}
