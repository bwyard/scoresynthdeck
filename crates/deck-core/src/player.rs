use crate::deck::{Heard, finish};
use crate::song::{BAR, BEAT, STEP, STEPS, Song};
use crate::synth::{BLOCK, Event, Synth};
use std::sync::Arc;

const STEP_VELOCITY: f32 = 0.8;
const STEP_LENGTH: i64 = STEP * 9 / 10;
const LONGEST_TAIL_SECONDS: usize = 8;

/// What a beat of the click sounds like.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Beat {
    First,
    Other,
}

/// Plays a song round and round, with voices of its own.
pub(crate) struct Player {
    synth: Synth,
    song: Arc<Song>,
    /// Ticks since the loop first began. Below zero while it counts in.
    now: Option<f64>,
    blocks_per_minute: f64,
}

impl Player {
    pub fn new(sample_rate: u32, song: Arc<Song>) -> Self {
        Self {
            synth: Synth::new(sample_rate, song.first()),
            song,
            now: None,
            blocks_per_minute: f64::from(sample_rate) * 60.0 / BLOCK as f64,
        }
    }

    pub fn position(&self) -> Option<i64> {
        self.now.map(|now| now as i64)
    }

    pub fn set_song(&mut self, song: Arc<Song>) {
        self.song = song;
    }

    pub fn set_parts(&mut self, song: &Song) {
        self.synth.set_parts(song.first());
    }

    pub fn apply(&mut self, event: Event) {
        self.synth.apply(event);
    }

    pub fn run(&mut self, count_in: bool) {
        self.now = Some(if count_in { -(BAR as f64) } else { 0.0 });
    }

    pub fn stop(&mut self) {
        self.now = None;
        self.synth.apply(Event::AllOff);
    }

    /// Adds the next block to `mix`, and says whether a beat began.
    pub fn render(
        &mut self,
        mix: &mut [f32; BLOCK],
        heard: &mut impl FnMut(Heard),
    ) -> Option<Beat> {
        let mut beat = None;
        if let Some(now) = self.now {
            let ticks_per_block = f64::from(self.song.tempo) * BEAT as f64 / self.blocks_per_minute;
            let next = now + ticks_per_block;
            for tick in now.ceil() as i64..next.ceil() as i64 {
                if tick.rem_euclid(BEAT) == 0 {
                    let first = tick.rem_euclid(BAR) == 0;
                    beat = Some(if first { Beat::First } else { Beat::Other });
                }
                if tick >= 0 {
                    self.begin(tick % self.song.length(), ticks_per_block, heard);
                } else if tick % STEP == 0 {
                    heard(Heard::Step { step: tick / STEP });
                }
            }
            self.now = Some(next);
        }
        self.synth.render(mix);
        beat
    }

    /// Starts every note that begins at this tick of the loop.
    fn begin(&mut self, tick: i64, ticks_per_block: f64, heard: &mut impl FnMut(Heard)) {
        let blocks = |ticks: i64| (ticks as f64 / ticks_per_block).max(1.0) as u32;
        if tick % STEP == 0 {
            heard(Heard::Step { step: tick / STEP });
            let step = (tick / STEP) as usize % STEPS;
            for (part, steps) in (0_u8..).zip(&self.song.steps) {
                if let Some(note) = steps.get(step).copied().flatten() {
                    self.synth
                        .play_for(part, note, STEP_VELOCITY, None, blocks(STEP_LENGTH));
                    heard(Heard::Loop { part, note });
                }
            }
        }
        let layers = self.song.layers.iter().filter(|layer| !layer.muted);
        for note in layers.flat_map(|layer| &layer.notes) {
            if note.at == tick {
                self.synth.play_for(
                    note.part,
                    note.note,
                    note.velocity,
                    Some(note.voice),
                    blocks(note.length),
                );
                heard(Heard::Loop {
                    part: note.part,
                    note: note.note,
                });
            }
        }
    }
}

/// The sound of a song played a number of times, with everything ringing out at the end.
pub fn render(song: &Arc<Song>, sample_rate: u32, times: u16) -> Vec<f32> {
    let mut player = Player::new(sample_rate, Arc::clone(song));
    let end = song.length() * i64::from(times);
    let mut sound = Vec::new();
    let mut block = |player: &mut Player| {
        let mut mix = [0.0; BLOCK];
        player.render(&mut mix, &mut |_| {});
        sound.extend(mix.map(finish));
    };
    player.run(false);
    while player.now.is_some_and(|now| now.ceil() < end as f64) {
        block(&mut player);
    }
    player.stop();
    for _ in 0..LONGEST_TAIL_SECONDS * sample_rate as usize / BLOCK {
        if player.synth.is_silent() {
            break;
        }
        block(&mut player);
    }
    sound
}
