//! Plays the effects of a song that are made of boxes.

use crate::mix::{Frame, SILENCE};
use crate::rig::{KICK, OWN, RIGS, part_number};
use crate::song::Song;
use crate::strip::Through;
use crate::synth::{BLOCK, PARTS};
use crate::table::{Lane, Lanes};
use score_cables::{Chain, Clock, End, Held, Hit, Host, Now, Patch, Shelf, Stock};

/// How long the effect for the whole song takes to come and to go.
const WHOLE_SECONDS: f32 = 0.02;
/// A beat that is further off than this says that the tempo changed, or that somebody went elsewhere in the song.
const SAME_BEAT: f64 = 1e-4;
/// Blocks between two looks at a chain that is silent.
const LOOKS: u64 = 32;

/// What a song asks of them.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Rigged {
    patches: [Patch; RIGS],
    /// The effect that the kick goes through, from 1, and the pad that it is.
    kick: u8,
    kick_part: Option<u8>,
    whole: Through,
    beats_per_second: f64,
}

/// Lets all of it through as it is.
fn plain() -> Patch {
    let patch = Patch::default();
    patch.join(End::In, End::Out, 1.0).unwrap_or(patch)
}

impl Rigged {
    pub fn of(song: &Song, kick: u8, tempo: f32) -> Self {
        let mut patches = [plain(); RIGS];
        for (patch, rig) in patches
            .iter_mut()
            .zip(&song.rigs)
            .filter(|(_, rig)| !rig.is_empty())
        {
            *patch = rig.patch(tempo);
        }
        Self {
            patches,
            kick,
            kick_part: song.mixer.kick,
            whole: song.mixer.through,
            beats_per_second: f64::from(tempo) / 60.0,
        }
    }
}

#[derive(Debug)]
pub(crate) struct Racks {
    shelf: Shelf,
    chains: [Chain; RIGS],
    held: [Held; RIGS],
    rate: f32,
    /// Samples since the song began, and the beats that go with them.
    sample: u64,
    clock: Clock,
    is_playing: bool,
    /// The effect for the whole song that is heard, and how much of it.
    whole: u8,
    open: f32,
}

impl Racks {
    /// Takes all of its memory here.
    pub fn new(sample_rate: f32) -> Self {
        Self {
            shelf: Shelf::new(Stock::default(), sample_rate),
            chains: std::array::from_fn(|_| Chain::new(sample_rate, Host::default())),
            held: [Held::default(); RIGS],
            rate: sample_rate,
            sample: 0,
            clock: Clock {
                beat: 0.0,
                at: 0,
                beats_per_second: 2.0,
            },
            is_playing: false,
            whole: 0,
            open: 0.0,
        }
    }

    pub fn hold(&mut self, rig: u8, held: Held) {
        if let Some(own) = self.held.get_mut(usize::from(rig)) {
            *own = held;
        }
    }

    pub fn let_go(&mut self) {
        self.held = [Held::default(); RIGS];
    }

    /// Begins with a song, as if its effects had been there for a while. They have to be silent.
    pub fn begin(&mut self, asked: &Rigged) {
        self.silence();
        self.is_playing = false;
        self.whole = asked.whole.rig;
        self.open = asked.whole.share;
    }

    pub fn silence(&mut self) {
        self.let_go();
        self.chains.iter_mut().for_each(Chain::silence);
    }

    pub fn is_silent(&self) -> bool {
        self.chains.iter().all(Chain::is_silent)
    }

    /// Keeps time with the song. It is looked at in every block, and says nothing new as long as the tempo stays.
    pub fn keep_time(&mut self, beat: Option<f64>, asked: &Rigged) {
        let begins = beat.is_some() && !self.is_playing;
        if begins {
            self.sample = 0;
        }
        self.is_playing = beat.is_some();
        let passed = self.sample as f64 - self.clock.at as f64;
        let own = self.clock.beat + passed / f64::from(self.rate) * self.clock.beats_per_second;
        let beat = beat.unwrap_or(own);
        if begins
            || (beat - own).abs() > SAME_BEAT
            || asked.beats_per_second.to_bits() != self.clock.beats_per_second.to_bits()
        {
            self.clock = Clock {
                beat,
                at: self.sample,
                beats_per_second: asked.beats_per_second,
            };
        }
    }

    /// What came to each effect goes through it, and on to the other sounds.
    pub fn sounds(&mut self, lanes: &mut Lanes, asked: &Rigged) {
        for at in 0..RIGS as u8 {
            let is_fed = lanes.fed >> at & 1 == 1;
            let own = *lanes.lane(Lane::Rig(at));
            if at + 1 == asked.whole.rig || at + 1 == self.whole {
                // Everything goes through that one at the end.
                if is_fed {
                    lanes.add_frames(&own, Lane::Main);
                }
                continue;
            }
            let Some(out) = self.through(at, &own, is_fed, lanes, asked) else {
                continue;
            };
            let to = if at + 1 == asked.kick && lanes.has_kick_apart {
                Lane::Kick
            } else {
                Lane::Main
            };
            lanes.add_frames(&out, to);
        }
    }

    /// Nothing when it sleeps and nothing came to it.
    fn through(
        &mut self,
        at: u8,
        sound: &[Frame; BLOCK],
        is_fed: bool,
        lanes: &Lanes,
        asked: &Rigged,
    ) -> Option<[Frame; BLOCK]> {
        let place = usize::from(at);
        let chain = self.chains.get_mut(place)?;
        let patch = asked.patches.get(place)?;
        // To look for changes takes longer than anything else here, so a silent one looks only now and then.
        let looks = (self.sample / BLOCK as u64 + u64::from(at)).is_multiple_of(LOOKS);
        if !is_fed && chain.is_silent() && (!looks || chain.is_wearing(patch)) {
            return None;
        }
        let held = self.held.get(place).copied().unwrap_or_default();
        let own = lanes.notes.get(place).copied().flatten();
        let kick = asked
            .kick_part
            .and_then(|kick| lanes.parts.get(usize::from(kick)));
        let numbered = [(OWN, own), (KICK, kick.copied().flatten())].into_iter();
        let parts = (0_u8..)
            .zip(lanes.parts)
            .map(|(part, hit)| (part_number(part), hit));
        let began = numbered
            .chain(parts)
            .filter_map(|(from, hard)| Some(Hit { from, hard: hard? }));
        let mut hits = [Hit {
            from: OWN,
            hard: 0.0,
        }; PARTS + 2];
        let count = hits
            .iter_mut()
            .zip(began)
            .map(|(place, hit)| *place = hit)
            .count();
        let hits = hits.get(..count).unwrap_or_default();
        let mut out = [SILENCE; BLOCK];
        for ((sample, out), x) in (self.sample..).zip(&mut out).zip(sound) {
            let now = Now {
                sample,
                clock: self.clock,
                hits: if sample == self.sample { hits } else { &[] },
                held,
            };
            *out = chain.step(*x, patch, &now, &mut self.shelf);
        }
        Some(out)
    }

    pub fn has_whole(&self, asked: &Rigged) -> bool {
        self.whole != 0 || asked.whole.rig != 0
    }

    /// The effect for all of it. Nothing changes while there is none.
    pub fn whole(&mut self, out: &mut [Frame; BLOCK], lanes: &Lanes, asked: &Rigged) {
        let Through { rig: wanted, share } = asked.whole;
        if self.whole == 0 {
            self.whole = wanted;
        }
        let Some(at) = self.whole.checked_sub(1) else {
            return;
        };
        let stays = self.whole == wanted;
        let step = 1.0 / (WHOLE_SECONDS * self.rate);
        let sound = *out;
        let through = self.through(at, &sound, true, lanes, asked);
        for (out, wet) in out.iter_mut().zip(through.unwrap_or(sound)) {
            let to = if stays { share } else { 0.0 };
            self.open += (to - self.open).clamp(-step, step);
            let open = self.open;
            *out = [0, 1].map(|side: usize| {
                let both = [*out, wet].map(|frame| frame.get(side).copied().unwrap_or(0.0));
                both[0] * (1.0 - open) + both[1] * open
            });
        }
        if !stays && self.open == 0.0 {
            self.whole = 0;
        }
    }

    /// After a block.
    pub fn passed(&mut self) {
        self.sample += BLOCK as u64;
    }
}
