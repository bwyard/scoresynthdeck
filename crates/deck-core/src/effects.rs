//! Echo and reverb over everything that is heard.

use crate::limiter::Limiter;
use crate::mix::{Frame, SILENCE, middle};
use score_effects::{Echo, EchoSettings, Reverb, ReverbSettings, beats};
use serde::{Deserialize, Serialize};

/// How far apart the echoes are, in beats. The screen has a name for each of them.
const ECHO_BEATS: [f32; 6] = [0.25, 1.0 / 3.0, 0.5, 0.75, 1.0, 2.0];
/// Two beats of the slowest song.
const LONGEST_ECHO: f32 = 3.0;
/// How loud every echo is next to the one before, with little echo and what much echo adds.
const REPEATS: (f32, f32) = (0.3, 0.35);
/// Seconds that the smallest room rings, and how many times longer the largest one does.
const RINGING: (f32, f32) = (0.8, 8.0);
/// Makes a full reverb about as present as a full echo.
const REVERB_LEVEL: f32 = 1.5;
/// How long a level takes from nothing to full.
const LEVEL_SECONDS: f32 = 0.03;
/// The tempo before there is a song.
const FIRST_TEMPO: f32 = 100.0;
/// About 70 dB down.
pub(crate) const SILENT: f32 = 3e-4;
/// The reverb can be silent for this long before it sounds again.
const REVERB_GAP: f32 = 0.3;
/// Where the echo of a single sound has its dial, which says how often it repeats.
const OWN_ECHO: f32 = 0.5;

/// What is done to the whole song. Every value goes from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(default, rename_all = "camelCase")]
pub struct Effects {
    pub echo: f32,
    /// Goes through six parts of a beat, so that the echoes stay in time with the song.
    pub echo_time: f32,
    pub reverb: f32,
    /// From a small room to a hall.
    pub room: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum EffectDial {
    Echo,
    EchoTime,
    Reverb,
    Room,
}

impl Default for Effects {
    /// Changes nothing.
    fn default() -> Self {
        Self {
            echo: 0.0,
            echo_time: 7.0 / 12.0,
            reverb: 0.0,
            room: 0.5,
        }
    }
}

impl Effects {
    pub fn of(self, dial: EffectDial) -> f32 {
        match dial {
            EffectDial::Echo => self.echo,
            EffectDial::EchoTime => self.echo_time,
            EffectDial::Reverb => self.reverb,
            EffectDial::Room => self.room,
        }
    }

    #[must_use]
    pub(crate) fn with(mut self, dial: EffectDial, value: f32) -> Self {
        if value.is_finite() {
            let place = match dial {
                EffectDial::Echo => &mut self.echo,
                EffectDial::EchoTime => &mut self.echo_time,
                EffectDial::Reverb => &mut self.reverb,
                EffectDial::Room => &mut self.room,
            };
            *place = value.clamp(0.0, 1.0);
        }
        self
    }

    pub(crate) fn is_sound(&self) -> bool {
        [self.echo, self.echo_time, self.reverb, self.room]
            .iter()
            .all(|x| (0.0..=1.0).contains(x))
    }

    pub(crate) fn is_on(self) -> bool {
        self.echo > 0.0 || self.reverb > 0.0
    }

    fn echo_seconds(self, tempo: f32) -> f32 {
        let last = ECHO_BEATS.len() - 1;
        let at = (self.echo_time * ECHO_BEATS.len() as f32) as usize;
        let count = ECHO_BEATS.get(at.min(last)).copied().unwrap_or(1.0);
        beats(count, tempo).min(LONGEST_ECHO)
    }
}

/// What the effects of a song come down to at its tempo.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Wanted {
    is_on: bool,
    echo: f32,
    reverb: f32,
    /// Both give only what they add. The sound itself goes around them.
    echoes: EchoSettings,
    room: ReverbSettings,
}

impl Wanted {
    pub fn of(effects: Effects, tempo: f32) -> Self {
        Self::when(effects.is_on(), effects, tempo)
    }

    /// For the sounds that have an echo or a reverb of their own. How much of it they get is said there, and
    /// how it sounds in the effects of the song.
    pub fn of_sounds(effects: Effects, tempo: f32) -> Self {
        let own = Effects {
            echo: OWN_ECHO,
            reverb: 1.0,
            ..effects
        };
        Self {
            echo: 1.0,
            ..Self::when(true, own, tempo)
        }
    }

    fn when(is_on: bool, effects: Effects, tempo: f32) -> Self {
        let (shortest, longer) = RINGING;
        let (few, more) = REPEATS;
        Self {
            is_on,
            echo: effects.echo,
            reverb: effects.reverb * REVERB_LEVEL,
            echoes: EchoSettings {
                amount: 1.0,
                time: effects.echo_seconds(tempo),
                repeats: if is_on {
                    few + more * effects.echo
                } else {
                    0.0
                },
            },
            room: ReverbSettings {
                amount: 1.0,
                // Switched off it has to be empty soon.
                length: if is_on {
                    shortest * longer.powf(effects.room)
                } else {
                    0.0
                },
                size: effects.room,
                ..ReverbSettings::default()
            },
        }
    }
}

/// The effects, and the sound that is still in them.
#[derive(Debug)]
pub(crate) struct Rack {
    sample_rate: f32,
    echo: Echo,
    reverb: Reverb,
    echo_level: f32,
    reverb_level: f32,
    /// How much of the sound goes in.
    open: f32,
    /// Keep what they add from piling up, one for each side.
    limiters: [Limiter; 2],
    /// Frames since anything was heard from the effects.
    quiet: usize,
    /// Frames until nothing old is left in them. Without any they rest.
    draining: usize,
}

/// One frame closer, in a straight line, so that it arrives.
pub(crate) fn toward(now: f32, wanted: f32, step: f32) -> f32 {
    now + (wanted - now).clamp(-step, step)
}

impl Rack {
    /// Takes all of its memory here, because the sound thread can't.
    pub fn new(sample_rate: u32) -> Self {
        let rate = sample_rate as f32;
        let off = Wanted::of(Effects::default(), FIRST_TEMPO);
        Self {
            sample_rate: rate,
            echo: Echo::new(off.echoes, LONGEST_ECHO, rate),
            reverb: Reverb::new(off.room, rate),
            echo_level: 0.0,
            reverb_level: 0.0,
            open: 0.0,
            limiters: [Limiter::new(rate), Limiter::new(rate)],
            quiet: 0,
            draining: 0,
        }
    }

    /// The sound with its effects. `click` is the part of it that gets none. An echo comes from the side of
    /// its sound, and the room from both.
    pub fn after(&mut self, sound: Frame, click: f32, wanted: &Wanted) -> Frame {
        if self.rests(wanted) {
            return sound;
        }
        let added = self.added(sound.map(|x| x - click), wanted);
        [sound[0] + added[0], sound[1] + added[1]]
    }

    pub fn rests(&self, wanted: &Wanted) -> bool {
        !wanted.is_on && self.draining == 0
    }

    /// Only what they add to a sound.
    pub fn added(&mut self, sound: Frame, wanted: &Wanted) -> Frame {
        self.follow(wanted);
        let entering = sound.map(|x| x * self.open);
        let echo = self.echo.step(entering, wanted.echoes);
        let echo = echo.map(|x| x * self.echo_level);
        let heard = [entering[0] + echo[0], entering[1] + echo[1]];
        let room = middle(self.reverb.step(heard, wanted.room)) * self.reverb_level;
        self.limited(echo, room)
    }

    fn limited(&mut self, echo: Frame, room: f32) -> Frame {
        let [left, right] = &mut self.limiters;
        let added = [left.next(echo[0] + room), right.next(echo[1] + room)];
        self.quiet = if added.iter().any(|x| x.abs() > SILENT) {
            0
        } else {
            self.quiet.saturating_add(1)
        };
        added
    }

    /// Begins with a song at its levels, as if it had been there for a while. Else a short hit on the first beat would
    /// have no echo. They have to be silent.
    pub fn begin(&mut self, wanted: &Wanted) {
        self.echo.jump_to(wanted.echoes);
        self.reverb.jump_to(wanted.room);
        self.open = f32::from(u8::from(wanted.is_on));
        self.echo_level = wanted.echo;
        self.reverb_level = wanted.reverb;
        self.quiet = 0;
        self.draining = 0;
    }

    /// Makes them as good as new. That clicks while they are heard.
    pub fn clear(&mut self) {
        self.silence();
        self.limiters.iter_mut().for_each(Limiter::clear);
        self.begin(&Wanted::of(Effects::default(), FIRST_TEMPO));
    }

    /// Whether anything was heard of them in this moment.
    pub fn is_heard(&self) -> bool {
        self.quiet == 0
    }

    /// For how many frames they can be silent before they sound again.
    pub fn gap(&self, wanted: &Wanted) -> usize {
        if wanted.is_on {
            ((wanted.echoes.time + REVERB_GAP) * self.sample_rate) as usize
        } else {
            0
        }
    }

    /// Forgets all sound that is still in them. That clicks while they are heard.
    pub fn silence(&mut self) {
        self.echo.silence();
        self.reverb.silence();
        self.limiters.iter_mut().for_each(Limiter::silence);
    }

    /// Whether they have nothing more to say.
    pub fn is_silent(&self, wanted: &Wanted) -> bool {
        let gap = wanted.echoes.time + REVERB_GAP;
        !wanted.is_on || self.quiet as f32 > gap * self.sample_rate
    }

    fn follow(&mut self, wanted: &Wanted) {
        self.draining = if wanted.is_on {
            // The memory of the echo is a power of two, and this is never less.
            (LONGEST_ECHO * self.sample_rate) as usize * 2 + 2
        } else {
            self.draining.saturating_sub(1)
        };
        let step = 1.0 / (LEVEL_SECONDS * self.sample_rate);
        self.open = toward(self.open, f32::from(u8::from(wanted.is_on)), step);
        self.echo_level = toward(self.echo_level, wanted.echo, step);
        self.reverb_level = toward(self.reverb_level, wanted.reverb, step);
    }
}

/// The echo and the reverb that single sounds have. They are there once for all of them, and rest while no
/// sound has any.
#[derive(Debug)]
pub(crate) struct Own {
    rack: Rack,
    is_awake: bool,
}

impl Own {
    pub fn new(sample_rate: u32) -> Self {
        let rack = Rack::new(sample_rate);
        Self {
            rack,
            is_awake: false,
        }
    }

    pub fn is_silent(&self) -> bool {
        !self.is_awake
    }

    /// Sleeps until a sound comes to it. It has to be silent.
    pub fn rest(&mut self) {
        self.is_awake = false;
    }

    pub fn silence(&mut self) {
        self.rack.silence();
    }

    /// Makes it as good as new. That clicks while it is heard.
    pub fn clear(&mut self) {
        self.rack.clear();
        self.is_awake = false;
    }

    pub fn wake(&mut self, wanted: &Wanted) {
        if !self.is_awake {
            self.is_awake = true;
            self.rack.quiet = 0;
            self.rack.echo_level = wanted.echo;
            self.rack.reverb_level = wanted.reverb;
            self.rack.echo.jump_to(wanted.echoes);
            self.rack.reverb.jump_to(wanted.room);
        }
    }

    /// What comes back. A sound with only an echo gets no reverb on it.
    pub fn next(&mut self, [to_echo, to_reverb]: [Frame; 2], wanted: &Wanted) -> Frame {
        if !self.is_awake {
            return SILENCE;
        }
        let rack = &mut self.rack;
        let echo = rack.echo.step(to_echo, wanted.echoes);
        let echo = echo.map(|x| x * rack.echo_level);
        let room = middle(rack.reverb.step(to_reverb, wanted.room)) * rack.reverb_level;
        let added = rack.limited(echo, room);
        self.is_awake = !rack.is_silent(wanted);
        added
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 48_000;
    const TEMPO: f32 = 120.0;

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn the_echo_dial_goes_through_six_parts_of_a_beat() {
        let times = [
            (0.0, 0.125),
            (0.16, 0.125),
            (0.18, 1.0 / 6.0),
            (0.4, 0.25),
            (0.6, 0.375),
            (0.7, 0.5),
            (0.9, 1.0),
            (1.0, 1.0),
        ];
        for (echo_time, wanted) in times {
            let effects = Effects {
                echo_time,
                ..Effects::default()
            };
            let seconds = effects.echo_seconds(TEMPO);
            assert!(near(seconds, wanted), "{echo_time} gives {seconds}");
            assert!(near(effects.echo_seconds(TEMPO / 2.0), wanted * 2.0));
        }
    }

    #[test]
    fn more_echo_repeats_longer_and_a_larger_room_rings_longer() {
        let wanted = [(0.0, 0.3, 0.8), (0.5, 0.475, 2.262_74), (1.0, 0.65, 6.4)];
        for (dial, repeats, length) in wanted {
            let effects = Effects {
                echo: dial,
                reverb: 0.5,
                room: dial,
                ..Effects::default()
            };
            let wanted = Wanted::of(effects, TEMPO);
            assert!(near(wanted.echo, dial) && near(wanted.reverb, 0.75));
            assert!(near(wanted.echoes.repeats, repeats), "{wanted:?}");
            assert!(near(wanted.room.length, length), "{wanted:?}");
            assert!(near(wanted.room.size, dial), "{wanted:?}");
        }
    }

    #[test]
    fn one_of_the_two_is_enough_to_switch_them_on() {
        let is_on = |echo, reverb| {
            let effects = Effects {
                echo,
                reverb,
                ..Effects::default()
            };
            let wanted = Wanted::of(effects, TEMPO);
            assert_eq!(wanted.is_on, effects.is_on());
            assert_eq!(wanted.echoes.repeats > 0.0, wanted.is_on);
            assert_eq!(wanted.room.length > 0.0, wanted.is_on);
            wanted.is_on
        };
        assert!(is_on(0.1, 0.0) && is_on(0.0, 0.1) && is_on(0.1, 0.1));
        assert!(!is_on(0.0, 0.0));
    }

    #[test]
    fn a_level_goes_in_a_straight_line_and_arrives() {
        let path = |from, to| {
            let steps = std::iter::successors(Some(from), |now| Some(toward(*now, to, 0.25)));
            steps.take(5).collect::<Vec<_>>()
        };
        assert_eq!(path(0.125, 0.75), [0.125, 0.375, 0.625, 0.75, 0.75]);
        assert_eq!(path(0.75, 0.125), [0.75, 0.5, 0.25, 0.125, 0.125]);
    }

    fn wanted(echo: f32, reverb: f32) -> Wanted {
        let effects = Effects {
            echo,
            reverb,
            ..Effects::default()
        };
        Wanted::of(effects, TEMPO)
    }

    /// What the effects add to a sound that gets no click.
    fn added(sound: &[f32], wanted: &Wanted) -> Vec<f32> {
        let mut rack = Rack::new(RATE);
        let after = sound.iter().map(|x| {
            let [left, right] = rack.after([*x; 2], 0.0, wanted);
            assert_eq!(left.to_bits(), right.to_bits());
            left - x
        });
        after.collect()
    }

    #[test]
    fn an_echo_comes_from_the_side_of_its_sound_and_the_room_from_both() {
        let loudest = |wanted: &Wanted| {
            let mut rack = Rack::new(RATE);
            (0..RATE).fold([0.0_f32; 2], |top, n| {
                let x = if n < 4_800 { 0.5 } else { 0.0 };
                let [left, right] = rack.after([x, 0.0], 0.0, wanted);
                [top[0].max((left - x).abs()), top[1].max(right.abs())]
            })
        };
        let [left, right] = loudest(&wanted(1.0, 0.0));
        assert!(left > 0.1 && right == 0.0, "{left} {right}");
        let [left, right] = loudest(&wanted(0.0, 1.0));
        assert!(left > 0.01 && (left - right).abs() < 1e-6, "{left} {right}");
    }

    #[test]
    fn the_room_hears_the_sound_and_its_echoes() {
        const WAIT: usize = 4_800;
        let burst = |n: usize| (n as f32 * 0.05).sin() * 0.1;
        let sound: Vec<f32> = (0..RATE as usize)
            .map(|n| match n {
                WAIT..9_600 => burst(n),
                _ => 0.0,
            })
            .collect();
        let echoes = added(&sound, &wanted(0.8, 0.0));
        // What is added comes out a little later than it was made.
        let Rack {
            limiters: [mut late, _],
            ..
        } = Rack::new(RATE);
        let delay = (0..1_000_u16)
            .position(|n| late.next(f32::from(u8::from(n == 0))) > 0.0)
            .unwrap_or_default();
        let entering: Vec<f32> = sound
            .iter()
            .zip(&echoes[delay..])
            .map(|(x, echo)| x + echo)
            .collect();
        let room = added(&entering, &wanted(0.0, 0.6));
        let both = added(&sound, &wanted(0.8, 0.6));
        let loudest = |sound: &[f32]| sound.iter().fold(0.0_f32, |top, x| top.max(x.abs()));
        assert!(loudest(&echoes) > 0.03 && loudest(&room) > 0.01);
        for ((both, echo), room) in both.iter().zip(&echoes).zip(&room) {
            assert!((both - echo - room).abs() < 1e-3, "{both} {echo} {room}");
        }
    }

    #[test]
    fn it_is_silent_once_an_echo_would_have_come() {
        let mut rack = Rack::new(1_000);
        let on = wanted(0.5, 0.0);
        // 0.375 seconds for the echo and 0.3 for the reverb.
        for (quiet, is_silent) in [(0, false), (665, false), (685, true)] {
            rack.quiet = quiet;
            assert_eq!(rack.is_silent(&on), is_silent, "{quiet}");
            assert!(rack.is_silent(&wanted(0.0, 0.0)));
        }
    }

    #[test]
    fn it_counts_how_long_nothing_was_heard() {
        let mut rack = Rack::new(RATE);
        let on = wanted(1.0, 0.0);
        for _ in 0..4_800 {
            rack.after(SILENCE, 0.0, &on);
        }
        assert_eq!(rack.quiet, 4_800);
        for _ in 0..RATE {
            rack.after([0.5; 2], 0.0, &on);
        }
        assert!(rack.quiet < 480, "{}", rack.quiet);
    }

    #[test]
    fn it_opens_and_closes_in_three_hundredths_of_a_second() {
        let mut rack = Rack::new(RATE);
        let on = wanted(1.0, 0.5);
        let levels = |rack: &Rack| [rack.open, rack.echo_level, rack.reverb_level];
        for _ in 0..720 {
            rack.after(SILENCE, 0.0, &on);
        }
        assert!(levels(&rack).iter().all(|x| (x - 0.5).abs() < 1e-3));
        for _ in 0..730 {
            rack.after(SILENCE, 0.0, &on);
        }
        assert_eq!(levels(&rack), [1.0, 1.0, 0.75]);
        for _ in 0..1_450 {
            rack.after(SILENCE, 0.0, &wanted(0.0, 0.0));
        }
        assert_eq!(levels(&rack), [0.0; 3]);
    }

    #[test]
    fn it_works_on_until_its_memory_is_empty_and_then_rests() {
        const FRAMES: usize = 6_002;
        let mut rack = Rack::new(1_000);
        rack.after(SILENCE, 0.0, &wanted(1.0, 1.0));
        assert_eq!(rack.draining, FRAMES);
        let off = wanted(0.0, 0.0);
        for left in (0..FRAMES).rev() {
            rack.after(SILENCE, 0.0, &off);
            assert_eq!(rack.draining, left);
        }
        let quiet = rack.quiet;
        assert_eq!(rack.after([0.5; 2], 0.0, &off), [0.5; 2]);
        assert_eq!(rack.quiet, quiet, "it still works");
    }
}
