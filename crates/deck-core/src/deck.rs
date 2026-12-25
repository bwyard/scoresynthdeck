use crate::player::{Beat, Player};
use crate::song::Song;
use crate::synth::{BLOCK, Event, Synth};
use std::f32::consts::TAU;
use std::sync::Arc;

const VOLUME: f32 = 0.5;
const CLICK_VOLUME: f32 = 0.35;
const CLICK_SECONDS: f32 = 0.012;

/// What the player asks of the deck. Whoever sends a song keeps a copy until the deck has let go of
/// it, so that none is ever freed while sound is worked out.
#[derive(Clone, Debug)]
pub enum Order {
    Play(Event),
    /// The song was changed. It keeps playing.
    Song(Arc<Song>),
    /// Another song, with its own sounds.
    Open(Arc<Song>),
    Run {
        count_in: bool,
    },
    Stop,
    Click(bool),
}

/// Something the deck did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Heard {
    /// Played by hand, and where the song was, in ticks since it began to play.
    Live { at: Option<i64>, event: Event },
    /// Played by the song.
    Loop { part: u8, note: u8 },
    /// The song came to a step. Below zero while it counts in.
    Step { step: i64 },
}

struct Click {
    on: bool,
    pitch: f32,
    phase: f32,
    loudness: f32,
    sample_rate: f32,
}

impl Click {
    fn start(&mut self, beat: Beat) {
        self.pitch = if beat == Beat::First {
            1_600.0
        } else {
            1_100.0
        };
        self.phase = 0.0;
        self.loudness = CLICK_VOLUME;
    }

    fn next(&mut self) -> f32 {
        if self.loudness < 1e-4 {
            return 0.0;
        }
        self.phase = (self.phase + self.pitch / self.sample_rate).fract();
        self.loudness *= 1.0 - 1.0 / (CLICK_SECONDS * self.sample_rate);
        (self.phase * TAU).sin() * self.loudness
    }
}

/// The whole instrument. The song has voices of its own, so somebody can play along to it.
pub struct Deck {
    live: Synth,
    song: Player,
    click: Click,
    block: [f32; BLOCK],
    used: usize,
}

/// Keeps loud chords from crackling.
pub(crate) fn finish(x: f32) -> f32 {
    (x * VOLUME).tanh()
}

impl Deck {
    pub fn new(sample_rate: u32, song: Arc<Song>) -> Self {
        Self {
            live: Synth::new(sample_rate, song.first()),
            song: Player::new(sample_rate, song),
            click: Click {
                on: true,
                pitch: 0.0,
                phase: 0.0,
                loudness: 0.0,
                sample_rate: sample_rate as f32,
            },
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

    /// Where the song is, in ticks since it began to play.
    pub fn position(&self) -> Option<i64> {
        self.song.position()
    }

    fn obey(&mut self, order: Order, heard: &mut impl FnMut(Heard)) {
        match order {
            Order::Play(event) => {
                self.live.apply(event);
                if event.is_setting() {
                    self.song.apply(event);
                }
                heard(Heard::Live {
                    at: self.song.position(),
                    event,
                });
            }
            Order::Song(song) => self.song.set_song(song),
            Order::Open(song) => {
                self.song.stop();
                self.live.apply(Event::AllOff);
                self.live.set_parts(song.first());
                self.song.set_parts(&song);
                self.song.set_song(song);
            }
            Order::Run { count_in } => self.song.run(count_in),
            Order::Stop => self.song.stop(),
            Order::Click(on) => self.click.on = on,
        }
    }

    fn next_block(&mut self, heard: &mut impl FnMut(Heard)) {
        let mut mix = [0.0; BLOCK];
        self.live.render(&mut mix);
        let counting_in = self.song.position().is_some_and(|now| now < 0);
        if let Some(beat) = self.song.render(&mut mix, heard)
            && (self.click.on || counting_in)
        {
            self.click.start(beat);
        }
        self.block = mix.map(|x| finish(x + self.click.next()));
        self.used = 0;
    }
}
