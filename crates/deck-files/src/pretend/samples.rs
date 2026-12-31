use super::{Goes, Pretend};
use crate::disk::Place;
use crate::samples::keep;
use deck_core::{Part, SAMPLE, Sample, Song, first_parts};
use std::path::Path;

/// A WAV file with a tone of this many moments in it.
pub fn tone(frames: u16, pitch: f32) -> Vec<u8> {
    let mut file = std::io::Cursor::new(Vec::new());
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: 48_000,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut wav = hound::WavWriter::new(&mut file, spec).unwrap();
    for at in 0..frames {
        let x = (f32::from(at) * pitch).sin() * 16_000.0;
        wav.write_sample(x as i16).unwrap();
    }
    wav.finalize().unwrap();
    file.into_inner()
}

/// A song that plays a sample whose file is nowhere.
pub fn with_a_missing_sample() -> Song {
    let mut parts = first_parts();
    let cut = serde_json::from_str(r#"{"id":5,"root":60}"#).unwrap();
    parts[1] = Part {
        sound: SAMPLE,
        sample: Some(cut),
        ..parts[1]
    };
    Song {
        parts: parts.to_vec(),
        samples: vec![Sample {
            id: 5,
            name: "Gone".into(),
            ..Sample::default()
        }],
        ..Song::default()
    }
}

/// How many more steps of the disk it takes when there are five samples more.
pub fn steps_for_five_more(disk: &Pretend, folder: &Path, look: impl Fn(Place)) -> usize {
    let steps = |disk: &Pretend| {
        disk.goes(Goes::Well);
        look(Place::on(disk, folder));
        disk.steps()
    };
    let before = steps(disk);
    for pitch in 1_u8..=5 {
        let file = tone(100, f32::from(pitch) / 10.0);
        keep(Place::on(disk, folder), "More", &file).unwrap();
    }
    steps(disk) - before
}
