//! Writes WAV files, and reads those that somebody else made. Anything can be in them.

use deck_core::{MOST_FRAMES, Wave};
use hound::{Sample, SampleFormat, WavReader, WavSpec, WavWriter};
use std::io::{BufWriter, Cursor, Seek, Write};

/// The most bytes a file can have: two channels of 32 bits, and room for pictures and words beside the sound.
pub const MOST_BYTES: u64 = MOST_FRAMES as u64 * 8 + 16_000_000;
const RATES: std::ops::RangeInclusive<u32> = 4_000..=384_000;
/// A sound that is quieter in the middle than this, next to its left side, would be lost when both become one.
const LOST: f32 = 0.05;
/// The largest number in a file with 24 bits.
pub(crate) const LOUDEST: f32 = 8_388_607.0;
/// What the app writes itself.
pub(crate) const WAV: WavSpec = WavSpec {
    channels: 1,
    sample_rate: 48_000,
    bits_per_sample: 24,
    sample_format: SampleFormat::Int,
};

fn in_minutes(seconds: f64) -> String {
    let seconds = seconds.round() as u64;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// The longest sound that fits.
pub fn most(rate: u32) -> String {
    in_minutes(MOST_FRAMES as f64 / f64::from(rate.max(1)))
}

pub fn too_long(seconds: f64, rate: u32) -> String {
    format!(
        "it is {} long, and the longest that fits is {}",
        in_minutes(seconds),
        most(rate)
    )
}

fn why(error: &hound::Error) -> String {
    match error {
        hound::Error::Unsupported => "this kind of WAV can't be read".into(),
        _ => "this is no WAV file, or it is damaged".into(),
    }
}

/// Every sample there is, from -1 to 1. A file that was cut off has fewer than it says.
fn samples(wav: WavReader<&[u8]>, spec: WavSpec) -> Vec<f32> {
    let most = MOST_FRAMES * usize::from(spec.channels);
    match spec.sample_format {
        SampleFormat::Float => {
            let samples = wav.into_samples::<f32>().map_while(Result::ok);
            samples.take(most).collect()
        }
        SampleFormat::Int => {
            let loudest = 2.0_f32.powi(i32::from(spec.bits_per_sample) - 1);
            let samples = wav.into_samples::<i32>().map_while(Result::ok);
            samples.map(|x| x as f32 / loudest).take(most).collect()
        }
    }
}

fn power(sound: impl Iterator<Item = f32>) -> f32 {
    sound.map(|x| x * x).sum()
}

/// Both sides as one. When they are each other's opposite there would be nothing left, so then it is the left.
fn as_one(sound: Vec<f32>, channels: usize) -> Vec<f32> {
    if channels != 2 {
        return sound;
    }
    let (pairs, _) = sound.as_chunks::<2>();
    let middle = |[left, right]: &[f32; 2]| left.midpoint(*right);
    let left = |[left, _]: &[f32; 2]| *left;
    let is_lost = power(pairs.iter().map(middle)) < LOST * LOST * power(pairs.iter().map(left));
    if is_lost {
        pairs.iter().map(left).collect()
    } else {
        pairs.iter().map(middle).collect()
    }
}

/// Sound that goes over the loudest there is, which numbers with a point can, comes back under it.
fn within_bounds(sound: Vec<f32>) -> Vec<f32> {
    let loudest = sound.iter().fold(0.0_f32, |top, x| top.max(x.abs()));
    if loudest <= 1.0 {
        return sound;
    }
    sound.into_iter().map(|x| x / loudest).collect()
}

/// Why sound with so many hertz and channels can't be read, if it can't.
pub fn check((rate, channels): (u32, usize)) -> Result<(), String> {
    if !(1..=2).contains(&channels) {
        return Err(format!(
            "it has {channels} channels, and only one or two can be read"
        ));
    }
    if !RATES.contains(&rate) {
        return Err(format!("its speed of {rate} Hz can't be read"));
    }
    Ok(())
}

/// Sound from any file as it is played here: for one ear, and never too loud.
pub fn ready(sound: Vec<f32>, channels: usize, rate: u32) -> Result<Wave, String> {
    let numbers = sound
        .into_iter()
        .map(|x| if x.is_finite() { x } else { 0.0 });
    let sound = within_bounds(as_one(numbers.collect(), channels));
    if sound.iter().all(|x| *x == 0.0) {
        return Err("there is no sound in it".into());
    }
    Ok(Wave::new(rate, sound))
}

/// Gives the sound in this file, ready to be played, or why there is none.
pub fn read(file: &[u8]) -> Result<Wave, String> {
    let wav = WavReader::new(file).map_err(|error| why(&error))?;
    let spec = wav.spec();
    let channels = usize::from(spec.channels);
    check((spec.sample_rate, channels))?;
    if wav.duration() as usize > MOST_FRAMES && file.len() as u64 > MOST_FRAMES as u64 {
        let seconds = f64::from(wav.duration()) / f64::from(spec.sample_rate);
        return Err(too_long(seconds, spec.sample_rate));
    }
    ready(samples(wav, spec), channels, spec.sample_rate)
}

/// A file with this sound in it, from -1 to 1.
pub fn made(sound: &[f32], sample_rate: u32) -> Result<Vec<u8>, String> {
    let spec = WavSpec { sample_rate, ..WAV };
    let mut file = Cursor::new(Vec::new());
    let whole = |x: &f32| (x.clamp(-1.0, 1.0) * LOUDEST).round() as i32;
    write_wav(&mut file, spec, sound.iter().map(whole)).map_err(|error| error.to_string())?;
    Ok(file.into_inner())
}

/// Writes sound into a file, a piece at a time.
pub(crate) fn write_wav<S: Sample>(
    file: impl Write + Seek,
    spec: WavSpec,
    sound: impl IntoIterator<Item = S>,
) -> hound::Result<()> {
    let mut wav = WavWriter::new(BufWriter::new(file), spec)?;
    sound.into_iter().try_for_each(|x| wav.write_sample(x))?;
    wav.finalize()
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn tone(frames: u32) -> Vec<f32> {
        (0..frames)
            .map(|at| (at as f32 * 0.05).sin() * 0.5)
            .collect()
    }

    /// Both channels have the same sound.
    fn written(spec: WavSpec, sound: &[f32]) -> Vec<u8> {
        let mut file = Cursor::new(Vec::new());
        let mut wav = hound::WavWriter::new(&mut file, spec).unwrap();
        let loudest = 2.0_f64.powi(i32::from(spec.bits_per_sample) - 1);
        for x in sound {
            for _ in 0..spec.channels {
                match spec.sample_format {
                    SampleFormat::Float => wav.write_sample(*x).unwrap(),
                    SampleFormat::Int => wav
                        .write_sample((f64::from(*x) * (loudest - 1.0)).round() as i32)
                        .unwrap(),
                }
            }
        }
        wav.finalize().unwrap();
        file.into_inner()
    }

    fn spec(channels: u16, sample_rate: u32, bits_per_sample: u16) -> WavSpec {
        WavSpec {
            channels,
            sample_rate,
            bits_per_sample,
            sample_format: SampleFormat::Int,
        }
    }

    fn float(channels: u16) -> WavSpec {
        WavSpec {
            sample_format: SampleFormat::Float,
            ..spec(channels, 48_000, 32)
        }
    }

    #[test]
    fn what_is_made_here_is_read_as_it_was() {
        let sound = tone(1_000);
        let wave = read(&made(&sound, 44_100).unwrap()).unwrap();
        assert_eq!((wave.rate(), wave.frames()), (44_100, 1_000));
        for (x, wanted) in wave.sound().iter().zip(&sound) {
            assert!((x - wanted).abs() < 1e-6, "{x} {wanted}");
        }
    }

    #[test]
    fn every_usual_kind_of_wav_sounds_the_same() {
        let sound = tone(1_000);
        let ints = [8, 16, 24, 32].map(|bits| [1, 2].map(|channels| spec(channels, 44_100, bits)));
        let floats = [float(1), float(2)];
        for spec in ints.into_iter().flatten().chain(floats) {
            let wave = read(&written(spec, &sound)).unwrap();
            assert_eq!((wave.rate(), wave.frames()), (spec.sample_rate, 1_000));
            let worst = (wave.sound().iter().zip(&sound))
                .map(|(x, wanted)| (x - wanted).abs())
                .fold(0.0, f32::max);
            let finest = 2.0_f32.powi(1 - i32::from(spec.bits_per_sample.min(16)));
            assert!(worst <= 1.1 * finest, "{spec:?}: {worst}");
        }
    }

    #[test]
    fn usual_rates_are_kept() {
        for rate in [
            8_000, 11_025, 22_050, 44_100, 48_000, 88_200, 96_000, 192_000,
        ] {
            let wave = read(&written(spec(1, rate, 16), &tone(100))).unwrap();
            assert_eq!(wave.rate(), rate);
        }
    }

    #[test]
    fn two_opposite_sides_do_not_become_silence() {
        let mut file = Cursor::new(Vec::new());
        let mut wav = hound::WavWriter::new(&mut file, float(2)).unwrap();
        for x in tone(500) {
            wav.write_sample(x).unwrap();
            wav.write_sample(-x).unwrap();
        }
        wav.finalize().unwrap();
        assert_eq!(read(&file.into_inner()).unwrap().sound(), tone(500));
    }

    #[test]
    fn what_is_too_loud_or_no_number_is_made_right() {
        let sound = [0.5, f32::NAN, -4.0, f32::INFINITY, 2.0];
        let wave = read(&written(float(1), &sound)).unwrap();
        assert_eq!(wave.sound(), [0.125, 0.0, -1.0, 0.0, 0.5]);
    }

    #[test]
    fn a_file_says_why_it_can_not_be_used() {
        let mut compressed = written(spec(1, 48_000, 16), &tone(100));
        compressed[20] = 0x55;
        let cases: [(Vec<u8>, &str); 8] = [
            (Vec::new(), "no WAV file"),
            (
                b"ID3 this is something else entirely, but long enough".to_vec(),
                "no WAV file",
            ),
            (compressed, "this kind of WAV"),
            (written(spec(1, 48_000, 16), &[]), "no sound in it"),
            (written(spec(2, 48_000, 16), &[0.0; 99]), "no sound in it"),
            (written(spec(6, 48_000, 16), &tone(9)), "6 channels"),
            (written(spec(1, 1, 16), &tone(9)), "1 Hz"),
            (
                written(spec(1, 48_000, 8), &vec![0.5; MOST_FRAMES + 1]),
                "it is 5:00 long",
            ),
        ];
        for (file, wanted) in cases {
            let problem = read(&file).unwrap_err();
            assert!(problem.contains(wanted), "{problem}, not {wanted}");
        }
    }

    #[test]
    fn a_file_that_was_cut_off_plays_as_far_as_it_goes() {
        let whole = written(spec(2, 48_000, 24), &tone(400));
        for length in 0..whole.len() {
            if let Ok(wave) = read(&whole[..length]) {
                let there = length.saturating_sub(whole.len() - 400 * 6) / 6;
                assert!(wave.frames().abs_diff(there) <= 1, "{length}");
            }
        }
        assert!(read(&whole[..whole.len() / 2]).is_ok());
    }

    proptest! {
        #[test]
        fn rubbish_is_never_a_crash(file in prop::collection::vec(any::<u8>(), 0..2_000)) {
            let _ = read(&file);
        }

        /// Most rubbish does not get past the first letters, so this breaks good files.
        #[test]
        fn a_broken_file_is_never_a_crash(
            channels in 1_u16..3,
            bits in prop::sample::select(vec![8_u16, 16, 24, 32]),
            breaks in prop::collection::vec((0_usize..400, any::<u8>()), 1..12),
        ) {
            let mut file = written(spec(channels, 44_100, bits), &tone(60));
            let length = file.len();
            for (at, byte) in breaks {
                file[at % length] = byte;
            }
            if let Ok(wave) = read(&file) {
                prop_assert!(wave.sound().iter().all(|x| (-1.0..=1.0).contains(x)));
            }
        }
    }
}
