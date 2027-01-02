//! Effects made of boxes, in a song.
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::float_cmp)]

#[path = "../../deck-synths/tests/ear/mod.rs"]
mod ear;

use deck_core::{
    Alone, BAR, BoxKind, Change, Deck, EffectDial, Event, Layer, Note, Order, READY, Rig,
    RigChange, STEP, Sent, ShapeDial, Song, SoundGroup, SweepDial, Through, loudest, render_sides,
};
use ear::steepest;
use std::collections::VecDeque;
use std::sync::Arc;

const RATE: u32 = 48_000;
const ORGAN: u8 = 9;
const RUN: Order = Order::Run {
    count_in: false,
    whole: false,
};

struct Played(Deck<Alone>);

impl Played {
    fn new(song: &Song) -> Self {
        let mut played = Self(Deck::new(RATE, Arc::new(song.clone()), Alone::default()));
        played.next(0.01, [Order::Click(false)]);
        played
    }

    fn next(&mut self, seconds: f32, orders: impl IntoIterator<Item = Order>) -> Vec<f32> {
        let mut orders: VecDeque<_> = orders.into_iter().collect();
        let mut sound = vec![0.0; (seconds * RATE as f32) as usize * 2];
        self.0.fill(&mut sound, 2, || orders.pop_front(), |_| {});
        sound
    }
}

fn strength(sound: &[f32]) -> f32 {
    (sound.iter().map(|x| x * x).sum::<f32>() / sound.len() as f32).sqrt()
}

fn decibels(sound: &[f32], than: &[f32]) -> f32 {
    20.0 * (strength(sound) / strength(than)).log10()
}

/// The sharpest corner on one side. A small click shows here also under a loud and steady sound.
fn sharpest(sound: &[f32]) -> f32 {
    let corners = sound
        .windows(9)
        .map(|nine| (nine[8] - 4.0 * nine[6] + 6.0 * nine[4] - 4.0 * nine[2] + nine[0]).abs());
    corners.fold(0.0, f32::max)
}

fn send(song: &Song) -> Order {
    Order::Song(Arc::new(song.clone()))
}

fn place(name: &str) -> u8 {
    READY.iter().position(|ready| ready.name == name).unwrap() as u8
}

fn rigged(song: Song, rig: u8, how: RigChange) -> Song {
    song.changed(Change::Rig { rig, how })
}

fn with_ready(song: Song, rig: u8, name: &str) -> Song {
    let ready = Some(place(name));
    rigged(song, rig, RigChange::Ready { ready })
}

fn by(rig: u8) -> Through {
    Through { rig, share: 1.0 }
}

fn sent(what: Sent, rig: u8) -> Change {
    Change::Through { what, to: by(rig) }
}

fn layer(rig: u8) -> Change {
    sent(Sent::Layer { layer: 0 }, rig)
}

fn grouped(group: SoundGroup, rig: u8) -> Change {
    sent(Sent::Group { group }, rig)
}

fn whole(rig: u8) -> Change {
    sent(Sent::Song, rig)
}

/// An organ that holds a chord all the time.
fn pad() -> Song {
    let mut song = Song::default();
    let voice = deck_core::Part {
        sound: ORGAN,
        ..song.parts[0]
    };
    let notes = [57, 60, 64].map(|note| Note {
        at: 0,
        length: song.length(),
        part: 0,
        note,
        velocity: 0.6,
        voice,
        extra: deck_core::Extra::default(),
    });
    song.layers = vec![Layer {
        notes: notes.to_vec(),
        ..Layer::default()
    }];
    song
}

fn drums() -> Song {
    let mut song = Song::default();
    for step in (0..16).step_by(4) {
        song.steps[1][step] = Some(song.parts[1].note);
        song.steps[3][(step + 4) % 16] = Some(song.parts[3].note);
        song.steps[6][step + 2] = Some(song.parts[6].note);
    }
    song
}

fn lead() -> Song {
    let mut song = pad();
    let first = song.layers[0].notes[0];
    song.layers[0].notes = (0..song.length() / (2 * STEP))
        .zip([69, 72, 76, 74, 81, 79, 76, 72].into_iter().cycle())
        .map(|(at, note)| Note {
            at: at * 2 * STEP,
            length: STEP,
            note,
            ..first
        })
        .collect();
    song
}

/// All of a song through its first effect.
fn through(song: Song) -> Song {
    song.changed(whole(1))
}

#[test]
fn an_effect_that_nothing_goes_through_changes_no_sample() {
    for song in [pad(), lead()] {
        let plain = render_sides(&Arc::new(song.clone()), RATE, 1);
        let with = with_ready(song, 0, "Big hall");
        let heard = render_sides(&Arc::new(with), RATE, 1);
        // A file with effects ends where nothing is left to hear.
        let (same, rest) = plain.split_at(heard.len());
        assert!(heard == same && loudest(rest) < 1e-3);
    }
}

fn effect(how: RigChange) -> Change {
    let what = Sent::Layer { layer: 0 };
    Change::Effects { what, how }
}

#[test]
fn an_effect_that_is_put_on_a_sound_is_heard_and_not_when_it_is_off_or_out() {
    let plain = file(&lead(), 2.0);
    let heard = [
        BoxKind::Echo,
        BoxKind::Reverb,
        BoxKind::Filter,
        BoxKind::Distortion,
        BoxKind::Chorus,
        BoxKind::Phaser,
    ];
    for kind_of_box in heard {
        let on = lead().changed(effect(RigChange::Put { kind_of_box }));
        let changed = furthest(&file(&on, 2.0), &plain);
        assert!(changed > 0.01, "{kind_of_box:?}: {changed}");
        let id = Some(0);
        for how in [RigChange::Off { id, off: true }, RigChange::TakeOut { id }] {
            let without = file(&on.clone().changed(effect(how)), 2.0);
            let left = furthest(&without, &plain);
            assert!(left < 1e-4, "{kind_of_box:?}, {how:?}: {left}");
        }
    }
}

#[test]
fn the_order_of_a_row_is_heard() {
    let put = |song: Song, kind_of_box| song.changed(effect(RigChange::Put { kind_of_box }));
    // A new one bends only a little. The seventh setting is how hard it bends.
    let harder = RigChange::Dial {
        id: 1,
        dial: 6,
        value: 1.0,
    };
    let row = put(put(lead(), BoxKind::Echo), BoxKind::Distortion).changed(effect(harder));
    let how = RigChange::Shift {
        id: Some(1),
        later: false,
    };
    let other = row.clone().changed(effect(how));
    let far = furthest(&file(&row, 2.0), &file(&other, 2.0));
    assert!(far > 0.01, "{far}");
}

#[test]
fn every_way_through_an_effect_is_heard() {
    let song = with_ready(pad(), 0, "Small room");
    let plain = Played::new(&song).next(2.0, [RUN]);
    let group = song.mix.keys.group;
    let ways = [layer(1), grouped(group, 1), whole(1)];
    for way in ways {
        let heard = Played::new(&song.clone().changed(way)).next(2.0, [RUN]);
        assert_ne!(heard, plain, "{way:?}");
        assert!(loudest(&heard[96_000..]) > 0.01, "{way:?}");
    }
}

#[test]
fn a_sound_with_its_own_effect_leaves_the_one_of_its_group() {
    let song = with_ready(with_ready(pad(), 0, "Small room"), 1, "Jet");
    let own = song.clone().changed(layer(1));
    let both = [SoundGroup::One, SoundGroup::Two].into_iter();
    let both = both.fold(own.clone(), |song, group| song.changed(grouped(group, 2)));
    assert_eq!(
        Played::new(&both).next(1.0, [RUN]),
        Played::new(&own).next(1.0, [RUN])
    );
}

#[test]
fn what_goes_through_the_one_for_everything_is_not_lost() {
    let song = through(with_ready(pad(), 0, "Small room"));
    let own = song.clone().changed(layer(1));
    let [heard, wanted] = [own, song].map(|song| Played::new(&song).next(1.0, [RUN]));
    assert!(decibels(&heard, &wanted).abs() < 0.1);
}

#[test]
fn changes_while_it_plays_do_not_click() {
    let song = with_ready(with_ready(pad(), 0, "Small room"), 1, "Slow swirl");
    let mut played = Played::new(&song);
    let quiet = steepest(&played.next(2.0, [RUN])[96_000..], 2);
    let mut steps = Vec::new();
    let mut now = song;
    let changes = [
        layer(1),
        layer(2),
        whole(1),
        layer(0),
        Change::Rig {
            rig: 0,
            how: RigChange::Add {
                kind_of_box: BoxKind::Chorus,
                after: Some(0),
            },
        },
        Change::Rig {
            rig: 0,
            how: RigChange::Remove { id: 0 },
        },
        whole(0),
    ];
    for change in changes {
        now = now.changed(change);
        steps.push((change, steepest(&played.next(0.3, [send(&now)]), 2)));
    }
    for (change, step) in steps {
        assert!(step < quiet * 1.6, "{change:?}: {step} and {quiet}");
    }
}

#[test]
fn going_elsewhere_in_the_song_does_not_click() {
    let song = through(with_ready(pad(), 0, "Slow swirl"));
    let mut played = Played::new(&song);
    let quiet = steepest(&played.next(2.0, [RUN])[96_000..], 2);
    // Held by hand, so that only what moves goes elsewhere.
    let keys = [57, 60, 64].map(|note| {
        Order::Play(Event::NoteOn {
            part: deck_core::KEYS,
            note,
            velocity: 0.6,
        })
    });
    let mut empty = song;
    empty.layers.clear();
    played.next(1.0, [send(&empty)].into_iter().chain(keys));
    let loud = steepest(&played.next(1.0, []), 2);
    let from = BAR / 2 + 7;
    let jumps = played.next(0.5, [Order::RunFrom { from, place: None }]);
    assert!(steepest(&jumps, 2) < loud.max(quiet) * 1.6);
}

#[test]
fn panic_ends_all_of_it_and_what_is_held() {
    let song = through(with_ready(pad(), 0, "Frozen pad"));
    let mut played = Played::new(&song);
    let hold = Order::HoldEffect {
        rig: 0,
        throw: false,
        freeze: true,
    };
    played.next(2.0, [RUN]);
    played.next(0.5, [hold, Order::Stop]);
    played.next(0.2, [Order::Panic]);
    assert!(loudest(&played.next(1.0, [])) < 1e-4);
}

#[test]
fn a_held_loop_goes_on_and_ends_after_it() {
    let song = through(with_ready(lead(), 0, "Dub echo"));
    let hold = |freeze| Order::HoldEffect {
        rig: 0,
        throw: false,
        freeze,
    };
    let mut played = Played::new(&song);
    played.next(2.0, [RUN]);
    played.next(8.0, [hold(true), Order::Stop]);
    let left = loudest(&played.next(1.0, []));
    assert!(left > 0.01, "{left}");
    played.next(20.0, [hold(false)]);
    assert!(loudest(&played.next(1.0, [])) < 0.001);
}

fn follow_with(song: &Song) -> [Order; 2] {
    let next = Arc::new(song.clone());
    [Order::Ready(Some((1, next))), Order::NextSong(true)]
}

#[test]
fn an_effect_rings_out_after_its_song_and_what_was_held_is_let_go() {
    let song = through(with_ready(lead(), 0, "Dub echo"));
    let hold = Order::HoldEffect {
        rig: 0,
        throw: false,
        freeze: true,
    };
    let mut played = Played::new(&song);
    played.next(4.0, [RUN, hold]);
    played.next(0.5, [Order::Stop]);
    let rings = loudest(&played.next(0.5, follow_with(&Song::default())));
    assert!(rings > 0.01, "{rings}");
    played.next(21.0, []);
    assert!(loudest(&played.next(1.0, [])) < 1e-4);
}

#[test]
fn the_effects_of_the_next_song_are_there_at_once() {
    let next = through(with_ready(lead(), 0, "Dub echo"));
    let mut alone = Played::new(&next);
    let alone = alone.next(3.0, [RUN]);
    let mut after = Played::new(&through(with_ready(Song::default(), 0, "Slow swirl")));
    after.next(1.0, []);
    let after = after.next(3.0, follow_with(&next));
    let other = alone.iter().zip(&after).map(|(a, b)| a - b);
    let other = loudest(&other.collect::<Vec<_>>());
    assert!(loudest(&alone) > 0.1 && other < 0.01, "{other}");
}

/// How much louder each ready one makes each of the three, as they are at first.
fn levels() -> Vec<(&'static str, [f32; 3])> {
    let songs = [pad(), drums(), lead()];
    let sound = |song: &Song| {
        let mut played = Played::new(song);
        played.next(1.0, [RUN]);
        played.next(4.8, [])
    };
    let plain = songs.each_ref().map(sound);
    let each = READY.iter().map(|ready| {
        let mut plain = plain.iter();
        let levels = songs.clone().map(|song| {
            let with = through(with_ready(song, 0, ready.name));
            decibels(&sound(&with), plain.next().unwrap())
        });
        (ready.name, levels)
    });
    each.collect()
}

#[test]
fn no_ready_effect_jumps_in_loudness() {
    let all = levels();
    let far: Vec<_> = all
        .iter()
        .filter(|(_, levels)| levels.iter().any(|x| x.abs() > 3.0))
        .collect();
    assert!(far.is_empty(), "{far:#.1?}");
}

#[test]
fn a_song_file_waits_for_the_last_echo() {
    let song = through(with_ready(lead(), 0, "Dub echo"));
    let plain = render_sides(&Arc::new(lead()), RATE, 1);
    let sound = render_sides(&Arc::new(song), RATE, 1);
    assert!(sound.len() > plain.len());
    assert!(loudest(&sound[sound.len() - 200..]) < 0.001);
}

#[test]
fn everything_at_once_with_the_most_boxes_stays_under_full() {
    let mut song = drums();
    song.layers = pad().layers;
    for (rig, name) in (0..).zip(["Dub echo", "Shimmer hall", "Jet", "Organ speaker"]) {
        song = with_ready(song, rig, name);
    }
    for (at, part) in (0_u8..).zip(&mut song.parts) {
        part.strip.through = by(1 + at % 4);
    }
    song = song.changed(layer(2));
    let sound = Played::new(&song).next(6.0, [RUN]);
    assert!(sound.iter().all(|x| x.is_finite() && x.abs() <= 1.0));
    assert!(!Rig::ready(0).unwrap().is_empty());
}

/// A file, as long as this many seconds, for two speakers.
fn file(song: &Song, seconds: f32) -> Vec<f32> {
    let mut sound = render_sides(&Arc::new(song.clone()), RATE, 8);
    sound.resize((seconds * RATE as f32) as usize * 2, 0.0);
    sound
}

fn furthest(one: &[f32], other: &[f32]) -> f32 {
    let far = one.iter().zip(other).map(|(a, b)| (a - b).abs());
    far.fold(0.0, f32::max)
}

/// Pads that ring as clearly as an organ, so that every time sounds the same.
fn clear_beat() -> Song {
    let mut song = Song::default();
    for (part, step) in [(1, 0), (3, 4), (1, 8), (3, 12)] {
        song.parts[part].sound = ORGAN;
        song.steps[part][step] = Some(57);
    }
    song
}

#[test]
fn a_way_to_an_effect_that_is_gone_loses_nothing() {
    let both = Song {
        layers: lead().layers,
        ..clear_beat()
    };
    let plain = file(&both, 4.0);
    let part = |part| sent(Sent::Part { part }, 1);
    let ways = [
        part(1),
        part(3),
        layer(1),
        grouped(SoundGroup::One, 1),
        grouped(SoundGroup::Two, 1),
        whole(1),
    ];
    for way in ways {
        let sound = file(&both.clone().changed(way), 4.0);
        let far = furthest(&sound, &plain);
        assert!(far < 1e-4, "{way:?}: {far}");
    }
    let mut noted = both;
    noted.layers[0]
        .notes
        .iter_mut()
        .for_each(|note| note.voice.strip.through = by(1));
    assert!(furthest(&file(&noted, 4.0), &plain) < 1e-4);
}

fn has_grains(rig: u8) -> bool {
    let rig = serde_json::to_string(&Rig::ready(rig).unwrap()).unwrap();
    rig.contains("\"grains\"")
}

#[test]
fn play_sounds_as_the_file_also_after_a_stop() {
    // Its voices begin as in a file every time, and not all do.
    let song = clear_beat();
    let part = |song: Song| {
        let song = song.changed(sent(Sent::Part { part: 1 }, 1));
        song.changed(sent(Sent::Part { part: 3 }, 1))
    };
    for (at, ready) in (0_u8..).zip(&READY) {
        let with = with_ready(song.clone(), 0, ready.name);
        for song in [with.clone().changed(whole(1)), part(with)] {
            let wanted = file(&song, 3.0);
            let mut played = Played::new(&song);
            played.next(0.1, []);
            let first = furthest(&played.next(3.0, [RUN]), &wanted);
            played.next(0.2, [Order::Stop]);
            played.next(0.2, [Order::Panic]);
            let second = furthest(&played.next(3.0, [RUN]), &wanted);
            assert!(first < 2e-3, "{}: {first}", ready.name);
            // Grains go on with other random numbers. Score can't set them back yet.
            assert!(second < 2e-3 || has_grains(at), "{}: {second}", ready.name);
        }
    }
}

#[test]
fn play_soon_after_a_stop_has_its_whole_first_beat() {
    for name in ["Jet", "Big hall", "Dub echo", "Slow swirl"] {
        let song = through(with_ready(clear_beat(), 0, name));
        let mut played = Played::new(&song);
        played.next(2.0, [RUN]);
        played.next(1.0, [Order::Stop]);
        let (new, wanted) = (played.next(0.5, [RUN]), file(&song, 0.5));
        // What still rang is gone by then.
        let faded = (0.031 * RATE as f32) as usize * 2;
        let far = furthest(&new[faded..], &wanted[faded..]);
        assert!(far < 0.01, "{name}: {far}");
        let begin = decibels(&new[..faded], &wanted[..faded]);
        assert!(begin > -1.0, "{name}: {begin}");
    }
}

#[test]
fn what_a_hand_holds_goes_on_without_a_click_when_the_song_begins_again() {
    let key = Event::NoteOn {
        part: 5,
        note: 45,
        velocity: 0.8,
    };
    for name in ["Jet", "Organ speaker", "Tape wobble"] {
        let mut song = with_ready(Song::default(), 0, name);
        song.parts[5].sound = ORGAN;
        for way in [whole(1), sent(Sent::Part { part: 5 }, 1)] {
            let song = song.clone().changed(way);
            let mut played = Played::new(&song);
            played.next(1.0, [RUN, Order::Play(key)]);
            let before = played.next(1.0, [Order::Stop]);
            let after = played.next(1.0, [RUN]);
            let (step, still) = (sharpest(&after), sharpest(&before));
            assert!(step < still * 8.0, "{name}, {way:?}: {step} and {still}");
            let level = decibels(&after[..4_800], &before);
            assert!(level > -6.0, "{name}, {way:?}: {level}");
        }
    }
}

#[test]
fn what_rings_in_an_effect_goes_on_when_it_comes_to_everything_or_leaves_it() {
    let silent = |song: &Song| Song {
        layers: Vec::new(),
        ..song.clone()
    };
    for name in ["Dub echo", "Big hall"] {
        let song = with_ready(with_ready(lead(), 0, name), 1, "Wide ping-pong");
        for (before, afters) in [
            (whole(1), vec![whole(0), whole(2)]),
            (layer(1), vec![whole(1), whole(2)]),
        ] {
            let song = song.clone().changed(before);
            let tail = |changes: &[Change]| {
                let mut played = Played::new(&song);
                played.next(3.0, [RUN]);
                let mut now = silent(&song);
                played.next(1.0, [send(&now), Order::Stop]);
                let mut sound = Vec::new();
                for change in changes {
                    now = now.changed(*change);
                    sound.extend(played.next(0.3, [send(&now)]));
                }
                sound.extend(played.next(0.3, []));
                sound
            };
            let still = tail(&[]);
            let level = loudest(&still);
            assert!(level > 6e-4, "{name}: {level}");
            for after in &afters[..1] {
                let far = furthest(&tail(&[*after]), &tail(&[Change::Swing { amount: 0.0 }]));
                assert!(far < 2e-4, "{name}, {before:?} and {after:?}: {far}");
            }
            let steps = steepest(&tail(&afters), 2);
            assert!(steps < 1.6 * steepest(&still, 2) + 1e-3, "{name}: {steps}");
        }
    }
}

#[test]
fn an_effect_comes_to_everything_and_leaves_it_without_a_click() {
    for name in ["Dub echo", "Big hall", "Metal room"] {
        let song = with_ready(with_ready(pad(), 0, name), 1, "Slow swirl").changed(layer(1));
        let mut played = Played::new(&song);
        let quiet = steepest(&played.next(3.0, [RUN])[96_000..], 2);
        let mut now = song;
        for change in [whole(1), whole(0), whole(2), layer(0), whole(1), whole(0)] {
            now = now.changed(change);
            let step = steepest(&played.next(0.4, [send(&now)]), 2);
            assert!(step < quiet * 1.6, "{name}, {change:?}: {step} and {quiet}");
        }
    }
}

#[test]
fn every_ready_effect_does_more_to_everything_than_turn_it_up_or_down() {
    let sound = |song: &Song| Played::new(song).next(4.0, [RUN]);
    let plain = sound(&lead());
    for ready in &READY {
        let with = sound(&through(with_ready(lead(), 0, ready.name)));
        let both: f32 = with.iter().zip(&plain).map(|(a, b)| a * b).sum();
        let level = both / plain.iter().map(|x| x * x).sum::<f32>();
        let rest: Vec<_> = with
            .iter()
            .zip(&plain)
            .map(|(a, b)| a - b * level)
            .collect();
        let rest = strength(&rest) / strength(&with);
        assert!(rest > 0.01, "{}: {rest}", ready.name);
    }
}

/// The effect that a kept loop goes through in another song, for the layer and for its first note.
fn ways(song: &Song) -> [Option<Rig>; 2] {
    let layer = song.layers.last().unwrap();
    let strips = [layer.strip, layer.notes[0].voice.strip];
    strips.map(|strip| {
        let at = usize::from(strip.through.rig).checked_sub(1)?;
        song.rigs.get(at).copied()
    })
}

#[test]
fn a_kept_loop_takes_its_effects_along() {
    let swirl = Rig::ready(place("Slow swirl"));
    let hall = Rig::ready(place("Big hall"));
    let song = with_ready(with_ready(lead(), 1, "Slow swirl"), 2, "Big hall");
    let mut noted = song.clone();
    noted.layers[0].notes[0].voice.strip.through = by(3);
    let mut beat = song.clone();
    beat.steps[1][0] = Some(57);
    let one = Sent::Part { part: 1 };
    let group = beat.mix.beat.group;
    let others = [
        Song::default(),
        with_ready(Song::default(), 0, "Jet").changed(whole(1)),
        with_ready(with_ready(Song::default(), 1, "Jet"), 2, "Dub echo"),
    ];
    for (from, layer, wanted) in [
        (song.clone().changed(layer(2)), Some(0), [swirl, None]),
        (noted.clone().changed(layer(2)), Some(0), [swirl, hall]),
        (noted, Some(0), [None, hall]),
        (beat.clone().changed(sent(one, 2)), None, [None, swirl]),
        (beat.changed(grouped(group, 3)), None, [hall, None]),
        (song, Some(0), [None, None]),
    ] {
        let (_, kept) = from.kept(layer).unwrap();
        assert_eq!(kept.has_no_rigs(), wanted == [None, None]);
        let used = wanted.iter().flatten().count();
        assert_eq!(kept.rigs.iter().filter(|rig| !rig.is_empty()).count(), used);
        for other in &others {
            let with = other.clone().with_kept(kept.clone()).unwrap();
            assert_eq!(ways(&with), wanted, "{layer:?}");
            assert_eq!(with.mixer.through, other.mixer.through);
            let only = other.only_kept(kept.clone()).unwrap();
            assert_eq!(ways(&only), wanted, "{layer:?}");
        }
    }
}

#[test]
fn a_knob_that_moves_by_itself_is_heard_through_an_effect_and_play_sounds_as_the_file() {
    let filter = SweepDial::Shape {
        dial: ShapeDial::Cutoff,
    };
    let echo = SweepDial::Effect {
        dial: EffectDial::Echo,
    };
    for ready in ["Dub echo", "Jet"] {
        let song = with_ready(lead(), 0, ready).changed(layer(1));
        for dial in [filter, echo] {
            let moving = song.clone().changed(Change::Sweep {
                layer: Some(0),
                dial,
                from: 0.0,
                to: 0.9,
                // As long as the part, so that it moves from the start.
                bars: u8::MAX,
            });
            assert!(moving.has_sweeps());
            let wanted = file(&moving, 2.0);
            let change = furthest(&wanted, &file(&song, 2.0));
            assert!(change > 0.01, "{ready}, {dial:?}: {change}");
            let mut played = Played::new(&moving);
            played.next(0.1, []);
            let far = furthest(&played.next(2.0, [RUN]), &wanted);
            assert!(far < 2e-3, "{ready}, {dial:?}: {far}");
        }
    }
}

fn onward(rig: u8, to: u8, share: f32) -> Change {
    let to = Through { rig: to, share };
    let how = RigChange::GoOn { to };
    Change::Rig { rig, how }
}

/// Two effects, the sound goes through the first.
fn two(song: Song, first: &str, second: &str) -> Song {
    with_ready(with_ready(song, 0, first), 1, second).changed(layer(1))
}

#[test]
fn an_effect_goes_on_into_another_one_wherever_they_are() {
    let song = two(lead(), "Small room", "Jet");
    let alone = file(&song, 4.0);
    let none = file(&song.clone().changed(onward(0, 2, 0.0)), 4.0);
    assert_eq!(furthest(&none, &alone), 0.0);
    let row = file(&song.clone().changed(onward(0, 2, 1.0)), 4.0);
    let half = file(&song.changed(onward(0, 2, 0.5)), 4.0);
    for (one, other) in [(&row, &alone), (&half, &alone), (&half, &row)] {
        assert!(furthest(one, other) > 0.01);
    }
    assert!(decibels(&row, &alone).abs() < 6.0);
    // The same row, where the second one has the lower number.
    let song = with_ready(with_ready(lead(), 0, "Jet"), 1, "Small room").changed(layer(2));
    let turned = file(&song.changed(onward(1, 1, 1.0)), 4.0);
    assert!(furthest(&turned, &row) < 1e-4);
}

#[test]
fn a_row_of_effects_is_never_a_circle() {
    let song = (0..3).fold(lead(), |song, rig| with_ready(song, rig, "Jet"));
    let song = song.changed(onward(0, 2, 1.0)).changed(onward(1, 3, 0.5));
    let to = |song: &Song| [0, 1, 2].map(|at| song.rigs[at].next().rig);
    assert_eq!(to(&song), [2, 3, 0]);
    for circle in [onward(2, 1, 1.0), onward(2, 2, 1.0), onward(2, 3, 0.0)] {
        assert_eq!(song.clone().changed(circle), song, "{circle:?}");
    }
    for wrong in [
        onward(2, 9, 1.0),
        onward(0, 3, 1.5),
        onward(0, 3, f32::NAN),
        onward(5, 1, 1.0),
        onward(200, 1, 1.0),
        onward(255, 1, 1.0),
    ] {
        assert_eq!(song.clone().changed(wrong), song, "{wrong:?}");
    }
    let other = with_ready(song.clone(), 1, "Small room");
    assert_eq!(to(&other), [2, 3, 0]);
    let gone = rigged(song, 1, RigChange::Ready { ready: None });
    assert_eq!(to(&gone), [0, 0, 0]);
}

#[test]
fn where_an_effect_goes_on_changes_without_a_click() {
    let song = two(pad(), "Small room", "Slow swirl");
    let mut played = Played::new(&song);
    let quiet = steepest(&played.next(2.0, [RUN])[96_000..], 2);
    let mut now = song;
    for changes in [
        &[onward(0, 2, 1.0)][..],
        &[onward(0, 2, 0.2)],
        &[whole(2)],
        &[whole(0)],
        &[whole(1)],
        &[whole(0)],
        // The other way around at once.
        &[onward(0, 0, 1.0), onward(1, 1, 1.0), layer(2)],
        &[onward(1, 0, 1.0), onward(0, 2, 1.0), layer(1)],
        &[onward(0, 0, 1.0)],
    ] {
        now = changes
            .iter()
            .fold(now, |song, change| song.changed(*change));
        let sound = played.next(0.4, [send(&now)]);
        let step = steepest(&sound, 2);
        assert!(step < quiet * 1.6, "{changes:?}: {step} and {quiet}");
        assert!(loudest(&sound[19_200..]) > 0.01, "{changes:?}");
    }
}

#[test]
fn an_effect_can_go_on_into_the_one_for_everything_and_nothing_is_lost() {
    let song = two(lead(), "Small room", "Jet").changed(whole(2));
    let plain = file(&song, 4.0);
    let sound = file(&song.changed(onward(0, 2, 1.0)), 4.0);
    assert!(furthest(&sound, &plain) < 1e-4);
    // The one for everything is the last, wherever it would go on.
    let song = two(lead(), "Small room", "Jet").changed(whole(1));
    let plain = file(&song, 4.0);
    let sound = file(&song.changed(onward(0, 2, 1.0)), 4.0);
    assert!(furthest(&sound, &plain) < 1e-4);
}

#[test]
fn a_kept_loop_takes_the_whole_row_along() {
    let song = two(lead(), "Slow swirl", "Big hall");
    let song = with_ready(song, 2, "Jet")
        .changed(onward(0, 3, 0.4))
        .changed(onward(2, 2, 0.7));
    let (_, kept) = song.kept(Some(0)).unwrap();
    let row = |song: &Song| {
        let mut way = song.layers.last().unwrap().strip.through;
        let mut row = Vec::new();
        while way.rig != 0 {
            let own = song.rigs[usize::from(way.rig) - 1];
            let to = Through::default();
            row.push((own.changed(RigChange::GoOn { to }), way.share));
            way = own.next();
        }
        row
    };
    let wanted = row(&song);
    assert_eq!(wanted.len(), 3);
    assert_eq!(row(&kept), wanted);
    for other in [
        Song::default(),
        with_ready(Song::default(), 1, "Dub echo"),
        song.clone(),
    ] {
        let with = other.with_kept(kept.clone()).unwrap();
        assert_eq!(row(&with), wanted);
    }
    // The same effects are not there twice.
    assert_eq!(song.clone().with_kept(kept).unwrap().rigs.len(), 3);
    let full = (0..6).fold(Song::default(), |song, rig| {
        with_ready(song, rig, "Dark tape").changed(sent(Sent::Part { part: rig }, rig + 1))
    });
    let (_, kept) = song.kept(Some(0)).unwrap();
    let with = full.clone().with_kept(kept.clone()).unwrap();
    assert_eq!((row(&with), &with.rigs), (Vec::new(), &full.rigs));
    // Those that nothing goes through make room.
    let free = (0..6).fold(full, |song, part| {
        song.changed(sent(Sent::Part { part }, 0))
    });
    assert_eq!(row(&free.with_kept(kept).unwrap()), wanted);
}

#[test]
fn a_circle_in_a_broken_file_does_no_harm() {
    let song = two(lead(), "Small room", "Jet").changed(onward(0, 2, 1.0));
    let mut written = serde_json::to_value(&song).unwrap();
    written["rigs"][1]["next"] = serde_json::json!({ "rig": 1, "share": 1.0 });
    let circle: Song = serde_json::from_value(written.clone()).unwrap();
    assert_eq!(circle.rigs[1].next().rig, 1);
    let sound = file(&circle, 4.0);
    assert!(sound.iter().all(|x| x.is_finite()) && loudest(&sound) <= 1.0);
    let mut played = Played::new(&song);
    played.next(0.5, [RUN]);
    assert!(loudest(&played.next(0.5, [send(&circle)])) > 0.01);
    let (_, kept) = circle.kept(Some(0)).unwrap();
    assert!(Song::default().with_kept(kept).unwrap().rigs.len() <= 8);
    written["rigs"][1]["next"] = serde_json::json!({ "rig": 200, "share": 1.0 });
    let far: Song = serde_json::from_value(written).unwrap();
    assert_eq!(far, song);
}

#[test]
fn an_effect_that_leaves_the_whole_song_goes_on_without_a_click() {
    for second in ["Bell body", "Jet"] {
        let song = two(pad(), "Tape wobble", second).changed(onward(0, 2, 1.0));
        let song = song.changed(whole(1));
        let mut played = Played::new(&song);
        let quiet = sharpest(&played.next(2.0, [RUN])[96_000..]);
        let left = sharpest(&played.next(0.1, [send(&song.changed(whole(0)))]));
        assert!(left < quiet * 1.2, "{second}: {left} and {quiet}");
    }
}

#[test]
fn an_effect_that_goes_on_into_an_empty_place_loses_nothing() {
    let song = two(lead(), "Small room", "Jet");
    let plain = file(&song, 4.0);
    let sound = file(&song.changed(onward(0, 5, 1.0)), 4.0);
    assert!(furthest(&sound, &plain) < 1e-4);
}
