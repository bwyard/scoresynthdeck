//! One note of any instrument, from its first sample until it is over.

use crate::bottle::Bottle;
use crate::hands::{Hands, Note};
use crate::instruments::{Instrument, Make};
use crate::line::{Line, Lines};
use crate::mandolin::Mandolin;
use crate::parts::{follow, share, soft_limit};
use crate::saxophone::Saxophone;
use crate::shakers::Shaker;
use crate::sitar::Sitar;
use crate::whistle::Whistle;
use deck_sounds::Knobs;
use std::fmt::Debug;

/// The knobs are looked at once in this many samples. It counts from the start of the note, so the size of a
/// block makes no difference.
const LOOK_EVERY: u8 = 16;
/// How quickly a model follows a knob. A jump would click.
const KNOB_SECONDS: f32 = 0.02;
/// Only a rare hard hit is louder than this.
const KNEE: f32 = 0.7;
const SILENT: f32 = 1e-4;
/// How long it is quiet before it counts as over.
const QUIET_SECONDS: f32 = 0.05;

/// What a model gives for one sample.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Stepped<M> {
    pub model: M,
    pub sound: f32,
    /// What goes into its delay lines.
    pub into: [f32; 2],
}

/// How an instrument makes sound. Its state is a small value, and its delay lines are kept for it.
pub(crate) trait Model: Copy + Debug {
    /// What the knobs mean for this note, worked out ahead because it is slow.
    type Settings: Copy + Debug;

    fn settings(&self, note: &Note, knobs: Knobs) -> Self::Settings;

    fn step(self, lines: &Lines, now: &Self::Settings, held: bool) -> Stepped<Self>;

    /// Whether something still gives it energy, so that silence is only a pause.
    fn is_driven(&self) -> bool;
}

#[derive(Clone, Debug)]
pub(crate) struct Playing<M: Model> {
    model: M,
    lines: Lines,
    note: Note,
    knobs: Knobs,
    settings: M::Settings,
    until_look: u8,
    /// Seconds since it was last heard.
    quiet: f32,
}

impl<M: Model> Playing<M> {
    fn start(model: M, note: Note, knobs: Knobs, lines: Lines) -> Self {
        Self {
            model,
            lines: lines.map(Line::emptied),
            note,
            knobs,
            settings: model.settings(&note, knobs),
            until_look: LOOK_EVERY,
            quiet: 0.0,
        }
    }

    fn is_over(&self) -> bool {
        self.quiet > QUIET_SECONDS
    }

    /// Moves the knobs towards where they are wanted, when it is time to look at them.
    fn looking(self, wanted: Knobs) -> Self {
        if self.until_look > 1 {
            return Self {
                until_look: self.until_look - 1,
                ..self
            };
        }
        let share = share(KNOB_SECONDS, f32::from(LOOK_EVERY) * self.note.dt());
        let mut knobs = self.knobs;
        for (knob, wanted) in knobs.iter_mut().zip(wanted) {
            *knob = follow(*knob, wanted, share);
        }
        Self {
            knobs,
            settings: self.model.settings(&self.note, knobs),
            until_look: LOOK_EVERY,
            ..self
        }
    }

    fn step(self, hands: Hands) -> (Self, f32) {
        if self.is_over() {
            return (self, 0.0);
        }
        let hands = hands.safe(self.knobs);
        let now = self.looking(hands.knobs);
        let stepped = now.model.step(&now.lines, &now.settings, hands.held);
        let is_heard = stepped.sound.abs() > SILENT || stepped.model.is_driven();
        let [first, second] = now.lines;
        let [into_first, into_second] = stepped.into;
        let next = Self {
            model: stepped.model,
            lines: [first.push(into_first), second.push(into_second)],
            quiet: if is_heard {
                0.0
            } else {
                now.quiet + now.note.dt()
            },
            ..now
        };
        (next, soft_limit(stepped.sound, KNEE))
    }

    fn step_as(self, hands: Hands, wrap: fn(Self) -> Any) -> (Any, f32) {
        let (next, sound) = self.step(hands);
        (wrap(next), sound)
    }
}

#[derive(Clone, Debug)]
enum Any {
    Sitar(Playing<Sitar>),
    Mandolin(Playing<Mandolin>),
    Whistle(Playing<Whistle>),
    Bottle(Playing<Bottle>),
    Saxophone(Playing<Saxophone>),
    Shaker(Playing<Shaker>),
}

/// Does the same with whatever is playing.
macro_rules! whichever {
    ($any:expr, $playing:ident => $done:expr) => {
        match $any {
            Any::Sitar($playing) => $done,
            Any::Mandolin($playing) => $done,
            Any::Whistle($playing) => $done,
            Any::Bottle($playing) => $done,
            Any::Saxophone($playing) => $done,
            Any::Shaker($playing) => $done,
        }
    };
}

#[derive(Clone, Debug)]
pub struct Voice(Any);

impl Voice {
    /// The first sample comes with the first [`step`](Self::step). `lines` can come from
    /// [`lines`](crate::lines), or from a voice that is no longer needed. They must be for the same sample rate.
    pub fn start(instrument: &Instrument, note: Note, knobs: Knobs, lines: Lines) -> Self {
        let note = Note {
            hz: instrument.sounding(note.hz),
            ..note
        }
        .safe(instrument.range);
        let Hands { knobs, .. } = Hands { knobs, held: true }.safe(instrument.sound.knobs);
        Self(match instrument.make {
            Make::Sitar => Any::Sitar(Playing::start(Sitar::new(&note), note, knobs, lines)),
            Make::Mandolin => {
                Any::Mandolin(Playing::start(Mandolin::new(&note), note, knobs, lines))
            }
            Make::Whistle => Any::Whistle(Playing::start(Whistle::new(&note), note, knobs, lines)),
            Make::Bottle => Any::Bottle(Playing::start(Bottle::new(&note), note, knobs, lines)),
            Make::Saxophone => {
                Any::Saxophone(Playing::start(Saxophone::new(&note), note, knobs, lines))
            }
            Make::Shaker(kind) => {
                Any::Shaker(Playing::start(Shaker::new(kind, &note), note, knobs, lines))
            }
        })
    }

    /// The voice one sample later, and that sample.
    #[must_use]
    pub fn step(self, hands: Hands) -> (Self, f32) {
        let (next, sound) = match self.0 {
            Any::Sitar(playing) => playing.step_as(hands, Any::Sitar),
            Any::Mandolin(playing) => playing.step_as(hands, Any::Mandolin),
            Any::Whistle(playing) => playing.step_as(hands, Any::Whistle),
            Any::Bottle(playing) => playing.step_as(hands, Any::Bottle),
            Any::Saxophone(playing) => playing.step_as(hands, Any::Saxophone),
            Any::Shaker(playing) => playing.step_as(hands, Any::Shaker),
        };
        (Self(next), sound)
    }

    /// Whether it has gone silent and stays so.
    pub fn is_over(&self) -> bool {
        whichever!(&self.0, playing => playing.is_over())
    }

    /// Its memory, for the next note.
    pub fn into_lines(self) -> Lines {
        whichever!(self.0, playing => playing.lines)
    }
}
