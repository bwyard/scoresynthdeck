//! Plays the effects of a song that are made of boxes.

use crate::mix::{Frame, Route, SILENCE};
use crate::rig::{KICK, OWN, RIGS, Rig, part_number};
use crate::song::Song;
use crate::strip::Through;
use crate::synth::{BLOCK, PARTS};
use crate::table::{Lane, Lanes};
use score_cables::{Chain, Clock, End, Held, Hit, Host, Now, Patch, Shelf, Stock, TICK};

/// How long the effect for the whole song takes to come and to go.
const WHOLE_SECONDS: f32 = 0.02;
/// A beat that is further off than this says that the tempo changed, or that somebody went elsewhere in the song.
const SAME_BEAT: f64 = 1e-4;
const FIRST_CLOCK: Clock = Clock {
    beat: 0.0,
    at: 0,
    beats_per_second: 2.0,
};
/// Blocks between two looks at the chains that are silent. A chain takes on a change only at a multiple of its tick, so
/// every block with a look has to begin at one.
const LOOKS: u64 = 32;
const _: () = assert!((LOOKS * BLOCK as u64).is_multiple_of(TICK));

/// What a song asks of them.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Rigged {
    patches: [Patch; RIGS],
    /// The effect that the kick goes through, from 1, and the pad that it is.
    kick: u8,
    kick_part: Option<u8>,
    whole: Through,
    beats_per_second: f64,
    /// Whether the song has no effects at all.
    is_plain: bool,
}

#[derive(Clone, Copy, Debug, Default)]
struct Turned {
    here: f32,
    open: f32,
}

/// Lets all of it through as it is.
fn plain() -> Patch {
    let patch = Patch::default();
    patch.join(End::In, End::Out, 1.0).unwrap_or(patch)
}

impl Rigged {
    pub fn of(song: &Song, tempo: f32) -> Self {
        let mixer = song.mixer;
        let kick = mixer
            .kick
            .and_then(|kick| song.parts.get(usize::from(kick)));
        let kick = kick.map_or(0, |kick| {
            let route = Route::from(song.mix.beat).of_sound(kick.strip);
            mixer.way_of(route).rig
        });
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
            is_plain: song.mixer.through.rig == 0 && song.rigs.iter().all(Rig::is_empty),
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
    /// The effect for the whole song.
    whole: u8,
    /// How far it has come there from being one like the others, and how much of everything goes through it.
    turned: Turned,
    turns: [Turned; BLOCK],
    /// What goes through it by itself while it is on its way there or back.
    apart: [Frame; BLOCK],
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
            clock: FIRST_CLOCK,
            is_playing: false,
            whole: 0,
            turned: Turned::default(),
            turns: [Turned::default(); BLOCK],
            apart: [SILENCE; BLOCK],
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

    pub fn held(&self) -> [Held; RIGS] {
        self.held
    }

    pub fn take_held(&mut self, held: [Held; RIGS]) {
        self.held = held;
    }

    /// Makes them as good as new, with all boxes on the shelf. That clicks while they are heard. It takes no memory.
    pub fn clear(&mut self) {
        self.let_go();
        for chain in &mut self.chains {
            chain.clear(&mut self.shelf);
        }
        self.sample = 0;
        self.clock = FIRST_CLOCK;
        self.is_playing = false;
        self.whole = 0;
        self.turned = Turned::default();
    }

    /// Begins with a song, as if its effects had been there for a while. They have to be silent.
    pub fn begin(&mut self, asked: &Rigged) {
        self.clear();
        let Through { rig, share } = asked.whole;
        if rig != 0 {
            self.whole = rig;
            self.turned = Turned {
                here: 1.0,
                open: share,
            };
        }
    }

    pub fn silence(&mut self) {
        self.let_go();
        self.chains.iter_mut().for_each(Chain::silence);
    }

    pub fn is_silent(&self) -> bool {
        self.chains.iter().all(Chain::is_silent)
    }

    /// Whether nothing of them is heard or asked for, so that a block can go by. From time to time none can, because the
    /// chains give their boxes back only when they are looked at.
    pub fn rests(&self, asked: &Rigged) -> bool {
        asked.is_plain && self.whole == 0 && !self.looks() && self.is_silent()
    }

    fn looks(&self) -> bool {
        self.sample.is_multiple_of(LOOKS * BLOCK as u64)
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

    /// How the effect for everything comes and goes in the next block.
    pub fn turn(&mut self, asked: &Rigged) {
        let Through { rig, share } = asked.whole;
        if self.whole == 0 {
            self.whole = rig;
        }
        let stays = self.whole != 0 && self.whole == rig;
        let to = if stays { [1.0, share] } else { [0.0; 2] };
        let step = 1.0 / (WHOLE_SECONDS * self.rate);
        for turn in &mut self.turns {
            let Turned { here, open } = &mut self.turned;
            *here += (to[0] - *here).clamp(-step, step);
            *open += (to[1] - *open).clamp(-step, step);
            *turn = self.turned;
        }
    }

    /// What came to each effect goes through it, and on to the other sounds.
    pub fn sounds(&mut self, lanes: &mut Lanes, asked: &Rigged) {
        for at in 0..RIGS as u8 {
            let is_fed = lanes.fed >> at & 1 == 1;
            let own = *lanes.lane(Lane::Rig(at));
            if at + 1 == self.whole {
                // Everything goes through that one at the end.
                let mut main = own;
                self.apart = own;
                let both = main.iter_mut().zip(&mut self.apart).zip(&self.turns);
                for ((main, apart), Turned { here, .. }) in both {
                    *main = main.map(|x| x * here);
                    *apart = apart.map(|x| x * (1.0 - here));
                }
                if is_fed {
                    lanes.add_frames(&main, Lane::Main);
                }
                continue;
            }
            let hit = lanes.notes.get(usize::from(at)).copied().flatten();
            let Some(out) = self.through(at, &own, is_fed, hit, lanes, asked) else {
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
        own: Option<f32>,
        lanes: &Lanes,
        asked: &Rigged,
    ) -> Option<[Frame; BLOCK]> {
        let place = usize::from(at);
        let looks = self.looks();
        let chain = self.chains.get_mut(place)?;
        let patch = asked.patches.get(place)?;
        // To look for changes takes longer than anything else here, so a silent one looks only now and then.
        if !is_fed && chain.is_silent() && (!looks || chain.is_wearing(patch)) {
            return None;
        }
        let held = self.held.get(place).copied().unwrap_or_default();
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

    pub fn has_whole(&self) -> bool {
        self.whole != 0
    }

    /// The effect for all of it. Nothing changes while there is none. What still rings in it when it leaves comes at full
    /// level, and goes on beside the others after that.
    pub fn whole(&mut self, out: &mut [Frame; BLOCK], lanes: &Lanes, asked: &Rigged) {
        let Some(at) = self.whole.checked_sub(1) else {
            return;
        };
        let mut entering = self.apart;
        for ((into, out), Turned { open, .. }) in
            entering.iter_mut().zip(&mut *out).zip(&self.turns)
        {
            for (into, out) in into.iter_mut().zip(out) {
                *into += *out * open;
                *out *= 1.0 - open;
            }
        }
        // Every note goes through it.
        let hit = lanes.parts.into_iter().flatten().reduce(f32::max);
        if let Some(wet) = self.through(at, &entering, true, hit, lanes, asked) {
            for (out, wet) in out.iter_mut().zip(wet) {
                *out = [out[0] + wet[0], out[1] + wet[1]];
            }
        }
        if self.whole != asked.whole.rig && self.turned.here == 0.0 && self.turned.open == 0.0 {
            self.whole = 0;
        }
    }

    /// After a block.
    pub fn passed(&mut self) {
        self.sample += BLOCK as u64;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rig::RigChange;
    use crate::song::Change;

    #[test]
    fn every_silent_effect_takes_on_a_change_and_gives_its_boxes_back() {
        const SMALL_ROOM: u8 = 5;
        let with = |song: Song, ready| {
            (0..RIGS as u8).fold(song, |song, rig| {
                let how = RigChange::Ready { ready };
                song.changed(Change::Rig { rig, how })
            })
        };
        let full = with(Song::default(), Some(SMALL_ROOM));
        assert_eq!(full.rigs.len(), RIGS);
        let plain = with(full.clone(), None);
        let mut racks = Racks::new(48_000.0);
        for song in [&full, &plain, &full] {
            let asked = Rigged::of(song, 120.0);
            for _ in 0..=LOOKS {
                if !racks.rests(&asked) {
                    racks.sounds(&mut Lanes::default(), &asked);
                }
                racks.passed();
            }
            let both = racks.chains.iter().zip(&asked.patches);
            let wearing: Vec<_> = both.map(|(chain, patch)| chain.is_wearing(patch)).collect();
            assert_eq!(wearing, [true; RIGS]);
        }
    }
}
