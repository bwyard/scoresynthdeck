use crate::BLOCK;
use crate::beepbox::{self, BeepBox, SETTINGS};
use crate::between::Between;
use crate::big::{self, Big};
use crate::comb::Comb;
use crate::little::{self, Little};
use crate::past::Past;
use crate::pocket::{self, Pocket};
use crate::ring::{self, Ring};
use crate::royal::{self, Royal};
use crate::slide::Slide;
use crate::sounds::{Kind, Touch};
use crate::source::{Moving, Place, Ramp, pairs, playable};
use crate::sync::Sync;
use crate::toy::Toy;
use crate::warm::{self, Warm};
use deck_dials::{Dial, KNOBS};
use prime_osc::{AdsrParams, AdsrStage, AdsrState, adsr_curve_step};
use prime_signal::low_pass;

/// Much shorter than these is a click.
const USUAL: Envelope = Envelope {
    times: AdsrParams {
        attack: 0.003,
        decay: 0.0,
        sustain: 1.0,
        release: 0.08,
    },
    bend: 4.0,
    fading: 0.0,
};
/// How quickly a knob is followed.
const KNOB_SECONDS: f32 = 0.01;
/// How quickly a voice that is taken over leaves its old sound.
const SEAM_SECONDS: f32 = 0.003;
const SILENT: f32 = 1e-4;
const USUAL_RATE: f32 = 48_000.0;
const LOWEST_RATE: f32 = 8_000.0;
const HIGHEST_RATE: f32 = 192_000.0;
const FIRST_HZ: f32 = 440.0;

/// How the loudness of a note goes.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Envelope {
    pub times: AdsrParams,
    /// How much sooner it falls at first than later.
    pub bend: f32,
    /// How fast it dies away by itself, this many times e in a second.
    pub fading: f32,
}

/// A note that begins.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Note {
    pub hz: f32,
    /// From 0 to 1.
    pub velocity: f32,
    /// Seconds it takes to get here from the note before. See [`glide_seconds`](crate::glide_seconds).
    pub glide: f32,
    /// Notes with the same seed have the same noise in them.
    pub seed: u32,
}

impl Note {
    /// In range, or nothing when a value is no number.
    fn checked(self, rate: f32) -> Option<Self> {
        let is_whole = self.hz.is_finite() && self.velocity.is_finite() && self.glide.is_finite();
        is_whole.then(|| Self {
            hz: playable(self.hz, rate),
            velocity: self.velocity.clamp(0.0, 1.0),
            glide: self.glide.max(0.0),
            ..self
        })
    }
}

#[derive(Clone, Copy, Debug)]
#[allow(
    clippy::large_enum_variant,
    reason = "a box would ask for memory in the middle of the sound"
)]
enum Maker {
    Ring(Moving<Ring, 4>),
    Comb(Moving<Comb, 6>),
    Big(Moving<Big, 11>),
    Sync(Moving<Sync, 3>),
    Toy(Moving<Toy, 17>),
    Warm(Moving<Warm, 14>),
    Pocket(Moving<Pocket, 8>),
    Little(Moving<Little, 11>),
    Royal(Moving<Royal, 13>),
    BeepBox(Moving<BeepBox, SETTINGS>),
}

/// The same for every kind of voice.
macro_rules! each {
    ($maker:expr, $moving:ident => $after:expr) => {
        match $maker {
            Maker::Ring($moving) => Maker::Ring($after),
            Maker::Comb($moving) => Maker::Comb($after),
            Maker::Big($moving) => Maker::Big($after),
            Maker::Sync($moving) => Maker::Sync($after),
            Maker::Toy($moving) => Maker::Toy($after),
            Maker::Warm($moving) => Maker::Warm($after),
            Maker::Pocket($moving) => Maker::Pocket($after),
            Maker::Little($moving) => Maker::Little($after),
            Maker::Royal($moving) => Maker::Royal($after),
            Maker::BeepBox($moving) => Maker::BeepBox($after),
        }
    };
}

impl Maker {
    fn new(kind: Kind, seed: u32) -> Self {
        match kind {
            Kind::Ring => Self::Ring(Moving::new(seed)),
            Kind::Comb => Self::Comb(Moving::new(seed)),
            Kind::BigMono => Self::Big(Moving::new(seed)),
            Kind::SyncLead => Self::Sync(Moving::new(seed)),
            Kind::Toy => Self::Toy(Moving::new(seed)),
            Kind::WarmPoly => Self::Warm(Moving::new(seed)),
            Kind::PocketChip => Self::Pocket(Moving::new(seed)),
            Kind::LittleMono => Self::Little(Moving::new(seed)),
            Kind::RoyalPoly => Self::Royal(Moving::new(seed)),
            Kind::BeepBoxFm => Self::BeepBox(Moving::new(seed)),
        }
    }

    fn toward(self, from: Place, to: Place, rate: f32) -> Self {
        each!(self, moving => moving.toward(from, to, rate))
    }

    fn play(self, first: usize, out: &mut [f32], past: &mut Past, rate: f32) -> Self {
        each!(self, moving => moving.play(first, out, past, rate))
    }
}

/// Plays one note at a time. Every step gives the voice as it is after it, and what it plays depends on
/// nothing else.
#[derive(Clone, Debug)]
pub struct Voice {
    rate: f32,
    kind: Kind,
    maker: Maker,
    past: Past,
    /// How far the pitch is moved, as a share, before and after the block.
    bend: [f32; 2],
    /// Nothing before the first note, which has nowhere to slide from.
    slide: Option<Slide>,
    velocity: f32,
    held: bool,
    envelope: AdsrState,
    /// What is left of a sound that dies away by itself.
    strength: f32,
    age: f32,
    /// They follow the real ones. A new note begins right at them.
    knobs: Option<[f32; KNOBS]>,
    between: Between,
    /// How loud the note is, and what is left of the sound that was here before.
    levels: Ramp<2>,
    /// The next sample of the block.
    at: usize,
    last: f32,
}

impl Voice {
    /// The only step that takes memory.
    pub fn new(rate: f32) -> Self {
        let rate = if rate.is_finite() { rate } else { USUAL_RATE };
        let rate = rate.clamp(LOWEST_RATE, HIGHEST_RATE);
        Self {
            rate,
            kind: Kind::Ring,
            maker: Maker::new(Kind::Ring, 0),
            past: Past::new(rate),
            bend: [1.0; 2],
            slide: None,
            velocity: 0.0,
            held: false,
            envelope: AdsrState::IDLE,
            strength: 0.0,
            age: 0.0,
            knobs: None,
            between: Between::OPEN,
            levels: starting(0.0),
            at: 0,
            last: 0.0,
        }
    }

    /// Plays the next note. A held sound with glide slides on. Everything else begins again, from the
    /// pitch it had when there is glide.
    #[must_use]
    pub fn play(self, kind: Kind, note: Note) -> Self {
        let is_held = self.held && self.kind == kind && kind.sound().touch == Touch::Held;
        if is_held && note.glide > 0.0 {
            self.slide_to(note)
        } else {
            self.start(kind, note)
        }
    }

    /// Begins a note, also when the voice still sounds.
    #[must_use]
    pub fn start(self, kind: Kind, note: Note) -> Self {
        let Some(note) = note.checked(self.rate) else {
            return self;
        };
        Self {
            kind,
            maker: Maker::new(kind, note.seed),
            past: self.past.forgotten(),
            slide: Some(toward(self.slide, note)),
            velocity: note.velocity,
            held: true,
            envelope: AdsrState::IDLE,
            strength: 1.0,
            age: 0.0,
            knobs: None,
            between: Between::OPEN,
            levels: starting(self.last),
            at: 0,
            bend: [self.bend[1]; 2],
            ..self
        }
    }

    /// Goes to another pitch without a new attack, and stays as loud as it is.
    #[must_use]
    pub fn slide_to(self, note: Note) -> Self {
        let slide = note
            .checked(self.rate)
            .map(|note| toward(self.slide, note))
            .or(self.slide);
        Self { slide, ..self }
    }

    /// Moves the pitch by this many notes, for a wobble. It gets there in the next [`BLOCK`].
    #[must_use]
    pub fn bent(self, notes: f32) -> Self {
        if !notes.is_finite() {
            return self;
        }
        let [_, before] = self.bend;
        let share = (notes / 12.0).exp2();
        let before = if self.knobs.is_none() { share } else { before };
        Self {
            bend: [before, share],
            ..self
        }
    }

    /// Ends at once, because something else goes on from here.
    #[must_use]
    pub fn cut(self) -> Self {
        Self {
            held: false,
            envelope: AdsrState::IDLE,
            strength: 0.0,
            levels: starting(0.0),
            at: 0,
            last: 0.0,
            ..self
        }
    }

    /// Lets go of the key.
    #[must_use]
    pub fn release(self) -> Self {
        Self {
            held: false,
            ..self
        }
    }

    pub fn is_over(&self) -> bool {
        let is_let_go = !self.held && self.envelope.stage == AdsrStage::Done;
        let [_, seam] = self.levels.to;
        self.at == 0 && (is_let_go || self.strength < SILENT) && seam.abs() < SILENT
    }

    /// Fills `out` with the next samples, as many as there are. The knobs go from 0 to 1. The voice looks at
    /// them, and at a release or a slide, once in every [`BLOCK`] samples.
    #[must_use]
    pub fn render(mut self, knobs: [f32; KNOBS], out: &mut [f32]) -> Self {
        let mut rest = out;
        while !rest.is_empty() {
            if self.is_over() {
                rest.fill(0.0);
                return Self { last: 0.0, ..self };
            }
            if self.at == 0 {
                self = self.toward_next_block(knobs);
            }
            let (now, later) = rest.split_at_mut((BLOCK - self.at).min(rest.len()));
            self = self.play_on(now);
            rest = later;
        }
        self
    }

    fn play_on(self, out: &mut [f32]) -> Self {
        let mut past = self.past;
        let maker = self.maker.play(self.at, out, &mut past, self.rate);
        let level = self.kind.sound().level;
        for (at, x) in (self.at..).zip(out.iter_mut()) {
            let [gain, seam] = self.levels.at(at);
            *x = *x * level * gain + seam;
        }
        Self {
            maker,
            past,
            at: (self.at + out.len()) % BLOCK,
            last: out.last().copied().unwrap_or(self.last),
            ..self
        }
    }

    fn toward_next_block(self, knobs: [f32; KNOBS]) -> Self {
        let seconds = BLOCK as f32 / self.rate;
        let slide = self.slide.unwrap_or(Slide::at(FIRST_HZ));
        let (before, knobs) = self.followed(knobs, seconds);
        let (between, knobs) = self.between.followed(self.kind, (before, knobs), seconds);
        let [bent_before, bent] = self.bend;
        let from = Place {
            hz: playable(slide.hz() * bent_before, self.rate),
            knobs: before,
            age: self.age,
        };
        let slide = slide.after(seconds);
        let to = Place {
            hz: playable(slide.hz() * bent, self.rate),
            knobs,
            age: self.age + seconds,
        };
        let Envelope {
            times,
            bend,
            fading,
        } = envelope(self.kind, to);
        let (loudness, envelope) = adsr_curve_step(self.envelope, &times, bend, self.held, seconds);
        let strength = self.strength * (-fading * seconds).exp();
        let [_, seam] = self.levels.to;
        Self {
            maker: self.maker.toward(from, to, self.rate),
            slide: Some(slide),
            envelope,
            strength,
            age: to.age,
            bend: [bent; 2],
            knobs: Some(knobs),
            between,
            levels: Ramp {
                from: self.levels.to,
                to: [
                    loudness * strength * self.velocity * between.gain(),
                    low_pass(seam, 0.0, SEAM_SECONDS, seconds),
                ],
            },
            ..self
        }
    }

    /// The knobs as the voice hears them, before and after the next block.
    fn followed(&self, wanted: [f32; KNOBS], seconds: f32) -> ([f32; KNOBS], [f32; KNOBS]) {
        let known = self.knobs.unwrap_or(self.kind.sound().knobs);
        let wanted = pairs(wanted, known, |wanted, known| {
            if wanted.is_finite() {
                wanted.clamp(0.0, 1.0)
            } else {
                known
            }
        });
        let before = self.knobs.unwrap_or(wanted);
        let mut dials = self.kind.sound().dials.iter();
        let after = pairs(before, wanted, |before, wanted| {
            // The way from one choice to another would lead through the others.
            if dials.next().is_some_and(Dial::is_list) {
                wanted
            } else {
                low_pass(before, wanted, KNOB_SECONDS, seconds)
            }
        });
        (before, after)
    }
}

fn starting(seam: f32) -> Ramp<2> {
    Ramp {
        from: [0.0, seam],
        to: [0.0, seam],
    }
}

fn toward(slide: Option<Slide>, note: Note) -> Slide {
    slide.map_or(Slide::at(note.hz), |slide| {
        slide.toward(note.hz, note.glide)
    })
}

pub(crate) fn fade_seconds(kind: Kind, knobs: [f32; KNOBS]) -> f32 {
    let place = Place {
        hz: FIRST_HZ,
        knobs,
        age: 0.0,
    };
    envelope(kind, place).times.release
}

fn envelope(kind: Kind, place: Place) -> Envelope {
    match kind {
        Kind::Ring => Envelope {
            fading: ring::fading(place),
            ..USUAL
        },
        Kind::BigMono => big::envelope(place),
        Kind::WarmPoly => warm::envelope(place),
        Kind::PocketChip => pocket::ENVELOPE,
        Kind::LittleMono => little::ENVELOPE,
        Kind::RoyalPoly => royal::envelope(place),
        Kind::BeepBoxFm => beepbox::envelope(place),
        Kind::Comb | Kind::SyncLead | Kind::Toy => USUAL,
    }
}
