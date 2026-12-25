use crate::synth::{BLOCK, Event, Synth, first_parts};
use crate::take::Take;
use std::sync::Arc;

const VOLUME: f32 = 0.5;

/// What the player asks of the deck.
#[derive(Clone, Debug)]
pub enum Order {
    Play(Event),
    /// Play a recording. The sender keeps a copy, so that the last one is never freed while sound is worked out.
    Start(Arc<Take>),
    Stop,
}

/// Something the deck did, and when.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Heard {
    /// Played by hand.
    Live {
        at: u64,
        event: Event,
    },
    /// Played by a recording.
    Tape {
        event: Event,
    },
    TapeEnded,
}

struct Playing {
    take: Arc<Take>,
    now: u64,
    next: usize,
}

/// The whole instrument. A recording has voices of its own, so somebody can play along to it.
pub struct Deck {
    live: Synth,
    tape: Synth,
    playing: Option<Playing>,
    now: u64,
    block: [f32; BLOCK],
    used: usize,
}

/// Keeps loud chords from crackling.
pub(crate) fn finish(x: f32) -> f32 {
    (x * VOLUME).tanh()
}

impl Deck {
    pub fn new(sample_rate: u32) -> Self {
        Self {
            live: Synth::new(sample_rate, first_parts()),
            tape: Synth::new(sample_rate, first_parts()),
            playing: None,
            now: 0,
            block: [0.0; BLOCK],
            used: BLOCK,
        }
    }

    /// Write the next frames, the same on every channel.
    pub fn fill(
        &mut self,
        output: &mut [f32],
        channels: usize,
        mut orders: impl FnMut() -> Option<Order>,
        mut heard: impl FnMut(Heard),
    ) {
        for frame in output.chunks_mut(channels.max(1)) {
            if self.used >= BLOCK {
                while let Some(order) = orders() {
                    self.obey(order, &mut heard);
                }
                self.next_block(&mut heard);
            }
            frame.fill(self.block.get(self.used).copied().unwrap_or_default());
            self.used += 1;
        }
    }

    fn obey(&mut self, order: Order, heard: &mut impl FnMut(Heard)) {
        match order {
            Order::Play(event) => {
                self.live.apply(event);
                heard(Heard::Live {
                    at: self.now,
                    event,
                });
            }
            Order::Start(take) => {
                self.tape.apply(Event::AllOff);
                self.tape.set_parts(take.first());
                self.playing = Some(Playing {
                    take,
                    now: 0,
                    next: 0,
                });
            }
            Order::Stop => {
                if self.playing.is_some() {
                    self.end_tape(heard);
                }
            }
        }
    }

    fn end_tape(&mut self, heard: &mut impl FnMut(Heard)) {
        self.tape.apply(Event::AllOff);
        self.playing = None;
        heard(Heard::TapeEnded);
    }

    fn next_block(&mut self, heard: &mut impl FnMut(Heard)) {
        let mut ended = false;
        if let Some(playing) = &mut self.playing {
            while let Some(timed) = playing
                .take
                .events
                .get(playing.next)
                .filter(|timed| timed.at <= playing.now)
            {
                self.tape.apply(timed.event);
                heard(Heard::Tape { event: timed.event });
                playing.next += 1;
            }
            playing.now += BLOCK as u64;
            ended = playing.now > playing.take.length;
        }
        if ended {
            self.end_tape(heard);
        }
        let mut mix = [0.0; BLOCK];
        self.live.render(&mut mix);
        self.tape.render(&mut mix);
        self.block = mix.map(finish);
        self.used = 0;
        self.now += BLOCK as u64;
    }
}
