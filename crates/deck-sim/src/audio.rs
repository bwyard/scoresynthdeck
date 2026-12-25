use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample, Stream, StreamConfig};
use crossbeam_queue::ArrayQueue;
use deck_core::{Deck, Heard, Order};
use std::error::Error;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

const WAITING: usize = 1_024;
/// One in this many frames goes to the picture of the sound on the screen.
const DRAW_EVERY: usize = 16;

/// What the sound thread shares with the rest. None of it ever waits.
pub struct Wires {
    pub orders: ArrayQueue<Order>,
    pub heard: ArrayQueue<Heard>,
    pub drawing: ArrayQueue<f32>,
    /// Frames played since the start.
    pub now: AtomicU64,
    /// The most frames the sound card has asked for at once.
    pub asked: AtomicU32,
}

impl Wires {
    pub fn new() -> Self {
        Self {
            orders: ArrayQueue::new(WAITING),
            heard: ArrayQueue::new(WAITING),
            drawing: ArrayQueue::new(WAITING),
            now: AtomicU64::new(0),
            asked: AtomicU32::new(0),
        }
    }
}

/// Starts the sound. It stops when the stream is dropped.
pub fn start(wires: &Arc<Wires>) -> Result<(Stream, u32), Box<dyn Error>> {
    let device = cpal::default_host()
        .default_output_device()
        .ok_or("no speakers or headphones found")?;
    let config = device.default_output_config()?;
    let rate = config.sample_rate();
    let wires = Arc::clone(wires);
    let stream = match config.sample_format() {
        SampleFormat::F32 => open::<f32>(&device, config.into(), wires),
        SampleFormat::I16 => open::<i16>(&device, config.into(), wires),
        SampleFormat::I32 => open::<i32>(&device, config.into(), wires),
        other => {
            return Err(format!("the sound card wants {other}, which is not supported").into());
        }
    }?;
    stream.play()?;
    Ok((stream, rate))
}

fn open<T: SizedSample + FromSample<f32>>(
    device: &cpal::Device,
    config: StreamConfig,
    wires: Arc<Wires>,
) -> Result<Stream, cpal::Error> {
    let channels = usize::from(config.channels).max(1);
    let mut deck = Deck::new(config.sample_rate);
    let mut sound = vec![0.0_f32; 4_096];
    device.build_output_stream(
        config,
        move |output: &mut [T], _: &cpal::OutputCallbackInfo| {
            let frames = output.len() / channels;
            wires.asked.fetch_max(frames as u32, Ordering::Relaxed);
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
            wires.now.fetch_add(frames as u64, Ordering::Relaxed);
        },
        |error| eprintln!("sound: {error}"),
        None,
    )
}
