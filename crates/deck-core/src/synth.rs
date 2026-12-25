use crate::sounds::SOUNDS;
use mi_plaits_dsp::voice::{Modulations, Patch, Voice};
use serde::{Deserialize, Serialize};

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
const GAME_CHIP: usize = 7;
const SILENT: f32 = 1e-4;
/// How long a voice is quiet before it counts as over.
const QUIET_SECONDS: f32 = 0.05;
/// A held note can start slowly, so it is given this long to be heard.
const SLOW_START_SECONDS: f32 = 1.0;

/// What the keys or one pad play.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Part {
    pub sound: u8,
    pub knobs: [f32; KNOBS],
    /// The note a pad plays. The keys choose their own.
    pub note: u8,
    pub volume: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Event {
    NoteOn { part: u8, note: u8, velocity: f32 },
    NoteOff { part: u8, note: u8 },
    Sound { part: u8, sound: u8 },
    Knob { part: u8, knob: u8, value: f32 },
    Volume { part: u8, value: f32 },
    AllOff,
}

impl Event {
    /// Whether it changes how a part sounds, and not what is played.
    pub fn is_setting(self) -> bool {
        matches!(
            self,
            Self::Sound { .. } | Self::Knob { .. } | Self::Volume { .. }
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
    };
    [
        part(0, 60, None),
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
        Event::NoteOn { .. } | Event::NoteOff { .. } | Event::AllOff => {}
    }
    parts
}

struct Slot {
    voice: Box<Voice<'static>>,
    part: u8,
    note: u8,
    velocity: f32,
    /// How the part sounded when the note was recorded. Other notes follow their part.
    own: Option<Part>,
    held: bool,
    /// Blocks until the note lets go by itself.
    left: Option<u32>,
    sounding: bool,
    /// Lets go of the trigger for one block, so that a voice that is taken over starts again.
    restart: bool,
    started: u64,
    age: u32,
    quiet: u32,
    /// Only for the game chip, which does not end by itself.
    fade: f32,
}

/// Plays notes. Makes all its voices at the start.
pub struct Synth {
    slots: Vec<Slot>,
    parts: [Part; PARTS],
    notes: u64,
    blocks_per_second: f32,
}

impl Synth {
    pub fn new(sample_rate: u32, parts: [Part; PARTS]) -> Self {
        let rate = sample_rate as f32;
        let slots = (0..VOICES)
            .map(|_| {
                let mut voice = Box::new(Voice::new(BLOCK, rate));
                voice.init();
                // The engine that is chosen first is not loaded otherwise.
                voice.reload_resources();
                Slot {
                    voice,
                    part: 0,
                    note: 0,
                    velocity: 0.0,
                    own: None,
                    held: false,
                    left: None,
                    sounding: false,
                    restart: false,
                    started: 0,
                    age: 0,
                    quiet: 0,
                    fade: 1.0,
                }
            })
            .collect();
        Self {
            slots,
            parts,
            notes: 0,
            blocks_per_second: rate / BLOCK as f32,
        }
    }

    pub fn set_parts(&mut self, parts: [Part; PARTS]) {
        self.parts = parts;
    }

    pub fn is_silent(&self) -> bool {
        self.slots.iter().all(|slot| !slot.sounding)
    }

    pub fn apply(&mut self, event: Event) {
        self.parts = changed(self.parts, event);
        match event {
            Event::NoteOn {
                part,
                note,
                velocity,
            } if usize::from(part) < PARTS && velocity > 0.0 => {
                self.release(|slot| slot.part == part && slot.note == note);
                self.start(part, note, velocity.min(1.0), None, None);
            }
            Event::NoteOn { part, note, .. } | Event::NoteOff { part, note } => {
                self.release(|slot| slot.part == part && slot.note == note);
            }
            Event::AllOff => self.release(|_| true),
            Event::Sound { .. } | Event::Knob { .. } | Event::Volume { .. } => {}
        }
    }

    /// Plays a note that lets go by itself after a number of blocks.
    pub(crate) fn play_for(
        &mut self,
        part: u8,
        note: u8,
        velocity: f32,
        own: Option<Part>,
        blocks: u32,
    ) {
        self.start(part, note, velocity, own, Some(blocks));
    }

    fn release(&mut self, matches: impl Fn(&Slot) -> bool) {
        for slot in self.slots.iter_mut().filter(|slot| matches(slot)) {
            slot.held = false;
        }
    }

    /// Takes a free voice, else the oldest one nobody holds, else the oldest.
    fn start(&mut self, part: u8, note: u8, velocity: f32, own: Option<Part>, left: Option<u32>) {
        self.notes += 1;
        let started = self.notes;
        if let Some(slot) = self
            .slots
            .iter_mut()
            .min_by_key(|slot| (slot.sounding, slot.held, slot.started))
        {
            slot.restart = slot.sounding;
            slot.part = part;
            slot.note = note;
            slot.velocity = velocity;
            slot.own = own;
            slot.held = true;
            slot.left = left;
            slot.sounding = true;
            slot.started = started;
            slot.age = 0;
            slot.quiet = 0;
            slot.fade = 1.0;
        }
    }

    /// Adds the next block to `mix`.
    pub fn render(&mut self, mix: &mut [f32; BLOCK]) {
        let quiet_for = (QUIET_SECONDS * self.blocks_per_second) as u32;
        let slow_start = (SLOW_START_SECONDS * self.blocks_per_second) as u32;
        let parts = &self.parts;
        for slot in self.slots.iter_mut().filter(|slot| slot.sounding) {
            let Some(part) = slot
                .own
                .or_else(|| parts.get(usize::from(slot.part)).copied())
            else {
                continue;
            };
            if let Some(left) = &mut slot.left {
                *left = left.saturating_sub(1);
                slot.held &= *left > 0;
            }
            let Some(sound) = SOUNDS.get(usize::from(part.sound)) else {
                continue;
            };
            let on = slot.held && !slot.restart;
            slot.restart = false;
            let [harmonics, timbre, morph, decay] = part.knobs;
            let patch = Patch {
                note: f32::from(slot.note),
                harmonics,
                timbre,
                morph,
                decay,
                engine: sound.engine,
                ..Patch::default()
            };
            let modulations = Modulations {
                trigger: f32::from(u8::from(on)),
                level: if slot.held || sound.fades {
                    slot.velocity
                } else {
                    0.0
                },
                trigger_patched: true,
                // Keeps the game chip from adding an envelope of its own. It gets `fade` instead.
                timbre_patched: sound.engine == GAME_CHIP,
                level_patched: true,
                ..Modulations::default()
            };
            let mut out = [0.0; BLOCK];
            let mut aux = [0.0; BLOCK];
            slot.voice.render(&patch, &modulations, &mut out, &mut aux);

            if sound.engine == GAME_CHIP && !slot.held {
                slot.fade *= 0.99;
            }
            for x in &mut out {
                *x *= slot.fade;
            }
            let volume = part.volume / FIRST_VOLUME;
            let loudest = out.iter().fold(0.0_f32, |top, x| top.max(x.abs()));
            slot.age = slot.age.saturating_add(1);
            slot.quiet = if loudest < SILENT { slot.quiet + 1 } else { 0 };
            slot.sounding = slot.quiet < quiet_for || (slot.held && slot.age < slow_start);
            for (mixed, x) in mix.iter_mut().zip(out) {
                *mixed += if x.is_finite() { x * volume } else { 0.0 };
            }
        }
    }
}
