//! Reads the sound files that somebody opens, of any kind that is known here. What is in a file counts, not how it is
//! called. Anything can be in them.

use crate::wav;
use deck_core::{MOST_FRAMES, Wave};
use std::io::{Cursor, Read};
use std::panic::{AssertUnwindSafe, catch_unwind};
use symphonia::core::audio::GenericAudioBufferRef;
use symphonia::core::codecs::CodecParameters;
use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::errors::Error;
use symphonia::core::formats::{FormatOptions, FormatReader, TrackType};
use symphonia::core::io::{MediaSourceStream, MediaSourceStreamOptions, ReadOnlySource};
use symphonia::default::formats::{AiffReader, FlacReader, MpaReader};

/// How the names of files end that can be opened.
pub const ENDINGS: [&str; 6] = ["wav", "mp3", "flac", "aif", "aiff", "aifc"];
/// Some files have something else before their first sound.
const MOST_JUNK: usize = 4_096;
const DAMAGED: &str = "this is no WAV, MP3, FLAC or AIFF file, or it is damaged";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Wav,
    Mp3,
    Flac,
    Aiff,
}

/// How long the words and pictures are that a file begins with, if it does.
fn tag_of(file: &[u8]) -> Option<usize> {
    let [b'I', b'D', b'3', _, _, flags, size @ ..] = file.first_chunk::<10>()? else {
        return None;
    };
    let size = size
        .iter()
        .fold(0, |sum, byte| (sum << 7) | usize::from(byte & 0x7f));
    let has_end = usize::from((flags >> 4) & 1);
    Some(10 + size + 10 * has_end)
}

fn after_tags(mut file: &[u8]) -> &[u8] {
    while let Some(length) = tag_of(file) {
        file = file.get(length..).unwrap_or_default();
    }
    file
}

/// Whether a piece of an MP3 begins like this.
fn is_layer_3([first, second]: [u8; 2]) -> bool {
    let version = (second >> 3) & 3;
    first == 0xff && second >> 5 == 7 && version != 1 && (second >> 1) & 3 == 1
}

/// What kind it is, and the bytes that its reader wants.
fn kind_of(file: &[u8]) -> Option<(Kind, &[u8])> {
    if file.starts_with(b"RIFF") {
        return Some((Kind::Wav, file));
    }
    if file.starts_with(b"FORM") {
        return Some((Kind::Aiff, file));
    }
    let sound = after_tags(file);
    if sound.starts_with(b"fLaC") {
        return Some((Kind::Flac, sound));
    }
    let silent = sound.iter().take_while(|byte| **byte == 0).count();
    let sound = sound.get(silent..)?;
    let begin = sound.iter().zip(sound.iter().skip(1)).take(MOST_JUNK);
    let begin = begin.map(|(one, two)| [*one, *two]);
    let at = begin.into_iter().position(is_layer_3)?;
    Some((Kind::Mp3, sound.get(at..)?))
}

/// How the name of a copy of this file has to end.
pub fn ending(file: &[u8]) -> &'static str {
    match kind_of(file) {
        Some((Kind::Mp3, _)) => "mp3",
        Some((Kind::Flac, _)) => "flac",
        Some((Kind::Aiff, _)) => "aiff",
        Some((Kind::Wav, _)) | None => "wav",
    }
}

/// The two pieces of an AIFF that matter, in the right order and as long as they really are. Everything else in it
/// can be damaged, or say that it needs more memory than there is.
fn sound_of_aiff(file: &[u8]) -> Option<(Vec<u8>, &[u8])> {
    let (head, mut rest) = file.split_first_chunk::<12>()?;
    let (mut about, mut sound) = (None, None);
    while let Some((name, after)) = rest.split_first_chunk::<4>() {
        let Some((length, after)) = after.split_first_chunk::<4>() else {
            break;
        };
        let length = u32::from_be_bytes(*length) as usize;
        let inside = after.get(..length).unwrap_or(after);
        match name {
            b"COMM" => about = about.or(Some(inside)),
            b"SSND" => sound = sound.or(Some(inside)),
            _ => {}
        }
        let next = length.saturating_add(length % 2);
        rest = after.get(next..).unwrap_or_default();
    }
    let (about, sound) = (about?, sound?);
    let long = |piece: &[u8]| u32::try_from(piece.len()).ok();
    let piece = |name: &[u8], length: u32| [name, &length.to_be_bytes()[..]].concat();
    let whole = long(about)?.checked_add(long(sound)?)?.checked_add(24)?;
    let begin = [
        &piece(b"FORM", whole),
        head.get(8..)?,
        &piece(b"COMM", long(about)?),
        about,
        &vec![0; about.len() % 2],
        &piece(b"SSND", long(sound)?),
    ];
    Some((begin.concat(), sound))
}

type Reader<'a> = Box<dyn FormatReader + 'a>;

/// Nothing here can go back in the file. If it could, the length of some MP3 files would be guessed from how large
/// they are, and what is longer than that would be lost.
fn reader<'a>((kind, file): (Kind, &'a [u8])) -> Result<Reader<'a>, Error> {
    let stream = |source: Box<dyn Read + Send + Sync + 'a>| -> MediaSourceStream<'a> {
        MediaSourceStream::new(
            Box::new(ReadOnlySource::new(source)),
            MediaSourceStreamOptions::default(),
        )
    };
    let options = FormatOptions::default();
    Ok(match kind {
        Kind::Wav => return Err(Error::Unsupported("another reader has these")),
        Kind::Mp3 => Box::new(MpaReader::try_new(stream(Box::new(file)), options)?),
        Kind::Flac => Box::new(FlacReader::try_new(stream(Box::new(file)), options)?),
        Kind::Aiff => {
            let damaged = Error::DecodeError("a piece is missing");
            let (begin, sound) = sound_of_aiff(file).ok_or(damaged)?;
            let source = stream(Box::new(Cursor::new(begin).chain(sound)));
            Box::new(AiffReader::try_new(source, options)?)
        }
    })
}

fn why(error: &Error) -> String {
    match error {
        Error::Unsupported(_) => "this kind of sound file can't be read".into(),
        _ => DAMAGED.into(),
    }
}

/// All sound that was read so far.
#[derive(Default)]
struct Heard {
    /// Hertz and channels, as soon as they are known.
    about: Option<(u32, usize)>,
    sound: Vec<f32>,
}

impl Heard {
    /// Puts a piece at its place. What could not be read before it stays silent, so that the rest is in time.
    fn add(
        &mut self,
        piece: &GenericAudioBufferRef,
        at: i64,
        room: &mut Vec<f32>,
    ) -> Result<(), String> {
        let spec = piece.spec();
        let now = (spec.rate(), spec.channels().count());
        let about = *self.about.get_or_insert(now);
        wav::check(about)?;
        // Nobody could say how to put these together.
        if about != now || piece.frames() == 0 {
            return Ok(());
        }
        piece.copy_to_vec_interleaved(room);
        let at = usize::try_from(at).unwrap_or(0);
        let begin = at.min(MOST_FRAMES) * about.1;
        if !self.sound.is_empty() && begin > self.sound.len() {
            self.sound.resize(begin, 0.0);
        }
        self.sound.extend_from_slice(room);
        Ok(())
    }

    fn is_too_long(&self) -> bool {
        let channels = self.about.map_or(1, |(_, channels)| channels);
        self.sound.len() / channels > MOST_FRAMES
    }

    fn why_too_long(&self, frames: Option<u64>) -> String {
        let rate = self.about.map_or(1, |(rate, _)| rate);
        match frames.filter(|frames| *frames > MOST_FRAMES as u64) {
            Some(frames) => wav::too_long(frames as f64 / f64::from(rate), rate),
            None => format!("it is longer than {}, the most that fits", wav::most(rate)),
        }
    }
}

fn decoded(file: (Kind, &[u8])) -> Result<Wave, String> {
    let mut reader = reader(file).map_err(|error| why(&error))?;
    let track = reader.default_track(TrackType::Audio).ok_or(DAMAGED)?;
    let frames = track.num_frames;
    let about = track
        .codec_params
        .as_ref()
        .and_then(CodecParameters::audio)
        .ok_or(DAMAGED)?;
    if let (Some(rate), Some(channels)) = (about.sample_rate, &about.channels) {
        wav::check((rate, channels.count()))?;
    }
    let mut decoder = symphonia::default::get_codecs()
        .make_audio_decoder(about, &AudioDecoderOptions::default())
        .map_err(|error| why(&error))?;
    let (mut heard, mut room) = (Heard::default(), Vec::new());
    // A file that was cut off or broken plays as far as it goes.
    while let Ok(Some(packet)) = reader.next_packet() {
        match decoder.decode(&packet) {
            Ok(piece) => heard.add(&piece, packet.pts.get(), &mut room)?,
            Err(Error::DecodeError(_)) => {}
            Err(_) => break,
        }
        if heard.is_too_long() {
            return Err(heard.why_too_long(frames));
        }
    }
    let (rate, channels) = heard.about.ok_or(DAMAGED)?;
    wav::ready(heard.sound, channels, rate)
}

/// Gives the sound in this file, ready to be played, or why there is none.
pub fn read(file: &[u8]) -> Result<Wave, String> {
    match kind_of(file) {
        None => Err(DAMAGED.into()),
        Some((Kind::Wav, file)) => wav::read(file),
        // Whoever made the reader may have forgotten something. The app has to go on.
        Some(found) => catch_unwind(AssertUnwindSafe(|| decoded(found)))
            .unwrap_or_else(|_| Err(DAMAGED.into())),
    }
}

/// Files that other programs made. In them is a tone of 440 Hz for half a second, with the right side half as loud.
#[cfg(test)]
pub mod tones {
    /// It says how much was added before and after the sound, and what it is called.
    pub const MP3: &[u8] = include_bytes!("tones/tone.mp3");
    /// It has nothing but sound in it.
    pub const BARE_MP3: &[u8] = include_bytes!("tones/bare.mp3");
    pub const FLAC: &[u8] = include_bytes!("tones/tone.flac");
    /// 24 bits, 96 kHz and only a twentieth of a second.
    pub const FINE_FLAC: &[u8] = include_bytes!("tones/fine.flac");
}

#[cfg(test)]
mod tests {
    use super::tones::{BARE_MP3, FINE_FLAC, FLAC, MP3};
    use super::*;
    use proptest::prelude::*;
    use std::time::Instant;

    const RATE: u32 = 44_100;
    const FRAMES: usize = 22_050;

    /// Both sides of the tone as one.
    fn tone(frames: usize) -> Vec<f32> {
        let turn = std::f32::consts::TAU * 440.0 / RATE as f32;
        (0..frames)
            .map(|at| (at as f32 * turn).sin() * 0.375)
            .collect()
    }

    fn farthest(sound: &[f32], wanted: &[f32]) -> f32 {
        let apart = sound
            .iter()
            .zip(wanted)
            .map(|(x, wanted)| (x - wanted).abs());
        apart.fold(0.0, f32::max)
    }

    fn piece(name: &[u8], inside: &[u8]) -> Vec<u8> {
        let length = u32::try_from(inside.len()).unwrap().to_be_bytes();
        let end = vec![0; inside.len() % 2];
        [name, &length, inside, &end].concat()
    }

    /// What an AIFF says of itself. An empty `packing` is the older kind, which has no name for how it is packed.
    fn about(channels: u16, frames: usize, bits: u16, rate: u32, packing: &[u8]) -> Vec<u8> {
        let above = rate.ilog2();
        let exponent = u16::try_from(16_383 + above).unwrap();
        let digits = u64::from(rate) << (63 - above);
        let inside = [
            &channels.to_be_bytes()[..],
            &u32::try_from(frames).unwrap().to_be_bytes(),
            &bits.to_be_bytes(),
            &exponent.to_be_bytes(),
            &digits.to_be_bytes(),
            packing,
            if packing.is_empty() { &[] } else { &[0, 0] },
        ];
        piece(b"COMM", &inside.concat())
    }

    fn sound(bytes: &[u8]) -> Vec<u8> {
        piece(b"SSND", &[&[0; 8], bytes].concat())
    }

    fn aiff(packing: &[u8], pieces: &[Vec<u8>]) -> Vec<u8> {
        let kind = if packing.is_empty() { b"AIFF" } else { b"AIFC" };
        piece(b"FORM", &[&kind[..], &pieces.concat()].concat())
    }

    fn usual_aiff(channels: u16, bits: u16) -> Vec<u8> {
        let loudest = 2.0_f64.powi(i32::from(bits) - 1) - 1.0;
        let bytes = usize::from(bits / 8);
        let one = |x: f32| {
            let whole = (f64::from(x) * loudest).round() as i32;
            let all = (whole << (32 - bits)).to_be_bytes();
            all[..bytes].repeat(channels.into())
        };
        let inside: Vec<u8> = tone(FRAMES).into_iter().flat_map(one).collect();
        let about = about(channels, FRAMES, bits, RATE, b"");
        aiff(b"", &[about, sound(&inside)])
    }

    #[test]
    fn every_kind_of_file_has_the_same_sound() {
        let files = [
            ("mp3", MP3, 0.02),
            ("flac", FLAC, 1e-4),
            ("aiff", &usual_aiff(1, 24), 1e-4),
        ];
        for (name, file, near) in files {
            assert_eq!(ending(file), name);
            let wave = read(file).unwrap();
            assert_eq!((wave.rate(), wave.frames()), (RATE, FRAMES), "{name}");
            // An MP3 is never quite the same, most of all where a sound begins and ends at once.
            let edge = if name == "mp3" { 600 } else { 0 };
            let inside = edge..FRAMES - edge;
            let apart = farthest(&wave.sound()[inside.clone()], &tone(FRAMES)[inside]);
            assert!(apart < near, "{name}: {apart}");
        }
    }

    #[test]
    fn a_fine_flac_keeps_its_speed_and_its_depth() {
        let wave = read(FINE_FLAC).unwrap();
        assert_eq!((wave.rate(), wave.frames()), (96_000, 4_800));
        let turn = std::f32::consts::TAU * 440.0 / 96_000.0;
        let wanted: Vec<f32> = (0..4_800)
            .map(|at| (at as f32 * turn).sin() * 0.375)
            .collect();
        let apart = farthest(wave.sound(), &wanted);
        assert!(apart < 1e-5, "{apart}");
    }

    #[test]
    fn an_mp3_that_says_nothing_of_itself_is_read_to_its_end() {
        let wave = read(BARE_MP3).unwrap();
        let more = wave.frames() - FRAMES;
        assert!(wave.rate() == RATE && more < 3_000, "{more}");
        assert!(
            wave.sound()[FRAMES..FRAMES + 500]
                .iter()
                .any(|x| x.abs() > 0.1)
        );
    }

    #[test]
    fn every_usual_kind_of_aiff_sounds_the_same() {
        for (channels, bits) in [1, 2]
            .into_iter()
            .flat_map(|it| [8, 16, 24, 32].map(|bits| (it, bits)))
        {
            let wave = read(&usual_aiff(channels, bits)).unwrap();
            assert_eq!((wave.rate(), wave.frames()), (RATE, FRAMES));
            let near = 1.1 * 2.0_f32.powi(1 - i32::from(bits.min(16)));
            let apart = farthest(wave.sound(), &tone(FRAMES));
            assert!(apart <= near, "{channels} {bits}: {apart}");
        }
        let floats: Vec<u8> = tone(900).iter().flat_map(|x| x.to_be_bytes()).collect();
        let turned: Vec<u8> = tone(900)
            .iter()
            .flat_map(|x| ((x * 32_767.0).round() as i16).to_le_bytes())
            .collect();
        for (packing, bits, inside) in [(b"fl32", 32, floats), (b"sowt", 16, turned)] {
            let pieces = [about(1, 900, bits, RATE, packing), sound(&inside)];
            let wave = read(&aiff(packing, &pieces)).unwrap();
            assert!(wave.frames() == 900 && farthest(wave.sound(), &tone(900)) < 1e-4);
        }
    }

    #[test]
    fn an_aiff_can_have_its_pieces_in_any_order_and_say_wrong_things() {
        let inside = sound(&vec![40; 800]);
        let said = about(1, 800, 8, RATE, b"");
        let words = piece(b"NAME", b"odd");
        let mut endless = piece(b"APPL", b"stoc");
        endless[4..8].copy_from_slice(&u32::MAX.to_be_bytes());
        let orders = [
            vec![words.clone(), inside.clone(), words, said.clone()],
            vec![said, inside, endless],
        ];
        for pieces in orders {
            assert_eq!(read(&aiff(b"", &pieces)).unwrap().frames(), 800);
        }
    }

    /// Words and pictures of this many bytes.
    fn tag(length: usize) -> Vec<u8> {
        let size = [21, 14, 7, 0].map(|by| (length >> by & 0x7f) as u8);
        [&b"ID3\x04\0\0"[..], &size, &vec![0xff; length]].concat()
    }

    #[test]
    fn what_is_in_a_file_counts_and_not_what_is_before_it() {
        let befores = [
            Vec::new(),
            tag(3_000_000),
            tag(0).repeat(200_000),
            vec![0; 5_000],
        ];
        for before in befores {
            let file = [&before[..], BARE_MP3].concat();
            assert_eq!(ending(&file), "mp3");
            assert_eq!(read(&file), read(BARE_MP3));
        }
        let file = [&tag(700)[..], FLAC].concat();
        assert_eq!((ending(&file), read(&file)), ("flac", read(FLAC)));
    }

    #[test]
    fn a_file_says_why_it_can_not_be_used() {
        let packed = |packing: &[u8], channels, rate| {
            let pieces = [about(channels, 90, 16, rate, packing), sound(&[7; 900])];
            aiff(packing, &pieces)
        };
        let silent = [about(1, 99, 16, RATE, b""), sound(&[0; 198])];
        let cases: [(Vec<u8>, &str); 11] = [
            (Vec::new(), "no WAV, MP3, FLAC or AIFF file"),
            (
                b"ID3 this is something else entirely".to_vec(),
                "no WAV, MP3",
            ),
            (b"OggS\0\x02".repeat(900), "no WAV, MP3"),
            (b"RIFF this is no sound".to_vec(), "no WAV file"),
            (b"fLaC and nothing more".to_vec(), "no WAV, MP3"),
            (aiff(b"", &[]), "no WAV, MP3"),
            (packed(b"ima4", 1, RATE), "this kind of sound file"),
            (packed(b"", 6, RATE), "6 channels"),
            (packed(b"", 1, 1), "1 Hz"),
            (aiff(b"", &silent), "no sound in it"),
            (tag(900), "no WAV, MP3"),
        ];
        for (file, wanted) in cases {
            let problem = read(&file).unwrap_err();
            assert!(problem.contains(wanted), "{problem}, not {wanted}");
        }
    }

    /// With `--nocapture` it tells how long everything takes.
    #[test]
    fn a_file_can_be_as_long_as_a_wav_and_no_longer() {
        let frames = MOST_FRAMES + 1;
        let long = [about(1, frames, 8, RATE, b""), sound(&vec![9; frames])];
        assert_eq!(
            read(&aiff(b"", &long)).unwrap_err(),
            "it is 5:27 long, and the longest that fits is 5:27"
        );
        let once = read(BARE_MP3).unwrap().frames();
        let fits = MOST_FRAMES / once;
        let begun = Instant::now();
        let wave = read(&BARE_MP3.repeat(fits)).unwrap();
        eprintln!(
            "an MP3 of 5 minutes: {:.2} s",
            begun.elapsed().as_secs_f32()
        );
        assert_eq!(wave.frames(), once * fits);
        let problem = read(&BARE_MP3.repeat(fits + 1)).unwrap_err();
        assert_eq!(problem, "it is longer than 5:27, the most that fits");
    }

    #[test]
    fn a_file_that_was_cut_off_plays_as_far_as_it_goes() {
        for (whole, near) in [
            (MP3, 4_000),
            (BARE_MP3, 4_000),
            (FLAC, 5_000),
            (&usual_aiff(2, 24), 10),
        ] {
            for length in (0..whole.len()).step_by(whole.len() / 300) {
                if let Ok(wave) = read(&whole[..length]) {
                    assert!(wave.frames() <= FRAMES + 3_000);
                }
            }
            let half = read(&whole[..whole.len() / 2]).unwrap().frames();
            assert!(half.abs_diff(FRAMES / 2) < near, "{half}");
        }
    }

    /// A FLAC knows where each of its pieces belongs. In an MP3 at most one of them closes up.
    #[test]
    fn what_comes_after_a_hole_in_a_file_is_still_heard_in_time() {
        let with_hole = |whole: &[u8]| {
            let mut file = whole.to_vec();
            let middle = file.len() / 2;
            file[middle..middle + 40].fill(0x55);
            read(&file).unwrap()
        };
        let wave = with_hole(FLAC);
        assert_eq!(wave.frames(), FRAMES);
        let end = FRAMES - 3_000..FRAMES;
        let apart = farthest(&wave.sound()[end.clone()], &tone(FRAMES)[end]);
        assert!(apart < 1e-4, "{apart}");
        assert!(with_hole(MP3).frames() >= FRAMES - 1_152);
    }

    fn is_fine(file: &[u8]) -> bool {
        read(file).map_or(true, |wave| {
            wave.sound().iter().all(|x| (-1.0..=1.0).contains(x))
        })
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(400))]

        #[test]
        fn rubbish_is_never_a_crash(
            begin in prop::sample::select(vec![&b""[..], b"fLaC\0\0\0\x22", b"FORM\0\0\x04\0AIFF", b"FORM\0\0\x04\0AIFCCOMM", b"\xff\xfb\x90\0", b"ID3\x04\0\0\0\0\0\x05"]),
            rest in prop::collection::vec(any::<u8>(), 0..3_000),
        ) {
            prop_assert!(is_fine(&[begin, &rest].concat()));
        }

        /// Most rubbish does not get past the first letters, so this breaks good files.
        #[test]
        fn a_broken_file_is_never_a_crash(
            which in 0_usize..4,
            is_early in any::<bool>(),
            breaks in prop::collection::vec((any::<prop::sample::Index>(), any::<u8>()), 1..12),
        ) {
            let mut file = [MP3, BARE_MP3, FLAC, &usual_aiff(2, 16)][which].to_vec();
            let length = if is_early { 200 } else { file.len() };
            for (at, byte) in breaks {
                file[at.index(length)] = byte;
            }
            prop_assert!(is_fine(&file));
        }
    }
}
