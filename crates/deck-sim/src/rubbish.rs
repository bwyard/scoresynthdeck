//! Rubbish from outside: song files, settings, recordings and MIDI messages that are damaged or were never right.
//! They are refused or they work. Nothing stops, nothing gets louder than full, and no note stays behind.
//!
//! `PROPTEST_CASES=100000` looks for longer.

use crate::app::App;
use crate::gear;
use crate::jobs::Jobs;
use crate::midi::Device;
use crate::sounds;
use deck_core::{
    Alone, Arrange, BAR, BEAT, Change, Deck, EffectDial, Event, Extra, KEYS, Layer, Note, Order,
    Point, STEP, Song, Span, SpanChange, SweepDial, Take, Track,
};
use deck_files::disk::Place;
use deck_files::pretend::Pretend;
use proptest::prelude::*;
use serde_json::{Value, json};
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

const RATE: u32 = 48_000;

fn config(cases: u32) -> ProptestConfig {
    let is_asked = std::env::var_os("PROPTEST_CASES").is_some();
    let usual = ProptestConfig::default();
    ProptestConfig {
        cases: if is_asked { usual.cases } else { cases },
        // A failing case becomes a test of its own, not a file of numbers.
        failure_persistence: None,
        ..usual
    }
}

fn slow(layer: Option<usize>, dial: SweepDial) -> Change {
    Change::Sweep {
        layer,
        dial,
        from: 0.1,
        to: 0.9,
        bars: 2,
    }
}

/// A song with something in every corner of the file.
fn full() -> Song {
    let song = Song::default();
    let note = |at: i64| Note {
        at: at * STEP,
        length: STEP,
        part: at as u8,
        note: 60,
        velocity: 0.5,
        voice: song.parts[0],
        extra: Extra::default(),
    };
    let take = Take {
        id: 1,
        ticks: BAR,
        sample_rate: 8_000,
        sound: vec![0.25; 4_000].into(),
    };
    let layer = Layer {
        notes: (0..3).map(note).collect(),
        take: Some(take),
        ..Layer::default()
    };
    let point = |at| Point {
        at,
        pitch: 60.0,
        volume: 0.5,
    };
    let song = Song {
        layers: vec![layer],
        ..song
    };
    let song = song.drawn(&[point(0), point(BEAT)]).unwrap();
    let (part, step, note) = (1, 0, Some(33));
    [
        Change::Step { part, step, note },
        Change::Hit {
            part,
            at: 160,
            note,
        },
        Change::Arrange { how: Arrange::Copy },
        Change::Arrange {
            how: Arrange::Times { place: 0, times: 2 },
        },
        slow(Some(0), SweepDial::Knob { knob: 1 }),
        slow(
            None,
            SweepDial::Effect {
                dial: EffectDial::Echo,
            },
        ),
    ]
    .into_iter()
    .fold(song, Song::changed)
}

/// Every place in it, as serde calls them.
fn places(value: &Value, here: &str) -> Vec<String> {
    let within: Vec<String> = match value {
        Value::Array(all) => (all.iter().enumerate())
            .flat_map(|(at, one)| places(one, &format!("{here}/{at}")))
            .collect(),
        Value::Object(all) => (all.iter())
            .flat_map(|(name, one)| places(one, &format!("{here}/{name}")))
            .collect(),
        _ => vec![],
    };
    [vec![here.to_owned()], within].concat()
}

fn nonsense() -> impl Strategy<Value = Value> {
    let numbers = [
        0.0, -1.0, 0.5, 1.0, 1.000_001, 1e-40, 1e39, -1e39, 1e300, 3.4e38, 127.0, 40.0, 240.0,
    ];
    let whole = [
        i64::MIN,
        -1,
        0,
        1,
        2,
        8,
        17,
        127,
        128,
        255,
        256,
        7_680,
        1 << 40,
        i64::MAX,
    ];
    prop_oneof![
        prop::sample::select(numbers.to_vec()).prop_map(|x| json!(x)),
        prop::sample::select(whole.to_vec()).prop_map(|x| json!(x)),
        Just(json!(u64::MAX)),
        Just(json!(null)),
        Just(json!([])),
        Just(json!({})),
        Just(json!("")),
        Just(json!(true)),
    ]
}

/// What happens to one place in a file that still is JSON.
#[derive(Clone, Debug)]
enum Wrong {
    Is(Value),
    Gone,
    Twice,
}

fn wrong() -> impl Strategy<Value = Wrong> {
    prop_oneof![
        6 => nonsense().prop_map(Wrong::Is),
        1 => Just(Wrong::Gone),
        1 => Just(Wrong::Twice),
    ]
}

fn changed(mut value: Value, at: prop::sample::Index, wrong: Wrong) -> Value {
    let all = places(&value, "");
    let place = at.get(&all).clone();
    let (parent, name) = place.rsplit_once('/').unwrap_or_default();
    match (wrong, value.pointer_mut(parent)) {
        (Wrong::Is(new), _) => {
            if let Some(old) = value.pointer_mut(&place) {
                *old = new;
            }
        }
        (Wrong::Gone, Some(Value::Object(all))) => drop(all.remove(name)),
        (Wrong::Gone, Some(Value::Array(all))) if !all.is_empty() => {
            all.remove(name.parse::<usize>().unwrap_or_default());
        }
        (Wrong::Twice, Some(Value::Array(all))) => all.extend(all.clone()),
        _ => {}
    }
    value
}

/// A file with a few wrong places in it.
fn damaged(whole: Value) -> impl Strategy<Value = Vec<u8>> {
    prop::collection::vec((any::<prop::sample::Index>(), wrong()), 1..5).prop_map(move |all| {
        let value =
            (all.into_iter()).fold(whole.clone(), |value, (at, how)| changed(value, at, how));
        value.to_string().into_bytes()
    })
}

/// A file with other bytes in it, or a piece of it gone or there twice.
fn garbled(whole: Vec<u8>) -> impl Strategy<Value = Vec<u8>> {
    let index = any::<prop::sample::Index>;
    let bytes = prop::collection::vec((index(), any::<u8>()), 0..6);
    (bytes, index(), index(), 0..3_usize).prop_map(move |(bytes, one, two, times)| {
        let mut text = whole.clone();
        for (at, byte) in bytes {
            let at = at.index(text.len());
            text[at] = byte;
        }
        let [from, to] = {
            let mut ends = [one, two].map(|at| at.index(text.len()));
            ends.sort_unstable();
            ends
        };
        [&text[..from], &text[from..to].repeat(times), &text[to..]].concat()
    })
}

fn songs(disk: &Pretend) -> Place<'_> {
    Place::on(disk, Path::new("songs"))
}

fn put(disk: &Pretend, name: &str, bytes: &[u8]) {
    let written = songs(disk).write(name, "new", |file| file.write_all(bytes));
    written.unwrap();
}

/// The files of the full song.
fn disk() -> Pretend {
    let disk = Pretend::empty();
    deck_files::save(songs(&disk), "song-1", &full()).unwrap();
    disk
}

fn page() -> Vec<u8> {
    songs(&disk()).read("song-1.json").unwrap()
}

/// Plays it in every way for a moment.
fn play(song: &Song) -> Result<(), TestCaseError> {
    let ways = [
        Order::Run {
            count_in: false,
            whole: true,
        },
        Order::Run {
            count_in: false,
            whole: false,
        },
        Order::RunFrom {
            from: BEAT,
            place: Some(1),
        },
    ];
    for way in ways {
        let mut deck = Deck::new(RATE, Arc::new(song.clone()), Alone::default());
        let mut orders = [way].into_iter();
        let mut sound = vec![0.0; RATE as usize / 4];
        deck.fill(&mut sound, 2, || orders.next(), |_| {});
        prop_assert!(
            sound.iter().all(|x| x.abs() <= 1.0),
            "too loud, or no number"
        );
    }
    Ok(())
}

/// A file is refused, or it is a song like any other.
fn opens_well(bytes: &[u8]) -> Result<(), TestCaseError> {
    let disk = disk();
    put(&disk, "song-1.json", bytes);
    let Ok(song) = deck_files::open(songs(&disk), "song-1") else {
        return Ok(());
    };
    prop_assert!(song.is_sound());
    play(&song)?;
    let track = Track::Layer { layer: 0 };
    let span = Span {
        track,
        from: 0,
        to: BAR,
    };
    let edits = [
        Change::Bars { bars: 8 },
        Change::Notes {
            how: SpanChange::Higher { span, by: 12 },
        },
        Change::NewLayer,
        Change::Arrange { how: Arrange::Copy },
        Change::Arrange {
            how: Arrange::Remove { place: 0 },
        },
        Change::ClearLines,
    ];
    let edited = edits.into_iter().fold(song, Song::changed);
    prop_assert!(edited.is_sound(), "it is damaged after a change");
    play(&edited)?;
    deck_files::save(songs(&disk), "song-2", &edited).unwrap();
    let again = deck_files::open(songs(&disk), "song-2").map_err(|error| error.to_string());
    prop_assert_eq!(again, Ok(edited));
    Ok(())
}

/// The file of a sound that somebody kept, and its number.
fn kept_sound() -> (u64, Vec<u8>) {
    let disk = Pretend::empty();
    App::quiet().keep_sound_in(songs(&disk), 3, "Rust").unwrap();
    let name = deck_files::names(songs(&disk), deck_files::Saved::Sound).remove(0);
    let id = name.trim_start_matches("sound-").parse().unwrap();
    (id, songs(&disk).read(&format!("{name}.json")).unwrap())
}

/// A kept sound says why it can't be used, or it is a sound like any other. It is always in the list.
fn sound_works(id: u64, bytes: &[u8]) -> Result<(), TestCaseError> {
    let disk = Pretend::empty();
    put(&disk, &format!("sound-{id}.json"), bytes);
    let list = json!(sounds::list(songs(&disk)));
    prop_assert_eq!(list.as_array().map(Vec::len), Some(1));
    let app = App::quiet();
    let went = app.use_sound_in(songs(&disk), id, 5, &crate::sound_thread::Nobody);
    prop_assert_eq!(went.is_ok(), list[0]["problem"].is_null(), "{}", list);
    let song = app.look(deck_recorder::Recorder::to_save);
    prop_assert!(song.is_sound());
    let step = Change::Step {
        part: 5,
        step: 0,
        note: Some(60),
    };
    play(
        &song
            .changed(step)
            .changed(Change::Arrange { how: Arrange::Copy }),
    )?;
    sounds::throw(songs(&disk), id).unwrap();
    Ok(())
}

fn settings() -> Value {
    json!({
        "speaker": "wasapi:a", "microphone": null, "volume": 0.5,
        "jobs": [
            { "handle": { "device": "Keys", "kind": "control", "channel": 0, "number": 21 }, "job": "volume" },
            { "handle": { "device": "Keys", "kind": "note", "channel": 1, "number": 36 }, "job": "hold",
              "isReversed": true }
        ]
    })
}

fn settings_work(bytes: &[u8], messages: &[Vec<u8>]) -> Result<(), TestCaseError> {
    let disk = Pretend::empty();
    put(&disk, "settings.json", bytes);
    let chosen = gear::read(songs(&disk));
    prop_assert!((0.0..=1.0).contains(&chosen.volume), "{}", chosen.volume);
    let mut jobs = Jobs::new(chosen.jobs, chosen.bend);
    for message in messages {
        jobs.hear("Keys", message);
    }
    for (_, value) in jobs.turns(|_| 0.5) {
        prop_assert!((0.0..=1.0).contains(&value));
    }
    jobs.presses();
    Ok(())
}

fn message() -> impl Strategy<Value = Vec<u8>> {
    let notes = (0x80_u8..0xA0, 30_u8..70, 0_u8..=127).prop_map(|(a, b, c)| vec![a, b, c]);
    let knobs = (0xB0_u8..0xC0, 0_u8..=127, 0_u8..=127).prop_map(|(a, b, c)| vec![a, b, c]);
    let wheels = (0xE0_u8..0xF0, 0_u8..=127, 0_u8..=127).prop_map(|(a, b, c)| vec![a, b, c]);
    prop_oneof![
        4 => notes,
        2 => knobs,
        1 => wheels,
        1 => prop::collection::vec(any::<u8>(), 0..6),
    ]
}

/// What somebody does with a MIDI device.
#[derive(Clone, Debug)]
enum Hand {
    Sends(usize, Vec<u8>),
    Learns(&'static str),
    PullsOut(usize),
}

fn hand() -> impl Strategy<Value = Hand> {
    prop_oneof![
        20 => (0..3_usize, message()).prop_map(|(at, message)| Hand::Sends(at, message)),
        1 => prop::sample::select(vec!["hold", "play", "volume", "knob1"]).prop_map(Hand::Learns),
        1 => (0..3_usize).prop_map(Hand::PullsOut),
    ]
}

proptest! {
    #![proptest_config(config(200))]

    #[test]
    fn a_damaged_song_is_refused_or_plays(bytes in damaged(serde_json::from_slice(&page()).unwrap())) {
        opens_well(&bytes)?;
    }

    #[test]
    fn a_garbled_song_is_refused_or_plays(bytes in garbled(page())) {
        opens_well(&bytes)?;
    }

    #[test]
    fn anything_at_all_in_a_song_file_is_refused(bytes in prop::collection::vec(any::<u8>(), 0..200)) {
        opens_well(&bytes)?;
    }

    #[test]
    fn a_damaged_kept_sound_says_so_or_plays(
        bytes in damaged(serde_json::from_slice(&kept_sound().1).unwrap()),
    ) {
        sound_works(kept_sound().0, &bytes)?;
    }

    #[test]
    fn a_garbled_kept_sound_says_so_or_plays(bytes in garbled(kept_sound().1)) {
        sound_works(kept_sound().0, &bytes)?;
    }

    #[test]
    fn a_garbled_recording_is_silent_or_plays(
        bytes in garbled(songs(&disk()).read("microphone-1.wav").unwrap()),
    ) {
        let disk = disk();
        put(&disk, "microphone-1.wav", &bytes);
        play(&deck_files::open(songs(&disk), "song-1").unwrap())?;
    }

    #[test]
    fn a_recording_opens_as_it_was_or_not_at_all_when_it_has_impossible_numbers(
        sound in prop::collection::vec(
            prop_oneof![9 => -1.0_f32..1.0, 1 => prop::num::f32::ANY],
            1..40,
        ),
    ) {
        let disk = disk();
        let song = full().with_all_layers(|layer| Layer {
            take: layer.take.map(|take| Take { sound: sound.clone().into(), id: 2, ..take }),
            ..layer
        });
        deck_files::save(songs(&disk), "song-2", &song).unwrap();
        let opened = deck_files::open(songs(&disk), "song-2").unwrap();
        let wanted = if sound.iter().all(|x| x.is_finite()) { sound } else { vec![] };
        for take in opened.all_layers().filter_map(|layer| layer.take.as_ref()) {
            prop_assert_eq!(&*take.sound, wanted.as_slice());
        }
        play(&opened)?;
    }

    #[test]
    fn damaged_settings_work_or_are_forgotten(
        bytes in prop_oneof![damaged(settings()), garbled(settings().to_string().into_bytes())],
        messages in prop::collection::vec(message(), 0..20),
    ) {
        settings_work(&bytes, &messages)?;
    }

    #[test]
    fn whatever_midi_devices_send_nothing_sounds_on_after_they_are_pulled_out(
        hands in prop::collection::vec(hand(), 1..60),
    ) {
        const ORGAN: u8 = 9;
        let app = App::quiet();
        let mut speakers = app.speakers((RATE, 1), Alone::default());
        let mut listen = |frames: usize| {
            let mut sound = vec![0.0_f32; frames];
            speakers.fill(&mut sound, &app.wires, (Instant::now(), Duration::ZERO));
            app.pass_on(&crate::sound_thread::Nobody);
            sound.iter().fold(0.0_f32, |most, x| if x.is_nan() { f32::INFINITY } else { most.max(x.abs()) })
        };
        (0..=16).for_each(|part| app.wires.order(Order::Play(Event::Sound { part, sound: ORGAN })));
        app.wires.order(Order::Play(Event::Volume { part: KEYS, value: 1.0 }));
        let devices = [("Keys", false), ("Pads", false), ("Panel", true)]
            .map(|(name, is_panel)| Device::new(name.into(), is_panel));
        for hand in hands {
            match hand {
                Hand::Sends(at, message) => devices[at].hear(&app.reach(), &message),
                Hand::Learns(job) => app.learn(Some(job)),
                Hand::PullsOut(at) => devices[at].unplug(&app.reach()),
            }
            prop_assert!(listen(240) <= 1.0);
        }
        for device in &devices {
            device.unplug(&app.reach());
        }
        listen(RATE as usize * 2);
        let left = listen(RATE as usize / 10);
        prop_assert!(left < 1e-3, "something sounds on: {left}");
    }
}
