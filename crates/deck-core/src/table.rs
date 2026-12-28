//! The last part of the way of every sound: all that sounds comes together here, and goes to the speakers.

use crate::effects::{Effects, Own, Rack, Wanted};
use crate::mix::{Frame, SILENCE, add};
use crate::mixer::Mixer;
use crate::ringing::fading;
use crate::shape::glide;
use crate::synth::BLOCK;
use prime_signal::low_pass;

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
        }
    }
}

/// What goes to the effects besides all that is heard, and is gone a moment later.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Carried {
    all: Frame,
    echo: Frame,
    reverb: Frame,
}

impl Carried {
    fn each(self, change: impl Fn(Frame) -> Frame) -> Self {
        Self {
            all: change(self.all),
            echo: change(self.echo),
            reverb: change(self.reverb),
        }
    }

    /// Takes away what this one adds.
    pub fn turned(self) -> Self {
        self.each(|frame| frame.map(|x| -x))
    }

    fn is_over(self) -> bool {
        self == Self::default()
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
    /// Both together: what the hands play and what the song plays.
    pub fn and(&self, other: &Self) -> Self {
        let main = all_plus(&self.main, &other.main);
        if !(self.is_split() || other.is_split()) {
            return Self {
                main,
                ..Self::default()
            };
        }
        Self {
            main,
            kick: all_plus(&self.kick, &other.kick),
            echo: all_plus(&self.echo, &other.echo),
            reverb: all_plus(&self.reverb, &other.reverb),
            has_kick: self.has_kick || other.has_kick,
            has_own: self.has_own || other.has_own,
            hit: self.hit.into_iter().chain(other.hit).reduce(f32::max),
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
        let main = match lane {
            Lane::Main => &mut self.main,
            Lane::Kick => {
                self.has_kick = true;
                &mut self.kick
            }
        };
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

    /// What of its last frame goes to the effects.
    pub fn last(&self) -> Carried {
        const LAST: usize = BLOCK - 1;
        Carried {
            all: plus(self.main[LAST], self.kick[LAST]),
            echo: self.echo[LAST],
            reverb: self.reverb[LAST],
        }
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
        if self.is_split() {
            [&mut self.kick, &mut self.echo, &mut self.reverb]
                .into_iter()
                .for_each(turn);
        }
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
}

impl Asked {
    pub fn of(effects: Effects, mixer: Mixer, tempo: f32) -> Self {
        Self {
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
            duck: Duck::default(),
            carried: Carried::default(),
            block_seconds: BLOCK as f32 / rate,
        }
    }

    /// Begins with a song at its levels, as if it had been there for a while. It has to be silent.
    pub fn begin(&mut self, asked: &Asked) {
        self.rack.begin(&asked.effects);
        self.own.rest();
        self.duck = Duck::default();
        self.carried = Carried::default();
    }

    /// Makes it as good as new. That clicks while it is heard.
    pub fn clear(&mut self) {
        self.rack.clear();
        self.own.clear();
        self.duck = Duck::default();
        self.carried = Carried::default();
    }

    /// Goes on with the room that another one makes for a kick, so that what is heard in both stays as loud.
    pub fn make_room_as(&mut self, other: &Self) {
        self.duck = other.duck;
    }

    /// Gives the effects this too, until it has faded.
    pub fn carry(&mut self, carried: Carried) {
        self.carried = carried;
    }

    /// Whether anything was heard of the effects in this moment.
    pub fn is_heard(&self, asked: &Asked) -> bool {
        !self.rack.rests(&asked.effects) && self.rack.is_heard() || !self.own.is_silent()
    }

    /// For how many frames the effects can be silent before they sound again.
    pub fn gap(&self, asked: &Asked) -> usize {
        self.rack.gap(&asked.effects)
    }

    /// Forgets all sound that is still in it. That clicks while it is heard.
    pub fn silence(&mut self) {
        self.rack.silence();
        self.own.silence();
        self.duck.now = 0.0;
    }

    /// Whether nothing more comes from it by itself.
    pub fn is_silent(&self, asked: &Asked) -> bool {
        self.rack.is_silent(&asked.effects) && self.own.is_silent()
    }

    fn rests(&self, lanes: &Lanes) -> bool {
        !lanes.is_split() && self.own.is_silent() && self.duck.rests() && self.carried.is_over()
    }

    /// What the speakers get. `clicks` is the part of the sound that nothing is done to.
    pub fn next(&mut self, lanes: &Lanes, clicks: &[f32; BLOCK], asked: &Asked) -> [Frame; BLOCK] {
        let mut out = lanes.main;
        if self.rests(lanes) {
            for (out, click) in out.iter_mut().zip(clicks) {
                *out = self.rack.after(*out, *click, &asked.effects);
            }
            return out;
        }
        self.come_together(&mut out, lanes, clicks, asked);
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
        clicks: &[f32; BLOCK],
        asked: &Asked,
    ) {
        if lanes.has_own {
            self.own.wake(&asked.own);
        }
        let (before, after) = self.duck.next(lanes.hit, asked.room(), self.block_seconds);
        let sounds = lanes.kick.iter().zip(&lanes.echo).zip(&lanes.reverb);
        let played = out.iter_mut().zip(clicks).zip(glide(before, after));
        for (((out, click), room), ((kick, echo), reverb)) in played.zip(sounds) {
            let sound = out.map(|x| x - click);
            let carried = self.carried;
            self.carried = carried.each(fading);
            let rest = if self.rack.rests(&asked.effects) {
                sound
            } else {
                let added = self
                    .rack
                    .added(plus(plus(sound, *kick), carried.all), &asked.effects);
                plus(sound, added)
            };
            let sent = [plus(*echo, carried.echo), plus(*reverb, carried.reverb)];
            let rest = plus(rest, self.own.next(sent, &asked.own));
            *out = plus(rest.map(|x| x * room), *kick);
        }
    }
}
