//! The effects of a song that are made of boxes: what is in them, what can be done with them, and what fits.

use crate::mix::{SoundGroup, is_first};
use crate::ready::{BEATS, READY};
use crate::row::follow;
use crate::song::{Change, Song};
use crate::strip::Through;
use score_cables::effects::{
    ChorusSettings, Curve, DistortionSettings, EchoSettings, FlangerSettings, GrainsSettings,
    PhaserSettings, ResonatorSettings, ReverbSettings, RotarySettings, beats,
};
use score_cables::{
    Cable, Cause, Dial, End, Every, Id, LevelSettings, Module, Mover, Patch, Shape, SvfKind,
    SvfSettings, Target,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Effects in a song.
pub const RIGS: usize = 8;
/// What all of them together may take. One is a thousandth of a core of a PC, as it was measured.
pub const MOST_POINTS: u16 = 100;
/// What an effect takes before there is a box in it.
const EMPTY_POINTS: u16 = 5;
const BOXES: usize = 12;
const MOST_SECONDS: f32 = 60.0;

/// Settings by their names, in the order in which the page shows them.
const DIALS: [(Dial, &str); 24] = [
    (Dial::Amount, "amount"),
    (Dial::Time, "time"),
    (Dial::Pitch, "pitch"),
    (Dial::Ring, "ring"),
    (Dial::Level, "level"),
    (Dial::Place, "place"),
    (Dial::Drive, "drive"),
    (Dial::Repeats, "repeats"),
    (Dial::Length, "length"),
    (Dial::Brightness, "brightness"),
    (Dial::Size, "size"),
    (Dial::Wait, "wait"),
    (Dial::Rate, "rate"),
    (Dial::Speed, "speed"),
    (Dial::Depth, "depth"),
    (Dial::Feedback, "feedback"),
    (Dial::Voices, "voices"),
    (Dial::Stages, "stages"),
    (Dial::Density, "density"),
    (Dial::Scatter, "scatter"),
    (Dial::Spread, "spread"),
    (Dial::Structure, "structure"),
    (Dial::Position, "position"),
    (Dial::Boost, "boost"),
];

fn dial(at: u8) -> Option<Dial> {
    DIALS.get(usize::from(at)).map(|(dial, _)| *dial)
}

fn named(name: &str) -> Option<Dial> {
    let found = DIALS.iter().find(|(_, own)| *own == name);
    found.map(|(dial, _)| *dial)
}

fn name_of(dial: Dial) -> &'static str {
    let found = DIALS.iter().find(|(own, _)| *own == dial);
    found.map_or("", |(_, name)| name)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum BoxKind {
    Echo,
    Reverb,
    /// A file names it after how it is made. One from another place would be another kind.
    #[serde(rename = "svf")]
    Filter,
    Distortion,
    Chorus,
    Flanger,
    Phaser,
    Rotary,
    Grains,
    Resonator,
    Level,
}

/// How far a setting of a box goes.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct BoxDial {
    /// Its number for a change.
    pub dial: u8,
    pub name: &'static str,
    pub least: f32,
    pub most: f32,
    pub is_in_octaves: bool,
}

/// What a kind of box has, for the page.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct BoxSpec {
    pub kind: BoxKind,
    pub points: u16,
    /// How many there can be in a song.
    pub most: u8,
    pub dials: Vec<BoxDial>,
    /// What can be chosen in it, such as the way a sound is bent. Empty when there is no such thing.
    pub choices: &'static [&'static str],
}

impl BoxKind {
    pub const ALL: [Self; 11] = [
        Self::Echo,
        Self::Reverb,
        Self::Filter,
        Self::Distortion,
        Self::Chorus,
        Self::Flanger,
        Self::Phaser,
        Self::Rotary,
        Self::Grains,
        Self::Resonator,
        Self::Level,
    ];

    fn of(module: &Module) -> Self {
        match module {
            Module::Echo(_) => Self::Echo,
            Module::Reverb(_) => Self::Reverb,
            Module::Grains(_) => Self::Grains,
            Module::Resonator(_) => Self::Resonator,
            Module::Rotary(_) => Self::Rotary,
            Module::Chorus(_) => Self::Chorus,
            Module::Flanger(_) => Self::Flanger,
            Module::Phaser(_) => Self::Phaser,
            Module::Distortion(_) => Self::Distortion,
            Module::Svf(_) => Self::Filter,
            Module::Level(_) => Self::Level,
        }
    }

    /// A new one, as it comes from the list. All that has an amount is heard fully, because the cable beside it carries
    /// the sound itself.
    fn fresh(self) -> Module {
        match self {
            Self::Echo => Module::Echo(EchoSettings {
                amount: 0.4,
                ..EchoSettings::default()
            }),
            Self::Reverb => Module::Reverb(ReverbSettings::default()),
            Self::Grains => Module::Grains(GrainsSettings::default()),
            Self::Resonator => Module::Resonator(ResonatorSettings {
                boost: 12.0,
                ..ResonatorSettings::default()
            }),
            Self::Rotary => Module::Rotary(RotarySettings {
                amount: 1.0,
                ..RotarySettings::default()
            }),
            Self::Chorus => Module::Chorus(ChorusSettings::default()),
            Self::Flanger => Module::Flanger(FlangerSettings::default()),
            Self::Phaser => Module::Phaser(PhaserSettings::default()),
            Self::Distortion => Module::Distortion(DistortionSettings::default()),
            Self::Filter => Module::Svf(SvfSettings::default()),
            Self::Level => Module::Level(LevelSettings::default()),
        }
    }

    /// Rounded up from `cargo run --release -p score-cables --example cost`.
    fn points(self) -> u16 {
        match self {
            Self::Filter | Self::Level => 1,
            Self::Echo => 2,
            Self::Flanger => 3,
            Self::Reverb => 4,
            Self::Distortion | Self::Phaser => 5,
            Self::Grains | Self::Resonator => 6,
            Self::Rotary => 7,
            Self::Chorus => 9,
        }
    }

    /// As many as the shelf has.
    fn most(self) -> u8 {
        match self {
            Self::Echo | Self::Chorus => 12,
            Self::Grains | Self::Resonator => 4,
            Self::Reverb | Self::Rotary | Self::Flanger | Self::Phaser => 8,
            Self::Distortion => 16,
            Self::Filter | Self::Level => u8::MAX,
        }
    }

    fn choices(self) -> &'static [&'static str] {
        match self {
            Self::Filter => &["Low", "Middle", "High"],
            Self::Distortion => &["Warm", "Soft", "Hard", "Fold"],
            Self::Grains => &["Playing", "Frozen"],
            _ => &[],
        }
    }

    fn spec(self) -> BoxSpec {
        let module = self.fresh();
        let dials = (0_u8..).zip(DIALS).filter_map(|(at, (dial, name))| {
            let range = module.range(dial)?;
            Some(BoxDial {
                dial: at,
                name,
                least: range.least,
                most: range.most,
                is_in_octaves: range.is_in_octaves,
            })
        });
        BoxSpec {
            kind: self,
            points: self.points(),
            most: self.most(),
            dials: dials.collect(),
            choices: self.choices(),
        }
    }
}

/// Every kind of box there is.
#[must_use]
pub fn box_specs() -> Vec<BoxSpec> {
    BoxKind::ALL.map(BoxKind::spec).into()
}

const CURVES: [Curve; 4] = [Curve::Warm, Curve::Soft, Curve::Hard, Curve::Fold];
const FILTERS: [SvfKind; 3] = [SvfKind::Low, SvfKind::Band, SvfKind::High];

fn choice_of(module: &Module) -> u8 {
    let at = match module {
        Module::Svf(settings) => FILTERS.iter().position(|own| *own == settings.kind),
        Module::Distortion(settings) => CURVES.iter().position(|own| *own == settings.curve),
        Module::Grains(settings) => Some(settings.freeze.into()),
        _ => None,
    };
    at.unwrap_or(0) as u8
}

fn chosen(module: Module, choice: u8) -> Module {
    let at = usize::from(choice);
    match module {
        Module::Svf(own) => Module::Svf(SvfSettings {
            kind: FILTERS.get(at).copied().unwrap_or(own.kind),
            ..own
        }),
        Module::Distortion(own) => Module::Distortion(DistortionSettings {
            curve: CURVES.get(at).copied().unwrap_or(own.curve),
            ..own
        }),
        Module::Grains(own) => Module::Grains(GrainsSettings {
            freeze: choice == 1,
            ..own
        }),
        other => other,
    }
}

/// What lets a setting move.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum RigCause {
    /// Up and down, smooth, in a zigzag or in jumps.
    Wave {
        shape: RigShape,
        #[serde(flatten)]
        every: RigEvery,
    },
    /// By chance, in jumps or not.
    Chance {
        jumps: bool,
        seed: u32,
        #[serde(flatten)]
        every: RigEvery,
    },
    /// Up, stays and down again after every hit, in seconds.
    Hit {
        from: RigFrom,
        up: f32,
        stay: f32,
        down: f32,
    },
    /// As loud as the sound that comes in.
    Loudness { up: f32, down: f32 },
}

/// Whose hits a setting follows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum RigFrom {
    /// Whatever goes through this effect.
    Own,
    /// The pad that is the kick, whichever it is.
    Kick,
    /// The keys or a pad, by hand and in the song.
    Part { part: u8 },
}

/// The numbers that they have for the boxes.
pub(crate) const OWN: u16 = 0;
pub(crate) const KICK: u16 = 1;

pub(crate) fn part_number(part: u8) -> u16 {
    KICK + 1 + u16::from(part)
}

impl RigFrom {
    fn number(self) -> u16 {
        match self {
            Self::Own => OWN,
            Self::Kick => KICK,
            Self::Part { part } => part_number(part),
        }
    }

    fn of(number: u16) -> Self {
        match number {
            OWN => Self::Own,
            KICK => Self::Kick,
            _ => Self::Part {
                part: u8::try_from(number - KICK - 1).unwrap_or(u8::MAX),
            },
        }
    }
}

/// What can move: a setting of a box, or how much goes through a cable.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum RigTarget {
    /// By its number in the list of what a box has.
    Dial {
        id: u8,
        dial: u8,
    },
    Cable {
        from: Option<u8>,
        to: Option<u8>,
    },
}

impl RigTarget {
    fn target(self) -> Option<Target> {
        Some(match self {
            Self::Dial { id, dial: at } => Target::Dial(Id(id), dial(at)?),
            Self::Cable { from, to } => Target::Cable(start(from), end(to)),
        })
    }
}

/// What can go through an effect of the song.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Sent {
    /// The keys or a pad.
    Part { part: u8 },
    /// A layer of the open part, whatever is in it.
    Layer { layer: usize },
    /// Every sound of a group that has no effect of its own.
    Group { group: SoundGroup },
    /// Everything that is heard.
    Song,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum RigShape {
    Smooth,
    Zigzag,
    Jump,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
pub struct RigEvery {
    /// How long one round takes.
    pub every: f32,
    /// Whether that is in beats and not in seconds.
    #[serde(rename = "inBeats")]
    pub in_beats: bool,
}

impl From<Every> for RigEvery {
    fn from(every: Every) -> Self {
        let (every, in_beats) = match every {
            Every::Seconds(seconds) => (seconds, false),
            Every::Beats(beats) => (beats, true),
        };
        Self {
            every: every as f32,
            in_beats,
        }
    }
}

impl From<RigEvery> for Every {
    fn from(RigEvery { every, in_beats }: RigEvery) -> Self {
        if in_beats {
            Self::Beats(every.into())
        } else {
            Self::Seconds(every.into())
        }
    }
}

impl From<Cause> for RigCause {
    fn from(cause: Cause) -> Self {
        match cause {
            Cause::Wave { shape, every } => Self::Wave {
                shape: match shape {
                    Shape::Smooth => RigShape::Smooth,
                    Shape::Zigzag => RigShape::Zigzag,
                    Shape::Jump => RigShape::Jump,
                },
                every: every.into(),
            },
            Cause::Chance {
                every,
                seed,
                is_jumping,
            } => Self::Chance {
                jumps: is_jumping,
                seed,
                every: every.into(),
            },
            Cause::Hit {
                from,
                up,
                stay,
                down,
            } => Self::Hit {
                from: RigFrom::of(from),
                up,
                stay,
                down,
            },
            Cause::Loudness { up, down } => Self::Loudness { up, down },
        }
    }
}

impl RigCause {
    /// Nothing when a number in it is none, or not one that a player could mean.
    fn cause(self) -> Option<Cause> {
        let are_fine = |all: &[f32]| all.iter().all(|x| (0.0..=MOST_SECONDS).contains(x));
        let is_round = |every: RigEvery| (0.01..=MOST_SECONDS).contains(&every.every);
        Some(match self {
            Self::Wave { shape, every } if is_round(every) => Cause::Wave {
                shape: match shape {
                    RigShape::Smooth => Shape::Smooth,
                    RigShape::Zigzag => Shape::Zigzag,
                    RigShape::Jump => Shape::Jump,
                },
                every: every.into(),
            },
            Self::Chance { jumps, seed, every } if is_round(every) => Cause::Chance {
                every: every.into(),
                seed,
                is_jumping: jumps,
            },
            Self::Hit {
                from,
                up,
                stay,
                down,
            } if are_fine(&[up, stay, down]) => Cause::Hit {
                from: from.number(),
                up,
                stay,
                down,
            },
            Self::Loudness { up, down } if are_fine(&[up, down]) => Cause::Loudness { up, down },
            _ => return None,
        })
    }
}

/// Something to do with an effect of the song.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum RigChange {
    /// One of the ready ones, by its place in the list, or none.
    Ready {
        ready: Option<u8>,
    },
    /// One of its four main sliders, from 0 to 1.
    Slider {
        slider: u8,
        value: f32,
    },
    /// A new box behind another one, or first of all. What went from there to others goes through it now.
    Add {
        kind_of_box: BoxKind,
        after: Option<u8>,
    },
    /// What came to it goes on to where it went.
    Remove {
        id: u8,
    },
    Dial {
        id: u8,
        dial: u8,
        value: f32,
    },
    Choice {
        id: u8,
        choice: u8,
    },
    /// Lets an echo keep time with the song, by its place in the list of beats, or not.
    Beats {
        id: u8,
        beats: Option<u8>,
    },
    /// Without a box at its start it brings what comes in, and without one at its end it leads out.
    Cable {
        from: Option<u8>,
        to: Option<u8>,
        level: f32,
    },
    Cut {
        from: Option<u8>,
        to: Option<u8>,
    },
    /// Lets something move. It has one movement at most here.
    Move {
        what: RigTarget,
        toward: f32,
        cause: RigCause,
    },
    Still {
        what: RigTarget,
    },
    /// What comes out of it goes on into another effect. That can't be a circle.
    GoOn {
        to: Through,
    },
}

impl RigChange {
    /// Whether it is one moment of a turn.
    pub(crate) fn is_turn(self) -> bool {
        matches!(
            self,
            Self::Slider { .. }
                | Self::Dial { .. }
                | Self::Cable { .. }
                | Self::Move { .. }
                | Self::GoOn { .. }
        )
    }

    pub(crate) fn goes_on_from(self, last: Self) -> bool {
        match (self, last) {
            (Self::Slider { slider, .. }, Self::Slider { slider: before, .. }) => slider == before,
            (
                Self::Cable { from, to, .. },
                Self::Cable {
                    from: start,
                    to: end,
                    ..
                },
            ) => (from, to) == (start, end),
            (
                Self::Dial { id, dial, .. },
                Self::Dial {
                    id: other,
                    dial: before,
                    ..
                },
            ) => (id, dial) == (other, before),
            (Self::Move { what, .. }, Self::Move { what: before, .. }) => what == before,
            (Self::GoOn { to }, Self::GoOn { to: before }) => to.rig == before.rig,
            _ => false,
        }
    }
}

/// An effect of a song.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(from = "SavedRig", into = "SavedRig")]
pub struct Rig {
    /// The ready one that it was, and where its sliders are.
    ready: Option<u8>,
    sliders: [f32; 4],
    beats: [Option<u8>; BOXES],
    patch: Patch,
    /// The effect that its sound goes on into.
    next: Through,
}

fn start(id: Option<u8>) -> End {
    id.map_or(End::In, |id| End::Box(Id(id)))
}

fn end(id: Option<u8>) -> End {
    id.map_or(End::Out, |id| End::Box(Id(id)))
}

fn number(end: End) -> Option<u8> {
    match end {
        End::Box(Id(id)) => Some(id),
        End::In | End::Out => None,
    }
}

impl Rig {
    /// A ready one, by its place in the list.
    #[must_use]
    pub fn ready(at: u8) -> Option<Self> {
        let ready = READY.get(usize::from(at))?;
        let mut rig = Self {
            ready: Some(at),
            sliders: ready.sliders.map(|slider| slider.first),
            ..Self::default()
        };
        rig.patch = ready.patch();
        for (slider, value) in ready.sliders.iter().zip(rig.sliders) {
            rig = rig.slid(slider, value);
        }
        Some(rig)
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.patch == Patch::default()
    }

    #[must_use]
    pub fn next(&self) -> Through {
        self.next
    }

    fn follows_the_kick(&self) -> bool {
        let is_kick = |mover: Mover| matches!(mover.cause, Cause::Hit { from: KICK, .. });
        self.patch.movers().any(is_kick)
    }

    /// The boxes for a song with this tempo.
    pub(crate) fn patch(&self, tempo: f32) -> Patch {
        let timed = (0_u8..).zip(self.beats);
        timed.fold(self.patch, |patch, (id, at)| {
            let count = at.and_then(|at| BEATS.get(usize::from(at)));
            let own = patch.boxes().find(|(own, _)| own.0 == id);
            match (count, own) {
                (Some(count), Some((id, module))) => {
                    patch.set(id, module.with(Dial::Time, beats(*count, tempo)))
                }
                _ => patch,
            }
        })
    }

    fn slid(mut self, slider: &crate::ready::Slider, value: f32) -> Self {
        for (id, at) in slider.beats(value) {
            if let Some(own) = self.beats.get_mut(usize::from(id)) {
                *own = Some(at);
            }
        }
        self.patch = slider.turned(self.patch, value);
        self
    }

    fn module(&self, id: u8) -> Option<Module> {
        let found = self.patch.boxes().find(|(own, _)| own.0 == id);
        found.map(|(_, module)| module)
    }

    fn with_module(mut self, id: u8, change: impl FnOnce(Module) -> Module) -> Self {
        if let Some(module) = self.module(id) {
            self.patch = self.patch.set(Id(id), change(module));
        }
        self
    }

    /// The same when it can't be done.
    #[must_use]
    pub fn changed(mut self, change: RigChange) -> Self {
        match change {
            RigChange::Ready { ready } => {
                let Some(ready) = ready else {
                    return Self::default();
                };
                // Another effect in its place stays in the row.
                let next = self.next;
                return Self::ready(ready).map_or(self, |rig| Self { next, ..rig });
            }
            RigChange::Slider { slider, value } if value.is_finite() => {
                let at = usize::from(slider);
                let ready = self.ready.and_then(|at| READY.get(usize::from(at)));
                let slider = ready.and_then(|ready| ready.sliders.get(at));
                if let (Some(slider), Some(own)) = (slider, self.sliders.get_mut(at)) {
                    *own = value.clamp(0.0, 1.0);
                    let value = *own;
                    return self.slid(slider, value);
                }
            }
            RigChange::Add { kind_of_box, after } => {
                self.patch = self.with_box(kind_of_box, after).unwrap_or(self.patch);
            }
            RigChange::Remove { id } => return self.without(id),
            RigChange::Dial {
                id,
                dial: at,
                value,
            } if value.is_finite() => {
                if let Some(dial) = dial(at) {
                    if dial == Dial::Time
                        && let Some(own) = self.beats.get_mut(usize::from(id))
                    {
                        *own = None;
                    }
                    return self.with_module(id, |module| module.with(dial, value));
                }
            }
            RigChange::Choice { id, choice } => {
                return self.with_module(id, |module| chosen(module, choice));
            }
            RigChange::Beats { id, beats } => {
                let is_echo = matches!(self.module(id), Some(Module::Echo(_)));
                let is_there = beats.is_none_or(|at| usize::from(at) < BEATS.len());
                if let Some(own) = self.beats.get_mut(usize::from(id))
                    && is_echo
                    && is_there
                {
                    *own = beats;
                }
            }
            RigChange::Cable { from, to, level } if level.is_finite() => {
                let joined = self.patch.join(start(from), end(to), level);
                self.patch = joined.unwrap_or(self.patch);
            }
            RigChange::Cut { from, to } => self.patch = self.patch.cut(start(from), end(to)),
            RigChange::Move {
                what,
                toward,
                cause,
            } => {
                if let (Some(to), Some(cause)) = (what.target(), cause.cause())
                    && toward.is_finite()
                {
                    let mover = Mover { cause, to, toward };
                    self.patch = self.patch.still(to).moving(mover).unwrap_or(self.patch);
                }
            }
            RigChange::Still { what } => {
                if let Some(target) = what.target() {
                    self.patch = self.patch.still(target);
                }
            }
            RigChange::GoOn { to } if to.is_sound() && !self.is_empty() => self.next = to,
            _ => {}
        }
        self
    }

    /// With a new box in the cables that leave this place. The sound itself beside everything stays as it is.
    fn with_box(&self, kind: BoxKind, after: Option<u8>) -> Option<Patch> {
        let (patch, id) = self.patch.put(kind.fresh()).ok()?;
        let from = start(after);
        let leaving = |cable: &Cable| cable.from == from && !patch.is_loop(*cable);
        let has_others = patch
            .cables()
            .any(|own| leaving(&own) && own.to != End::Out);
        let taken = |cable: &Cable| {
            leaving(cable) && !(after.is_none() && has_others && cable.to == End::Out)
        };
        let mut next = patch;
        let mut goes_on = false;
        for cable in patch.cables().filter(taken) {
            next = next
                .cut(cable.from, cable.to)
                .join(End::Box(id), cable.to, cable.level)
                .ok()?;
            goes_on = true;
        }
        if !goes_on {
            next = next.join(End::Box(id), End::Out, 1.0).ok()?;
        }
        next.join(from, End::Box(id), 1.0).ok()
    }

    fn without(mut self, id: u8) -> Self {
        let own = End::Box(Id(id));
        let patch = self.patch;
        let mut next = patch.remove(Id(id));
        let is_early = |cable: &Cable| !patch.is_loop(*cable);
        for before in patch
            .cables()
            .filter(|cable| cable.to == own && is_early(cable))
        {
            for after in patch
                .cables()
                .filter(|cable| cable.from == own && cable.to != own)
            {
                let has = next
                    .cables()
                    .any(|cable| cable.from == before.from && cable.to == after.to);
                if !has {
                    let level = before.level * after.level;
                    next = next.join(before.from, after.to, level).unwrap_or(next);
                }
            }
        }
        self.patch = next;
        if let Some(beats) = self.beats.get_mut(usize::from(id)) {
            *beats = None;
        }
        self
    }
}

/// How an effect is written down.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export, rename = "Rig"))]
#[serde(rename_all = "camelCase")]
pub struct SavedRig {
    /// The name of the ready one that it was.
    #[serde(default)]
    ready: Option<String>,
    #[serde(default)]
    sliders: [f32; 4],
    /// In the order of the sound.
    boxes: Vec<SavedBox>,
    cables: Vec<SavedCable>,
    #[serde(default)]
    movers: Vec<SavedMover>,
    /// The effect that its sound goes on into.
    #[serde(default, skip_serializing_if = "is_first")]
    next: Through,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export, rename = "RigBox"))]
#[serde(rename_all = "camelCase")]
pub struct SavedBox {
    id: u8,
    kind: BoxKind,
    dials: BTreeMap<String, f32>,
    #[serde(default)]
    choice: u8,
    #[serde(default)]
    beats: Option<u8>,
}

/// Without a start it brings what comes in. Without an end it leads out.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export, rename = "RigCable"))]
#[serde(rename_all = "camelCase")]
pub struct SavedCable {
    from: Option<u8>,
    to: Option<u8>,
    level: f32,
    /// Whether it goes around again. The page asks that; a file does not have to say it.
    #[serde(default)]
    is_loop: bool,
}

/// A setting is written with its name, so that the list of them can grow.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export, rename = "RigMoved"))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SavedTarget {
    Dial { id: u8, dial: String },
    Cable { from: Option<u8>, to: Option<u8> },
}

impl From<Target> for SavedTarget {
    fn from(target: Target) -> Self {
        match target {
            Target::Dial(Id(id), dial) => Self::Dial {
                id,
                dial: name_of(dial).to_owned(),
            },
            Target::Cable(from, to) => Self::Cable {
                from: number(from),
                to: number(to),
            },
        }
    }
}

impl SavedTarget {
    fn target(self) -> Option<Target> {
        Some(match self {
            Self::Dial { id, dial } => Target::Dial(Id(id), named(&dial)?),
            Self::Cable { from, to } => Target::Cable(start(from), end(to)),
        })
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export, rename = "RigMover"))]
#[serde(rename_all = "camelCase")]
pub struct SavedMover {
    what: SavedTarget,
    toward: f32,
    cause: RigCause,
}

impl From<Rig> for SavedRig {
    fn from(rig: Rig) -> Self {
        let boxes = rig.patch.boxes().map(|(Id(id), module)| SavedBox {
            id,
            kind: BoxKind::of(&module),
            dials: DIALS
                .iter()
                .filter_map(|(dial, name)| Some(((*name).to_owned(), module.value(*dial)?)))
                .collect(),
            choice: choice_of(&module),
            beats: rig.beats.get(usize::from(id)).copied().flatten(),
        });
        let ready = rig.ready.and_then(|at| READY.get(usize::from(at)));
        Self {
            ready: ready.map(|ready| ready.name.to_owned()),
            sliders: rig.sliders,
            boxes: boxes.collect(),
            cables: rig
                .patch
                .cables()
                .map(|cable| SavedCable {
                    from: number(cable.from),
                    to: number(cable.to),
                    level: cable.level,
                    is_loop: rig.patch.is_loop(cable),
                })
                .collect(),
            movers: rig
                .patch
                .movers()
                .map(|mover| SavedMover {
                    what: mover.to.into(),
                    toward: mover.toward,
                    cause: mover.cause.into(),
                })
                .collect(),
            next: rig.next,
        }
    }
}

impl From<SavedRig> for Rig {
    /// What this app doesn't know, or what doesn't fit, is left out.
    fn from(saved: SavedRig) -> Self {
        let ready = saved.ready.and_then(|name| {
            let at = READY.iter().position(|ready| ready.name == name)?;
            u8::try_from(at).ok()
        });
        let mut rig = Self {
            ready,
            sliders: saved
                .sliders
                .map(|x| if x.is_nan() { 0.0 } else { x.clamp(0.0, 1.0) }),
            next: Some(saved.next)
                .filter(|next| next.is_sound())
                .unwrap_or_default(),
            ..Self::default()
        };
        for own in saved.boxes {
            let dials = own.dials.iter();
            let module = dials.fold(own.kind.fresh(), |module, (name, value)| {
                named(name).map_or(module, |dial| module.with(dial, *value))
            });
            let module = chosen(module, own.choice);
            let Ok(patch) = rig.patch.put_as(Id(own.id), module) else {
                continue;
            };
            rig.patch = patch;
            rig = rig.changed(RigChange::Beats {
                id: own.id,
                beats: own.beats,
            });
        }
        for own in saved.cables {
            let joined = rig.patch.join(start(own.from), end(own.to), own.level);
            rig.patch = joined.unwrap_or(rig.patch);
        }
        for own in saved.movers {
            let (Some(to), Some(cause)) = (own.what.target(), own.cause.cause()) else {
                continue;
            };
            let mover = Mover {
                cause,
                to,
                toward: own.toward,
            };
            rig.patch = rig.patch.moving(mover).unwrap_or(rig.patch);
        }
        rig
    }
}

/// What all effects of a song take.
#[must_use]
pub fn points(rigs: &[Rig]) -> u16 {
    let used = rigs.iter().filter(|rig| !rig.is_empty());
    used.map(|rig| {
        let boxes = rig.patch.boxes();
        let boxes = boxes.map(|(_, module)| BoxKind::of(&module).points());
        boxes.fold(EMPTY_POINTS, u16::saturating_add)
    })
    .fold(0, u16::saturating_add)
}

/// Whether they can all play at once.
pub(crate) fn fits(rigs: &[Rig]) -> bool {
    let count = |kind: BoxKind| {
        let boxes = rigs.iter().flat_map(|rig| rig.patch.boxes());
        boxes
            .filter(|(_, module)| BoxKind::of(module) == kind)
            .count()
    };
    rigs.len() <= RIGS
        && points(rigs) <= MOST_POINTS
        && BoxKind::ALL
            .iter()
            .all(|kind| count(*kind) <= kind.most().into())
}

/// Takes an effect along into another list, with all that it goes on into. Says where it is there.
pub(crate) fn taken(from: &[Rig], to: &mut Vec<Rig>, through: Through) -> Through {
    let next = |rig: u8| from.get(usize::from(rig) - 1).map_or(0, |own| own.next.rig);
    let row: Vec<_> = follow(through.rig, next).collect();
    let numbers = row.into_iter().rev();
    let after = numbers.fold(0, |after, rig| {
        let own = from.get(usize::from(rig) - 1);
        let Some(own) = own.filter(|own| !own.is_empty()) else {
            return 0;
        };
        let next = if after == 0 {
            Through::default()
        } else {
            Through {
                rig: after,
                ..own.next
            }
        };
        let rig = Rig { next, ..*own };
        let same = to.iter().position(|own| *own == rig);
        let free = || to.iter().position(Rig::is_empty);
        let at = same.or_else(free).unwrap_or(to.len());
        match to.get_mut(at) {
            Some(own) => *own = rig,
            None => to.push(rig),
        }
        u8::try_from(at + 1).unwrap_or(0)
    });
    if after == 0 {
        return Through::default();
    }
    Through {
        rig: after,
        ..through
    }
}

impl Song {
    /// Where an effect goes on, from 1.
    pub(crate) fn goes_on(&self, rig: u8) -> Through {
        let own = self.rigs.get(usize::from(rig.wrapping_sub(1)));
        own.filter(|own| !own.is_empty())
            .map_or(Through::default(), |own| own.next)
    }

    /// Keeps the pad that is the kick when an effect needs it. To guess it takes too long while it plays.
    fn keep_kick(&mut self) {
        if self.rigs.iter().any(Rig::follows_the_kick) {
            self.mixer.kick = Some(self.kick());
        }
    }

    /// Takes an effect of another song along, and says where it is now. Without a free place there is none.
    pub fn with_rig_of(&mut self, rigs: &[Rig], through: Through) -> Through {
        let mut own = self.rigs.clone();
        let through = taken(rigs, &mut own, through);
        if through.rig == 0 || !fits(&own) {
            return Through::default();
        }
        self.rigs = own;
        self.keep_kick();
        through
    }

    /// What a change of its effects makes of it. The same when it doesn't fit.
    pub(crate) fn rigged(mut self, change: Change) -> Self {
        match change {
            Change::Rig {
                rig,
                how: RigChange::GoOn { to },
            } if follow(to.rig, |rig| self.goes_on(rig).rig).any(|after| after == rig + 1) => {}
            Change::Rig { rig, how } if usize::from(rig) < RIGS => {
                let mut rigs = self.rigs.clone();
                rigs.resize(rigs.len().max(usize::from(rig) + 1), Rig::default());
                let Some(own) = rigs.get_mut(usize::from(rig)) else {
                    return self;
                };
                *own = own.changed(how);
                if own.is_empty() {
                    // Another one that comes to this place later has nothing to do with it.
                    let before = rigs.iter_mut().filter(|own| own.next.rig == rig + 1);
                    before.for_each(|own| own.next = Through::default());
                }
                let used = rigs.iter().rposition(|rig| !rig.is_empty());
                rigs.truncate(used.map_or(0, |last| last + 1));
                // What was too full in a file can still be made smaller.
                if fits(&rigs) || points(&rigs) < points(&self.rigs) {
                    self.rigs = rigs;
                    self.keep_kick();
                }
            }
            Change::Through { what, to } if to.is_sound() => match what {
                Sent::Part { part } => {
                    if let Some(part) = self.parts.get_mut(usize::from(part)) {
                        part.strip.through = to;
                    }
                }
                Sent::Layer { layer } => {
                    if let Some(layer) = self.layers.get_mut(layer) {
                        layer.strip.through = to;
                    }
                }
                Sent::Group { group } => self.mixer = self.mixer.with_group_through(group, to),
                Sent::Song => self.mixer.through = to,
            },
            _ => {}
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all() -> impl Iterator<Item = Rig> {
        (0..READY.len() as u8).filter_map(Rig::ready)
    }

    #[test]
    fn what_is_written_down_is_read_as_it_was() {
        for rig in all() {
            let text = serde_json::to_string(&rig).unwrap();
            assert_eq!(serde_json::from_str::<Rig>(&text).unwrap(), rig, "{text}");
        }
    }

    #[test]
    fn a_broken_file_gives_what_can_be_read_of_it() {
        for text in [
            r#"{"boxes":[],"cables":[]}"#,
            r#"{"ready":"Nobody","boxes":[{"id":99,"kind":"echo","dials":{}}],"cables":[{"from":3,"to":4,"level":1}]}"#,
            r#"{"boxes":[{"id":0,"kind":"echo","dials":{"time":1e30,"wings":2},"beats":77}],"cables":[{"from":null,"to":0,"level":-4}],
                "movers":[{"what":{"kind":"dial","id":0,"dial":"time"},"toward":2,"cause":{"kind":"hit","from":{"kind":"own"},"up":-1,"stay":0,"down":0}}]}"#,
        ] {
            let rig: Rig = serde_json::from_str(text).unwrap();
            assert_eq!(rig.patch.movers().count(), 0);
            assert!(rig.patch.boxes().count() <= 1);
        }
    }

    #[test]
    fn a_new_box_goes_into_the_cable_and_out_again() {
        let rig = Rig::ready(5).unwrap();
        let more = rig.changed(RigChange::Add {
            kind_of_box: BoxKind::Filter,
            after: None,
        });
        let has = |rig: &Rig, from, to| {
            let mut cables = rig.patch.cables();
            cables.any(|own| own.from == start(from) && own.to == end(to))
        };
        assert!(has(&more, None, Some(1)) && has(&more, Some(1), Some(0)));
        assert!(has(&more, None, None) && !has(&more, None, Some(0)));
        let less = more.changed(RigChange::Remove { id: 1 });
        assert!(has(&less, None, Some(0)) && has(&less, Some(0), None));
    }

    #[test]
    fn more_than_fits_is_refused_and_less_is_not() {
        let mut song = Song::default();
        for rig in 0..RIGS as u8 {
            for _ in 0..12 {
                let how = RigChange::Add {
                    kind_of_box: BoxKind::Reverb,
                    after: None,
                };
                song = song.changed(Change::Rig { rig, how });
            }
        }
        assert!(fits(&song.rigs));
        let most = usize::from(BoxKind::Reverb.most());
        let boxes = song.rigs.iter().map(|rig| rig.patch.boxes().count());
        assert_eq!(boxes.sum::<usize>(), most);
        let none = song.changed(Change::Rig {
            rig: 0,
            how: RigChange::Ready { ready: None },
        });
        assert_eq!(none.rigs, []);
    }

    #[test]
    fn an_effect_that_follows_the_kick_keeps_which_pad_that_is() {
        let ready = |name| {
            let at = READY.iter().position(|ready| ready.name == name);
            let how = RigChange::Ready {
                ready: at.map(|at| at as u8),
            };
            Song::default().changed(Change::Rig { rig: 0, how })
        };
        assert_eq!(ready("Big hall").mixer.kick, None);
        let song = ready("Pumping room");
        assert_eq!(song.mixer.kick, Some(Song::default().kick()));
    }

    #[test]
    fn echoes_keep_time_until_somebody_sets_seconds() {
        let rig = Rig::ready(0).unwrap();
        let time = |rig: &Rig, tempo| {
            let patch = rig.patch(tempo);
            let (_, module) = patch.boxes().next().unwrap();
            module.value(Dial::Time).unwrap()
        };
        assert!((time(&rig, 120.0) - 0.375).abs() < 1e-6);
        assert!((time(&rig, 60.0) - 0.75).abs() < 1e-6);
        let free = rig.changed(RigChange::Dial {
            id: 0,
            dial: 1,
            value: 0.2,
        });
        assert_eq!(time(&free, 60.0), 0.2);
    }

    #[test]
    fn every_kind_of_box_is_described_and_has_a_name_for_each_setting() {
        for spec in box_specs() {
            assert!((1..=8).contains(&spec.dials.len()), "{:?}", spec.kind);
            assert_eq!(BoxKind::of(&spec.kind.fresh()), spec.kind);
            for choice in 0..spec.choices.len() as u8 {
                let module = chosen(spec.kind.fresh(), choice);
                assert_eq!(choice_of(&module), choice);
            }
        }
    }
}
