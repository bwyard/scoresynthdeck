use crate::second_core::SecondCore;
use crate::shown::Touched;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample, Stream, StreamConfig};
use crossbeam_queue::ArrayQueue;
use deck_core::{Deck, Heard, Order, Song};
use std::error::Error;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::time::Instant;

const WAITING: usize = 1_024;
const MOMENTS: usize = 64;
/// One in this many frames goes to the picture of the sound on the screen.
const DRAW_EVERY: usize = 16;
const STOPPED: i64 = i64::MIN;

/// Where the song is at a moment that somebody hears.
#[derive(Clone, Copy, Debug)]
pub struct Moment {
    pub heard: Instant,
    pub tick: i64,
}

/// What the sound thread shares with the rest. None of it ever waits.
pub struct Wires {
    pub orders: ArrayQueue<Order>,
    pub heard: ArrayQueue<Heard>,
    pub drawing: ArrayQueue<f32>,
    /// Knobs and buttons of the deck itself.
    pub controls: ArrayQueue<Touched>,
    /// Whether the pads make the beat now. Then they are touched, and make no sound.
    pub pads_make_beat: AtomicBool,
    /// Only the latest are kept.
    pub moments: ArrayQueue<Moment>,
    position: AtomicI64,
}

impl Wires {
    pub fn new() -> Self {
        Self {
            orders: ArrayQueue::new(WAITING),
            heard: ArrayQueue::new(WAITING),
            drawing: ArrayQueue::new(WAITING),
            controls: ArrayQueue::new(WAITING),
            pads_make_beat: AtomicBool::new(false),
            moments: ArrayQueue::new(MOMENTS),
            position: AtomicI64::new(STOPPED),
        }
    }

    /// Asks the sound thread for something. It is lost when far too much is waiting.
    pub fn order(&self, order: Order) {
        let _ = self.orders.push(order);
    }

    /// Where the song is, in ticks since it began to play.
    pub fn position(&self) -> Option<i64> {
        Some(self.position.load(Ordering::Relaxed)).filter(|now| *now != STOPPED)
    }
}

/// Starts the sound. It stops when the stream is dropped.
pub fn start(wires: &Arc<Wires>, song: Arc<Song>) -> Result<Stream, Box<dyn Error>> {
    let device = cpal::default_host()
        .default_output_device()
        .ok_or("no speakers or headphones found")?;
    let config = device.default_output_config()?;
    let wires = Arc::clone(wires);
    let stream = match config.sample_format() {
        SampleFormat::F32 => open::<f32>(&device, config.into(), wires, song),
        SampleFormat::I16 => open::<i16>(&device, config.into(), wires, song),
        SampleFormat::I32 => open::<i32>(&device, config.into(), wires, song),
        other => {
            return Err(format!("the sound card wants {other}, which is not supported").into());
        }
    }?;
    stream.play()?;
    Ok(stream)
}

fn open<T: SizedSample + FromSample<f32>>(
    device: &cpal::Device,
    config: StreamConfig,
    wires: Arc<Wires>,
    song: Arc<Song>,
) -> Result<Stream, cpal::Error> {
    let channels = usize::from(config.channels).max(1);
    let mut deck = Deck::new(config.sample_rate, song, SecondCore::start());
    let mut sound = vec![0.0_f32; 4_096];
    device.build_output_stream(
        config,
        move |output: &mut [T], info: &cpal::OutputCallbackInfo| {
            if let Some(tick) = deck.position() {
                let times = info.timestamp();
                let heard = Instant::now() + times.playback.duration_since(times.callback);
                wires.moments.force_push(Moment { heard, tick });
            }
            for part in output.chunks_mut(sound.len() * channels) {
                let count = part.len() / channels;
                let Some(sound) = sound.get_mut(..count) else {
                    continue;
                };
                deck.fill(
                    sound,
                    1,
                    || wires.orders.pop(),
                    |what| {
                        wires.heard.force_push(what);
                    },
                );
                for (frame, x) in part.chunks_mut(channels).zip(sound.iter()) {
                    frame.fill(T::from_sample(*x));
                }
                for x in sound.iter().step_by(DRAW_EVERY) {
                    wires.drawing.force_push(*x);
                }
            }
            wires
                .position
                .store(deck.position().unwrap_or(STOPPED), Ordering::Relaxed);
        },
        |error| eprintln!("sound: {error}"),
        None,
    )
}
