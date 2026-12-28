#![deny(
    clippy::disallowed_types,
    clippy::disallowed_methods,
    clippy::disallowed_macros
)]

use crate::gear::{self, Kind};
use crate::pulse::Pulse;
use crate::second_core::SecondCore;
use crate::shown::Touched;
use cpal::traits::{DeviceTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample, Stream, StreamConfig};
use crossbeam_queue::ArrayQueue;
use deck_core::{BEAT, Deck, Heard, Helper, Led, Order, Passed, Song};
use std::error::Error;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU32, AtomicU64, Ordering};
use std::time::{Duration, Instant};

const WAITING: usize = 1_024;
const MOMENTS: usize = 64;
/// More than a second of them.
const PIECES: usize = 512;
/// One in this many frames goes to the picture of the sound on the screen.
const DRAW_EVERY: usize = 16;
/// The most frames that are made at once.
const PIECE: usize = 4_096;
const STOPPED: i64 = i64::MIN;

/// Where the song is at a moment that somebody hears.
#[derive(Clone, Copy, Debug)]
pub struct Moment {
    pub heard: Instant,
    pub tick: i64,
}

/// A piece of sound: when it is heard, and where the song is in it, in beats.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    pub heard: Instant,
    pub seconds: f64,
    pub from: Option<f64>,
    /// Nothing when the song ended in it.
    pub until: Option<f64>,
    pub beats_per_second: f64,
}

impl Piece {
    fn of(passed: &Passed, begins: Instant, seconds_per_frame: f64) -> Self {
        let beats = |ticks| ticks / BEAT as f64;
        Self {
            heard: begins + Duration::from_secs_f64(passed.at as f64 * seconds_per_frame),
            seconds: passed.frames as f64 * seconds_per_frame,
            from: passed.from.map(beats),
            until: passed.until.map(beats),
            beats_per_second: beats(passed.ticks_per_frame) / seconds_per_frame,
        }
    }
}

/// What the sound thread shares with the rest. None of it ever waits.
pub struct Wires {
    pub orders: ArrayQueue<Order>,
    pub heard: ArrayQueue<Heard>,
    pub drawing: ArrayQueue<f32>,
    /// Knobs and buttons of the deck itself.
    pub controls: ArrayQueue<Touched>,
    /// Only the latest are kept.
    pub moments: ArrayQueue<Moment>,
    /// Only filled while the deck shares its beat with another device.
    pub pieces: ArrayQueue<Piece>,
    is_shared: AtomicBool,
    /// How fast another device lets the song go. Zero when none does.
    led_speed: AtomicU64,
    led_tempo: AtomicU32,
    /// Whether anything is still heard. It is lost with the speaker, or with the helper that plays the song.
    pub pulse: Pulse,
    /// Somebody began to play, and did not end it.
    is_wanted: AtomicBool,
    position: AtomicI64,
}

impl Wires {
    pub fn new() -> Self {
        Self {
            orders: ArrayQueue::new(WAITING),
            heard: ArrayQueue::new(WAITING),
            drawing: ArrayQueue::new(WAITING),
            controls: ArrayQueue::new(WAITING),
            moments: ArrayQueue::new(MOMENTS),
            pieces: ArrayQueue::new(PIECES),
            is_shared: AtomicBool::new(false),
            led_speed: AtomicU64::new(0),
            led_tempo: AtomicU32::new(0),
            pulse: Pulse::new(),
            is_wanted: AtomicBool::new(false),
            position: AtomicI64::new(STOPPED),
        }
    }

    /// Says that nothing plays, while there is no sound.
    pub fn stopped(&self) {
        self.position.store(STOPPED, Ordering::Relaxed);
    }

    /// Whether somebody wants to know when every beat is heard.
    pub fn share(&self, is_shared: bool) {
        self.is_shared.store(is_shared, Ordering::Relaxed);
        while self.pieces.pop().is_some() {}
    }

    /// Lets the song go as fast as another device from now on, or as fast as it is written.
    pub fn lead(&self, led: Option<Led>) {
        let (speed, tempo) = led.map_or((0.0, 0.0), |led| (led.speed, led.tempo));
        self.led_tempo.store(tempo.to_bits(), Ordering::Relaxed);
        self.led_speed.store(speed.to_bits(), Ordering::Release);
    }

    pub fn led(&self) -> Option<Led> {
        let speed = f64::from_bits(self.led_speed.load(Ordering::Acquire));
        let tempo = f32::from_bits(self.led_tempo.load(Ordering::Relaxed));
        (speed > 0.0).then_some(Led { speed, tempo })
    }

    /// Forgets what nobody listened to, so that it does not all sound at once when a speaker is back.
    pub fn forget_orders(&self) {
        while self.orders.pop().is_some() {}
    }

    /// Asks the sound thread for something. When far too much is waiting, the oldest is lost, so that the end of a
    /// note or a wheel that goes back is still heard of.
    pub fn order(&self, order: Order) {
        match order {
            Order::Run { .. } | Order::RunFrom { .. } | Order::Around { .. } => self.want(true),
            Order::Stop | Order::Open(_) => self.want(false),
            _ => {}
        }
        let _ = self.orders.force_push(order);
    }

    /// Says whether something should play now.
    pub fn want(&self, is_wanted: bool) {
        self.is_wanted.store(is_wanted, Ordering::Relaxed);
    }

    /// Where the song is, in ticks since it began to play.
    pub fn position(&self) -> Option<i64> {
        Some(self.position.load(Ordering::Relaxed)).filter(|now| *now != STOPPED)
    }
}

/// Notices when nothing plays though somebody began it, whatever the reason is.
#[derive(Debug, Default)]
pub struct Watch {
    /// How much sound was made when it was noticed first.
    since: Option<u64>,
}

impl Watch {
    /// Says so once. Without a speaker it is clear at once. With one, the deck first has to do what it was asked.
    pub fn has_stopped(&mut self, wires: &Wires, is_silent: bool) -> bool {
        let is_wanted = wires.is_wanted.load(Ordering::Relaxed);
        let has_heard = is_silent || wires.orders.is_empty();
        if !(is_wanted && has_heard && wires.position().is_none()) {
            self.since = None;
            return false;
        }
        let beats = wires.pulse.beats();
        let has_stopped = is_silent || beats >= *self.since.get_or_insert(beats) + 2;
        if has_stopped {
            self.since = None;
            wires.want(false);
        }
        has_stopped
    }
}

/// Starts the sound. It stops when the stream is dropped.
pub fn start(wires: &Arc<Wires>, begin: Begin) -> Result<Stream, Box<dyn Error>> {
    let device = gear::find(Kind::Speaker, begin.speaker.as_deref())?;
    let config = device.default_output_config()?;
    let wires = Arc::clone(wires);
    let stream = match config.sample_format() {
        SampleFormat::F32 => open::<f32>(&device, config.into(), wires, begin),
        SampleFormat::I16 => open::<i16>(&device, config.into(), wires, begin),
        SampleFormat::I32 => open::<i32>(&device, config.into(), wires, begin),
        other => {
            return Err(format!("the sound card wants {other}, which is not supported").into());
        }
    }?;
    stream.play()?;
    Ok(stream)
}

/// What the sound begins with.
pub struct Begin {
    /// The id of the speaker, or nothing for the usual one.
    pub speaker: Option<String>,
    pub song: Arc<Song>,
    pub volume: f32,
}

/// Makes the sound for as many speakers as there are.
pub struct Speakers<H> {
    deck: Deck<H>,
    sound: Vec<f32>,
    channels: usize,
    seconds_per_frame: f64,
}

impl<H: Helper> Speakers<H> {
    pub fn new(deck: Deck<H>, sample_rate: u32, channels: u16) -> Self {
        Self {
            deck,
            sound: vec![0.0; PIECE * usize::from(channels).max(1)],
            channels: usize::from(channels).max(1),
            seconds_per_frame: 1.0 / f64::from(sample_rate.max(1)),
        }
    }

    /// Writes the next frames. They are heard `late` after `now`.
    pub fn fill<T: SizedSample + FromSample<f32>>(
        &mut self,
        output: &mut [T],
        wires: &Wires,
        (now, late): (Instant, Duration),
    ) {
        let (deck, channels) = (&mut self.deck, self.channels);
        if let Some(tick) = deck.position() {
            let heard = now + late;
            wires.moments.force_push(Moment { heard, tick });
        }
        deck.follow(wires.led());
        let is_shared = wires.is_shared.load(Ordering::Relaxed);
        for (at, part) in output.chunks_mut(PIECE * channels).enumerate() {
            let Some(sound) = self.sound.get_mut(..part.len()) else {
                continue;
            };
            deck.fill(
                sound,
                channels,
                || wires.orders.pop(),
                |what| {
                    wires.heard.force_push(what);
                },
            );
            if is_shared {
                let before = (at * PIECE) as f64 * self.seconds_per_frame;
                let begins = now + late + Duration::from_secs_f64(before);
                for passed in deck.passed() {
                    let piece = Piece::of(passed, begins, self.seconds_per_frame);
                    wires.pieces.force_push(piece);
                }
            }
            for (out, x) in part.iter_mut().zip(sound.iter()) {
                *out = T::from_sample(*x);
            }
            for frame in sound.chunks(channels).step_by(DRAW_EVERY) {
                wires.drawing.force_push(drawn(frame));
            }
        }
        if !deck.is_whole() {
            wires.pulse.lose();
        }
        wires
            .position
            .store(deck.position().unwrap_or(STOPPED), Ordering::Relaxed);
        wires.pulse.beat();
    }
}

/// What the picture shows of all speakers: the middle of left and right.
fn drawn(frame: &[f32]) -> f32 {
    match frame {
        [left, right, ..] => f32::midpoint(*left, *right),
        alone => alone.first().copied().unwrap_or_default(),
    }
}

fn open<T: SizedSample + FromSample<f32>>(
    device: &cpal::Device,
    config: StreamConfig,
    wires: Arc<Wires>,
    Begin { song, volume, .. }: Begin,
) -> Result<Stream, cpal::Error> {
    let deck = Deck::new(config.sample_rate, song, SecondCore::start()).at_volume(volume);
    let mut speakers = Speakers::new(deck, config.sample_rate, config.channels);
    let complains = Arc::clone(&wires);
    device.build_output_stream(
        config,
        move |output: &mut [T], info: &cpal::OutputCallbackInfo| {
            let times = info.timestamp();
            let late = times.playback.duration_since(times.callback);
            speakers.fill(output, &wires, (Instant::now(), late));
        },
        move |error| complains.pulse.complain(error),
        None,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use deck_core::{Alone, Event, KEYS};

    const RATE: u32 = 48_000;
    const LATE: Duration = Duration::from_millis(20);

    fn speakers(channels: u16) -> Speakers<Alone> {
        let deck = Deck::new(RATE, Arc::default(), Alone::default());
        Speakers::new(deck, RATE, channels)
    }

    fn press(wires: &Wires) {
        wires.order(Order::Play(Event::NoteOn {
            part: KEYS,
            note: 60,
            velocity: 1.0,
        }));
    }

    /// What one speaker gives when somebody presses a key, for so many frames.
    fn pressed(channels: u16, frames: usize) -> (Vec<f32>, Wires) {
        let wires = Wires::new();
        press(&wires);
        let mut output = vec![9.0_f32; frames * usize::from(channels)];
        speakers(channels).fill(&mut output, &wires, (Instant::now(), LATE));
        for frame in output.chunks(usize::from(channels)) {
            assert!(frame.iter().all(|x| x.to_bits() == frame[0].to_bits()));
        }
        let one = output.iter().step_by(usize::from(channels)).copied();
        (one.collect(), wires)
    }

    #[test]
    fn the_last_that_was_asked_for_is_never_lost() {
        let wires = Wires::new();
        for _ in 0..WAITING {
            press(&wires);
        }
        wires.order(Order::Bend(0.0));
        assert_eq!(wires.orders.len(), WAITING);
        let last = std::iter::from_fn(|| wires.orders.pop()).last();
        assert!(matches!(last, Some(Order::Bend(_))));
    }

    #[test]
    fn every_speaker_gets_the_same_sound_however_much_is_asked_for() {
        let frames = PIECE * 2 + 100;
        let (alone, _) = pressed(1, frames);
        assert!(alone.iter().any(|x| x.abs() > 0.01));
        assert!(alone.iter().all(|x| x.abs() <= 1.0));
        let (of_six, _) = pressed(6, frames);
        assert_eq!(alone, of_six);
    }

    #[test]
    fn the_picture_shows_what_comes_from_only_one_speaker() {
        assert_eq!(drawn(&[0.5, 0.0]), 0.25);
        assert_eq!(drawn(&[0.0, 0.5, 0.0, 0.0]), 0.25);
        assert_eq!([drawn(&[0.5]), drawn(&[])], [0.5, 0.0]);
    }

    #[test]
    fn the_pieces_say_when_every_beat_is_heard_and_only_when_somebody_shares_it() {
        let wires = Wires::new();
        let mut speakers = speakers(2);
        wires.order(Order::Run {
            count_in: false,
            whole: false,
        });
        let now = Instant::now();
        let mut output = vec![0.0_f32; 2 * 10_000];
        speakers.fill(&mut output, &wires, (now, LATE));
        assert!(wires.pieces.is_empty());
        wires.share(true);
        speakers.fill(&mut output, &wires, (now, LATE));
        let pieces: Vec<_> = std::iter::from_fn(|| wires.pieces.pop()).collect();
        let seconds: f64 = pieces.iter().map(|piece| piece.seconds).sum();
        assert!((seconds - 10_000.0 / 48_000.0).abs() < 0.006);
        for two in pieces.windows(2) {
            assert_eq!(two[0].until, two[1].from);
            let passed = (two[1].heard - two[0].heard).as_secs_f64();
            assert!((passed - two[0].seconds).abs() < 1e-6);
            let beats = two[1].from.unwrap() - two[0].from.unwrap();
            assert!((beats - passed * two[0].beats_per_second).abs() < 1e-6);
        }
        assert!((pieces[0].heard - now).as_secs_f64() - 0.02 < 0.006);
        wires.share(false);
        speakers.fill(&mut output, &wires, (now, LATE));
        assert!(wires.pieces.is_empty());
    }

    #[test]
    fn a_sound_card_that_wants_whole_numbers_gets_the_same_sound() {
        let wires = Wires::new();
        press(&wires);
        let mut output = [0_i16; 2_000];
        speakers(2).fill(&mut output, &wires, (Instant::now(), LATE));
        let (wanted, _) = pressed(2, 1_000);
        let wanted = wanted.into_iter().map(<i16 as cpal::Sample>::from_sample);
        assert!(output.iter().step_by(2).copied().eq(wanted));
    }

    #[test]
    fn the_picture_of_the_sound_is_a_part_of_it_and_the_window_hears_of_the_key() {
        let (sound, wires) = pressed(2, 1_600);
        let drawing: Vec<f32> = std::iter::from_fn(|| wires.drawing.pop()).collect();
        let wanted: Vec<f32> = sound.into_iter().step_by(DRAW_EVERY).collect();
        assert_eq!(drawing, wanted);
        let mut heard = std::iter::from_fn(|| wires.heard.pop());
        assert!(heard.any(|what| what == Heard::Key { note: 60 }));
    }

    #[test]
    fn it_tells_where_the_song_is_and_when_that_is_heard() {
        let wires = Wires::new();
        let mut speakers = speakers(2);
        let mut output = vec![0.0_f32; 9_600];
        let now = Instant::now();
        speakers.fill(&mut output, &wires, (now, LATE));
        assert_eq!(wires.position(), None);
        assert!(wires.moments.is_empty());

        wires.order(Order::Run {
            count_in: false,
            whole: false,
        });
        speakers.fill(&mut output, &wires, (now, LATE));
        let position = wires.position().unwrap();
        assert!(position > 0);

        speakers.fill(&mut output, &wires, (now, LATE));
        // It tells the place at the first of the new frames, not at the last.
        let moment = wires.moments.pop().unwrap();
        assert_eq!((moment.heard, moment.tick), (now + LATE, position));
        assert!(wires.position().unwrap() > position);

        wires.order(Order::Stop);
        speakers.fill(&mut output, &wires, (now, LATE));
        assert_eq!(wires.position(), None);
    }
}
