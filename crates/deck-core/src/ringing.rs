//! What still sounds of the song before, while the next one plays. It has its own voices, levels and effects, so
//! nothing of the new song changes how it rings out.

use crate::mix::{Frame, Gain, Mix, SILENCE};
use crate::player::Player;
use crate::song::Song;
use crate::synth::{BLOCK, Event, Synth};
use crate::table::{Edge, Lane, Lanes, Table};
use crate::theremin::Theremin;
use crate::way::Way;
use std::sync::Arc;

/// Echoes longer than this are faded out, so that the memory of the old song is free again.
const LONGEST_SECONDS: usize = 20;
const LAST_FADE_SECONDS: usize = 5;
/// How much of a jump is left after every sample. It is gone within about 15 ms.
const JUMP_LEFT: f32 = 0.99;
const NOTHING: f32 = 1e-6;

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
    /// What is left in them of somebody who plays along, after their song began again.
    hand: Edge,
    /// It holds this while there is no song before, so that nobody waits for the memory of one.
    nobody: Arc<Song>,
    sample_rate: usize,
    /// Frames until all of it has to be over. With none left nothing rings.
    left: usize,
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
            hand: Edge::default(),
            nobody,
            sample_rate: sample_rate as usize,
            left: 0,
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
        self.left = LONGEST_SECONDS * self.sample_rate;
        self.quiet = 0;
        live.set_parts(song.first());
        live.take_song(&song);
        player.set_parts(&song);
        let is_whole = song.is_arranged();
        player.set_song(song);
        player.set_push(push);
        player.follow(led);
        table.begin(&player.asked());
        player.run(false, is_whole);
    }

    /// Lets the same song begin again, with effects made of boxes in which nothing is left, so that they sound as in a
    /// file. What rings in the old ones rings out here. `hand` is the last of what is played by hand, which goes on in
    /// the new ones. It gives back whether that has to come there little by little.
    pub fn begin_again(&mut self, player: &mut Player, table: &mut Table, hand: Edge) -> bool {
        if !table.has_sound_in_boxes() {
            table.begin_boxes(&player.asked());
            return false;
        }
        self.make_room();
        player.stop();
        self.player.play_as(player);
        std::mem::swap(player, &mut self.player);
        std::mem::swap(table, &mut self.table);
        table.begin(&player.asked());
        table.take_held_of(&mut self.table);
        self.hand = hand;
        self.left = LONGEST_SECONDS * self.sample_rate;
        self.quiet = 0;
        true
    }

    /// A third song is too much. Of the oldest only a short fade is left.
    fn make_room(&mut self) {
        if self.left > 0 {
            self.jump = self.last;
            self.rest();
        }
    }

    /// Ends all of it at once, and lets go of its song. It clicks while it is still heard.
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
        self.hand = Edge::default();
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
            let left = self.jump.map(|jump| jump * JUMP_LEFT);
            self.jump = left.map(|jump| if jump.abs() < NOTHING { 0.0 } else { jump });
        }
        mix
    }

    fn ring(&mut self, mix: &mut [Frame; BLOCK]) {
        let seconds = BLOCK as f32 / self.sample_rate as f32;
        let levels = self.mix.levels;
        let (song, _) = self.player.render(&mut |_| {});
        let mut hands = Lanes::default();
        (self.live).render_at(Some(self.player.clock()), levels, &mut hands);
        let route = self.mix.theremin.into();
        let gains = self.theremin_gain.next(levels.gains(route), seconds);
        let hand = std::array::from_fn(|_| self.theremin.next());
        let way = (self.live.way_of(route), Lane::Main);
        let none = None::<std::iter::Empty<Frame>>;
        self.theremin_way
            .add(hand, gains, none, way, seconds, &mut hands);
        self.hand.go(&mut hands, 1.0);
        let asked = self.player.asked();
        let sound = self.table.next(&song.and(&hands), &[0.0; BLOCK], &asked);
        let fade = (LAST_FADE_SECONDS * self.sample_rate) as f32;
        for (frame, sound) in mix.iter_mut().zip(sound) {
            let gain = (self.left as f32 / fade).min(1.0);
            *frame = sound.map(|x| x * gain);
            self.left = self.left.saturating_sub(1);
        }
        let sounds = !self.player.is_silent()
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
