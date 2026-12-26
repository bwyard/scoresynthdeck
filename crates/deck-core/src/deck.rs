use crate::effects::Rack;
use crate::hands::{Hands, Moment};
use crate::movement::Clock;
use crate::player::{Beat, Player};
use crate::song::Song;
use crate::synth::{BLOCK, Event, KEYS, Synth};
use crate::theremin::Theremin;
use prime_osc::{lfo_sine, osc_step};
use std::sync::Arc;

const VOLUME: f32 = 0.5;
const CLICK_VOLUME: f32 = 0.35;
const CLICK_SECONDS: f32 = 0.012;
/// Frames worked out at a time, 5 ms at 48 kHz. What is played by hand starts at the next piece.
const PIECE: usize = BLOCK * 20;
/// More than a piece can bring, so that the list never has to grow while sound is worked out.
const MOST_HEARD: usize = 256;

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
    /// A piano key was pressed. What it plays comes as `Live`.
    Key { note: u8 },
    /// What sounds or changes because of a hand, and where the song was, in ticks since it began to play.
    Live { at: Option<i64>, event: Event },
    /// Played by the song.
    Loop { part: u8, note: u8 },
    /// The song came to a step. Below zero while it counts in.
    Step { step: i64 },
}

#[derive(Debug)]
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
        let (x, phase) = osc_step(self.phase, self.pitch, self.sample_rate, lfo_sine);
        self.phase = phase;
        self.loudness *= 1.0 - 1.0 / (CLICK_SECONDS * self.sample_rate);
        x * self.loudness
    }
}

/// The half of the deck that plays the song. It needs nothing from the other half while it works out
/// a piece, so another core can do it.
#[derive(Debug)]
pub struct SongHalf {
    player: Player,
    click: Click,
    sound: [f32; PIECE],
    /// The part of it that is the click, which gets no effects.
    clicks: [f32; PIECE],
    frames: usize,
    heard: Vec<Heard>,
}

impl SongHalf {
    pub fn work(&mut self) {
        let Self {
            player,
            click,
            sound,
            clicks,
            frames,
            heard,
        } = self;
        let blocks = sound.chunks_mut(BLOCK).zip(clicks.chunks_mut(BLOCK));
        for (block, clicks) in blocks.take(*frames / BLOCK) {
            let mut mix = [0.0; BLOCK];
            let counting_in = player.position().is_some_and(|now| now < 0);
            let beat = player.render(&mut mix, &mut |what| {
                if heard.len() < MOST_HEARD {
                    heard.push(what);
                }
            });
            if let Some(beat) = beat
                && (click.on || counting_in)
            {
                click.start(beat);
            }
            for ((out, clicked), x) in block.iter_mut().zip(clicks).zip(mix) {
                *clicked = click.next();
                *out = x + *clicked;
            }
        }
    }
}

/// Works out the song half while the deck works out what is played by hand.
pub trait Helper {
    fn start(&mut self, half: Box<SongHalf>);
    /// Waits for the half that was started.
    fn finish(&mut self) -> Option<Box<SongHalf>>;
}

/// Does it on the same core.
#[derive(Debug, Default)]
pub struct Alone(Option<Box<SongHalf>>);

impl Helper for Alone {
    fn start(&mut self, mut half: Box<SongHalf>) {
        half.work();
        self.0 = Some(half);
    }

    fn finish(&mut self) -> Option<Box<SongHalf>> {
        self.0.take()
    }
}

/// The whole instrument. The song has voices of its own, so somebody can play along to it.
#[derive(Debug)]
pub struct Deck<H> {
    live: Synth,
    hands: Hands,
    block_seconds: f32,
    theremin: Theremin,
    /// Away only while the helper has it.
    song: Option<Box<SongHalf>>,
    helper: H,
    rack: Rack,
    piece: [f32; PIECE],
    frames: usize,
    used: usize,
}

/// Keeps loud chords from crackling.
pub(crate) fn finish(x: f32) -> f32 {
    (x * VOLUME).tanh()
}

impl<H: Helper> Deck<H> {
    pub fn new(sample_rate: u32, song: Arc<Song>, helper: H) -> Self {
        Self {
            live: Synth::new(sample_rate, song.first()),
            hands: Hands::new(song.easy),
            block_seconds: BLOCK as f32 / sample_rate as f32,
            theremin: Theremin::new(sample_rate),
            song: Some(Box::new(SongHalf {
                player: Player::new(sample_rate, song),
                click: Click {
                    on: true,
                    pitch: 0.0,
                    phase: 0.0,
                    loudness: 0.0,
                    sample_rate: sample_rate as f32,
                },
                sound: [0.0; PIECE],
                clicks: [0.0; PIECE],
                frames: 0,
                heard: Vec::with_capacity(MOST_HEARD),
            })),
            helper,
            rack: Rack::new(sample_rate),
            piece: [0.0; PIECE],
            frames: 0,
            used: 0,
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
        let channels = channels.max(1);
        let mut wanted = output.len() / channels;
        for frame in output.chunks_mut(channels) {
            if self.used >= self.frames {
                while let Some(order) = orders() {
                    self.obey(order, &mut heard);
                }
                self.next_piece(wanted, &mut heard);
            }
            frame.fill(self.piece.get(self.used).copied().unwrap_or_default());
            self.used += 1;
            wanted = wanted.saturating_sub(1);
        }
    }

    /// Where the song is, in ticks since it began to play.
    pub fn position(&self) -> Option<i64> {
        self.song.as_ref().and_then(|song| song.player.position())
    }

    fn obey(&mut self, order: Order, heard: &mut impl FnMut(Heard)) {
        let Some(SongHalf { player, click, .. }) = self.song.as_deref_mut() else {
            return;
        };
        let at = player.position();
        let live = &mut self.live;
        let mut tell = |event| {
            live.apply(event);
            heard(Heard::Live { at, event });
        };
        match order {
            Order::Play(Event::NoteOn {
                part: KEYS,
                note,
                velocity,
            }) if velocity > 0.0 => {
                self.hands.press(note, velocity, &mut tell);
                heard(Heard::Key { note });
            }
            Order::Play(
                Event::NoteOn {
                    part: KEYS, note, ..
                }
                | Event::NoteOff { part: KEYS, note },
            ) => self.hands.lift(note, &mut tell),
            Order::Play(event) => {
                match event {
                    Event::Theremin { pitch, volume } | Event::Drawing { pitch, volume } => {
                        self.theremin.follow(pitch, volume);
                    }
                    Event::AllOff => {
                        self.hands.let_all_go(&mut tell);
                        self.theremin.let_go();
                    }
                    _ => {}
                }
                tell(event);
                if event.is_setting() {
                    player.apply(event);
                }
            }
            Order::Song(song) => {
                self.hands.set(song.easy, &mut tell);
                player.set_song(song);
            }
            Order::Open(song) => {
                self.hands.let_all_go(&mut tell);
                self.hands.set(song.easy, &mut tell);
                player.stop();
                self.live.apply(Event::AllOff);
                self.theremin.let_go();
                self.live.set_parts(song.first());
                player.set_parts(&song);
                player.set_song(song);
            }
            Order::Run { count_in } => player.run(count_in),
            Order::Stop => player.stop(),
            Order::Click(on) => click.on = on,
        }
    }

    /// Works out enough whole blocks for `wanted` frames, or as many as fit in a piece.
    fn next_piece(&mut self, wanted: usize, heard: &mut impl FnMut(Heard)) {
        self.frames = wanted.next_multiple_of(BLOCK).clamp(BLOCK, PIECE);
        self.used = 0;
        let (now, ticks) = self
            .song
            .as_ref()
            .map_or_default(|song| song.player.ticks());
        let mut clock = self.song.as_ref().map(|song| song.player.clock());
        if let Some(mut song) = self.song.take() {
            song.frames = self.frames;
            self.helper.start(song);
        }
        let blocks = self.piece.chunks_mut(BLOCK).take(self.frames / BLOCK);
        for (passed, block) in blocks.enumerate() {
            let moment = Moment {
                now: now.map(|now| now + passed as f64 * ticks),
                ticks,
                seconds: self.block_seconds,
            };
            let live = &mut self.live;
            self.hands.pass(moment, &mut |event| {
                live.apply(event);
                heard(Heard::Live {
                    at: moment.now.map(|now| now as i64),
                    event,
                });
            });
            let mut mix = [0.0; BLOCK];
            match clock {
                Some(now) => self.live.render_at(now, &mut mix),
                None => self.live.render(&mut mix),
            }
            clock = clock.map(Clock::next);
            for (out, x) in block.iter_mut().zip(mix) {
                *out = x + self.theremin.next();
            }
        }
        self.song = self.helper.finish();
        if let Some(song) = &mut self.song {
            let wanted = song.player.effects();
            let played = song.sound.iter().zip(&song.clicks);
            for (x, (song, click)) in self.piece.iter_mut().zip(played).take(self.frames) {
                *x = finish(self.rack.after(*x + song, *click, &wanted));
            }
            song.heard.drain(..).for_each(heard);
        }
    }
}
