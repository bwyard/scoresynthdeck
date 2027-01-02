//! Exports every layer of a song as a sound file of its own, to go on with them in another program.

use deck_core::Song;
use deck_files::{Result, check_length, sound_of, write_sound};
use serde::Serialize;
use std::fs;
use std::path::Path;
use ts_rs::TS;

/// Softer than the last step of a sound file.
const SILENT: f32 = 1e-7;

const MOST_FOLDERS: u32 = 10_000;

/// A layer that can have a sound file.
#[derive(Debug, PartialEq, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct LayerApart {
    name: String,
    /// It is heard nowhere, so it gets no file.
    is_off: bool,
}

/// What was made.
#[derive(Debug, PartialEq, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct ExportedApart {
    /// The name of their folder.
    folder: String,
    files: usize,
    /// The layers without a file, because nothing of them is heard.
    left_out: Vec<String>,
}

pub fn layers_of(song: &Song) -> Vec<LayerApart> {
    let layers = song.stems().into_iter().map(|stem| LayerApart {
        name: stem.name,
        is_off: stem.is_off,
    });
    layers.collect()
}

/// Every system has some signs that can't be in the name of a file.
fn file_name(layer: &str) -> String {
    let safe: String = layer
        .chars()
        .map(|x| {
            if x.is_control() || "<>:\"/\\|?*".contains(x) {
                ' '
            } else {
                x
            }
        })
        .collect();
    format!("{safe}.wav")
}

/// The first one that is not there yet, so that none is ever replaced.
fn free_folder(folder: &Path, song: &str) -> Result<String> {
    (1..=MOST_FOLDERS)
        .map(|at| {
            if at == 1 {
                format!("{song} layers")
            } else {
                format!("{song} layers {at}")
            }
        })
        .find(|name| !folder.join(name).exists())
        .ok_or_else(|| "there are too many of its folders already".into())
}

/// Makes the files. All of them begin together and are equally long. `goes_on` hears which one is next, of
/// how many, and says whether they are still wanted.
pub fn export(
    folder: &Path,
    name: &str,
    song: &Song,
    goes_on: impl FnMut(usize, usize) -> bool,
) -> Result<ExportedApart> {
    check_length(song)?;
    let name = free_folder(folder, name)?;
    // Only when all of them are whole, the folder gets its name.
    let new = folder.join(format!("{name}.new"));
    if new.exists() {
        fs::remove_dir_all(&new)?;
    }
    fs::create_dir_all(&new)?;
    let made = write_all(&new, song, goes_on).and_then(|(files, left_out)| {
        fs::rename(&new, folder.join(&name))?;
        Ok(ExportedApart {
            folder: name,
            files,
            left_out,
        })
    });
    if made.is_err() {
        // What went wrong is more important than what is left of it.
        let _ = fs::remove_dir_all(&new);
    }
    made
}

/// Gives how many files there are, and which layers have none.
fn write_all(
    folder: &Path,
    song: &Song,
    mut goes_on: impl FnMut(usize, usize) -> bool,
) -> Result<(usize, Vec<String>)> {
    let has_sides = song.has_sides();
    let (off, on): (Vec<_>, Vec<_>) = song.stems().into_iter().partition(|stem| stem.is_off);
    let mut left_out: Vec<_> = off.into_iter().map(|stem| stem.name).collect();
    let mut made = Vec::new();
    let count = on.len();
    for (at, stem) in (1..).zip(on) {
        if !goes_on(at, count) {
            return Err("stopped, and nothing was kept".into());
        }
        // Only one is in memory at a time. A long song takes hundreds of megabytes.
        let sound = sound_of(stem.song, has_sides);
        if sound.iter().all(|x| x.abs() < SILENT) {
            left_out.push(stem.name);
            continue;
        }
        let file = folder.join(file_name(&stem.name));
        write_sound(&mut fs::File::create(&file)?, has_sides, &sound)?;
        made.push((file, sound.len()));
    }
    let Some(longest) = made.iter().map(|(_, length)| *length).max() else {
        return Err("nothing in it is heard".into());
    };
    for (file, length) in &made {
        let mut wav = hound::WavWriter::append(file)?;
        (*length..longest).try_for_each(|_| wav.write_sample(0))?;
        wav.finalize()?;
    }
    Ok((made.len(), left_out))
}

#[cfg(test)]
mod tests {
    use super::*;
    use deck_core::{
        Arrange, BAR, Change, Event, Extra, GROUPS, Group, Layer, Note, SOUNDS, SoundGroup, Source,
        Speakers, Take, first_parts, name_of,
    };
    use deck_files::{Saved, names};
    use proptest::prelude::*;

    const RATE: u32 = 48_000;

    /// A bar is a second and a half, so that this is quick.
    fn beat() -> Song {
        Song {
            tempo: 160.0,
            bars: 1,
            ..Song::default()
        }
        .changed(Change::Step {
            part: 1,
            step: 0,
            note: Some(33),
        })
    }

    fn layer(sound: u8, note: u8) -> Layer {
        let voice = deck_core::changed(first_parts(), Event::Sound { part: 0, sound })[0];
        let note = Note {
            at: 0,
            length: BAR / 2,
            part: 0,
            note,
            velocity: 0.8,
            voice,
            extra: Extra::default(),
        };
        Layer {
            notes: vec![note],
            ..Layer::default()
        }
    }

    fn voice(loudness: f32) -> Layer {
        let sound: Vec<f32> = (0..RATE)
            .map(|at| (at as f32 * 0.05).sin() * loudness)
            .collect();
        Layer {
            take: Some(Take {
                id: 5,
                ticks: BAR,
                sample_rate: RATE,
                sound: sound.into(),
            }),
            ..Layer::default()
        }
    }

    /// The samples of every file, by name.
    fn sounds(folder: &Path) -> Vec<(String, Vec<i32>)> {
        let mut all: Vec<_> = fs::read_dir(folder)
            .unwrap()
            .map(|file| {
                let file = file.unwrap();
                let mut wav = hound::WavReader::open(file.path()).unwrap();
                let sound = wav.samples::<i32>().map(|x| x.unwrap()).collect();
                (file.file_name().into_string().unwrap(), sound)
            })
            .collect();
        all.sort();
        all
    }

    fn there(folder: &Path) -> Vec<String> {
        let mut all: Vec<_> = fs::read_dir(folder)
            .unwrap()
            .map(|file| file.unwrap().file_name().into_string().unwrap())
            .collect();
        all.sort();
        all
    }

    #[test]
    fn every_layer_gets_a_file_with_only_that_layer_and_all_are_equally_long() -> Result<()> {
        let place = tempfile::tempdir()?;
        let song = Song {
            layers: vec![layer(9, 60), voice(0.5), layer(9, 64)],
            ..beat()
        };
        let mut steps = Vec::new();
        let exported = export(place.path(), "song-7", &song, |at, of| {
            steps.push((at, of));
            true
        })?;
        assert_eq!(
            (exported.folder.as_str(), exported.files),
            ("song-7 layers", 4)
        );
        assert_eq!(exported.left_out, [] as [&str; 0]);
        assert_eq!(steps, [(1, 4), (2, 4), (3, 4), (4, 4)]);
        assert_eq!(there(place.path()), ["song-7 layers"]);
        let files = sounds(&place.path().join("song-7 layers"));
        let organ = name_of(&song.layers[0].notes[0].voice);
        let wanted = [
            format!("1 {organ}.wav"),
            "2 Microphone.wav".into(),
            format!("3 {organ} 2.wav"),
            "Beat.wav".into(),
        ];
        let names: Vec<_> = files.iter().map(|(name, _)| name.clone()).collect();
        assert_eq!(names, wanted);
        let length = files[0].1.len();
        assert!(length >= 6 * RATE as usize);
        for (name, sound) in &files {
            assert_eq!(sound.len(), length, "{name}");
        }
        // Each is what the song sounds like with nothing else in it.
        let alone = Song {
            layers: vec![layer(9, 60)],
            ..song.clone()
        }
        .changed(Change::Mute {
            layer: None,
            muted: true,
        });
        export(place.path(), "alone", &alone, |_, _| true)?;
        let alone = &sounds(&place.path().join("alone layers"))[0].1;
        assert_eq!(files[0].1[..alone.len()], alone[..]);
        assert!(files[0].1[alone.len()..].iter().all(|x| *x == 0));
        Ok(())
    }

    #[test]
    fn what_is_off_or_silent_is_left_out_and_named() -> Result<()> {
        let place = tempfile::tempdir()?;
        let song = Song {
            layers: vec![layer(9, 60), layer(3, 60), voice(0.0), Layer::default()],
            ..beat()
        }
        .changed(Change::Mute {
            layer: Some(1),
            muted: true,
        })
        .changed(Change::Loudness {
            layer: None,
            volume: 0.0,
        });
        let off: Vec<_> = layers_of(&song).into_iter().map(|it| it.is_off).collect();
        assert_eq!(off, [false, true, false, true]);
        let exported = export(place.path(), "song-7", &song, |_, _| true)?;
        assert_eq!(exported.files, 1);
        let second = format!("2 {}", name_of(&song.layers[1].notes[0].voice));
        assert_eq!(exported.left_out, [second.as_str(), "Beat", "3 Microphone"]);
        Ok(())
    }

    #[test]
    fn a_side_makes_all_of_them_stereo() -> Result<()> {
        let place = tempfile::tempdir()?;
        let song = Song {
            layers: vec![layer(9, 60)],
            ..beat()
        }
        .changed(Change::Output {
            source: Source::Layer { layer: 0 },
            output: deck_core::Output {
                group: SoundGroup::Two,
                speakers: Speakers::Left,
            },
        });
        export(place.path(), "song-7", &song, |_, _| true)?;
        for name in there(&place.path().join("song-7 layers")) {
            let file = place.path().join("song-7 layers").join(name);
            assert_eq!(hound::WavReader::open(file)?.spec().channels, 2);
        }
        Ok(())
    }

    #[test]
    fn the_whole_song_is_in_it_once_and_a_part_that_is_open_four_times() -> Result<()> {
        let place = tempfile::tempdir()?;
        let song = Song {
            layers: vec![layer(9, 60)],
            ..beat()
        }
        .changed(Change::Arrange { how: Arrange::Copy })
        .changed(Change::Bars { bars: 2 });
        let length = |song: &Song| -> Result<f64> {
            let exported = export(place.path(), "song-7", song, |_, _| true)?;
            let file = place.path().join(exported.folder).join("Beat.wav");
            Ok(f64::from(hound::WavReader::open(file)?.duration()) / f64::from(RATE))
        };
        let (whole, part) = (length(&song)?, length(&song.only_open())?);
        assert!((4.5..5.5).contains(&whole), "{whole}");
        assert!((12.0..13.0).contains(&part), "{part}");
        // Nothing is ever replaced.
        assert_eq!(there(place.path()), ["song-7 layers", "song-7 layers 2"]);
        Ok(())
    }

    #[test]
    fn when_it_is_stopped_or_can_not_go_on_nothing_is_left_of_it() -> Result<()> {
        let place = tempfile::tempdir()?;
        let song = Song {
            layers: vec![layer(9, 60)],
            ..beat()
        };
        assert!(export(place.path(), "song-7", &song, |at, _| at < 2).is_err());
        assert!(export(place.path(), "song-7", &Song::default(), |_, _| true).is_err());
        let off = song.clone().changed(Change::Mute {
            layer: Some(0),
            muted: true,
        });
        assert!(export(place.path(), "song-7", &off.only_open(), |_, _| true).is_ok());
        let long = Song {
            tempo: 40.0,
            ..song.clone()
        };
        let long = (0..40).fold(long.changed(Change::Bars { bars: 8 }), |song, _| {
            song.changed(Change::Arrange {
                how: Arrange::Again { section: 0 },
            })
        });
        assert!(export(place.path(), "long", &long, |_, _| true).is_err());
        // A power cut left half of it. It is made again.
        let half = place.path().join("song-7 layers 2.new");
        fs::create_dir(&half)?;
        fs::write(half.join("9 Old.wav"), "half")?;
        export(place.path(), "song-7", &song, |_, _| true)?;
        assert_eq!(there(place.path()), ["song-7 layers", "song-7 layers 2"]);
        assert_eq!(there(&place.path().join("song-7 layers 2")).len(), 2);
        assert_eq!(names(place.path(), Saved::Song), [] as [String; 0]);
        // A file is where the folder has to be.
        let file = place.path().join("file");
        fs::write(&file, "")?;
        assert!(export(&file, "song-7", &song, |_, _| true).is_err());
        Ok(())
    }

    #[test]
    fn every_name_of_a_sound_can_be_a_file() {
        let presets = GROUPS.iter().flat_map(Group::presets).map(|it| it.name);
        for name in presets.chain(SOUNDS.iter().map(|sound| sound.name)) {
            assert_eq!(file_name(name), format!("{name}.wav"));
        }
        assert_eq!(file_name("a/b\\c:d*e\n"), "a b c d e .wav");
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(12))]

        #[test]
        fn whatever_the_song_is_all_files_are_equally_long(
            layers in proptest::collection::vec((0_u8..24, 40_u8..80, 0_i64..BAR, any::<bool>(), 1_u8..3), 1..4),
            echo in 0.0_f32..0.6,
            left in any::<bool>(),
        ) {
            let place = tempfile::tempdir().unwrap();
            let layers = layers.into_iter().map(|(sound, note, at, muted, bars)| {
                let mut one = layer(sound, note);
                one.notes[0].at = at;
                one.muted = muted;
                one.bars = Some(bars);
                one
            });
            let mut song = Song { layers: layers.collect(), tempo: 240.0, bars: 2, ..beat() };
            song = song.changed(Change::Effect { dial: deck_core::EffectDial::Echo, value: echo });
            if left {
                song.mix.beat.speakers = Speakers::Left;
            }
            let exported = export(place.path(), "song-7", &song, |_, _| true).unwrap();
            let files = sounds(&place.path().join(&exported.folder));
            prop_assert_eq!(files.len(), exported.files);
            prop_assert_eq!(files.len() + exported.left_out.len(), layers_of(&song).len());
            for (_, sound) in &files {
                prop_assert_eq!(sound.len(), files[0].1.len());
            }
        }
    }
}
