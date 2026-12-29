//! What the mixer does to a recording, or to a line of the theremin, from one block to the next.

use crate::mix::{Frame, Gain, SILENCE};
use crate::rig::RIGS;
use crate::strip::{Strip, Through};
use crate::synth::BLOCK;
use crate::table::{Lane, Lanes};
use crate::way::Way;

/// Recordings after these, in the layers of one part, are heard without echo and reverb of their own.
pub(crate) const MOST_RECORDINGS: usize = 32;
/// How much of a jump is left after every sample. It is gone within about 15 ms.
const JUMP_LEFT: f32 = 0.99;
const NOTHING: f32 = 1e-6;

/// Lets a recording that is suddenly cut off, or begins, do so without a click.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Seam {
    last: Frame,
    jump: Frame,
    is_cut: bool,
}

impl Seam {
    pub fn cut(&mut self) {
        self.is_cut = true;
    }

    /// Begins from silence.
    pub fn forget(&mut self) {
        self.last = SILENCE;
    }

    fn is_open(&self) -> bool {
        self.jump != SILENCE || self.last != SILENCE
    }

    pub fn close(&mut self, takes: &mut [Frame; BLOCK]) {
        if self.is_cut {
            let [first, ..] = takes;
            self.jump = [self.last[0] - first[0], self.last[1] - first[1]];
            self.is_cut = false;
        }
        for frame in takes {
            *frame = [frame[0] + self.jump[0], frame[1] + self.jump[1]];
            self.last = *frame;
            let left = self.jump.map(|jump| jump * JUMP_LEFT);
            self.jump = left.map(|jump| if jump.abs() < NOTHING { 0.0 } else { jump });
        }
    }
}

/// One for every way that a recording goes.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Seams {
    main: Seam,
    echo: Seam,
    reverb: Seam,
    rigs: [Seam; RIGS],
}

impl Seams {
    fn each(&mut self, change: impl FnMut(&mut Seam)) {
        [&mut self.main, &mut self.echo, &mut self.reverb]
            .into_iter()
            .chain(&mut self.rigs)
            .for_each(change);
    }

    pub fn cut(&mut self) {
        self.each(Seam::cut);
    }

    pub fn forget(&mut self) {
        self.each(Seam::forget);
    }

    pub fn close(&mut self, takes: &mut Lanes) {
        self.main.close(&mut takes.main);
        takes.has_own |= self.echo.is_open() || self.reverb.is_open();
        self.echo.close(&mut takes.echo);
        self.reverb.close(&mut takes.reverb);
        for ((at, seam), sound) in (0_u8..).zip(&mut self.rigs).zip(&mut takes.rigs) {
            if seam.is_open() || takes.fed >> at & 1 == 1 {
                takes.fed |= 1 << at;
                seam.close(sound);
            } else {
                seam.is_cut = false;
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Strand {
    sends: Gain,
    way: Way,
}

impl Strand {
    /// The next sound begins right with its own.
    pub fn restart(&mut self) {
        self.way.restart();
        self.sends.restart();
    }

    pub fn add(
        &mut self,
        sound: [f32; BLOCK],
        gains: impl Iterator<Item = Frame>,
        (strip, through): (Strip, Through),
        block_seconds: f32,
        lanes: &mut Lanes,
    ) {
        let sends = self.sends.next_or_rest(strip.sends(), block_seconds);
        let way = (through, Lane::Main);
        self.way.add(sound, gains, sends, way, block_seconds, lanes);
    }
}

/// One for each layer with a recording, known by its place among them.
#[derive(Debug)]
pub(crate) struct Strands {
    each: Vec<(Strand, bool)>,
}

impl Strands {
    pub fn new() -> Self {
        Self {
            each: vec![(Strand::default(), false); MOST_RECORDINGS],
        }
    }

    pub fn add(
        &mut self,
        at: usize,
        sound: [f32; BLOCK],
        gains: impl Iterator<Item = Frame>,
        strip: (Strip, Through),
        block_seconds: f32,
        lanes: &mut Lanes,
    ) {
        match self.each.get_mut(at) {
            Some((strand, is_heard)) => {
                *is_heard = true;
                strand.add(sound, gains, strip, block_seconds, lanes);
            }
            None => lanes.add(sound, gains, None::<std::iter::Empty<Frame>>, Lane::Main),
        }
    }

    /// Makes them as good as new.
    pub fn clear(&mut self) {
        self.each.fill((Strand::default(), false));
    }

    /// After a block. What was not heard in it begins anew.
    pub fn end(&mut self) {
        for (strand, is_heard) in &mut self.each {
            if !std::mem::replace(is_heard, false) {
                strand.restart();
            }
        }
    }
}
