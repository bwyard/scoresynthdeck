//! The last part of the way of every sound: all that sounds comes together here, and goes to the speakers.

use crate::effects::{Own, Rack, Wanted};
use crate::mix::{Frame, Route, SILENCE, add};
use crate::mixer::Mixer;
use crate::racks::{Racks, Rigged};
use crate::rig::RIGS;
use crate::ringing::fading;
use crate::shape::glide;
use crate::song::Song;
use crate::synth::{BLOCK, PARTS};
use prime_signal::low_pass;
use score_cables::Held;

/// How quickly everything steps back when the kick is hit, how long it waits there, and how it comes back.
const BACK_SECONDS: f32 = 0.004;
const WAIT_SECONDS: f32 = 0.03;
const RETURN_SECONDS: f32 = 0.09;
/// How much of the rest goes away with the slider at its end.
const MOST_ROOM: f32 = 0.9;
const FOLLOW_SECONDS: f32 = 0.01;
const ARRIVED: f32 = 1e-4;

/// Which way a sound goes to the table.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Lane {
    #[default]
    Main,
    /// Everything else makes room for it.
    Kick,
    /// Through one of the effects of the song, from 0.
    Rig(u8),
}

/// One block of sound on its way. A second pair of speakers, such as headphones, would get lanes of its own
/// beside `main`, and nothing in them would reach the table.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Lanes {
    pub main: [Frame; BLOCK],
    /// The kick, while everything else makes room for it.
    pub kick: [Frame; BLOCK],
    pub echo: [Frame; BLOCK],
    pub reverb: [Frame; BLOCK],
    /// Whether anything is in the kick, and in the echo or the reverb.
    pub has_kick: bool,
    pub has_own: bool,
    /// How hard the kick was hit, in the block where it begins.
    pub hit: Option<f32>,
    /// What goes to each effect of the song. A bit in `fed` says that something did.
    pub rigs: [[Frame; BLOCK]; RIGS],
    pub fed: u8,
    /// How hard a note was hit that began in this block, for each effect that it goes through, and for each part.
    pub notes: [Option<f32>; RIGS],
    pub parts: [Option<f32>; PARTS],
    /// Whether everything makes room for the kick now.
    pub has_kick_apart: bool,
    /// Where the song is, while it plays.
    pub beat: Option<f64>,
}

/// The last frame of every lane, which is gone a moment later. When a sound goes on in another table, it leaves the old
/// one little by little, and comes to the new one so. Else both would have a step in what goes into their effects.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Carried {
    lanes: [Frame; LANES],
    fed: u8,
    has_kick: bool,
    has_own: bool,
}

const LANES: usize = RIGS + 4;
/// The first lanes, the main one and the kick, are heard as they are.
const HEARD_AS_IT_IS: usize = 2;

impl Default for Carried {
    fn default() -> Self {
        Self {
            lanes: [SILENCE; LANES],
            fed: 0,
            has_kick: false,
            has_own: false,
        }
    }
}

impl Carried {
    /// Takes away what this one adds.
    pub fn turned(self) -> Self {
        Self {
            lanes: self.lanes.map(|frame| frame.map(|x| -x)),
            ..self
        }
    }

    fn is_over(&self) -> bool {
        self.lanes == [SILENCE; LANES]
    }

    /// Adds what is left of it to a block. While nothing goes through an effect with everything, the main sound stays
    /// as it is, to the last bit. Then this gives back what only the echo and the reverb over everything get.
    fn add_to(&mut self, lanes: &mut Lanes, has_whole: bool) -> [Frame; BLOCK] {
        let mut apart = [SILENCE; BLOCK];
        if self.is_over() {
            return apart;
        }
        lanes.fed |= self.fed;
        lanes.has_own |= self.has_own;
        lanes.has_kick |= self.has_kick;
        for (at, (own, lane)) in self.lanes.iter_mut().zip(lanes.all_mut()).enumerate() {
            let is_heard = at < HEARD_AS_IT_IS && !has_whole;
            let to = if is_heard { &mut apart } else { lane };
            for frame in to {
                *frame = plus(*frame, *own);
                *own = fading(*own);
            }
        }
        apart
    }
}

impl Default for Lanes {
    fn default() -> Self {
        Self {
            main: [SILENCE; BLOCK],
            kick: [SILENCE; BLOCK],
            echo: [SILENCE; BLOCK],
            reverb: [SILENCE; BLOCK],
            has_kick: false,
            has_own: false,
            hit: None,
            rigs: [[SILENCE; BLOCK]; RIGS],
            fed: 0,
            notes: [None; RIGS],
            parts: [None; PARTS],
            has_kick_apart: false,
            beat: None,
        }
    }
}

fn plus([a, b]: Frame, [c, d]: Frame) -> Frame {
    [a + c, b + d]
}

fn all_plus(one: &[Frame; BLOCK], two: &[Frame; BLOCK]) -> [Frame; BLOCK] {
    let mut sum = *one;
    for (out, x) in sum.iter_mut().zip(two) {
        *out = plus(*out, *x);
    }
    sum
}

impl Lanes {
    fn all(&self) -> impl Iterator<Item = &[Frame; BLOCK]> {
        let own = [&self.main, &self.kick, &self.echo, &self.reverb];
        own.into_iter().chain(&self.rigs)
    }

    fn all_mut(&mut self) -> impl Iterator<Item = &mut [Frame; BLOCK]> {
        let own = [
            &mut self.main,
            &mut self.kick,
            &mut self.echo,
            &mut self.reverb,
        ];
        own.into_iter().chain(&mut self.rigs)
    }

    /// Both together: what the hands play and what the song plays.
    pub fn and(&self, other: &Self) -> Self {
        let main = all_plus(&self.main, &other.main);
        let mut rigs = self.rigs;
        if other.fed != 0 {
            for (own, other) in rigs.iter_mut().zip(&other.rigs) {
                *own = all_plus(own, other);
            }
        }
        let mut notes = self.notes;
        for (own, other) in notes.iter_mut().zip(other.notes) {
            *own = hardest(*own, other);
        }
        let mut parts = self.parts;
        for (own, other) in parts.iter_mut().zip(other.parts) {
            *own = hardest(*own, other);
        }
        let of_rigs = Self {
            main,
            rigs,
            notes,
            fed: self.fed | other.fed,
            parts,
            has_kick_apart: self.has_kick_apart || other.has_kick_apart,
            beat: self.beat.or(other.beat),
            ..Self::default()
        };
        if !(self.is_split() || other.is_split()) {
            return of_rigs;
        }
        Self {
            main,
            kick: all_plus(&self.kick, &other.kick),
            echo: all_plus(&self.echo, &other.echo),
            reverb: all_plus(&self.reverb, &other.reverb),
            has_kick: self.has_kick || other.has_kick,
            has_own: self.has_own || other.has_own,
            hit: hardest(self.hit, other.hit),
            ..of_rigs
        }
    }

    /// Adds a sound. `sends` says how much of it goes to the echo and to the reverb.
    pub fn add(
        &mut self,
        sound: [f32; BLOCK],
        gains: impl Iterator<Item = Frame>,
        sends: Option<impl Iterator<Item = Frame>>,
        lane: Lane,
    ) {
        let main = Self::wanted(&mut self.main, &mut self.kick, &mut self.rigs, lane);
        self.has_kick |= lane == Lane::Kick;
        self.fed |= fed_by(lane);
        let Some(sends) = sends else {
            return add(main, sound, gains);
        };
        self.has_own = true;
        let lanes = main.iter_mut().zip(&mut self.echo).zip(&mut self.reverb);
        let played = sound.into_iter().zip(gains).zip(sends);
        for (((out, echo), reverb), ((x, gain), [to_echo, to_reverb])) in lanes.zip(played) {
            let x = gain.map(|gain| x * gain);
            *out = plus(*out, x);
            *echo = plus(*echo, x.map(|x| x * to_echo));
            *reverb = plus(*reverb, x.map(|x| x * to_reverb));
        }
    }

    fn wanted<'a>(
        main: &'a mut [Frame; BLOCK],
        kick: &'a mut [Frame; BLOCK],
        rigs: &'a mut [[Frame; BLOCK]; RIGS],
        lane: Lane,
    ) -> &'a mut [Frame; BLOCK] {
        match lane {
            Lane::Main => main,
            Lane::Kick => kick,
            Lane::Rig(at) => rigs.get_mut(usize::from(at)).unwrap_or(main),
        }
    }

    pub fn lane(&self, lane: Lane) -> &[Frame; BLOCK] {
        match lane {
            Lane::Main => &self.main,
            Lane::Kick => &self.kick,
            Lane::Rig(at) => self.rigs.get(usize::from(at)).unwrap_or(&self.main),
        }
    }

    /// A note begins that goes through this effect, from 1.
    pub fn hit(&mut self, rig: u8, part: u8, hard: f32) {
        let own = self.notes.get_mut(usize::from(rig.wrapping_sub(1)));
        for hit in own.into_iter().chain(self.parts.get_mut(usize::from(part))) {
            *hit = hardest(*hit, Some(hard));
        }
    }

    /// With everything that would go through an effect where the rest is, for when there are none.
    fn without_ways(&self) -> Self {
        let mut all = *self;
        for (at, sound) in (0_u8..).zip(&self.rigs) {
            if self.fed >> at & 1 == 1 {
                all.main = all_plus(&all.main, sound);
            }
        }
        all
    }

    /// Adds what is on both sides already.
    pub fn add_frames(&mut self, sound: &[Frame; BLOCK], lane: Lane) {
        let to = Self::wanted(&mut self.main, &mut self.kick, &mut self.rigs, lane);
        *to = all_plus(to, sound);
        self.has_kick |= lane == Lane::Kick;
        self.fed |= fed_by(lane);
    }

    /// The last frame of every lane.
    pub fn last(&self) -> Carried {
        let mut carried = Carried {
            fed: self.fed,
            has_kick: self.has_kick,
            has_own: self.has_own,
            ..Carried::default()
        };
        for (own, lane) in carried.lanes.iter_mut().zip(self.all()) {
            *own = lane.last().copied().unwrap_or(SILENCE);
        }
        carried
    }

    fn is_split(&self) -> bool {
        self.has_kick || self.has_own
    }

    /// Turns down everything in it, frame by frame.
    pub fn opened(&mut self, door: &[f32; BLOCK]) {
        let turn = |lane: &mut [Frame; BLOCK]| {
            for (frame, open) in lane.iter_mut().zip(door) {
                *frame = frame.map(|x| x * open);
            }
        };
        turn(&mut self.main);
        if self.fed != 0 {
            self.rigs.iter_mut().for_each(turn);
        }
        if self.is_split() {
            [&mut self.kick, &mut self.echo, &mut self.reverb]
                .into_iter()
                .for_each(turn);
        }
    }
}

/// How hard the harder of two notes was hit.
fn hardest(a: Option<f32>, b: Option<f32>) -> Option<f32> {
    a.into_iter().chain(b).reduce(f32::max)
}

fn fed_by(lane: Lane) -> u8 {
    match lane {
        Lane::Rig(at) => 1_u8.checked_shl(at.into()).unwrap_or(0),
        _ => 0,
    }
}

/// Lets everything else step back for a moment.
#[derive(Clone, Copy, Debug, Default)]
struct Duck {
    /// How far it steps back at the most.
    most: f32,
    /// How far it is on the way there, for a hit as hard as it was.
    now: f32,
    hit: f32,
    wait: f32,
}

impl Duck {
    fn rests(&self) -> bool {
        self.now == 0.0 && self.hit == 0.0
    }

    /// How loud everything else is at the begin and at the end of the next block.
    fn next(&mut self, hit: Option<f32>, wanted: f32, block_seconds: f32) -> (f32, f32) {
        let gain = |duck: &Self| 1.0 - duck.most * duck.now;
        let before = gain(self);
        let near = |now: f32, to: f32, seconds| {
            if (to - now).abs() < ARRIVED {
                to
            } else {
                low_pass(now, to, seconds, block_seconds)
            }
        };
        if self.now == 0.0 {
            self.most = wanted;
        }
        if let Some(hit) = hit {
            self.hit = hit;
            self.wait = WAIT_SECONDS;
        }
        self.most = near(self.most, wanted, FOLLOW_SECONDS);
        self.now = if self.wait > 0.0 {
            near(self.now, self.hit, BACK_SECONDS)
        } else {
            near(self.now, 0.0, RETURN_SECONDS)
        };
        self.wait = (self.wait - block_seconds).max(0.0);
        if self.wait == 0.0 {
            self.hit = 0.0;
        }
        (before, gain(self))
    }
}

/// What a song asks of the table.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Asked {
    pub effects: Wanted,
    own: Wanted,
    mixer: Mixer,
    rigged: Rigged,
}

impl Asked {
    pub fn of(song: &Song, tempo: f32) -> Self {
        let (effects, mixer) = (song.effects, song.mixer);
        let kick = mixer
            .kick
            .and_then(|kick| song.parts.get(usize::from(kick)));
        let kick = kick.map_or(0, |kick| {
            let route = Route::from(song.mix.beat).of_sound(kick.strip);
            mixer.way_of(route).rig
        });
        Self {
            rigged: Rigged::of(song, kick, tempo),
            effects: Wanted::of(effects, tempo),
            own: Wanted::of_sounds(effects, tempo),
            mixer,
        }
    }

    fn room(&self) -> f32 {
        self.mixer
            .kick_now()
            .map_or(0.0, |_| self.mixer.room * MOST_ROOM)
    }
}

#[derive(Debug)]
pub(crate) struct Table {
    rack: Rack,
    own: Own,
    /// Nothing for a sound file of a song without such effects.
    racks: Option<Box<Racks>>,
    duck: Duck,
    carried: Carried,
    block_seconds: f32,
}

impl Table {
    /// Takes all of its memory here, because the sound thread can't.
    pub fn new(sample_rate: u32) -> Self {
        let rate = sample_rate as f32;
        Self {
            rack: Rack::new(sample_rate),
            own: Own::new(sample_rate),
            racks: Some(Box::new(Racks::new(rate))),
            duck: Duck::default(),
            carried: Carried::default(),
            block_seconds: BLOCK as f32 / rate,
        }
    }

    /// For a song that has no effects made of boxes, which take much memory.
    pub fn without_racks(sample_rate: u32) -> Self {
        let rate = sample_rate as f32;
        Self {
            rack: Rack::new(sample_rate),
            own: Own::new(sample_rate),
            racks: None,
            duck: Duck::default(),
            carried: Carried::default(),
            block_seconds: BLOCK as f32 / rate,
        }
    }

    /// Somebody holds a button of an effect, or lets go.
    pub fn hold(&mut self, rig: u8, throw: bool, freeze: bool) {
        if let Some(racks) = &mut self.racks {
            racks.hold(rig, Held { throw, freeze });
        }
    }

    /// Begins with a song at its levels, as if it had been there for a while. It has to be silent.
    pub fn begin(&mut self, asked: &Asked) {
        self.rack.begin(&asked.effects);
        self.own.rest();
        self.duck = Duck::default();
        self.carried = Carried::default();
        if let Some(racks) = &mut self.racks {
            racks.begin(&asked.rigged);
        }
    }

    /// Makes all of it as good as new. That clicks while it is heard. It takes no memory.
    pub fn clear(&mut self) {
        self.rack.clear();
        self.own.clear();
        self.duck = Duck::default();
        self.carried = Carried::default();
        if let Some(racks) = &mut self.racks {
            racks.clear();
        }
    }

    /// Whether anything is left in the effects made of boxes.
    pub fn has_sound_in_boxes(&self) -> bool {
        !self.racks.as_ref().is_none_or(|racks| racks.is_silent())
    }

    /// Lets the effects made of boxes begin as in a file. They have to be silent. What is held stays held.
    pub fn begin_boxes(&mut self, asked: &Asked) {
        if let Some(racks) = &mut self.racks {
            let held = racks.held();
            racks.begin(&asked.rigged);
            racks.take_held(held);
        }
    }

    /// What was held in another one is held in this one now.
    pub fn take_held_of(&mut self, other: &mut Self) {
        if let Some((own, other)) = self.racks.as_mut().zip(other.racks.as_mut()) {
            own.take_held(other.held());
            other.let_go();
        }
    }

    /// Lets go of every button of an effect, so that no loop goes round for ever.
    pub fn let_go(&mut self) {
        if let Some(racks) = &mut self.racks {
            racks.let_go();
        }
    }

    /// Goes on with the room that another one makes for a kick, so that what is heard in both stays as loud.
    pub fn make_room_as(&mut self, other: &Self) {
        self.duck = other.duck;
    }

    /// Gets this too, until it has faded.
    pub fn carry(&mut self, carried: Carried) {
        self.carried = carried;
    }

    /// Whether anything was heard of the effects in this moment.
    pub fn is_heard(&self, asked: &Asked) -> bool {
        !self.rack.rests(&asked.effects) && self.rack.is_heard()
            || !self.own.is_silent()
            || self.has_sound_in_boxes()
    }

    /// For how many frames the effects can be silent before they sound again.
    pub fn gap(&self, asked: &Asked) -> usize {
        self.rack.gap(&asked.effects)
    }

    /// Forgets all sound that is still in it. That clicks while it is heard.
    pub fn silence(&mut self) {
        self.rack.silence();
        self.own.silence();
        if let Some(racks) = &mut self.racks {
            racks.silence();
        }
        self.duck.now = 0.0;
    }

    /// Whether nothing more comes from it by itself.
    pub fn is_silent(&self, asked: &Asked) -> bool {
        self.rack.is_silent(&asked.effects) && self.own.is_silent() && !self.has_sound_in_boxes()
    }

    fn rests(&self, lanes: &Lanes) -> bool {
        !lanes.is_split() && self.own.is_silent() && self.duck.rests()
    }

    /// What the speakers get. `clicks` is the part of the sound that nothing is done to.
    pub fn next(&mut self, lanes: &Lanes, clicks: &[f32; BLOCK], asked: &Asked) -> [Frame; BLOCK] {
        let mut lanes = *lanes;
        let Some(mut racks) = self.racks.take() else {
            let apart = self.carried.add_to(&mut lanes, false);
            return self.mixed(&lanes.without_ways(), &apart, clicks, asked);
        };
        racks.keep_time(lanes.beat, &asked.rigged);
        racks.turn(&asked.rigged);
        let apart = self.carried.add_to(&mut lanes, racks.has_whole());
        racks.sounds(&mut lanes, &asked.rigged);
        let mut out = self.mixed(&lanes, &apart, clicks, asked);
        if racks.has_whole() {
            for (out, click) in out.iter_mut().zip(clicks) {
                *out = out.map(|x| x - click);
            }
            racks.whole(&mut out, &lanes, &asked.rigged);
            for (out, click) in out.iter_mut().zip(clicks) {
                *out = out.map(|x| x + click);
            }
        }
        racks.passed();
        self.racks = Some(racks);
        out
    }

    /// `apart` goes to the echo and the reverb over everything, and is not heard itself.
    fn mixed(
        &mut self,
        lanes: &Lanes,
        apart: &[Frame; BLOCK],
        clicks: &[f32; BLOCK],
        asked: &Asked,
    ) -> [Frame; BLOCK] {
        let mut out = lanes.main;
        if self.rests(lanes) && *apart == [SILENCE; BLOCK] {
            for (out, click) in out.iter_mut().zip(clicks) {
                *out = self.rack.after(*out, *click, &asked.effects);
            }
            return out;
        }
        self.come_together(&mut out, lanes, (apart, clicks), asked);
        for (out, click) in out.iter_mut().zip(clicks) {
            *out = out.map(|x| x + click);
        }
        out
    }

    /// All but the click, with every echo and reverb, and with room for the kick.
    fn come_together(
        &mut self,
        out: &mut [Frame; BLOCK],
        lanes: &Lanes,
        (apart, clicks): (&[Frame; BLOCK], &[f32; BLOCK]),
        asked: &Asked,
    ) {
        if lanes.has_own {
            self.own.wake(&asked.own);
        }
        let (before, after) = self.duck.next(lanes.hit, asked.room(), self.block_seconds);
        let sounds = lanes.kick.iter().zip(&lanes.echo).zip(&lanes.reverb);
        let played = out.iter_mut().zip(clicks).zip(glide(before, after));
        let sounds = sounds.zip(apart);
        for (((out, click), room), (((kick, echo), reverb), apart)) in played.zip(sounds) {
            let sound = out.map(|x| x - click);
            let rest = if self.rack.rests(&asked.effects) {
                sound
            } else {
                let added = self
                    .rack
                    .added(plus(plus(sound, *kick), *apart), &asked.effects);
                plus(sound, added)
            };
            let rest = plus(rest, self.own.next([*echo, *reverb], &asked.own));
            *out = plus(rest.map(|x| x * room), *kick);
        }
    }
}
