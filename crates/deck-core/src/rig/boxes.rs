//! The kinds of boxes in an effect: what can be set in each, what it takes, and how a new one is.

use score_cables::effects::{
    ChorusSettings, Curve, DistortionSettings, EchoSettings, FlangerSettings, GrainsSettings,
    PhaserSettings, ResonatorSettings, ReverbSettings, RotarySettings,
};
use score_cables::{Dial, LevelSettings, Module, SvfKind, SvfSettings};
use serde::{Deserialize, Serialize};

/// Settings by their names, in the order in which the page shows them.
pub(super) const DIALS: [(Dial, &str); 24] = [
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

pub(super) fn dial(at: u8) -> Option<Dial> {
    DIALS.get(usize::from(at)).map(|(dial, _)| *dial)
}

pub(super) fn named(name: &str) -> Option<Dial> {
    let found = DIALS.iter().find(|(_, own)| *own == name);
    found.map(|(dial, _)| *dial)
}

pub(super) fn name_of(dial: Dial) -> &'static str {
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

    pub(super) fn of(module: &Module) -> Self {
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
    pub(super) fn fresh(self) -> Module {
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
    pub(super) fn points(self) -> u16 {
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
    pub(super) fn most(self) -> u8 {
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

pub(super) fn choice_of(module: &Module) -> u8 {
    let at = match module {
        Module::Svf(settings) => FILTERS.iter().position(|own| *own == settings.kind),
        Module::Distortion(settings) => CURVES.iter().position(|own| *own == settings.curve),
        Module::Grains(settings) => Some(settings.freeze.into()),
        _ => None,
    };
    at.unwrap_or(0) as u8
}

pub(super) fn chosen(module: Module, choice: u8) -> Module {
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

#[cfg(test)]
mod tests {
    use super::*;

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
