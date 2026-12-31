//! The two things for the left hand on a keyboard: the pitch, which springs back, and Mod. They change what is
//! played by hand on the keys, while it sounds. The notes of the song stay as they are.

use crate::movement::is_of_pitch;
use crate::sounds::Sound;
use crate::synth::Part;
use prime_signal::low_pass;

/// How far the pitch can be bent, in notes. It is an octave.
const MOST_NOTES: f32 = 12.0;
/// How quickly a voice follows them. At once would crackle.
const BEND_SECONDS: f32 = 0.005;
const MOD_SECONDS: f32 = 0.02;
const NOTHING: f32 = 1e-4;
/// A filter from here on is as good as open, so Mod moves something else.
const OPEN: f32 = 0.9;
/// From here on more brightness is hardly heard, so Mod moves something else too.
const BRIGHT: f32 = 0.6;
/// Just below open, because an open filter is taken out.
const ALMOST_OPEN: f32 = 0.999;
/// How much the pitch wobbles at most when Mod begins it: a little more than half a note.
const WOBBLE: f32 = 0.35;
/// How much further a wobble of the pitch goes that the sound has already.
const MORE_WOBBLE: f32 = 0.25;

/// Where both of them are. At the start nothing is changed.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Wheels {
    /// How many notes the pitch is moved.
    pub bend: f32,
    /// From 0 to 1.
    pub mods: f32,
}

impl Wheels {
    /// Where a voice is after the next block. A new note begins right there.
    pub fn toward(self, wanted: Self, begins: bool, block_seconds: f32) -> Self {
        let near = |now: f32, wanted: f32, seconds: f32| {
            let next = low_pass(now, wanted, seconds, block_seconds);
            if begins || (next - wanted).abs() < NOTHING {
                wanted
            } else {
                next
            }
        };
        Self {
            bend: near(self.bend, wanted.bend, BEND_SECONDS),
            mods: near(self.mods, wanted.mods, MOD_SECONDS),
        }
    }

    /// The part as Mod makes it: more of its own movement, else brighter, else with a wobble of the pitch.
    pub fn modded(self, mut part: Part, sound: &Sound) -> Part {
        if self.mods <= 0.0 {
            return part;
        }
        let up = |value: &mut f32, most: f32| *value += (most - *value).max(0.0) * self.mods;
        let has_movement = part.movement.amount > 0.0;
        let bright = sound
            .brightness()
            .filter(|knob| part.knobs.get(*knob).is_some_and(|now| *now < BRIGHT));
        if has_movement {
            let most = if is_of_pitch(part.movement, sound) {
                (part.movement.amount + MORE_WOBBLE).min(1.0)
            } else {
                1.0
            };
            up(&mut part.movement.amount, most);
        } else if part.shape.cutoff < OPEN {
            up(&mut part.shape.cutoff, ALMOST_OPEN);
        } else if let Some(knob) = bright.and_then(|knob| part.knobs.get_mut(knob)) {
            up(knob, 1.0);
        } else {
            let most = if is_of_pitch(part.movement, sound) {
                WOBBLE
            } else {
                1.0
            };
            up(&mut part.movement.amount, most);
        }
        part
    }
}

/// Both of them, as somebody moves them.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Hand {
    now: Wheels,
    /// It was set back while somebody still bends. What comes until they let go would make the pitch jump.
    waits: bool,
    /// Which way they bent then.
    was: f32,
}

impl Hand {
    pub fn now(self) -> Wheels {
        self.now
    }

    pub fn bend(&mut self, notes: f32) {
        if !notes.is_finite() {
            return;
        }
        self.waits &= notes * self.was > 0.0;
        if !self.waits {
            self.now.bend = notes.clamp(-MOST_NOTES, MOST_NOTES);
        }
    }

    pub fn modulate(&mut self, how: f32) {
        if how.is_finite() {
            self.now.mods = how.clamp(0.0, 1.0);
        }
    }

    /// Back to where nothing is changed.
    pub fn rest(&mut self) {
        if self.now.bend != 0.0 {
            self.waits = true;
            self.was = self.now.bend;
        }
        self.now = Wheels::default();
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp)]
mod tests {
    use super::*;
    use crate::sounds::SOUNDS;
    use crate::synth::first_parts;
    use deck_song::{Movement, Shape};

    const BLOCK_SECONDS: f32 = 0.000_25;

    fn full(part: Part) -> Part {
        let mods = 1.0;
        let wheels = Wheels { bend: 0.0, mods };
        wheels.modded(part, &SOUNDS[usize::from(part.sound)])
    }

    /// Every sound as it is when somebody picks it.
    fn plain() -> impl Iterator<Item = (&'static Sound, Part)> {
        (0_u8..).zip(&SOUNDS).map(|(number, sound)| {
            let part = Part {
                sound: number,
                knobs: sound.knobs,
                ..first_parts()[0]
            };
            (sound, part)
        })
    }

    #[test]
    fn a_voice_gets_there_smoothly_and_then_it_is_there_exactly() {
        let mut now = Wheels::default();
        let wanted = Wheels {
            bend: 2.0,
            mods: 1.0,
        };
        for (to, from) in [(wanted, now), (Wheels::default(), wanted)] {
            for _ in 0..1_000 {
                let next = now.toward(to, false, BLOCK_SECONDS);
                assert!((next.bend - now.bend).abs() < 0.11, "{next:?} {from:?}");
                assert!((next.mods - now.mods).abs() < 0.02, "{next:?} {from:?}");
                now = next;
            }
            assert_eq!(now, to);
        }
        assert_eq!(now.toward(wanted, true, BLOCK_SECONDS), wanted);
    }

    #[test]
    fn mod_does_something_to_every_sound_and_nothing_at_rest() {
        for (sound, part) in plain() {
            assert_eq!(Wheels::default().modded(part, sound), part);
            assert_ne!(full(part), part, "{}", sound.name);
            assert!(full(part).is_sound(), "{}", sound.name);
        }
    }

    #[test]
    fn mod_takes_the_movement_first_then_the_filter_then_the_brightness_then_a_wobble() {
        let mut all = plain().filter_map(|(sound, part)| Some((sound.brightness()?, part)));
        let (knob, part) = all.next().unwrap();
        let mut bright = part;
        bright.knobs[knob] = 1.0;
        let mut dark = part;
        dark.knobs[knob] = 0.2;
        let closed = Part {
            shape: Shape {
                cutoff: 0.3,
                ..part.shape
            },
            ..dark
        };
        let moving = Part {
            movement: Movement {
                what: 0.99,
                amount: 0.2,
                ..Movement::default()
            },
            ..closed
        };
        let same =
            |a: Part, b: Part| (a.movement, a.shape, a.knobs) == (b.movement, b.shape, b.knobs);
        let mut wanted = moving;
        wanted.movement.amount = 1.0;
        assert!(same(full(moving), wanted));
        let mut wanted = closed;
        wanted.shape.cutoff = ALMOST_OPEN;
        assert!(same(full(closed), wanted));
        let mut wanted = dark;
        wanted.knobs[knob] = 1.0;
        assert!(same(full(dark), wanted));
        let mut wanted = bright;
        wanted.movement.amount = WOBBLE;
        assert!(same(full(bright), wanted));
        // A wobble that is there already does not become a siren.
        let mut wobbling = bright;
        wobbling.movement.amount = 0.3;
        assert_eq!(full(wobbling).movement.amount, 0.3 + MORE_WOBBLE);
    }

    #[test]
    fn after_a_rest_it_waits_until_somebody_lets_go() {
        for way in [1.0, -1.0] {
            let mut hand = Hand::default();
            hand.bend(2.0 * way);
            hand.modulate(0.5);
            hand.rest();
            assert_eq!(hand.now(), Wheels::default());
            hand.bend(1.5 * way);
            assert_eq!(hand.now().bend, 0.0);
            // A second rest does not forget that it waits.
            hand.rest();
            hand.bend(1.0 * way);
            assert_eq!(hand.now().bend, 0.0);
            hand.bend(0.0);
            hand.bend(1.0 * way);
            assert_eq!(hand.now().bend, way);
            hand.rest();
            // It went past the middle without stopping there.
            hand.bend(-0.5 * way);
            assert_eq!(hand.now().bend, -0.5 * way);
            // Mod can stay where it is, so nobody has to let go of it.
            hand.modulate(0.6);
            assert_eq!(hand.now().mods, 0.6);
        }
    }

    #[test]
    fn at_rest_nothing_has_to_be_let_go() {
        let mut hand = Hand::default();
        hand.rest();
        hand.bend(1.0);
        assert_eq!(hand.now().bend, 1.0);
        for wrong in [f32::NAN, f32::INFINITY] {
            hand.bend(wrong);
            hand.modulate(wrong);
        }
        assert_eq!(
            hand.now(),
            Wheels {
                bend: 1.0,
                mods: 0.0
            }
        );
        hand.bend(99.0);
        hand.modulate(99.0);
        assert_eq!(
            hand.now(),
            Wheels {
                bend: MOST_NOTES,
                mods: 1.0
            }
        );
    }
}
