use crate::alone::{Under, Waiting};
use crate::easy::NOTES;
use crate::effects::EffectDial;
use crate::family::{Ask, Bodies, Engine, Tools};
use crate::fm::Rings;
use crate::mix::{Frame, Gain, Levels, Mix, Route, SILENCE, is_first};
use crate::mixer::{Mixer, has};
use crate::movement::{Clock, KNOB_SECONDS, Movement, MovementDial, Mover};
use crate::presets::name_of;
use crate::sample::{Cut, Play, SAMPLE, Sample};
use crate::sampler;
use crate::score::Instruments;
use crate::sections::STEP_VELOCITY;
use crate::shape::{Shape, ShapeDial, Shaper, glide, left, soften};
use crate::song::{Note, Song};
use crate::sounds::{SOUNDS, Sound, is_of_the_second_lot, sound_at};
use crate::strip::{Strip, StripDial, Through};
use crate::sweep::Swept;
use crate::table::{Lane, Lanes};
use crate::way::Way;
use crate::wheels::Wheels;
use prime_signal::{high_pass, low_pass};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::sync::Arc;

/// Frames worked out at a time. A note can start at any block, so this is also how exact its timing is.
pub const BLOCK: usize = 12;
pub const KNOBS: usize = 4;
pub const PADS: usize = 16;
/// The part the piano keys play. Pad `n`, from 0, is part `n + 1`.
pub const KEYS: u8 = 0;
pub const PARTS: usize = PADS + 1;

/// Halfway leaves room to make a part louder than the rest.
const FIRST_VOLUME: f32 = 0.5;
const VOICES: usize = 12;
/// How quickly a volume follows its knob. A jump would crackle.
const VOLUME_SECONDS: f32 = 0.01;
/// Takes away what is below about 20 Hz. Nobody hears it, and it makes the rest distort.
const RUMBLE_SECONDS: f32 = 0.008;
const SILENT: f32 = 1e-4;
/// How quickly the step is gone when a sound of Score takes the place of another in a voice, or the other way round.
const STEP_SECONDS: f32 = 0.002;
/// How long a voice is quiet before it counts as over.
const QUIET_SECONDS: f32 = 0.05;
/// The same for rain, which is quiet between its drops.
const DRY_SECONDS: f32 = 2.0;
/// A held note can start slowly, so it is given this long to be heard.
const SLOW_START_SECONDS: f32 = 1.0;
/// How quickly a pad is gone that another one stops.
const STOP_SECONDS: f32 = 0.005;
/// The same for a sample that would go on when everything has to end.
const END_SECONDS: f32 = 1.0;
/// Beats in a second when there is no song: 120 in a minute.
const STANDING_BEATS: f64 = 2.0;
/// Closer than this a knob is there.
const THERE: f32 = 1e-4;

/// What the keys or one pad play.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
pub struct Part {
    pub sound: u8,
    #[cfg_attr(feature = "types", ts(type = "number[]"))]
    pub knobs: [f32; KNOBS],
    /// The note a pad plays. The keys choose their own.
    pub note: u8,
    pub volume: f32,
    /// How it starts and fades, and its filter. Songs from before there were shapes have none.
    #[serde(default)]
    pub shape: Shape,
    /// How it moves by itself. Songs from before there was movement have none.
    #[serde(default)]
    pub movement: Movement,
    /// The sample it plays, when its sound is `SAMPLE`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "types", ts(optional))]
    pub sample: Option<Cut>,
    /// The pads that end when this one is hit. The first one is the lowest bit.
    #[serde(default, skip_serializing_if = "is_nothing")]
    #[cfg_attr(feature = "types", ts(optional, as = "Option<u16>"))]
    pub stops: u16,
    /// What the mixer does to it. It stays when another sound is picked, as the volume does.
    #[serde(default, skip_serializing_if = "is_first")]
    #[cfg_attr(feature = "types", ts(optional, as = "Option<Strip>"))]
    pub strip: Strip,
}

// Serde gives it by reference.
#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_nothing(stops: &u16) -> bool {
    *stops == 0
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export, rename = "DeckEvent"))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Event {
    NoteOn {
        part: u8,
        note: u8,
        velocity: f32,
    },
    NoteOff {
        part: u8,
        note: u8,
    },
    Sound {
        part: u8,
        sound: u8,
    },
    /// A sound with all its knobs and its shape at once, so that nobody hears it half chosen.
    Ready {
        part: u8,
        sound: u8,
        #[cfg_attr(feature = "types", ts(type = "number[]"))]
        knobs: [f32; KNOBS],
        shape: Shape,
    },
    /// Everything about a part at once.
    Part {
        part: u8,
        to: Part,
    },
    Knob {
        part: u8,
        knob: u8,
        value: f32,
    },
    Volume {
        part: u8,
        value: f32,
    },
    /// The note a pad plays from now on.
    Tune {
        part: u8,
        note: u8,
    },
    /// How it starts and fades, and its filter.
    Shape {
        part: u8,
        dial: ShapeDial,
        value: f32,
    },
    /// How it moves by itself.
    Movement {
        part: u8,
        dial: MovementDial,
        value: f32,
    },
    /// One of the effects over everything. The song has it too: this says when it was turned.
    Effect {
        dial: EffectDial,
        value: f32,
    },
    /// What the mixer does to it.
    Strip {
        part: u8,
        dial: StripDial,
        value: f32,
    },
    /// Where a hand is on the theremin. The pitch is a note, with everything between two notes too.
    Theremin {
        pitch: f32,
        volume: f32,
    },
    /// The same while a line is drawn, which is not recorded: the line itself is kept.
    Drawing {
        pitch: f32,
        volume: f32,
    },
    AllOff,
}

impl Part {
    /// Whether a part from a file can be played.
    pub(crate) fn is_sound(&self) -> bool {
        sound_at(self.sound).is_some()
            && (self.sound == SAMPLE) == self.sample.is_some()
            && self.sample.is_none_or(|cut| cut.is_sound())
            && self.note < NOTES
            && self.strip.is_sound()
            && self
                .knobs
                .iter()
                .copied()
                .chain([self.volume])
                .chain(self.shape.values())
                .chain(self.movement.values())
                .all(|x| (0.0..=1.0).contains(&x))
    }

    /// Whether it goes on by itself after its key, until that is hit again.
    pub(crate) fn toggles(&self) -> bool {
        self.sample.is_some_and(|cut| cut.play == Play::Toggle)
    }

    fn stops(&self, part: u8) -> bool {
        let pad = u32::from(part).checked_sub(1);
        pad.is_some_and(|pad| self.stops.checked_shr(pad).unwrap_or(0) & 1 == 1)
    }

    fn is_same_sample(&self, other: &Self) -> bool {
        let piece = |part: &Self| part.sample.map(|cut| (cut.id, cut.piece));
        piece(self) == piece(other)
    }
}

impl Event {
    /// Whether it changes how a part sounds, and not what is played.
    pub fn is_setting(self) -> bool {
        matches!(
            self,
            Self::Sound { .. }
                | Self::Ready { .. }
                | Self::Part { .. }
                | Self::Knob { .. }
                | Self::Volume { .. }
                | Self::Tune { .. }
                | Self::Shape { .. }
                | Self::Movement { .. }
                | Self::Effect { .. }
                | Self::Strip { .. }
        )
    }
}

/// What every part plays when the deck is turned on.
pub fn first_parts() -> [Part; PARTS] {
    let part = |sound: u8, note: u8, knobs: Option<[f32; KNOBS]>| Part {
        sound,
        note,
        knobs: knobs
            .or_else(|| SOUNDS.get(usize::from(sound)).map(|sound| sound.knobs))
            .unwrap_or_default(),
        volume: FIRST_VOLUME,
        shape: Shape::default(),
        movement: Movement::default(),
        sample: None,
        stops: 0,
        strip: Strip::default(),
    };
    [
        part(1, 60, None),
        part(21, 33, None),
        part(21, 28, Some([0.7, 0.7, 0.8, 0.5])),
        part(22, 48, None),
        part(22, 60, Some([0.9, 0.6, 0.2, 0.3])),
        part(23, 72, None),
        part(23, 72, Some([0.4, 0.6, 0.7, 0.7])),
        part(20, 72, Some([0.3, 0.6, 0.3, 0.4])),
        part(20, 48, Some([0.8, 0.5, 0.8, 0.8])),
        part(17, 60, Some([0.7, 0.9, 0.3, 0.2])),
        part(18, 72, None),
        part(15, 48, Some([0.6, 0.5, 0.3, 0.4])),
        part(7, 60, Some([0.5, 0.6, 0.5, 0.3])),
        part(8, 48, None),
        part(8, 53, None),
        part(8, 55, None),
        part(16, 36, None),
    ]
}

/// The parts after an event.
#[must_use]
pub fn changed(mut parts: [Part; PARTS], event: Event) -> [Part; PARTS] {
    match event {
        Event::Sound { part, sound } => {
            if let (Some(part), Some(picked)) = (
                parts.get_mut(usize::from(part)),
                SOUNDS.get(usize::from(sound)),
            ) {
                part.sound = sound;
                part.knobs = picked.knobs;
                part.shape = Shape::default();
                part.movement = Movement::default();
                part.sample = None;
            }
        }
        Event::Ready {
            part,
            sound,
            knobs,
            shape,
        } => {
            if let (Some(part), Some(shape)) = (parts.get_mut(usize::from(part)), shape.in_range())
                && usize::from(sound) < SOUNDS.len()
                && knobs.iter().all(|x| x.is_finite())
            {
                part.sound = sound;
                part.knobs = knobs.map(|x| x.clamp(0.0, 1.0));
                part.shape = shape;
                part.movement = Movement::default();
                part.sample = None;
            }
        }
        Event::Part { part, to } => {
            if let Some(part) = parts.get_mut(usize::from(part))
                && to.is_sound()
            {
                *part = to;
            }
        }
        Event::Knob { part, knob, value } => {
            if let Some(knob) = parts
                .get_mut(usize::from(part))
                .and_then(|part| part.knobs.get_mut(usize::from(knob)))
                && value.is_finite()
            {
                *knob = value.clamp(0.0, 1.0);
            }
        }
        Event::Volume { part, value } => {
            if let Some(part) = parts.get_mut(usize::from(part))
                && value.is_finite()
            {
                part.volume = value.clamp(0.0, 1.0);
            }
        }
        Event::Tune { part, note } => {
            if let Some(part) = parts.get_mut(usize::from(part))
                && note < NOTES
            {
                part.note = note;
            }
        }
        Event::Shape { part, dial, value } => {
            if let Some(part) = parts.get_mut(usize::from(part)) {
                part.shape = part.shape.with(dial, value);
            }
        }
        Event::Movement { part, dial, value } => {
            if let Some(part) = parts.get_mut(usize::from(part)) {
                part.movement = part.movement.with(dial, value);
            }
        }
        Event::Strip { part, dial, value } => {
            if let Some(part) = parts.get_mut(usize::from(part)) {
                part.strip = part.strip.with(dial, value);
            }
        }
        Event::NoteOn { .. }
        | Event::NoteOff { .. }
        | Event::Effect { .. }
        | Event::Theremin { .. }
        | Event::Drawing { .. }
        | Event::AllOff => {}
    }
    parts
}

/// A long note is not heard to its end when it is only tried.
const LONGEST_HEARD_SECONDS: f32 = 2.0;
/// A recording takes longer to get to know.
const LONGEST_SAMPLE_SECONDS: f32 = 30.0;

/// A note that begins.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Press {
    pub part: u8,
    pub note: u8,
    pub velocity: f32,
    /// How the part sounded when the note was recorded. Other notes follow their part.
    pub own: Option<Part>,
    /// Blocks until the note lets go by itself.
    pub blocks: Option<u32>,
    pub route: Route,
    /// The part of the song that a recorded note is from, and the layer. A step of the beat has none.
    pub from: Option<(usize, Option<usize>)>,
    /// The first of the layers that were one with that before it was split, or itself.
    pub line: Option<usize>,
}

impl Press {
    /// Where the notes come from that it can take the place of.
    fn source(&self) -> Option<(usize, Option<usize>)> {
        self.from.map(|(section, _)| (section, self.line))
    }
}

impl Press {
    /// Whether the mixer has it off. What is in a layer goes by the layer.
    fn is_quiet(&self, mixer: Mixer) -> bool {
        let is_step = matches!(self.from, Some((_, None)));
        let is_played = self.from.is_none() && self.own.is_none();
        (is_step || is_played) && has(mixer.off, self.part)
            || is_step && has(mixer.quiet, self.part)
    }
}

/// Which note it is.
#[derive(Clone, Copy, Debug)]
struct Turn {
    /// Of all.
    started: u64,
    /// Since the song began.
    seed: u32,
}

/// Times that depend on the sample rate.
#[derive(Clone, Copy, Debug)]
struct Pace {
    sample_rate: f32,
    block_seconds: f32,
    /// How many blocks a voice may be quiet.
    quiet: u32,
    dry: u32,
    quiet_at_first: u32,
}

/// What a voice needs to play a block, besides its part.
#[derive(Clone, Copy)]
struct Stage<'a> {
    rings: &'a Rings,
    instruments: &'a Instruments,
    samples: &'a [Sample],
    clock: Clock,
    pace: Pace,
}

impl<'a> Stage<'a> {
    fn tools(self) -> Tools<'a> {
        Tools {
            instruments: self.instruments,
            samples: self.samples,
            sample_rate: self.pace.sample_rate,
            block_seconds: self.pace.block_seconds,
        }
    }
}

struct Slot {
    bodies: Bodies,
    press: Press,
    /// For a synth that plays one note at a time.
    under: Under,
    /// Whether the note took the place of another of the same keys.
    follows: bool,
    held: bool,
    sounding: bool,
    started: u64,
    /// For what is a little different in every note.
    seed: u32,
    age: u32,
    /// Blocks it plays before it can be let go, so that the shortest tap is heard.
    least: u32,
    quiet: u32,
    /// Follows the volume of the part. A new note begins right at it.
    volume: Option<f32>,
    /// Follows the sliders of its group.
    gain: Gain,
    /// How much goes to the echo, and how much to the reverb.
    sends: Gain,
    lane: Lane,
    way: Way,
    /// What is too low to hear.
    rumble: f32,
    shaper: Shaper,
    mover: Mover,
    /// Where the song has its knobs. When its part is over it stays like that, so that it rings out as it was.
    swept: Swept,
    /// Follow that, for the knobs of the sound itself. Nothing for one that no move turned.
    knobs: [Option<f32>; KNOBS],
    /// How far it has followed the wheels of a keyboard.
    wheels: Wheels,
    /// The last sample, unless the voice was free, and what is left of the step from there to a sound that took over.
    last: Option<f32>,
    step: f32,
    /// How long it takes to end, when something else makes it, and what is left of it.
    leaving: Option<f32>,
    leaves: f32,
}

impl Slot {
    fn new(rate: f32) -> Self {
        Self {
            bodies: Bodies::new(rate),
            press: Press::default(),
            under: Under::default(),
            follows: false,
            held: false,
            sounding: false,
            started: 0,
            seed: 0,
            age: 0,
            least: 0,
            quiet: 0,
            volume: None,
            gain: Gain::default(),
            sends: Gain::default(),
            lane: Lane::default(),
            way: Way::default(),
            rumble: 0.0,
            shaper: Shaper::new(),
            mover: Mover::default(),
            swept: Swept::default(),
            knobs: [None; KNOBS],
            wheels: Wheels::default(),
            last: None,
            step: 0.0,
            leaving: None,
            leaves: 1.0,
        }
    }

    /// Makes it as good as new. A note that begins sets everything else.
    fn clear(&mut self) {
        self.bodies.clear();
        self.held = false;
        self.sounding = false;
        self.started = 0;
        self.rumble = 0.0;
        self.step = 0.0;
        self.shaper = Shaper::new();
        self.mover = Mover::default();
    }

    /// Ends it in this time, whatever its key does.
    fn leave(&mut self, seconds: f32) {
        self.let_all_go();
        self.leaving = Some(self.leaving.map_or(seconds, |now| now.min(seconds)));
    }

    /// Whether this is what the same keys, or the same layer, play now.
    fn is_line_of(&self, press: &Press) -> bool {
        let is_recorded = |press: &Press| press.own.is_some();
        self.sounding
            && self.press.part == press.part
            && self.press.source() == press.source()
            && is_recorded(&self.press) == is_recorded(press)
    }

    /// The next note of a synth that plays one at a time. With glide it goes on without a new start.
    fn follow(&mut self, press: Press, turn: Turn, slides: bool) {
        if self.held {
            self.under = self.under.with(Waiting {
                note: self.press.note,
                blocks: self.press.blocks,
            });
        } else {
            self.under = Under::default();
        }
        self.under = self.under.without(press.note);
        if self.held && slides {
            self.press = Press {
                velocity: self.press.velocity,
                ..press
            };
            self.take(turn);
        } else {
            self.begin(press, turn);
        }
        self.follows = true;
    }

    /// Lets go of a key. The one that was held before it comes back, if there is one.
    fn let_go(&mut self, note: u8) {
        if self.press.note != note {
            self.under = self.under.without(note);
        } else if let Some((Waiting { note, blocks }, under)) =
            self.under.last().filter(|_| self.held)
        {
            self.press.note = note;
            self.press.blocks = blocks;
            self.under = under;
        } else {
            self.held = false;
        }
    }

    fn let_all_go(&mut self) {
        self.under = Under::default();
        self.held = false;
    }

    fn take(&mut self, turn: Turn) {
        self.started = turn.started;
        self.seed = turn.seed;
    }

    fn begin(&mut self, press: Press, turn: Turn) {
        // The trigger is off for one block, so that a voice that is taken over starts again.
        self.least = if self.sounding || self.bodies.is_triggered() {
            2
        } else {
            1
        };
        self.shaper.begin(self.sounding);
        self.mover.begin(self.sounding, turn.seed);
        self.swept = Swept::default();
        self.knobs = [None; KNOBS];
        self.last = self.last.filter(|_| self.sounding);
        if !self.sounding {
            self.gain.restart();
            self.sends.restart();
            self.way.restart();
        }
        self.press = press;
        self.follows = false;
        self.held = true;
        self.sounding = true;
        self.take(turn);
        self.age = 0;
        self.quiet = 0;
        self.volume = None;
        self.leaving = None;
        self.leaves = 1.0;
    }

    /// The part with its knobs where the song has them. A new note begins right there.
    fn turned(&mut self, part: Part, block_seconds: f32) -> Part {
        let mut part = self.swept.shaped(part);
        let begins = self.age == 0;
        let all = self.knobs.iter_mut().zip(self.swept.knobs());
        for ((now, wanted), knob) in all.zip(&mut part.knobs) {
            let to = wanted.unwrap_or(*knob);
            let from = now.or(wanted.map(|wanted| if begins { wanted } else { *knob }));
            let next = from.map(|from| low_pass(from, to, KNOB_SECONDS, block_seconds));
            *now = next.filter(|next| wanted.is_some() || (next - to).abs() > THERE);
            *knob = now.unwrap_or(*knob);
        }
        part
    }

    /// The next block, as this part sounds now.
    fn render(
        &mut self,
        part: Part,
        sound: &'static Sound,
        wheels: Wheels,
        stage: Stage,
    ) -> [f32; BLOCK] {
        let Stage { clock, pace, .. } = stage;
        self.count_down();
        let begins = self.age == 0;
        let part = self.turned(part, pace.block_seconds);
        self.wheels = self.wheels.toward(wheels, begins, pace.block_seconds);
        let part = self.wheels.modded(part, sound);
        let held = self.held || self.age < self.least;
        let rings = (!held && part.shape.lasts_longer())
            .then(|| {
                let note = self.press.note;
                sound.engine.ring_seconds(sound, &part, note, stage.rings)
            })
            .flatten();
        let gain_before = self.mover.gain();
        let moved = self
            .mover
            .step(&part, sound, self.age, clock, pace.block_seconds);
        let part = moved.applied(part);
        self.shaper
            .follow(held, part.shape, rings, pace.block_seconds);
        let ask = self.ask(part, moved.notes() + self.wheels.bend, sound);
        let (out, replaces) = self.bodies.block(&ask, stage.tools());
        let mut out = out.map(|x| self.heard(x, pace));
        let filtered = self.shaper.filtered(out, part.shape, pace.block_seconds);
        let changes = part.movement.amount > 0.0 || self.swept.is_on();
        self.listen(&out, &filtered, sound, changes, pace);
        let before = self.volume.unwrap_or(part.volume);
        let now = low_pass(before, part.volume, VOLUME_SECONDS, pace.block_seconds);
        self.volume = Some(now);
        let level = sound.level_at(part.knobs, self.press.note);
        // Those from before keep every sample.
        let (filtered, volume) = if is_of_the_second_lot(part.sound) {
            (filtered.map(|x| soften(x * level)), now / FIRST_VOLUME)
        } else {
            (filtered, level * now / FIRST_VOLUME)
        };
        let gains = self.shaper.gains(part.shape, pace.block_seconds);
        let moving = glide(gain_before, moved.gain());
        out.iter_mut()
            .zip(filtered)
            .zip(gains.zip(moving))
            .for_each(|((out, x), (gain, moving))| *out = x * gain * volume * moving);
        if let Some(seconds) = self.leaving {
            let before = self.leaves;
            self.leaves *= left(pace.block_seconds, seconds);
            let left = glide(before, self.leaves);
            out.iter_mut()
                .zip(left)
                .for_each(|(out, left)| *out *= left);
            self.sounding &= self.leaves > SILENT;
        }
        self.joined(out, replaces, pace.sample_rate)
    }

    /// Adds a block of it where it goes.
    fn send(
        &mut self,
        sound: [f32; BLOCK],
        gains: Frame,
        (strip, through): (Strip, Through),
        block_seconds: f32,
        lanes: &mut Lanes,
    ) {
        let gains = self.gain.next(gains, block_seconds);
        let sends = self.sends.next_or_rest(strip.sends(), block_seconds);
        let way = (through, self.lane);
        self.way.add(sound, gains, sends, way, block_seconds, lanes);
    }

    fn ask(&self, part: Part, notes: f32, sound: &'static Sound) -> Ask {
        Ask {
            sound,
            part,
            note: self.press.note,
            notes,
            velocity: self.press.velocity,
            lasting: self.shaper.lasting(),
            begins: self.age == 0,
            follows: self.follows,
            restarts: self.age == 0 && self.least > 1,
            seed: self.seed,
        }
    }

    /// Goes on from the last sample when one sound takes the place of another, because a step is a click.
    fn joined(&mut self, mut out: [f32; BLOCK], replaces: bool, sample_rate: f32) -> [f32; BLOCK] {
        if replaces {
            self.step = self.last.map_or(0.0, |last| last - out[0]);
        }
        if self.step != 0.0 {
            let share = (-1.0 / (STEP_SECONDS * sample_rate)).exp();
            for x in &mut out {
                *x += self.step;
                self.step *= share;
            }
            if self.step.abs() < SILENT {
                self.step = 0.0;
            }
        }
        self.last = out.last().copied();
        out
    }

    /// The part of a sample that can be heard.
    fn heard(&mut self, x: f32, pace: Pace) -> f32 {
        let x = if x.is_finite() { x } else { 0.0 };
        let sample_seconds = pace.block_seconds / BLOCK as f32;
        let (heard, rumble) = high_pass(self.rumble, x, RUMBLE_SECONDS, sample_seconds);
        self.rumble = rumble;
        heard
    }

    fn count_down(&mut self) {
        self.press.blocks = self.press.blocks.map(|left| left.saturating_sub(1));
        self.under = self.under.later();
        if self.press.blocks == Some(0) {
            self.let_go(self.press.note);
        }
    }

    /// Notices when the voice is over. One that `moves` can be quiet for a while and come back.
    fn listen(
        &mut self,
        heard: &[f32; BLOCK],
        filtered: &[f32; BLOCK],
        sound: &Sound,
        moves: bool,
        pace: Pace,
    ) {
        let loudest = heard
            .iter()
            .chain(filtered)
            .fold(0.0_f32, |top, x| top.max(x.abs()));
        self.age = self.age.saturating_add(1);
        self.quiet = if loudest < SILENT { self.quiet + 1 } else { 0 };
        let goes_on = if let Some(is_over) = self.bodies.is_over(sound.engine) {
            // What the filters hold of it rings out, or its end would be a step.
            !is_over || self.quiet == 0
        } else if self.held && moves {
            true
        } else if sound.engine.pauses() {
            self.held || self.quiet < pace.dry
        } else {
            self.quiet < pace.quiet || (self.held && self.age < pace.quiet_at_first)
        };
        self.sounding = goes_on && !self.shaper.is_cut_off();
    }
}

/// Plays notes. Makes all its voices at the start.
pub struct Synth {
    slots: Vec<Slot>,
    parts: [Part; PARTS],
    /// Where the notes go that are played by hand.
    mix: Mix,
    /// The part that the keys play, and how their wheels change it.
    wheels: (u8, Wheels),
    mixer: Mixer,
    notes: u64,
    /// How many of them there were when the song began.
    notes_before: u64,
    rings: Rings,
    /// The song that the samples are in. Whoever sent it keeps it too, so it is never freed here.
    song: Option<Arc<Song>>,
    instruments: &'static Instruments,
    pace: Pace,
}

impl fmt::Debug for Synth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Synth")
            .field("parts", &self.parts)
            .field("notes", &self.notes)
            .finish_non_exhaustive()
    }
}

impl Synth {
    pub fn new(sample_rate: u32, parts: [Part; PARTS]) -> Self {
        let rate = sample_rate as f32;
        let blocks = |seconds: f32| (seconds * rate / BLOCK as f32) as u32;
        sampler::ready();
        Self {
            slots: (0..VOICES).map(|_| Slot::new(rate)).collect(),
            parts,
            mix: Mix::default(),
            wheels: (KEYS, Wheels::default()),
            mixer: Mixer::default(),
            notes: 0,
            notes_before: 0,
            rings: Rings::new(),
            song: None,
            instruments: Instruments::ready(),
            pace: Pace {
                sample_rate: rate,
                block_seconds: BLOCK as f32 / rate,
                quiet: blocks(QUIET_SECONDS),
                dry: blocks(DRY_SECONDS),
                quiet_at_first: blocks(SLOW_START_SECONDS),
            },
        }
    }

    /// From now on the wheels of a keyboard change what is played by hand in this part.
    pub(crate) fn set_wheels(&mut self, part: u8, wheels: Wheels) {
        self.wheels = (part, wheels);
    }

    /// The note a pad plays when it is hit.
    pub(crate) fn note_of(&self, part: u8) -> Option<u8> {
        self.parts.get(usize::from(part)).map(|part| part.note)
    }

    /// Whether a part has the same sound now, by the name that somebody sees.
    pub(crate) fn has_sound_of(&self, part: u8, other: &Part) -> bool {
        self.parts.get(usize::from(part)).is_some_and(|now| {
            now.sound == other.sound && now.is_same_sample(other) && name_of(now) == name_of(other)
        })
    }

    /// Whether its part has another sound after this event.
    pub(crate) fn is_other_sound(&self, event: Event) -> bool {
        let (Event::Sound { part, .. } | Event::Ready { part, .. } | Event::Part { part, .. }) =
            event
        else {
            return false;
        };
        let next = changed(self.parts, event);
        next.get(usize::from(part))
            .is_some_and(|next| !self.has_sound_of(part, next))
    }

    pub(crate) fn part(&self, part: u8) -> Option<&Part> {
        self.parts.get(usize::from(part))
    }

    /// Whether a note of this part is a recording.
    pub(crate) fn plays_sample(&self, part: u8, own: Option<Part>) -> bool {
        let part = own.or_else(|| self.parts.get(usize::from(part)).copied());
        part.is_some_and(|part| part.sample.is_some())
    }

    /// Plays the samples of this song from now on.
    pub(crate) fn follow(&mut self, song: &Arc<Song>) {
        self.song = Some(Arc::clone(song));
    }

    /// Whether a key or pad of this part has to be hit again to end.
    pub(crate) fn toggles(&self, part: u8) -> bool {
        let part = self.parts.get(usize::from(part));
        part.is_some_and(Part::toggles)
    }

    /// Whether somebody still holds this note, and nothing has ended it.
    pub(crate) fn holds(&self, part: u8, note: u8) -> bool {
        self.slots.iter().any(|slot| {
            let press = &slot.press;
            let is_it = press.own.is_none() && (press.part, press.note) == (part, note);
            is_it && slot.sounding && slot.held
        })
    }

    pub fn set_parts(&mut self, parts: [Part; PARTS]) {
        self.parts = parts;
    }

    pub(crate) fn parts(&self) -> &[Part; PARTS] {
        &self.parts
    }

    /// Turns the knobs of the notes that the song plays. Where this gives nothing they stay where they are.
    pub(crate) fn sweep(&mut self, to: impl Fn(&Press, &Part) -> Option<Swept>) {
        for slot in self.slots.iter_mut().filter(|slot| slot.sounding) {
            let press = &slot.press;
            let part = press
                .own
                .as_ref()
                .or_else(|| self.parts.get(usize::from(press.part)));
            slot.swept = part.and_then(|part| to(press, part)).unwrap_or(slot.swept);
        }
    }

    /// The mix for what is played by hand. What sounds already goes there too, but a note of the song that
    /// is only tried stays where it is.
    pub(crate) fn set_mix(&mut self, mix: Mix) {
        self.mix = mix;
        self.send(|press| Press {
            route: if press.own.is_none() {
                mix.played(press.part).into()
            } else {
                press.route
            },
            ..press
        });
    }

    /// The effect that this goes through.
    pub(crate) fn way_of(&self, route: Route) -> Through {
        self.mixer.way_of(route)
    }

    /// Plays with the samples, the groups and the mixer of this song from now on.
    pub(crate) fn take_song(&mut self, song: &Arc<Song>) {
        self.set_mix(song.mix);
        self.follow(song);
        self.set_mixer(song.mixer);
    }

    /// Which pads are off, and which one is the kick, from now on.
    pub(crate) fn set_mixer(&mut self, mixer: Mixer) {
        self.mixer = mixer;
    }

    /// Gives every note that sounds its place in the mix and in the song.
    pub(crate) fn send(&mut self, to: impl Fn(Press) -> Press) {
        for slot in &mut self.slots {
            slot.press = to(slot.press);
        }
    }

    pub fn is_silent(&self) -> bool {
        self.slots.iter().all(|slot| !slot.sounding)
    }

    /// Counts the notes from the start again. What is a little different in every note, like noise, is then the same
    /// every time the song is played.
    pub(crate) fn begin_song(&mut self) {
        self.notes_before = self.notes;
    }

    /// Ends every note at once. It is for when nothing of them is heard any more.
    pub(crate) fn cut(&mut self) {
        for slot in &mut self.slots {
            slot.held = false;
            slot.sounding = false;
        }
    }

    /// Ends every note at once, and leaves nothing of them in the voices. What comes next sounds as in a new synth.
    pub(crate) fn clear(&mut self) {
        self.slots.iter_mut().for_each(Slot::clear);
    }

    /// Plays the same sounds as another one from now on.
    pub(crate) fn play_parts_of(&mut self, other: &Self) {
        self.parts = other.parts;
    }

    pub fn apply(&mut self, event: Event) {
        self.parts = changed(self.parts, event);
        match event {
            Event::NoteOn {
                part,
                note,
                velocity,
            } if usize::from(part) < PARTS && velocity > 0.0 => {
                self.let_go(part, note);
                if has(self.mixer.off, part) {
                    return;
                }
                self.start(Press {
                    part,
                    note,
                    velocity: velocity.min(1.0),
                    route: self.mix.played(part).into(),
                    ..Press::default()
                });
            }
            Event::NoteOn { part, note, .. } | Event::NoteOff { part, note } => {
                self.let_go(part, note);
            }
            Event::AllOff => {
                self.release(|_| true);
                // A recording of minutes would go on after everything else.
                self.leave(END_SECONDS, |slot| {
                    slot.bodies.is_over(Engine::Sample) == Some(false)
                });
            }
            // Whoever holds the pad lets go of its new note, so the old one ends here.
            Event::Tune { part, .. } => self.release(|slot| slot.press.part == part),
            Event::Sound { .. }
            | Event::Ready { .. }
            | Event::Part { .. }
            | Event::Knob { .. }
            | Event::Volume { .. }
            | Event::Shape { .. }
            | Event::Movement { .. }
            | Event::Effect { .. }
            | Event::Strip { .. }
            | Event::Theremin { .. }
            | Event::Drawing { .. } => {}
        }
    }

    /// Lets one note be heard with the sound it keeps. It takes the place of the last one that was.
    pub(crate) fn hear(&mut self, note: &Note, route: Route, ticks_per_block: f64) {
        let seconds = if crate::samples::sample_of(&note.voice).is_some() {
            LONGEST_SAMPLE_SECONDS
        } else {
            LONGEST_HEARD_SECONDS
        };
        let longest = f64::from(seconds / self.pace.block_seconds);
        let blocks = (note.length as f64 / ticks_per_block).min(longest);
        self.release(|slot| slot.press.own.is_some());
        self.leave(STOP_SECONDS, |slot| {
            slot.press.own.is_some() && slot.bodies.is_over(Engine::Sample) == Some(false)
        });
        self.start(Press {
            part: note.part,
            note: note.note,
            velocity: note.velocity,
            own: Some(note.voice),
            route,
            blocks: Some(blocks.max(1.0) as u32),
            ..Press::default()
        });
    }

    fn let_go(&mut self, part: u8, note: u8) {
        for slot in &mut self.slots {
            if slot.press.part == part {
                slot.let_go(note);
            }
        }
    }

    fn release(&mut self, matches: impl Fn(&Slot) -> bool) {
        for slot in self.slots.iter_mut().filter(|slot| matches(slot)) {
            slot.let_all_go();
        }
    }

    fn leave(&mut self, seconds: f32, matches: impl Fn(&Slot) -> bool) {
        let slots = self.slots.iter_mut();
        slots
            .filter(|slot| slot.sounding && matches(slot))
            .for_each(|slot| slot.leave(seconds));
    }

    fn part_of(&self, press: &Press) -> Option<Part> {
        let now = || self.parts.get(usize::from(press.part)).copied();
        press.own.or_else(now)
    }

    /// The voice that a synth which plays one note at a time goes on with, and whether it slides.
    fn line_of(&mut self, press: &Press) -> Option<(&mut Slot, bool)> {
        let part = self.part_of(press)?;
        let parts = self.parts;
        let of = |press: &Press| {
            let now = || parts.get(usize::from(press.part)).copied();
            press.own.or_else(now)
        };
        let engine = SOUNDS.get(usize::from(part.sound))?.engine;
        if !engine.is_alone() {
            return None;
        }
        let same = |slot: &&mut Slot| {
            slot.is_line_of(press) && of(&slot.press).is_some_and(|own| own.sound == part.sound)
        };
        let slot = self.slots.iter_mut().find(same)?;
        Some((slot, engine.slides(part.knobs)))
    }

    /// Takes a free voice, else the oldest one nobody holds, else the oldest.
    pub(crate) fn start(&mut self, press: Press) {
        self.notes += 1;
        if let Some(part) = self.part_of(&press).filter(|part| part.stops != 0) {
            self.leave(STOP_SECONDS, |slot| part.stops(slot.press.part));
        }
        let turn = Turn {
            started: self.notes,
            seed: (self.notes - self.notes_before) as u32,
        };
        let lane = if self.mixer.kick_now() == Some(press.part) {
            Lane::Kick
        } else {
            Lane::Main
        };
        if let Some((slot, slides)) = self.line_of(&press) {
            slot.follow(press, turn, slides);
            slot.lane = lane;
            return;
        }
        if let Some(slot) = self
            .slots
            .iter_mut()
            .min_by_key(|slot| (slot.sounding, slot.held, slot.started))
        {
            slot.under = Under::default();
            slot.begin(press, turn);
            slot.lane = lane;
        }
    }

    /// Adds the next block to `mix`, without a song to keep time with, and without a mix of its own.
    pub fn render(&mut self, mix: &mut [f32; BLOCK]) {
        let mut lanes = Lanes::default();
        self.render_at(None, Levels::default(), &mut lanes);
        for ((out, [x, _]), [kick, _]) in mix.iter_mut().zip(lanes.main).zip(lanes.kick) {
            *out += x + kick;
        }
    }

    /// Adds the next block to its lanes, while the song is here, if there is one.
    pub(crate) fn render_at(&mut self, clock: Option<Clock>, levels: Levels, lanes: &mut Lanes) {
        let clock = clock.unwrap_or(Clock {
            beat: None,
            beats_per_block: f64::from(self.pace.block_seconds) * STANDING_BEATS,
        });
        let stage = Stage {
            rings: &self.rings,
            instruments: self.instruments,
            samples: self.song.as_ref().map_or(&[], |song| &song.samples),
            clock,
            pace: self.pace,
        };
        let mixer = self.mixer;
        lanes.has_kick_apart = mixer.kick_now().is_some();
        for slot in self.slots.iter_mut().filter(|slot| slot.sounding) {
            let part = slot
                .press
                .own
                .or_else(|| self.parts.get(usize::from(slot.press.part)).copied());
            let Some((part, sound)) = part.and_then(|part| Some((part, sound_at(part.sound)?)))
            else {
                continue;
            };
            let (wheeled, wheels) = self.wheels;
            let is_wheeled = slot.press.own.is_none() && slot.press.part == wheeled;
            let wheels = if is_wheeled {
                wheels
            } else {
                Wheels::default()
            };
            let begins = slot.age == 0;
            let played = slot.render(part, sound, wheels, stage);
            let route = if slot.press.own.is_none() {
                slot.press.route.of_part(part.strip)
            } else {
                slot.press.route.of_sound(part.strip)
            };
            let wanted = if slot.press.is_quiet(mixer) {
                SILENCE
            } else {
                levels.gains(route)
            };
            if slot.lane == Lane::Kick && begins && part.volume > 0.0 && wanted != SILENCE {
                let hit = (slot.press.velocity / STEP_VELOCITY).min(1.0);
                lanes.hit = Some(lanes.hit.map_or(hit, |other| other.max(hit)));
            }
            let through = mixer.way_of(route);
            if begins && part.volume > 0.0 && wanted != SILENCE {
                lanes.hit(through.rig, slot.press.part, slot.press.velocity);
            }
            slot.send(
                played,
                wanted,
                (route.strip, through),
                self.pace.block_seconds,
                lanes,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plaits::{GAME_CHIP, patch};
    use mi_plaits_dsp::voice::{Modulations, Voice};

    const RATE: f32 = 48_000.0;
    const HELD: usize = 1_500;

    /// A sound as it was before there were shapes: straight from Plaits, without its rumble.
    fn plain(number: u8) -> Vec<f32> {
        let sound = &SOUNDS[usize::from(number)];
        let Engine::Plaits(plaits) = sound.engine else {
            unreachable!()
        };
        let engine = plaits.number;
        let part = Part {
            sound: number,
            knobs: sound.knobs,
            ..first_parts()[0]
        };
        let mut voice = Voice::new(BLOCK, RATE);
        voice.init();
        voice.reload_resources();
        let mut rumble = 0.0;
        (0..HELD * 2)
            .flat_map(|block| {
                let is_held = block < HELD;
                let modulations = Modulations {
                    trigger: f32::from(u8::from(is_held)),
                    level: if is_held || sound.fades { 0.8 } else { 0.0 },
                    trigger_patched: engine != GAME_CHIP,
                    level_patched: true,
                    ..Modulations::default()
                };
                let mut out = [0.0; BLOCK];
                voice.render(
                    &patch(60.0, part, engine),
                    &modulations,
                    &mut out,
                    &mut [0.0; BLOCK],
                );
                out.map(|x| {
                    let heard;
                    (heard, rumble) = high_pass(
                        rumble,
                        x,
                        RUMBLE_SECONDS,
                        BLOCK as f32 / RATE / BLOCK as f32,
                    );
                    heard * sound.engine.level()
                })
            })
            .collect()
    }

    fn played(number: u8) -> Vec<f32> {
        let mut synth = Synth::new(RATE as u32, first_parts());
        synth.apply(Event::Sound {
            part: KEYS,
            sound: number,
        });
        synth.start(Press {
            part: KEYS,
            note: 60,
            velocity: 0.8,
            blocks: Some(HELD as u32 + 1),
            ..Press::default()
        });
        (0..HELD * 2)
            .flat_map(|_| {
                let mut mix = [0.0; BLOCK];
                synth.render(&mut mix);
                mix
            })
            .collect()
    }

    /// The noise of Plaits is different every time, so sounds made of it can't be compared.
    #[test]
    fn without_a_shape_every_sound_is_as_plaits_makes_it() {
        const NOISY: [&str; 6] = ["Swarm", "Wind", "Rain", "Plucked string", "Snare", "Hi-hat"];
        for (number, sound) in (0_u8..).zip(&SOUNDS) {
            if NOISY.contains(&sound.name) || !matches!(sound.engine, Engine::Plaits(_)) {
                continue;
            }
            // Once a voice is over it is not played any more.
            let same = played(number)
                .into_iter()
                .zip(plain(number))
                .all(|(played, plain)| {
                    played.to_bits() == plain.to_bits()
                        || (played == 0.0 && plain.abs() < SILENT * 2.0)
                });
            assert!(same, "{}", sound.name);
        }
    }

    fn press(note: u8) -> Press {
        Press {
            note,
            velocity: 0.8,
            ..Press::default()
        }
    }

    /// The notes of all voices, in order.
    fn playing(synth: &Synth) -> Vec<u8> {
        let mut notes: Vec<_> = synth
            .slots
            .iter()
            .filter(|slot| slot.sounding)
            .map(|slot| slot.press.note)
            .collect();
        notes.sort_unstable();
        notes
    }

    #[test]
    fn a_new_note_takes_a_free_voice_then_one_let_go_then_the_oldest() {
        let mut synth = Synth::new(RATE as u32, first_parts());
        let full = VOICES as u8;
        (0..full).for_each(|note| synth.start(press(note)));
        assert_eq!(playing(&synth), (0..full).collect::<Vec<_>>());
        for note in [7, 5] {
            synth.apply(Event::NoteOff { part: KEYS, note });
        }
        // The older of the two that nobody holds, then the other, then the oldest of all.
        for (new, gone) in [(100, 5), (101, 7), (102, 0), (103, 1)] {
            assert!(playing(&synth).contains(&gone));
            synth.start(press(new));
            assert!(!playing(&synth).contains(&gone), "{gone}");
            assert!(playing(&synth).contains(&new));
            assert_eq!(playing(&synth).len(), VOICES);
        }
    }

    #[test]
    fn a_key_lets_go_of_its_own_note_only() {
        let held = |synth: &Synth| synth.slots.iter().filter(|slot| slot.held).count();
        let on = |part, note, velocity| Event::NoteOn {
            part,
            note,
            velocity,
        };
        let mut synth = Synth::new(RATE as u32, first_parts());
        for event in [on(0, 60, 0.8), on(0, 61, 0.8), on(1, 60, 0.8)] {
            synth.apply(event);
        }
        assert_eq!(held(&synth), 3);
        synth.apply(on(0, 60, 0.8));
        assert_eq!(held(&synth), 3, "the same key again");
        synth.apply(Event::NoteOff { part: 0, note: 60 });
        assert_eq!(held(&synth), 2);
        synth.apply(on(1, 60, 0.0));
        assert_eq!(held(&synth), 1, "no velocity is letting go");
        synth.apply(on(PARTS as u8, 60, 0.8));
        assert_eq!(held(&synth), 1, "there is no such part");
        synth.apply(Event::AllOff);
        assert_eq!(held(&synth), 0);
    }

    #[test]
    fn a_part_from_a_file_has_to_be_in_range() {
        let good = first_parts()[1];
        assert!(good.is_sound());
        let last = SOUNDS.len() as u8;
        let edge = Part {
            sound: last - 1,
            knobs: [0.0, 1.0, 0.0, 1.0],
            note: 127,
            volume: 1.0,
            ..good
        };
        assert!(edge.is_sound());
        assert!(
            !Part {
                sound: last,
                ..good
            }
            .is_sound()
        );
        assert!(!Part { note: 128, ..good }.is_sound());
        for value in [-0.01, 1.01, f32::NAN, f32::INFINITY] {
            let shape = Shape {
                cutoff: value,
                ..good.shape
            };
            let movement = Movement {
                speed: value,
                ..good.movement
            };
            assert!(
                !Part {
                    volume: value,
                    ..good
                }
                .is_sound()
            );
            assert!(!Part { shape, ..good }.is_sound());
            assert!(!Part { movement, ..good }.is_sound());
            for knob in 0..KNOBS {
                let mut part = good;
                part.knobs[knob] = value;
                assert!(!part.is_sound());
            }
        }
    }

    #[test]
    fn a_note_lets_go_by_itself_after_its_blocks() {
        let mut synth = Synth::new(RATE as u32, first_parts());
        synth.start(Press {
            blocks: Some(10),
            ..press(60)
        });
        let held = (0..100)
            .take_while(|_| {
                synth.render(&mut [0.0; BLOCK]);
                synth.slots.iter().any(|slot| slot.held)
            })
            .count();
        assert!((9..=10).contains(&held), "{held}");
    }
}
