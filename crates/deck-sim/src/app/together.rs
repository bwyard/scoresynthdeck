//! The parts of the app that were made one after the other, in one song: a sample on a pad and in a layer, a synth of
//! our own, loops of different length, a fill, an ending and a swing.

use super::faults::{Plugs, RATE, USUAL, told};
use super::*;
use crate::loops;
use crate::samples::tests::tone;
use deck_core::{
    Arrange, BAR, BEAT, Ending, EndingKind, Extra, KEYS, Layer, Note, Output, Part, SOUNDS, STEP,
    When, render,
};
use std::path::PathBuf;

const PAD: u8 = 2;
/// The layers of the song, from the bottom.
const NAMES: [&str; 3] = ["Big mono", "Drip", "Warm poly"];

struct Nobody;

impl Window for Nobody {
    fn tell(&self, _: &str, _: impl Serialize + Clone) {}
}

fn note(at: i64, note: u8, voice: Part) -> Note {
    Note {
        at,
        length: BEAT,
        part: KEYS,
        note,
        velocity: 0.6,
        voice,
        extra: Extra::default(),
    }
}

fn number_of(sound: &str) -> u8 {
    let at = SOUNDS.iter().position(|one| one.name == sound).unwrap();
    u8::try_from(at).unwrap()
}

fn layer(notes: Vec<Note>, bars: Option<u8>, when: When) -> Layer {
    Layer {
        notes,
        bars,
        when,
        ..Layer::default()
    }
}

/// A folder for the songs, and an app in which somebody made this song in it. The file that the sample came from is
/// gone.
fn made(app: App) -> (tempfile::TempDir, App) {
    let folder = tempfile::tempdir().unwrap();
    let file: PathBuf = folder.path().join("from a stick.wav");
    std::fs::write(&file, tone(9_000, 0.09)).unwrap();
    let place = folder.path().into();
    let dressed = app.use_file((place, &file), "Drip", PAD, &Nobody).unwrap();
    std::fs::remove_file(&file).unwrap();
    let drip = dressed.parts[usize::from(PAD)];
    let [keys, ..] = dressed.parts;
    let with = |name| Part {
        sound: number_of(name),
        ..keys
    };
    let (bass, chords) = (with(NAMES[0]), with(NAMES[2]));
    let song = Song {
        bars: 4,
        tempo: 150.0,
        layers: vec![
            // One bar, and two notes that slide into each other.
            layer(
                vec![note(0, 36, bass), note(BEAT / 2, 43, bass)],
                Some(1),
                When::Always,
            ),
            // Three bars, so it is never in step with the others.
            layer(
                vec![note(0, 60, drip), note(BAR + STEP, 67, drip)],
                Some(3),
                When::Always,
            ),
            // The fill: only in the last bar.
            layer(
                vec![note(3 * BAR, 60, chords), note(3 * BAR, 64, chords)],
                None,
                When::LastBar,
            ),
        ],
        ..app.look(Recorder::to_save)
    };
    let step = |song: Song, step| {
        song.changed(Change::Step {
            part: PAD,
            step,
            note: Some(60),
        })
    };
    let swung = song.changed(Change::Swing { amount: 0.6 });
    let song = step(step(swung, 4), 12).changed(Change::Arrange {
        how: Arrange::Ending {
            place: 0,
            ending: Some(Ending {
                kind: EndingKind::Silence,
                beats: 1,
            }),
        },
    });
    app.go_on_with(song);
    (folder, app)
}

fn song_of(app: &App) -> Song {
    app.look(Recorder::to_save)
}

fn sound(song: &Song) -> Vec<f32> {
    render(&Arc::new(song.clone()), RATE, 1)
}

/// Without a word about which moment differs, because there are hundreds of thousands.
fn is_same(one: &[f32], other: &[f32]) -> bool {
    one == other
}

fn loudest(sound: &[f32]) -> f32 {
    sound.iter().fold(0.0, |top, x| top.max(x.abs()))
}

#[test]
fn a_song_with_everything_in_it_sounds_the_same_when_it_is_opened_again() {
    let (folder, app) = made(App::quiet());
    let song = song_of(&app);
    let before = sound(&song);
    for (gone, name) in NAMES.iter().enumerate() {
        let mut less = song.clone();
        less.layers.remove(gone);
        assert!(sound(&less) != before, "{name} is not heard");
    }
    let without = |step| {
        song.clone().changed(Change::Step {
            part: PAD,
            step,
            note: None,
        })
    };
    assert!(sound(&without(4)) != before, "the pad is not heard");
    assert!(
        sound(&without(12)) != before,
        "the pad is not heard before the ending"
    );
    // The last beat is silent, and takes 0.4 seconds.
    let last = before.len() - RATE as usize / 10;
    assert!(loudest(&before[last..]) < 1e-4);

    let (name, _) = app.save_in(folder.path()).unwrap();
    let text = std::fs::read_to_string(folder.path().join(format!("{name}.json"))).unwrap();
    assert!(text.contains("\"format\":5"));
    let later = App::quiet();
    later.open_in(folder.path(), &name).unwrap();
    assert_eq!((later.trouble(), song_of(&later)), (None, song.clone()));
    assert!(is_same(&sound(&song_of(&later)), &before));
    // And once more, from what the later one wrote down.
    later.keep_in(folder.path());
    let last = App::quiet();
    last.bring_back(folder.path());
    assert!(is_same(&sound(&song_of(&last)), &before));
}

/// A synth and a sample that somebody kept, and one of `BeepBox`, on the keys and pads of the song that swings.
#[test]
fn a_song_that_swings_with_kept_sounds_and_one_of_beepbox_opens_the_same() {
    let (folder, app) = made(App::quiet());
    let place = folder.path();
    let dress = |part: u8, to: Part| app.dress(&[(part, to)], &Nobody).unwrap();
    let keys = song_of(&app).parts[usize::from(KEYS)];
    let sound_of = |name, knobs| Part {
        sound: number_of(name),
        knobs,
        ..keys
    };
    dress(KEYS, sound_of("BeepBox FM", [0.3, 0.8, 0.2, 0.6]));
    let fm = app.keep_sound_in(place.into(), KEYS, "My bell").unwrap();
    let drip = app.keep_sound_in(place.into(), PAD, "My drip").unwrap();
    dress(KEYS, sound_of("Warm poly", [0.5; 4]));
    let used = |id, part| {
        let dressed = app.use_sound_in(place.into(), id, part, &Nobody).unwrap();
        dressed.parts[usize::from(part)]
    };
    let voices = [
        used(fm.id, 4),
        used(drip.id, 5),
        sound_of("BeepBox FM", [0.7, 0.2, 0.9, 0.1]),
    ];
    let mut song = song_of(&app);
    let late = |voice| {
        layer(
            vec![note(STEP, 60, voice), note(3 * STEP, 64, voice)],
            None,
            When::Always,
        )
    };
    song.layers.extend(voices.map(late));
    app.go_on_with(song);

    let song = song_of(&app);
    let before = sound(&song);
    for gone in NAMES.len()..song.layers.len() {
        let mut less = song.clone();
        less.layers.remove(gone);
        assert!(sound(&less) != before, "layer {gone} is not heard");
    }
    let straight = song.clone().changed(Change::Swing { amount: 0.0 });
    assert!(sound(&straight) != before, "the swing is not heard");

    // The song does not need the kept sounds any more.
    let (name, _) = app.save_in(place).unwrap();
    for id in [fm.id, drip.id] {
        crate::sounds::throw(place.into(), id).unwrap();
    }
    let later = App::quiet();
    later.open_in(place, &name).unwrap();
    assert_eq!((later.trouble(), song_of(&later)), (None, song));
    assert!(is_same(&sound(&song_of(&later)), &before));
}

#[test]
fn the_speaker_goes_away_in_the_middle_of_it_and_the_song_plays_the_same_afterwards() {
    let plugs = Plugs::default();
    plugs.are(&[USUAL]);
    let app = plugs.app();
    app.first_sound();
    let (_folder, app) = made(app);
    let song = song_of(&app);
    let play = || {
        app.wires.order(Order::Click(false));
        app.wires.order(Order::Run {
            count_in: false,
            whole: false,
        });
        plugs.hear(&app, RATE as usize)
    };
    // The first speaker heard how the song was made, so the second one is where it is compared from.
    play();
    let away_and_back = || {
        told(&app);
        plugs.pull_out(&app);
        plugs.are(&[USUAL]);
        app.look_for_sound();
        assert_eq!(app.problem(), None);
        told(&app);
        let silence = plugs.hear(&app, RATE as usize / 10);
        assert!(loudest(&silence) == 0.0, "it plays by itself");
        play()
    };
    let first = away_and_back();
    assert!(loudest(&first) > 0.05);
    assert!(is_same(&away_and_back(), &first));
    assert_eq!(song_of(&app), song);
}

/// The files of the layers begin together, so in another program they are the song again. The last thing that every
/// sound goes through makes loud moments a little rounder, the whole song more than each layer. That is taken off here.
#[test]
fn the_files_of_the_layers_are_together_the_whole_song_with_its_sample() {
    let (folder, app) = made(App::quiet());
    let song = song_of(&app);
    let apart = app
        .save_apart_in(folder.path(), true, &Nobody)
        .and_then(|apart| serde_json::to_value(apart).map_err(|error| error.to_string()))
        .unwrap();
    assert_eq!(apart["files"], 4);
    let inside = folder.path().join(apart["folder"].as_str().unwrap());
    let read = |file: PathBuf| -> Vec<f32> {
        let wav = hound::WavReader::open(file).unwrap();
        let full = f32::from(i16::MAX) * 256.0;
        let sound = wav.into_samples::<i32>();
        sound.map(|x| x.unwrap() as f32 / full).collect()
    };
    let mut names: Vec<_> = std::fs::read_dir(&inside)
        .unwrap()
        .map(|file| file.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort_unstable();
    let wanted = ["1 Big mono", "2 Drip", "3 Warm poly", "Beat"];
    assert_eq!(names, wanted.map(|name| format!("{name}.wav")));
    let files: Vec<_> = names.iter().map(|name| read(inside.join(name))).collect();
    let whole = sound(&song);
    let most = whole
        .iter()
        .enumerate()
        .map(|(at, x)| {
            let all: f32 = files
                .iter()
                .map(|file| file.get(at).map_or(0.0, |x| x.atanh()))
                .sum();
            (x.atanh() - all).abs()
        })
        .fold(0.0, f32::max);
    assert!((0.1..0.9).contains(&loudest(&whole)));
    assert!(most < 5e-4, "{most}");
}

#[test]
fn a_synth_and_a_sample_go_into_another_song_as_kept_loops() {
    let (folder, app) = made(App::quiet());
    let song = song_of(&app);
    // What each of them sounds like without the rest.
    let alone = |song: &Song, layer: usize| {
        let mut only = song.clone();
        only.layers = vec![only.layers[layer].clone()];
        only.steps = Song::default().steps;
        sound(&only)
    };
    let kept = [0, 1].map(|layer| {
        let kept = app.keep_loop_in(folder.path(), Some(layer)).unwrap();
        serde_json::to_value(kept).unwrap()
    });
    assert_eq!(
        kept.clone().map(|it| it["title"].clone()),
        ["Big mono", "Drip"]
    );
    let formats = kept.clone().map(|it| {
        let name = it["name"].as_str().unwrap();
        let text = std::fs::read_to_string(folder.path().join(format!("{name}.json"))).unwrap();
        let head: serde_json::Value = serde_json::from_str(&text).unwrap();
        (
            head["format"].clone(),
            head["samples"].as_array().map_or(0, Vec::len),
        )
    });
    assert_eq!(formats, [(4.into(), 0), (5.into(), 1)]);

    // Another song, that never heard of the sample.
    let other = App::quiet();
    other.go_on_with(Song {
        bars: song.bars,
        tempo: song.tempo,
        swing: song.swing,
        order: song.order.clone(),
        ..Song::default()
    });
    for it in &kept {
        let name = it["name"].as_str().unwrap();
        other.put_loop_in(folder.path(), name).unwrap();
    }
    let now = song_of(&other);
    assert_eq!((now.layers.len(), now.samples.len()), (2, 1));
    for layer in [0, 1] {
        assert_eq!(now.layers[layer].output, Output::default());
        assert!(
            alone(&now, layer) == alone(&song, layer),
            "{}",
            NAMES[layer]
        );
    }
    let (name, _) = other.save_in(folder.path()).unwrap();
    let later = App::quiet();
    later.open_in(folder.path(), &name).unwrap();
    assert!(is_same(&sound(&song_of(&later)), &sound(&now)));

    // Without the file of the sample it says so, and the song stays as it is.
    std::fs::remove_dir_all(folder.path().join(samples::FOLDER)).unwrap();
    let list = serde_json::to_value(loops::list(folder.path())).unwrap();
    let problems =
        [&list[0]["problem"], &list[1]["problem"]].map(|it| it.as_str().unwrap_or_default());
    assert_eq!(
        problems,
        ["Drip is missing. Open the same file again first", ""]
    );
    let drip = kept[1]["name"].as_str().unwrap();
    let problem = later.put_loop_in(folder.path(), drip).err().unwrap();
    assert!(
        problem.to_string().starts_with("Drip is missing"),
        "{problem}"
    );
    assert!(is_same(&sound(&song_of(&later)), &sound(&now)));
}

#[test]
fn a_loop_with_a_sample_is_kept_heard_put_in_another_song_and_thrown_away() {
    let (folder, app) = made(App::quiet());
    let first = song_of(&app);
    let kept = app.keep_loop_in(folder.path(), Some(1)).unwrap();
    let kept = serde_json::to_value(kept).unwrap();
    let name = kept["name"].as_str().unwrap();
    assert_eq!(
        (&kept["title"], &kept["problem"]),
        (&"Drip".into(), &serde_json::Value::Null)
    );
    let (first_name, _) = app.save_in(folder.path()).unwrap();

    // Another song with nothing in it. It never heard of the sample.
    let other = App::quiet();
    other.go_on_with(Song {
        tempo: first.tempo,
        ..Song::default()
    });
    let empty = song_of(&other);
    let mut speakers = other.speakers((RATE, 2), deck_core::Alone::default());
    let mut hear = |app: &App| {
        let mut second = vec![0.0; RATE as usize * 2];
        speakers.fill(&mut second, &app.wires, (Instant::now(), Duration::ZERO));
        loudest(&second)
    };
    other.wires.order(Order::Click(false));
    assert!(other.hear_loop_in(folder.path(), name).unwrap());
    assert!(hear(&other) > 0.05, "the loop is not heard by itself");
    assert_eq!(song_of(&other), empty);
    // Whatever is done with the sounds goes back to the song, which is silent.
    let own = samples::list(folder.path().into())[0].id;
    let place = folder.path().into();
    other.use_sample(place, own, 5, &Nobody).unwrap();
    hear(&other);
    assert!(hear(&other) < 1e-3, "the loop goes on");
    other.undo(&Nobody);
    assert_eq!(song_of(&other).samples.len(), 0);

    other.put_loop_in(folder.path(), name).unwrap();
    let second = song_of(&other);
    let (second_name, _) = other.save_in(folder.path()).unwrap();
    assert_eq!((second.layers.len(), second.samples.len()), (1, 1));
    let sounds = [&first, &second].map(sound);
    assert!(loudest(&sounds[1]) > 0.05);

    other.throw_loop_in(folder.path(), name).unwrap();
    assert_eq!(loops::list(folder.path()).len(), 0);
    assert!(other.hear_loop_in(folder.path(), name).is_err());
    assert!(other.put_loop_in(folder.path(), name).is_err());
    // The sample is in no loop any more, and stays for both songs.
    for (name, before) in [first_name, second_name].iter().zip(&sounds) {
        let later = App::quiet();
        later.open_in(folder.path(), name).unwrap();
        assert_eq!(later.trouble(), None);
        assert!(sound(&song_of(&later)) == *before, "{name}");
    }
}

/// The two largest samples a song can have. With `--nocapture` it tells how long everything takes.
#[test]
fn the_largest_samples_are_opened_cut_played_and_opened_again_in_time() {
    let folder = tempfile::tempdir().unwrap();
    let write = |name: &str, frames: u32, every: u32| {
        let spec = hound::WavSpec {
            channels: 2,
            sample_rate: RATE,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let file = folder.path().join(name);
        let mut wav = hound::WavWriter::create(&file, spec).unwrap();
        for at in 0..frames {
            let since = at % every;
            let x = if since < 4_800 && since % 100 < 50 {
                9_000_i16
            } else {
                0
            };
            wav.write_sample(x).unwrap();
            wav.write_sample(x).unwrap();
        }
        wav.finalize().unwrap();
        file
    };
    let most = u32::try_from(deck_core::MOST_FRAMES).unwrap();
    let files = [
        write("One.wav", most, 24_000),
        write("Two.wav", most, 36_000),
        write("Three.wav", 48_000, 48_000),
    ];
    let place = || folder.path().into();
    let timed = |what: &str, longest: f32, does: &mut dyn FnMut()| {
        let begun = Instant::now();
        does();
        let took = begun.elapsed().as_secs_f32();
        eprintln!("{what}: {took:.2} s");
        assert!(took < longest, "{what} takes {took} s");
    };
    let app = App::quiet();
    timed("hear a file of 5 minutes", 20.0, &mut || {
        app.try_file(&files[0]).unwrap();
    });
    timed("use it", 20.0, &mut || {
        app.use_file((place(), &files[0]), "One", 1, &Nobody)
            .unwrap();
    });
    timed("use another one", 20.0, &mut || {
        app.use_file((place(), &files[1]), "Two", 2, &Nobody)
            .unwrap();
    });
    let id = song_of(&app).samples[0].id;
    let mut hits = Vec::new();
    timed("find its hits", 20.0, &mut || {
        hits = app.chop(id, (0.0, 1.0), 0.5);
    });
    assert!(hits.len() == deck_core::MOST_PIECES, "{}", hits.len());
    timed("draw it", 2.0, &mut || {
        assert_eq!(app.outline(id, (0.0, 1.0), 1_000).len(), 1_000);
    });
    let full = song_of(&app);
    let problem = app.use_file((place(), &files[2]), "Three", 3, &Nobody);
    assert!(problem.err().unwrap().contains("10 minutes"));
    assert_eq!(song_of(&app), full);

    let hit = |part| Order::Hit {
        part,
        velocity: 0.8,
    };
    let mut speakers = app.speakers((RATE, 2), deck_core::Alone::default());
    for part in [1, 2] {
        app.wires.order(hit(part));
    }
    let mut second = vec![0.0; RATE as usize * 2];
    timed("play a second of both", 0.5, &mut || {
        speakers.fill(&mut second, &app.wires, (Instant::now(), Duration::ZERO));
    });
    assert!(loudest(&second) > 0.05);
    app.edit(Change::Step {
        part: 1,
        step: 0,
        note: Some(60),
    })
    .unwrap();
    let (name, _) = app.save_in(folder.path()).unwrap();
    let later = App::quiet();
    timed("open the song", 40.0, &mut || {
        later.open_in(folder.path(), &name).unwrap();
    });
    assert_eq!((later.trouble(), song_of(&later)), (None, song_of(&app)));
}
