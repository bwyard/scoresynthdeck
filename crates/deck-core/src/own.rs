//! Plays the synths of our own, from `deck-synths`.

use crate::dials::{Dial, List, between, picks};
use crate::family::{Ask, Engine};
use crate::sounds::Sound;
use crate::synth::BLOCK;
use deck_synths::{Kind, Note, Voice};

const fn own(kind: Kind) -> Sound {
    let sound = kind.sound();
    Sound {
        name: sound.name,
        about: sound.about,
        knobs: sound.knobs,
        engine: Engine::Own(kind),
        fades: false,
    }
}

/// Brings all of them to the loudness of the others.
pub(crate) const LEVEL: f32 = 1.5;

/// A song knows them by their place, so a new one goes at the end.
pub(crate) const BY_US: [Sound; 6] = [
    own(Kind::BigMono),
    own(Kind::WarmPoly),
    own(Kind::PocketChip),
    own(Kind::LittleMono),
    own(Kind::RoyalPoly),
    own(Kind::BeepBoxFm),
];

pub(crate) fn dial(kind: Kind, knob: usize) -> Option<Dial> {
    let dial = kind.sound().dials.get(knob)?;
    let [low, high] = dial.ends;
    Some(if dial.choices.is_empty() {
        between(dial.name, low, high)
    } else {
        picks(dial.name, List::Words(dial.choices))
    })
}

fn hz(note: f32) -> f32 {
    440.0 * ((note - 69.0) / 12.0).exp2()
}

/// One voice, which can become every kind.
#[derive(Debug)]
pub(crate) struct OwnBody {
    /// Only gone while it is worked on.
    voice: Option<Voice>,
    /// What it plays, or nothing when another family does.
    playing: Option<Kind>,
    note: u8,
}

impl OwnBody {
    pub fn new(rate: f32) -> Self {
        Self {
            voice: Some(Voice::new(rate)),
            playing: None,
            note: 0,
        }
    }

    pub fn is_playing(&self) -> bool {
        self.playing.is_some()
    }

    pub fn stop(&mut self) {
        if self.playing.take().is_some() {
            self.voice = self.voice.take().map(Voice::cut);
        }
    }

    /// Makes it as good as new. A new note does not slide from the last one.
    pub fn clear(&mut self) {
        self.stop();
        self.note = 0;
    }

    /// The next block, and whether another note began in it.
    pub fn block(&mut self, kind: Kind, ask: &Ask) -> ([f32; BLOCK], bool) {
        let mut out = [0.0; BLOCK];
        let is_held = ask.lasting > 0.0;
        let begins = ask.begins || (is_held && self.playing != Some(kind));
        let glide = kind.glide_seconds(ask.part.knobs);
        let note = Note {
            hz: hz(f32::from(ask.note)),
            velocity: ask.velocity,
            glide: if ask.follows { glide } else { 0.0 },
            seed: ask.seed,
        };
        let slides = !begins && ask.note != self.note;
        self.note = ask.note;
        self.playing = Some(kind);
        self.voice = self.voice.take().map(|voice| {
            let voice = if begins {
                voice.start(kind, note)
            } else if slides {
                voice.slide_to(Note { glide, ..note })
            } else {
                voice
            };
            let voice = if is_held { voice } else { voice.release() };
            voice.bent(ask.notes).render(ask.part.knobs, &mut out)
        });
        (out, begins)
    }
}
