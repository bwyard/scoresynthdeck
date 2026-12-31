//! What still sounds of the song before, while the next one plays. It has its own voices, levels and effects, so
//! nothing of the new song changes how it rings out.

use crate::mix::{Frame, Gain, SILENCE};
use crate::player::Player;
use crate::racks::Rigged;
use crate::song::Song;
use crate::synth::{BLOCK, Event, Synth};
use crate::table::{Carried, Lane, Lanes, Table};
use crate::theremin::Theremin;
use crate::way::Way;
use deck_song::Mix;
use std::sync::Arc;

/// Echoes longer than this are faded out, so that the memory of the old song is free again.
const LONGEST_SECONDS: usize = 20;
const LAST_FADE_SECONDS: usize = 5;
/// How long the old sound is still heard when the same song begins again.
const SHORT_FADE_SECONDS: f32 = 0.03;
/// How much of a jump is left after every sample. It is gone within about 15 ms.
const JUMP_LEFT: f32 = 0.99;
const NOTHING: f32 = 1e-6;

/// What is left of a jump after one more sample.
pub(crate) fn fading(jump: Frame) -> Frame {
    let left = jump.map(|x| x * JUMP_LEFT);
    left.map(|x| if x.abs() < NOTHING { 0.0 } else { x })
}

/// Everything that makes the sound of a song.
pub(crate) struct Voices<'a> {
    pub player: &'a mut Player,
    pub live: &'a mut Synth,
    pub theremin: &'a mut Theremin,
    pub theremin_gain: &'a mut Gain,
    pub theremin_way: &'a mut Way,
    pub mix: &'a mut Mix,
    pub table: &'a mut Table,
}

#[derive(Debug)]
pub(crate) struct Ringing {
    player: Player,
    live: Synth,
    theremin: Theremin,
    theremin_gain: Gain,
    theremin_way: Way,
    mix: Mix,
    table: Table,
    /// The effects made of boxes that the old song has.
    rigged: Rigged,
    /// It holds this while there is no song before, so that nobody waits for the memory of one.
    nobody: Arc<Song>,
    sample_rate: usize,
    /// Frames until all of it has to be over. With none left nothing rings.
    left: usize,
    /// How many of them it fades.
    fade: usize,
    /// How loud what the song plays still is, and how much of that goes in every frame. The echoes are not in it.
    song: (f32, f32),
    /// Frames since anything of it was heard.
    quiet: usize,
    last: Frame,
    jump: Frame,
}

impl Ringing {
    /// Takes all of its memory here, because the sound thread can't.
    pub fn new(sample_rate: u32) -> Self {
        let nobody = Arc::new(Song::default());
        let mut live = Synth::new(sample_rate, nobody.first());
        live.follow(&nobody);
        Self {
            player: Player::new(sample_rate, Arc::clone(&nobody)),
            live,
            theremin: Theremin::new(sample_rate),
            theremin_gain: Gain::default(),
            theremin_way: Way::default(),
            mix: nobody.mix,
            table: Table::new(sample_rate),
            rigged: Rigged::of(&nobody, nobody.tempo),
            nobody,
            sample_rate: sample_rate as usize,
            left: 0,
            fade: 0,
            song: (1.0, 0.0),
            quiet: 0,
            last: SILENCE,
            jump: SILENCE,
        }
    }

    /// Begins the next song from its start. What sounds of the old one is let go, and rings out here.
    pub fn change(&mut self, now: Voices<'_>, song: Arc<Song>) {
        let Voices {
            player,
            live,
            theremin,
            theremin_gain,
            theremin_way,
            mix,
            table,
        } = now;
        self.make_room();
        let (push, led) = (player.push(), player.led());
        player.stop();
        live.apply(Event::AllOff);
        theremin.let_go();
        table.let_go();
        std::mem::swap(player, &mut self.player);
        std::mem::swap(live, &mut self.live);
        std::mem::swap(theremin, &mut self.theremin);
        std::mem::swap(theremin_gain, &mut self.theremin_gain);
        self.theremin_way = std::mem::take(theremin_way);
        std::mem::swap(table, &mut self.table);
        self.mix = std::mem::replace(mix, song.mix);
        self.ring_out();
        live.set_parts(song.first());
        live.take_song(&song);
        player.set_parts(&song);
        let is_whole = song.is_arranged();
        player.set_song(song);
        player.set_push(push);
        player.follow(led);
        player.run(false, is_whole);
        table.begin(&player.asked(), &player.rigged());
    }

    /// Lets the same song begin again with voices and effects in which nothing is left, so that it sounds as in a file.
    /// The old sound fades quickly. `hand` is the last that was heard of somebody who plays along. Then the echoes ring
    /// out, because those of their notes are in them too.
    pub fn begin_again(&mut self, player: &mut Player, table: &mut Table, hand: Option<Carried>) {
        self.make_room();
        player.stop();
        self.player.play_as(player);
        std::mem::swap(player, &mut self.player);
        std::mem::swap(table, &mut self.table);
        table.begin(&player.asked(), &player.rigged());
        table.take_held_of(&mut self.table);
        self.ring_out();
        let short = SHORT_FADE_SECONDS * self.sample_rate as f32;
        if let Some(hand) = hand {
            self.song.1 = 1.0 / short;
            // Its sound goes to the table of the new song now. It leaves the old one and comes to the new one little by
            // little, so that no echo has a click.
            self.table.carry(hand);
            table.carry(hand.turned());
            table.make_room_as(&self.table);
        } else {
            self.fade = short as usize;
            self.left = self.fade;
        }
    }

    /// A third song is too much. Of the oldest only a short fade is left.
    fn make_room(&mut self) {
        if self.left > 0 {
            self.jump = self.last;
            self.rest();
        }
    }

    fn ring_out(&mut self) {
        self.rigged = self.player.rigged();
        self.left = LONGEST_SECONDS * self.sample_rate;
        self.fade = LAST_FADE_SECONDS * self.sample_rate;
        self.quiet = 0;
        self.song = (1.0, 0.0);
    }

    /// Ends all of it at once, and lets go of its song. The voices and effects are as good as new after it. It clicks
    /// while it is still heard.
    pub fn rest(&mut self) {
        if self.left == 0 {
            return;
        }
        self.left = 0;
        self.live.cut();
        self.live.follow(&self.nobody);
        self.theremin.cut();
        self.player.rest(&self.nobody);
        self.table.clear();
    }

    /// Ends it when nobody can hear it, as for Panic.
    pub fn cut(&mut self) {
        self.rest();
        self.jump = SILENCE;
    }

    /// The next block, with its effects.
    pub fn next(&mut self) -> [Frame; BLOCK] {
        let mut mix = [SILENCE; BLOCK];
        if self.left > 0 {
            self.ring(&mut mix);
        }
        for frame in &mut mix {
            *frame = [frame[0] + self.jump[0], frame[1] + self.jump[1]];
            self.last = *frame;
            self.jump = fading(self.jump);
        }
        mix
    }

    /// How loud what the song plays still is in every frame of the next block.
    fn song_fade(&mut self) -> [f32; BLOCK] {
        std::array::from_fn(|_| {
            let (gain, step) = self.song;
            self.song.0 = (gain - step).max(0.0);
            gain
        })
    }

    fn ring(&mut self, mix: &mut [Frame; BLOCK]) {
        let seconds = BLOCK as f32 / self.sample_rate as f32;
        let levels = self.mix.levels;
        let (mut song, _) = self.player.render(&mut |_| {});
        song.opened(&self.song_fade());
        let mut hands = Lanes::default();
        (self.live).render_at(Some(self.player.clock()), levels, &mut hands);
        let route = self.mix.theremin.into();
        let gains = self.theremin_gain.next(levels.gains(route), seconds);
        let hand = std::array::from_fn(|_| self.theremin.next());
        let way = (self.live.way_of(route), Lane::Main);
        let none = None::<std::iter::Empty<Frame>>;
        self.theremin_way
            .add(hand, gains, none, way, seconds, &mut hands);
        let asked = self.player.asked();
        song.join(&hands);
        let sound = self
            .table
            .next(&song, &[0.0; BLOCK], (&asked, &self.rigged));
        let fade = self.fade.max(1) as f32;
        for (frame, sound) in mix.iter_mut().zip(sound) {
            let gain = (self.left as f32 / fade).min(1.0);
            *frame = sound.map(|x| x * gain);
            self.left = self.left.saturating_sub(1);
        }
        let sounds = (!self.player.is_silent() && self.song.0 > 0.0)
            || !self.live.is_silent()
            || !self.theremin.is_silent()
            || self.table.is_heard(&asked);
        self.quiet = if sounds { 0 } else { self.quiet + BLOCK };
        // An echo can still come after a silence.
        if self.left == 0 || self.quiet > self.table.gap(&asked) {
            self.left = self.left.max(1);
            self.rest();
        }
    }
}
