//! A loop that is kept apart from its song, to go on with it in another one.

use crate::mixer::has;
use crate::rig::taken;
use crate::song::{BAR, Layer, Song};
use crate::strip::{Strip, Through};
use crate::synth::PARTS;
use crate::when::When;
use std::mem::take;

const BEAT: &str = "Beat";

/// Sends a layer, each of its notes and the sound that waits in it through other effects. What `to` needs goes from one to the next.
fn sent_on<T>(layer: Layer, first: T, to: impl Fn(T, Through) -> (T, Through)) -> (T, Layer) {
    let (first, through) = to(first, layer.strip.through);
    let strip = Strip {
        through,
        ..layer.strip
    };
    let (first, sound) = match layer.sound {
        Some(mut sound) => {
            let (next, through) = to(first, sound.strip.through);
            sound.strip.through = through;
            (next, Some(sound))
        }
        None => (first, None),
    };
    let none = Vec::with_capacity(layer.notes.len());
    let (last, notes) =
        layer
            .notes
            .into_iter()
            .fold((first, none), |(now, mut notes), mut note| {
                let (next, through) = to(now, note.voice.strip.through);
                note.voice.strip.through = through;
                notes.push(note);
                (next, notes)
            });
    let layer = Layer {
        notes,
        sound,
        strip,
        ..layer
    };
    (last, layer)
}

impl Song {
    /// A layer of the open part by itself, with its sounds, and what it is called. Without a layer it is the
    /// beat. What is empty can't be kept.
    pub fn kept(&self, layer: Option<usize>) -> Option<(String, Self)> {
        let (name, bars, mut layer) = match layer {
            Some(at) => {
                let layer = self.layers.get(at)?;
                let sounds: Vec<_> = layer.sounds(&self.samples).into_iter().collect();
                let bars = u8::try_from(self.round_of(at) / BAR).ok()?;
                (sounds.join(", "), bars, layer.clone())
            }
            None => (BEAT.into(), 1, self.beat_as_layer()),
        };
        // In the other song it is in another group.
        let group = self.mixer.way_of_group(layer.output.group);
        layer.strip.through = layer.strip.through.or(group);
        let (rigs, layer) = sent_on(layer, Vec::new(), |rigs, through| {
            taken(&self.rigs, rigs, through)
        });
        let song = Self {
            tempo: self.tempo,
            bars,
            rigs,
            layers: vec![Layer {
                id: 0,
                muted: false,
                when: When::Always,
                bars: None,
                output: Self::default().mix.keys,
                together: None,
                ..layer
            }],
            samples: self.samples.clone(),
            ..Self::default()
        }
        .with_needed_samples();
        (!song.is_empty()).then_some((name, song))
    }

    /// The beat as notes that have their sounds with them, because another song has other pads.
    fn beat_as_layer(&self) -> Layer {
        Layer {
            notes: (0..PARTS as u8)
                .filter(|part| !has(self.mixer.off, *part))
                .flat_map(|part| self.beat_of(part))
                .collect(),
            volume: self.beat.volume,
            output: self.mix.beat,
            ..Layer::default()
        }
    }

    /// With a kept loop as one more layer of the open part. It goes where the piano keys go, and round by
    /// itself when it is not as long as the part.
    pub fn with_kept(self, mut kept: Self) -> Option<Self> {
        let layer = take(&mut kept.layers).into_iter().next()?;
        let (mut song, layer) = sent_on(layer, self, |song, through| {
            song.with_rig_of(&kept.rigs, through)
        });
        song.layers.push(Layer {
            output: song.mix.keys,
            bars: (kept.bars != song.bars).then_some(kept.bars),
            ..layer
        });
        Some(song.with_samples(&kept.samples))
    }

    /// Only a kept loop, as it would sound in this song: with its speed, its swing and its effects, and round by
    /// itself.
    pub fn only_kept(&self, kept: Self) -> Option<Self> {
        let empty = Self {
            tempo: self.tempo,
            swing: self.swing,
            bars: kept.bars,
            parts: self.parts.clone(),
            effects: self.effects,
            easy: self.easy,
            mix: self.mix,
            mixer: self.mixer,
            rigs: self.rigs.clone(),
            ..Self::default()
        };
        empty.with_kept(kept)
    }
}
