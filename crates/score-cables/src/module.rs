use score_effects::{
    ChorusSettings, DistortionSettings, EchoSettings, FlangerSettings, GrainsSettings,
    PhaserSettings, ResonatorSettings, ReverbSettings, RotarySettings,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SvfKind {
    Low,
    Band,
    High,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SvfSettings {
    pub kind: SvfKind,
    /// Hertz, from 20 to 20,000.
    pub pitch: f32,
    /// From 0.5 to 8. At 0.7 nothing rings.
    pub ring: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LevelSettings {
    /// From 0 to 4. At 1 it changes nothing.
    pub level: f32,
    /// From -1 for all of it on the left to 1 on the right.
    pub place: f32,
}

impl Default for SvfSettings {
    fn default() -> Self {
        Self {
            kind: SvfKind::Low,
            pitch: 1_000.0,
            ring: 0.7,
        }
    }
}

impl Default for LevelSettings {
    fn default() -> Self {
        Self {
            level: 1.0,
            place: 0.0,
        }
    }
}

/// What a box is, with its settings. They are those of `score-effects`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Module {
    Echo(EchoSettings),
    Reverb(ReverbSettings),
    Grains(GrainsSettings),
    Resonator(ResonatorSettings),
    Rotary(RotarySettings),
    Chorus(ChorusSettings),
    Flanger(FlangerSettings),
    Phaser(PhaserSettings),
    Distortion(DistortionSettings),
    /// The one of Prime. That of `score-effects` will be another kind, so that a patch says which one it was made with.
    Svf(SvfSettings),
    Level(LevelSettings),
}

/// A setting that a movement can turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dial {
    Amount,
    Time,
    Repeats,
    Length,
    Brightness,
    Size,
    Wait,
    Density,
    Pitch,
    Scatter,
    Spread,
    Structure,
    Position,
    Boost,
    Speed,
    Rate,
    Depth,
    Voices,
    Stages,
    Feedback,
    Drive,
    Ring,
    Level,
    Place,
}

impl Dial {
    pub const ALL: [Self; 24] = [
        Self::Amount,
        Self::Time,
        Self::Repeats,
        Self::Length,
        Self::Brightness,
        Self::Size,
        Self::Wait,
        Self::Density,
        Self::Pitch,
        Self::Scatter,
        Self::Spread,
        Self::Structure,
        Self::Position,
        Self::Boost,
        Self::Speed,
        Self::Rate,
        Self::Depth,
        Self::Voices,
        Self::Stages,
        Self::Feedback,
        Self::Drive,
        Self::Ring,
        Self::Level,
        Self::Place,
    ];
}

/// How far a setting goes, and whether halfway is in the middle or in octaves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Range {
    pub least: f32,
    pub most: f32,
    pub is_in_octaves: bool,
}

const fn even(least: f32, most: f32) -> Range {
    Range {
        least,
        most,
        is_in_octaves: false,
    }
}

const fn octaves(least: f32, most: f32) -> Range {
    Range {
        least,
        most,
        is_in_octaves: true,
    }
}

const SHARE: Range = even(0.0, 1.0);
const FEEDBACK: Range = even(0.0, 0.95);
const RATE: Range = octaves(0.01, 50.0);

impl Range {
    /// From `base` at 0 to `toward` at 1, in octaves where the setting is heard so.
    #[must_use]
    pub fn between(self, base: f32, toward: f32, part: f32) -> f32 {
        let [base, toward] = [base, toward].map(|x| x.clamp(self.least, self.most));
        if self.is_in_octaves {
            base * (toward / base).powf(part)
        } else {
            base + (toward - base) * part
        }
    }
}

impl Module {
    fn place(&mut self, dial: Dial) -> Option<(&mut f32, Range)> {
        Some(match (self, dial) {
            (Self::Echo(s), Dial::Amount) => (&mut s.amount, SHARE),
            (Self::Echo(s), Dial::Time) => (&mut s.time, octaves(0.001, 4.0)),
            (Self::Echo(s), Dial::Repeats) => (&mut s.repeats, FEEDBACK),
            (Self::Reverb(s), Dial::Amount) => (&mut s.amount, SHARE),
            (Self::Reverb(s), Dial::Length) => (&mut s.length, octaves(0.05, 30.0)),
            (Self::Reverb(s), Dial::Brightness) => (&mut s.brightness, SHARE),
            (Self::Reverb(s), Dial::Size) => (&mut s.size, SHARE),
            (Self::Reverb(s), Dial::Wait) => (&mut s.wait, even(0.0, 0.5)),
            (Self::Grains(s), Dial::Amount) => (&mut s.amount, SHARE),
            (Self::Grains(s), Dial::Time) => (&mut s.time, octaves(0.001, 4.0)),
            (Self::Grains(s), Dial::Size) => (&mut s.size, octaves(0.005, 0.5)),
            (Self::Grains(s), Dial::Density) => (&mut s.density, octaves(0.5, 16.0)),
            (Self::Grains(s), Dial::Pitch) => (&mut s.pitch, even(-24.0, 24.0)),
            (Self::Grains(s), Dial::Scatter) => (&mut s.scatter, SHARE),
            (Self::Grains(s), Dial::Spread) => (&mut s.spread, SHARE),
            (Self::Resonator(s), Dial::Amount) => (&mut s.amount, SHARE),
            (Self::Resonator(s), Dial::Pitch) => (&mut s.pitch, octaves(20.0, 12_000.0)),
            (Self::Resonator(s), Dial::Structure) => (&mut s.structure, SHARE),
            (Self::Resonator(s), Dial::Brightness) => (&mut s.brightness, SHARE),
            (Self::Resonator(s), Dial::Length) => (&mut s.length, octaves(0.05, 30.0)),
            (Self::Resonator(s), Dial::Position) => (&mut s.position, SHARE),
            (Self::Resonator(s), Dial::Boost) => (&mut s.boost, even(0.0, 48.0)),
            (Self::Rotary(s), Dial::Amount) => (&mut s.amount, SHARE),
            (Self::Rotary(s), Dial::Speed) => (&mut s.speed, SHARE),
            (Self::Rotary(s), Dial::Depth) => (&mut s.depth, SHARE),
            (Self::Chorus(s), Dial::Amount) => (&mut s.amount, SHARE),
            (Self::Chorus(s), Dial::Rate) => (&mut s.rate, RATE),
            (Self::Chorus(s), Dial::Depth) => (&mut s.depth, SHARE),
            (Self::Chorus(s), Dial::Voices) => (&mut s.voices, even(2.0, 4.0)),
            (Self::Flanger(s), Dial::Amount) => (&mut s.amount, SHARE),
            (Self::Flanger(s), Dial::Rate) => (&mut s.rate, RATE),
            (Self::Flanger(s), Dial::Depth) => (&mut s.depth, SHARE),
            (Self::Flanger(s), Dial::Feedback) => (&mut s.feedback, FEEDBACK),
            (Self::Phaser(s), Dial::Amount) => (&mut s.amount, SHARE),
            (Self::Phaser(s), Dial::Rate) => (&mut s.rate, RATE),
            (Self::Phaser(s), Dial::Depth) => (&mut s.depth, SHARE),
            (Self::Phaser(s), Dial::Stages) => (&mut s.stages, even(2.0, 12.0)),
            (Self::Phaser(s), Dial::Feedback) => (&mut s.feedback, FEEDBACK),
            (Self::Distortion(s), Dial::Amount) => (&mut s.amount, SHARE),
            (Self::Distortion(s), Dial::Drive) => (&mut s.drive, SHARE),
            (Self::Svf(s), Dial::Pitch) => (&mut s.pitch, octaves(20.0, 20_000.0)),
            (Self::Svf(s), Dial::Ring) => (&mut s.ring, octaves(0.5, 8.0)),
            (Self::Level(s), Dial::Level) => (&mut s.level, even(0.0, 4.0)),
            (Self::Level(s), Dial::Place) => (&mut s.place, even(-1.0, 1.0)),
            _ => return None,
        })
    }

    /// How far this setting goes. Nothing if the box has no such one.
    #[must_use]
    pub fn range(mut self, dial: Dial) -> Option<Range> {
        self.place(dial).map(|(_, range)| range)
    }

    #[must_use]
    pub fn value(mut self, dial: Dial) -> Option<f32> {
        self.place(dial).map(|(value, _)| *value)
    }

    /// The same box with one setting turned. A setting it does not have changes nothing, and neither does what is not a
    /// number.
    #[must_use]
    pub fn with(mut self, dial: Dial, to: f32) -> Self {
        if let Some((value, range)) = self.place(dial)
            && !to.is_nan()
        {
            *value = to.clamp(range.least, range.most);
        }
        self
    }

    /// With every setting where it can be. What is not a number becomes the least.
    pub(crate) fn in_range(mut self) -> Self {
        for dial in Dial::ALL {
            if let Some((value, range)) = self.place(dial) {
                *value = if value.is_nan() {
                    range.least
                } else {
                    value.clamp(range.least, range.most)
                };
            }
        }
        self
    }

    /// Part of the way from where the setting is toward another value.
    pub(crate) fn moved(mut self, dial: Dial, toward: f32, part: f32) -> Self {
        if let Some((value, range)) = self.place(dial) {
            *value = range.between(*value, toward, part.clamp(0.0, 1.0));
        }
        self
    }

    pub(crate) fn is_same_kind(&self, other: &Self) -> bool {
        std::mem::discriminant(self) == std::mem::discriminant(other)
    }
}
