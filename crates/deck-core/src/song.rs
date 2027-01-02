use crate::easy::{Easy, NOTES};
use crate::effects::{EffectDial, Effects};
use crate::extra::{Extra, Special};
use crate::hits::Hit;
use crate::line::{Line, Point};
use crate::mix::{
    LOUDEST, Level, Mix, MixDial, Output, Route, Source, Speakers, as_made, is_as_made, is_first,
};
use crate::mixer::{Mixer, MixerDial};
use crate::notes::NoteChange;
use crate::pull::Pull;
use crate::rig::{RIGS, Rig, RigChange, Sent};
use crate::sample::Sample;
use crate::section_name::SectionName;
use crate::sections::{Arrange, Place, Round, Section};
use crate::sounds::{is_from_before, is_of_the_second_lot};
use crate::span::SpanChange;
use crate::split::Together;
use crate::strip::{Strip, StripDial, Through};
use crate::sweep::{Sweep, SweepDial};
use crate::swing::Swing;
use crate::synth::{PARTS, Part, first_parts};
use crate::take::Take;
use crate::when::When;
use serde::{Deserialize, Serialize};
use std::ops::RangeInclusive;

/// Time in a song is counted in ticks, so that it follows the tempo.
pub const STEP: i64 = 240;
pub const STEPS: usize = 16;
pub const BEAT: i64 = STEP * 4;
pub const BAR: i64 = BEAT * 4;

pub(crate) const MAX_BARS: u8 = 8;
const TEMPOS: (f32, f32) = (40.0, 240.0);

/// A note that was played into a layer. It keeps its sound, so later layers can use another one.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Note {
    pub at: i64,
    pub length: i64,
    pub part: u8,
    pub note: u8,
    pub velocity: f32,
    pub voice: Part,
    /// What it has beyond that. Most notes have nothing.
    #[serde(default, skip_serializing_if = "is_first")]
    pub extra: Extra,
}

impl Note {
    pub(crate) fn is_sound(&self) -> bool {
        self.length > 0
            && self.at >= 0
            && self.note < NOTES
            && usize::from(self.part) < PARTS
            && (0.0..=1.0).contains(&self.velocity)
            && self.voice.is_sound()
            && self.extra.is_sound()
    }
}

/// A note of the song that begins now, from a step or a layer.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Due {
    pub part: u8,
    pub note: u8,
    pub velocity: f32,
    /// The sound it was recorded with.
    pub own: Option<Part>,
    /// Ticks.
    pub length: i64,
    pub route: Route,
    /// Which layer it is from. A step of the beat has none.
    pub layer: Option<usize>,
    /// The first of the layers that were one with that before it was split, or itself.
    pub line: Option<usize>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Layer {
    /// Which layer it is in the places where its part is different. Without any there is no need for one.
    #[serde(default, skip_serializing_if = "is_first")]
    pub id: u32,
    pub muted: bool,
    /// From 0 to 2. At 1 it is as loud as it was made.
    #[serde(default = "as_made", skip_serializing_if = "is_as_made")]
    pub volume: f32,
    pub notes: Vec<Note>,
    /// What its first note plays, while it has none. Without this that is the sound of the piano.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sound: Option<Part>,
    /// What the microphone heard.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub take: Option<Take>,
    /// What the theremin plays. No two of them at the same moment.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lines: Vec<Line>,
    /// Songs from before there were groups have the usual one.
    #[serde(default, skip_serializing_if = "is_first")]
    pub output: Output,
    /// After how many bars it begins again. Nothing when it goes round with its part.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bars: Option<u8>,
    /// In which bars it is heard while it is on.
    #[serde(default, skip_serializing_if = "is_first")]
    pub when: When,
    /// A knob that the song turns by itself. Such a layer has nothing else, and always bars of its own, which can
    /// be more than its part has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sweep: Option<Sweep>,
    /// What the mixer does to it, beside what it does to its sounds.
    #[serde(default, skip_serializing_if = "is_first")]
    pub strip: Strip,
    /// Which other layers it was one with before that was split, when they need it to be heard as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub together: Option<Together>,
}

impl Default for Layer {
    fn default() -> Self {
        Self {
            id: 0,
            muted: false,
            volume: as_made(),
            notes: Vec::new(),
            sound: None,
            take: None,
            lines: Vec::new(),
            output: Output::default(),
            bars: None,
            when: When::default(),
            sweep: None,
            strip: Strip::default(),
            together: None,
        }
    }
}

impl Layer {
    /// Gets ready for a note of this sound, which a hand plays from these speakers, and says how the note is written.
    /// A layer has one side for all of its notes. As soon as one of them has a place of its own, every note says where
    /// it is, because both would add up. What the theremin plays can't say it, so its layer stays as it is.
    #[must_use]
    pub fn placed_for(mut self, mut voice: Part, speakers: Speakers) -> (Self, Part) {
        let is_placed = voice.strip.is_placed();
        let has_placed = self.notes.iter().any(|note| note.voice.strip.is_placed());
        let says_places = self.lines.is_empty() && (is_placed || has_placed);
        if !says_places {
            return (self, voice);
        }
        let side = std::mem::take(&mut self.output.speakers);
        for note in &mut self.notes {
            note.voice.strip = note.voice.strip.heard_from(side);
        }
        if !is_placed {
            voice.strip = voice.strip.heard_from(speakers);
        }
        (self, voice)
    }

    pub(crate) fn level(&self) -> Level {
        Level {
            muted: self.muted,
            volume: self.volume,
            when: self.when,
        }
    }

    pub(crate) fn set_level(&mut self, level: Level) {
        self.muted = level.muted;
        self.volume = level.volume;
        self.when = level.when;
    }

    pub(crate) fn route(&self) -> Route {
        Route {
            output: self.output,
            volume: self.volume,
            strip: self.strip,
        }
    }

    /// How long it is before it begins again, in ticks. It is never longer than its part.
    pub(crate) fn round(&self, part: i64) -> i64 {
        let own = self.bars.map(|bars| i64::from(bars.max(1)) * BAR);
        own.map_or(part, |own| own.min(part))
    }

    /// Where it is itself when its part is at this moment. It begins again with every round of the part.
    pub(crate) fn moment(&self, tick: i64, part: i64) -> i64 {
        tick % self.round(part)
    }

    /// With bars of its own a note ends where the next round has it again.
    pub(crate) fn heard_length(&self, length: i64, part: i64) -> i64 {
        self.bars.map_or(length, |_| length.min(self.round(part)))
    }

    /// Without its lines between two moments of the part, in every round.
    fn erased(self, (from, to): (i64, i64), part: i64) -> Self {
        let round = self.round(part);
        if self.bars.is_none() {
            return self.without(&(from..=to));
        }
        let begins = (0..).map(|nth| nth * round).take_while(|at| *at < part);
        begins
            .map(|begin| ((from - begin).max(0), (to - begin).min(round)))
            .filter(|(from, to)| from < to)
            .fold(self, |layer, (from, to)| layer.without(&(from..=to)))
    }

    /// Changes its notes. When none is left, it keeps the sound that they had, or the first of more.
    pub(crate) fn with_notes(&mut self, change: impl FnOnce(&mut Vec<Note>)) {
        let sound = self.voices().next().copied();
        change(&mut self.notes);
        self.sound = sound.filter(|_| self.is_silent());
    }

    pub(crate) fn voices(&self) -> impl Iterator<Item = &Part> {
        self.notes.iter().map(|note| &note.voice).chain(&self.sound)
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.is_silent() && self.sweep.is_none()
    }

    /// Whether it waits for a first note with the sound that the piano has then.
    pub fn waits_for_piano(&self) -> bool {
        self.is_empty() && self.sound.is_none()
    }

    /// Whether nothing of it is heard by itself. A move is not.
    pub(crate) fn is_silent(&self) -> bool {
        self.notes.is_empty() && self.take.is_none() && self.lines.is_empty()
    }

    /// Whether it is only for the theremin, so that another line can go in it.
    fn is_drawing(&self) -> bool {
        let has_only_lines = !self.lines.is_empty() && self.notes.is_empty() && self.take.is_none();
        let is_usual = self.bars.is_none() && self.when == When::Always;
        !self.muted && is_usual && has_only_lines
    }

    fn without(self, part: &RangeInclusive<i64>) -> Self {
        Self {
            lines: self
                .lines
                .iter()
                .flat_map(|line| line.without(part))
                .collect(),
            ..self
        }
    }

    /// With another line, which takes the place of what was there at the same moments.
    #[must_use]
    pub fn with_line(self, line: Line) -> Self {
        let rest = self.without(&line.span());
        Self {
            lines: rest.lines.into_iter().chain([line]).collect(),
            ..rest
        }
    }
}

/// A loop: a pattern of steps for every part, with played layers on top. A longer song has more of
/// them, and this one is open.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Song {
    /// Beats per minute.
    pub tempo: f32,
    /// How late every second step is heard. It moves no note in the song.
    #[serde(default, skip_serializing_if = "is_first")]
    pub swing: Swing,
    pub bars: u8,
    pub parts: Vec<Part>,
    /// The note of every step of every part. The pattern is one bar and repeats.
    pub steps: Vec<[Option<u8>; STEPS]>,
    /// The notes of the pattern that are not on one of these steps.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub between: Vec<Hit>,
    /// Which steps of the pattern have more than their note.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub special: Vec<Special>,
    pub layers: Vec<Layer>,
    /// Songs from before there were effects have none.
    #[serde(default)]
    pub effects: Effects,
    /// How the piano keys are played. Songs from before there was help with that have none.
    #[serde(default)]
    pub easy: Easy,
    /// The groups of sounds. In songs from before there were any, everything is at full.
    #[serde(default, skip_serializing_if = "is_first")]
    pub mix: Mix,
    /// The mixer. In songs from before there was one it does nothing.
    #[serde(default, skip_serializing_if = "is_first")]
    pub mixer: Mixer,
    /// Effects made of boxes. A sound says which one it goes through.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rigs: Vec<Rig>,
    /// Whether the beat of the open part is heard, and how loud.
    #[serde(default, skip_serializing_if = "is_first")]
    pub beat: Level,
    /// The name of the part that is open.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<SectionName>,
    /// The part that the open one is, except for what is different in its only place.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub of: Option<usize>,
    /// The parts in front of the open one, and those behind it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub before: Vec<Section>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub after: Vec<Section>,
    /// How the whole song goes. Empty while it is only one loop.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub order: Vec<Place>,
    /// Every sample that is played in it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub samples: Vec<Sample>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Change {
    Tempo {
        tempo: f32,
    },
    /// How late every second step is heard, from 0 to 1.
    Swing {
        amount: f32,
    },
    Bars {
        bars: u8,
    },
    Step {
        part: u8,
        step: u8,
        note: Option<u8>,
    },
    /// The same at a moment of the bar, in ticks, which can be between two of the 16 steps.
    Hit {
        part: u8,
        #[cfg_attr(feature = "types", ts(type = "number"))]
        at: i64,
        note: Option<u8>,
    },
    /// Turns a layer of the open part off or on, or its beat when there is no layer.
    Mute {
        layer: Option<usize>,
        muted: bool,
    },
    /// Turns a layer of the open part on, or its beat when there is no layer, but only in some bars.
    When {
        layer: Option<usize>,
        when: When,
    },
    /// Makes a layer of the open part softer or louder, or its beat when there is no layer. From 0 to 2.
    Loudness {
        layer: Option<usize>,
        volume: f32,
    },
    Voice {
        layer: usize,
        voice: Part,
        knob: Option<u8>,
    },
    /// Lets a layer of the open part go round after this many bars, or with its part.
    Round {
        layer: usize,
        bars: Option<u8>,
    },
    /// Lets the song turn a knob of a layer of the open part from here to there, or of its beat when there is no
    /// layer. It gets there at the end of the part, and takes this many bars.
    Sweep {
        layer: Option<usize>,
        dial: SweepDial,
        from: f32,
        to: f32,
        bars: u8,
    },
    /// Turns the layers of all other parts that sound the same off or on too, and makes them as loud. Without
    /// a layer it is for the beats.
    LevelEverywhere {
        layer: Option<usize>,
    },
    Effect {
        dial: EffectDial,
        value: f32,
    },
    /// Moves a slider of the mixer for a layer of the open part.
    Strip {
        layer: usize,
        dial: StripDial,
        value: f32,
    },
    /// Turns the layers of all other parts that sound the same off or on too, makes them as loud, and moves their
    /// sliders of the mixer to the same places.
    StripEverywhere {
        layer: usize,
    },
    /// Turns the keys or a pad off or on, in the beat and by hand.
    Off {
        part: u8,
        off: bool,
    },
    /// Moves a slider of the mixer for the whole song.
    Mixer {
        dial: MixerDial,
        value: f32,
    },
    /// Changes one of the effects of the song. The first one is 0.
    Rig {
        rig: u8,
        how: RigChange,
    },
    /// Changes the effect that something goes through. It gets one of its own when it has none.
    Effects {
        what: Sent,
        how: RigChange,
    },
    /// Sends something through an effect of the song.
    Through {
        what: Sent,
        to: Through,
    },
    /// Lets everything step back when the kick is hit, or not. The pad that is the kick is kept from then on.
    MakeRoom {
        on: bool,
    },
    /// Says which pad is the kick.
    Kick {
        part: u8,
    },
    /// Moves one of the sliders of the groups.
    Mix {
        dial: MixDial,
        value: f32,
    },
    /// Puts a sound in another group, or lets it come from another speaker.
    Output {
        source: Source,
        output: Output,
    },
    /// Takes away what the theremin plays in this part of the loop, in ticks.
    Erase {
        #[cfg_attr(feature = "types", ts(type = "number"))]
        from: i64,
        #[cfg_attr(feature = "types", ts(type = "number"))]
        to: i64,
    },
    /// Takes away everything the theremin plays.
    ClearLines,
    Easy {
        easy: Easy,
    },
    /// Adds a layer without anything in it, unless there is one already that can be heard. It goes where
    /// the piano keys go, because its notes are written with them.
    NewLayer,
    /// Puts a layer in the open part that waits for notes with this sound.
    NewSound {
        voice: Part,
    },
    /// Takes a layer of the open part away, with everything in it.
    RemoveLayer {
        layer: usize,
    },
    /// Changes one note, or adds one or takes one away.
    Note {
        how: NoteChange,
    },
    /// Changes many notes at once.
    Notes {
        how: SpanChange,
    },
    /// Lets the notes of a layer of the open part begin on the nearest steps, or nearer to them. What the
    /// microphone recorded and what the theremin plays stays.
    Pull {
        layer: usize,
        pull: Pull,
    },
    /// Gives every sound in a layer of the open part a layer of its own.
    Split {
        layer: usize,
    },
    /// Changes the parts of the song, or their order.
    Arrange {
        how: Arrange,
    },
    /// Takes away everything that is played, in all parts.
    Clear,
}

impl Change {
    /// Whether it turns something that is in the song already, so that more of it can be one change.
    pub fn is_turn(self, song: &Song) -> bool {
        match self {
            Self::Note { how } => how.is_turn(song),
            Self::Swing { .. }
            | Self::Loudness { .. }
            | Self::Strip { .. }
            | Self::When { .. }
            | Self::Round { .. }
            | Self::Voice { .. }
            | Self::Arrange {
                how: Arrange::Ending { .. },
            }
            | Self::Through { .. } => true,
            Self::Rig { how, .. } | Self::Effects { how, .. } => how.is_turn(),
            Self::Notes { how } => {
                matches!(how, SpanChange::Higher { .. } | SpanChange::Louder { .. })
            }
            _ => false,
        }
    }

    /// Whether both turn the same thing of the same notes further.
    pub fn goes_on_from(self, last: Self) -> bool {
        match (self, last) {
            (Self::Note { how }, Self::Note { how: before }) => how.goes_on_from(before),
            (Self::Notes { how }, Self::Notes { how: before }) => how.goes_on_from(before),
            (Self::Loudness { layer, .. }, Self::Loudness { layer: before, .. })
            | (Self::When { layer, .. }, Self::When { layer: before, .. }) => layer == before,
            (Self::Round { layer, .. }, Self::Round { layer: before, .. }) => layer == before,
            (
                Self::Voice { layer, knob, .. },
                Self::Voice {
                    layer: other,
                    knob: before,
                    ..
                },
            ) => (layer, knob) == (other, before),
            (
                Self::Arrange {
                    how: Arrange::Ending { place, .. },
                },
                Self::Arrange {
                    how: Arrange::Ending { place: before, .. },
                },
            ) => place == before,
            (
                Self::Strip { layer, dial, .. },
                Self::Strip {
                    layer: other,
                    dial: before,
                    ..
                },
            ) => (layer, dial) == (other, before),
            (
                Self::Rig { rig, how },
                Self::Rig {
                    rig: other,
                    how: before,
                },
            ) => rig == other && how.goes_on_from(before),
            (
                Self::Effects { what, how },
                Self::Effects {
                    what: other,
                    how: before,
                },
            ) => what == other && how.goes_on_from(before),
            (
                Self::Through { what, to },
                Self::Through {
                    what: other,
                    to: before,
                },
            ) => what == other && to.rig == before.rig,
            (Self::Swing { .. }, Self::Swing { .. }) => true,
            _ => false,
        }
    }
}

impl Default for Song {
    fn default() -> Self {
        Self {
            tempo: 100.0,
            swing: Swing::default(),
            bars: 2,
            parts: first_parts().to_vec(),
            steps: vec![[None; STEPS]; PARTS],
            between: Vec::new(),
            special: Vec::new(),
            layers: Vec::new(),
            effects: Effects::default(),
            easy: Easy::default(),
            mix: Mix::default(),
            mixer: Mixer::default(),
            rigs: Vec::new(),
            beat: Level::default(),
            name: None,
            of: None,
            before: Vec::new(),
            after: Vec::new(),
            order: Vec::new(),
            samples: Vec::new(),
        }
    }
}

impl Song {
    /// Whether every layer and every beat is as loud as it was made, and no beat is off.
    pub fn has_first_levels(&self) -> bool {
        self.rounds().all(Round::has_first_levels)
    }

    /// Whether everything is played with a sound that the versions before our own synths have too.
    pub fn has_first_sounds(&self) -> bool {
        self.sounds().all(is_from_before)
    }

    /// Whether anything is played with a sound that came after our first synths.
    pub fn has_second_lot(&self) -> bool {
        self.sounds().any(is_of_the_second_lot)
    }

    /// Whether a layer keeps a sound for its first note.
    pub fn has_waiting_sounds(&self) -> bool {
        self.all_layers().any(|layer| layer.sound.is_some())
    }

    /// Whether somebody typed the name of a part.
    pub fn has_own_names(&self) -> bool {
        self.sections()
            .any(|(name, _)| matches!(name, Some(SectionName::Own(_))))
    }

    fn sounds(&self) -> impl Iterator<Item = u8> {
        let voices = self.all_layers().flat_map(Layer::voices);
        self.parts.iter().chain(voices).map(|part| part.sound)
    }

    /// Whether any layer goes round by itself.
    pub fn has_rounds(&self) -> bool {
        self.all_layers().any(|layer| layer.bars.is_some())
    }

    pub fn has_swing(&self) -> bool {
        self.swing.amount() > 0.0
    }

    /// Of the open part, in ticks.
    pub fn length(&self) -> i64 {
        self.open_round().length()
    }

    /// Whether nothing would be heard, also when there are layers that wait for a first note.
    pub fn is_empty(&self) -> bool {
        self.rounds().all(Round::is_empty)
    }

    pub(crate) fn first(&self) -> [Part; PARTS] {
        self.parts
            .as_slice()
            .try_into()
            .unwrap_or_else(|_| first_parts())
    }

    /// Whether anything in its sound file comes from only one side.
    pub fn has_sides(&self) -> bool {
        let is_aside = |strip: Strip| strip.side() != 0.0;
        let notes = self.all_layers().flat_map(|layer| &layer.notes);
        let sounds = self.parts.iter().chain(notes.map(|note| &note.voice));
        let layers = self.all_layers().map(|layer| layer.output);
        layers
            .chain([self.mix.beat])
            .any(|output| output.speakers != Speakers::Both)
            || self.all_layers().any(|layer| is_aside(layer.strip))
            || sounds.map(|part| part.strip).any(is_aside)
    }

    /// Whether everything is in its first group and place, with the sliders where they begin.
    pub fn has_first_mix(&self) -> bool {
        is_first(&self.mix) && self.all_layers().all(|layer| is_first(&layer.output))
    }

    /// How loud a layer of the open part is, or its beat when there is no layer.
    pub(crate) fn level(&self, layer: Option<usize>) -> Option<Level> {
        layer.map_or(Some(self.beat), |at| self.layers.get(at).map(Layer::level))
    }

    fn with_level(&mut self, layer: Option<usize>, change: impl Fn(Level) -> Level) {
        match layer.map(|at| self.layers.get_mut(at)) {
            None => self.beat = change(self.beat),
            Some(Some(layer)) => layer.set_level(change(layer.level())),
            Some(None) => {}
        }
    }

    /// How long a layer of the open part is before it begins again, in ticks. A layer that is not there has
    /// the length of the part. In a move there is no time for a note.
    pub(crate) fn round_of(&self, layer: usize) -> i64 {
        let part = self.length();
        self.layers.get(layer).map_or(part, |layer| {
            layer.sweep.as_ref().map_or(layer.round(part), |_| 0)
        })
    }

    fn is_sweep(&self, layer: usize) -> bool {
        let layer = self.layers.get(layer);
        layer.is_some_and(|layer| layer.sweep.is_some())
    }

    fn output_of(&mut self, source: Source) -> Option<&mut Output> {
        match source {
            Source::Beat => Some(&mut self.mix.beat),
            Source::Keys => Some(&mut self.mix.keys),
            Source::Theremin => Some(&mut self.mix.theremin),
            Source::Layer { layer } => self.layers.get_mut(layer).map(|layer| &mut layer.output),
        }
    }

    fn sent(mut self, source: Source, output: Output) -> Self {
        if let Source::Layer { layer } = source
            && let Some(layer) = self.layers.get_mut(layer)
            && layer.output.speakers != output.speakers
        {
            layer.strip.place = Strip::default().place;
        }
        if let Some(place) = self.output_of(source) {
            *place = output;
        }
        self
    }

    /// After how many bars a layer begins again. A slow move always says how long it is, and can be longer than its
    /// part.
    fn with_round(mut self, layer: usize, bars: Option<u8>) -> Self {
        let bars = if self.is_sweep(layer) {
            let longest = self.longest_sweep();
            Some(bars.unwrap_or(longest).clamp(1, longest))
        } else {
            bars.map(|bars| bars.max(1))
                .filter(|bars| *bars < self.bars)
        };
        if let Some(layer) = self.layers.get_mut(layer) {
            layer.bars = bars;
        }
        self
    }

    /// With a layer for the first notes of this sound. One for the piano is only added when none waits yet.
    fn with_new_layer(mut self, sound: Option<Part>) -> Self {
        let waits = |it: &Layer| !it.muted && it.waits_for_piano();
        if sound.is_some() || !self.layers.iter().any(waits) {
            self.layers.push(Layer {
                output: self.mix.keys,
                sound,
                ..Layer::default()
            });
        }
        self
    }

    #[must_use]
    pub fn changed(mut self, change: Change) -> Self {
        match change {
            Change::Tempo { tempo } if tempo.is_finite() => {
                self.tempo = tempo.clamp(TEMPOS.0, TEMPOS.1);
            }
            Change::Swing { amount } => self.swing = Swing::new(amount).unwrap_or(self.swing),
            Change::Bars { bars } => self.bars = bars.clamp(1, MAX_BARS),
            Change::Step { part, step, note } => return self.with_step(part, step, note),
            Change::Hit { part, at, note } => return self.with_hit(part, at, note),
            Change::Mute { layer, muted } => {
                self.with_level(layer, |level| Level { muted, ..level });
            }
            Change::When { layer, when } => {
                self.with_level(layer, |level| Level {
                    muted: false,
                    when,
                    ..level
                });
            }
            Change::Loudness { layer, volume } if volume.is_finite() => {
                let volume = volume.clamp(0.0, LOUDEST);
                self.with_level(layer, |level| Level { volume, ..level });
            }
            Change::Voice { layer, voice, knob } if voice.is_sound() => {
                if let Some(layer) = self.layers.get_mut(layer) {
                    layer.give(&voice, knob);
                }
            }
            Change::Round { layer, bars } => return self.with_round(layer, bars),
            Change::Sweep {
                layer,
                dial,
                from,
                to,
                bars,
            } => return self.swept((layer, dial), (from, to), bars),
            Change::LevelEverywhere { layer } => return self.with_level_everywhere(layer),
            Change::Effect { dial, value } => self.effects = self.effects.with(dial, value),
            Change::Mix { dial, value } => self.mix.levels = self.mix.levels.with(dial, value),
            Change::Rig { .. } | Change::Effects { .. } | Change::Through { .. } => {
                return self.rigged(change);
            }
            Change::Strip { .. }
            | Change::StripEverywhere { .. }
            | Change::Off { .. }
            | Change::Mixer { .. }
            | Change::MakeRoom { .. }
            | Change::Kick { .. } => return self.mixed(change),
            Change::Output { source, output } => return self.sent(source, output),
            Change::Erase { from, to } => {
                let part = self.length();
                let span = (from.min(to), from.max(to));
                return self.with_lines(|layer| layer.erased(span, part));
            }
            Change::ClearLines => {
                return self.with_lines(|layer| Layer {
                    lines: Vec::new(),
                    ..layer
                });
            }
            Change::Easy { easy } => self.easy = easy.kept(),
            Change::NewLayer => return self.with_new_layer(None),
            Change::NewSound { voice } if voice.is_sound() => {
                return self.with_new_layer(Some(voice));
            }
            Change::RemoveLayer { layer } if layer < self.layers.len() => {
                self.layers.remove(layer);
            }
            Change::Tempo { .. }
            | Change::Loudness { .. }
            | Change::Voice { .. }
            | Change::NewSound { .. }
            | Change::RemoveLayer { .. } => {}
            Change::Note { how } => return self.with_note(how),
            Change::Notes { how } => return self.with_span(how),
            Change::Pull { layer, pull } => return self.pulled(layer, pull),
            Change::Split { layer } => return self.split(layer),
            Change::Arrange { how } => return self.arranged(how),
            Change::Clear => {
                return Self {
                    tempo: self.tempo,
                    bars: self.bars,
                    parts: self.parts,
                    effects: self.effects,
                    easy: self.easy,
                    mix: self.mix,
                    mixer: self.mixer,
                    rigs: self.rigs,
                    samples: self.samples,
                    ..Self::default()
                };
            }
        }
        self
    }

    fn with_step(mut self, part: u8, step: u8, note: Option<u8>) -> Self {
        let steps = self.steps.get_mut(usize::from(part));
        if let Some(place) = steps.and_then(|steps| steps.get_mut(usize::from(step))) {
            *place = note.filter(|note| *note < NOTES);
            if place.is_none() {
                let at = i64::from(step) * STEP;
                self.special.retain(|it| (it.part, it.at) != (part, at));
            }
        }
        self
    }

    /// Changes the lines of every layer that can be heard. A layer that has nothing left goes away.
    fn with_lines(self, change: impl Fn(Layer) -> Layer) -> Self {
        let layers = self.layers.into_iter().filter_map(|layer| {
            if layer.muted || layer.lines.is_empty() {
                return Some(layer);
            }
            Some(change(layer)).filter(|layer| !layer.is_empty())
        });
        Self {
            layers: layers.collect(),
            ..self
        }
    }

    /// With a line that was drawn. All of them share a layer, unless that one is turned off.
    pub fn drawn(&self, stroke: &[Point]) -> Option<Self> {
        let line = Line::drawn(stroke, self.length())?;
        let mut layers = self.layers.clone();
        let layer = match layers.iter().rposition(Layer::is_drawing) {
            Some(at) => layers.remove(at),
            None => Layer {
                output: self.mix.theremin,
                ..Layer::default()
            },
        };
        // The newest drawing is heard, so its layer goes on top.
        layers.push(layer.with_line(line));
        Some(Self {
            layers,
            ..self.clone()
        })
    }

    /// Whether a song from a file can be played.
    pub fn is_sound(&self) -> bool {
        (TEMPOS.0..=TEMPOS.1).contains(&self.tempo)
            && self.swing.is_sound()
            && self.parts.len() == PARTS
            && self.effects.is_sound()
            && self.parts.iter().all(Part::is_sound)
            && self.easy.is_sound()
            && self.mix.is_sound()
            && self.mixer.is_sound()
            && self.rigs.len() <= RIGS
            && self.has_sound_sections()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sections::STEP_LENGTH;

    fn note(at: i64, note: u8) -> Note {
        Note {
            at,
            length: 100,
            part: 3,
            note,
            velocity: 0.5,
            voice: first_parts()[3],
            extra: Extra::default(),
        }
    }

    fn due(song: &Song, tick: i64) -> Vec<(u8, u8, i64)> {
        song.open_round()
            .due(tick, Output::default())
            .map(|due| (due.part, due.note, due.length))
            .collect()
    }

    fn line(from: i64, to: i64, pitch: f32) -> Line {
        let point = |at| Point {
            at,
            pitch,
            volume: 0.5,
        };
        Line::drawn(&[point(from), point(to)], BAR).unwrap()
    }

    fn pitch_at(song: &Song, tick: i64) -> Option<f32> {
        song.open_round()
            .hand_at(tick as f64)
            .map(|(hand, _)| hand.pitch)
    }

    #[test]
    fn where_two_lines_meet_the_last_one_that_is_on_counts() {
        let layers = [line(0, 2 * BEAT, 60.0), line(BEAT, 3 * BEAT, 72.0)];
        let song = Song {
            layers: layers.map(|line| Layer::default().with_line(line)).to_vec(),
            ..Song::default()
        };
        let heard = |song: &Song| [0, 1, 2, 3].map(|beat| pitch_at(song, beat * BEAT + STEP));
        assert_eq!(heard(&song), [Some(60.0), Some(72.0), Some(72.0), None]);
        let muted = song.changed(Change::Mute {
            layer: Some(1),
            muted: true,
        });
        assert_eq!(heard(&muted), [Some(60.0), Some(60.0), None, None]);
    }

    #[test]
    fn erasing_and_clearing_lines_keep_the_notes_beside_them() {
        let song = Song {
            layers: vec![
                Layer {
                    notes: vec![note(0, 60)],
                    ..Layer::default().with_line(line(0, BEAT, 60.0))
                },
                Layer::default().with_line(line(0, BEAT, 72.0)),
            ],
            ..Song::default()
        };
        for change in [Change::Erase { from: 0, to: BAR }, Change::ClearLines] {
            let left = song.clone().changed(change);
            assert_eq!(left.layers.len(), 1);
            assert_eq!(left.layers[0].notes, [note(0, 60)]);
            assert_eq!(left.layers[0].lines, []);
        }
    }

    #[test]
    fn a_drawing_never_goes_into_a_layer_with_notes() {
        let song = Song {
            layers: vec![
                Layer::default().with_line(line(0, BEAT, 60.0)),
                Layer {
                    notes: vec![note(0, 60)],
                    ..Layer::default().with_line(line(0, BEAT, 72.0))
                },
            ],
            ..Song::default()
        };
        assert_eq!(pitch_at(&song, 0), Some(72.0));
        let song = song.drawn(line(0, STEP, 64.0).points()).unwrap();
        assert_eq!(song.layers.len(), 2);
        assert_eq!(song.layers[0].notes.len(), 1);
        assert_eq!(pitch_at(&song, 0), Some(64.0));
        assert_eq!(pitch_at(&song, 2 * STEP), Some(60.0));
        assert_eq!(song.drawn(&[]), None);
    }

    #[test]
    fn a_song_with_something_broken_is_refused() {
        let with = |layer| Song {
            layers: vec![Layer::default(), layer],
            ..Song::default()
        };
        let noted = |note| {
            with(Layer {
                notes: vec![note],
                ..Layer::default()
            })
        };
        let first = Song::default;
        let good = note(0, 60);
        assert!(first().is_sound() && noted(good).is_sound());
        let broken_line = Line::unchecked(line(0, BEAT, 60.0).points().iter().rev().copied());
        let mut steps = first().steps;
        steps[2][3] = Some(NOTES);
        let broken = [
            with(Layer {
                lines: vec![line(0, BEAT, 60.0), broken_line],
                ..Layer::default()
            }),
            noted(Note { at: -1, ..good }),
            noted(Note { length: 0, ..good }),
            noted(Note {
                note: NOTES,
                ..good
            }),
            noted(Note {
                part: PARTS as u8,
                ..good
            }),
            noted(Note {
                velocity: 1.1,
                ..good
            }),
            Song {
                tempo: f32::NAN,
                ..first()
            },
            Song {
                tempo: 39.0,
                ..first()
            },
            Song { bars: 0, ..first() },
            Song {
                bars: MAX_BARS + 1,
                ..first()
            },
            Song {
                parts: vec![],
                ..first()
            },
            Song {
                steps: vec![],
                ..first()
            },
            Song { steps, ..first() },
        ];
        for (at, song) in broken.iter().enumerate() {
            assert!(!song.is_sound(), "number {at}");
        }
    }

    #[test]
    fn steps_and_layers_begin_together_and_steps_repeat_every_bar() {
        let song = Song {
            layers: vec![
                Layer {
                    muted: false,
                    notes: vec![note(STEP, 70), note(STEP + 1, 71)],
                    ..Layer::default()
                },
                Layer {
                    muted: true,
                    notes: vec![note(STEP, 72)],
                    ..Layer::default()
                },
            ],
            ..Song::default().changed(Change::Step {
                part: 1,
                step: 1,
                note: Some(33),
            })
        };
        assert_eq!(due(&song, STEP), [(1, 33, STEP_LENGTH), (3, 70, 100)]);
        assert_eq!(due(&song, STEP + 1), [(3, 71, 100)]);
        assert_eq!(due(&song, BAR + STEP), [(1, 33, STEP_LENGTH)]);
        assert_eq!(due(&song, 0), []);
    }
}
