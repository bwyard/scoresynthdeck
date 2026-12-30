//! Plays the instruments of Score.
//!
//! An instrument takes memory while it is set up, which the sound thread can't do. So every setting that a knob can
//! reach is set up once, before anything plays, and a note only picks one.

use crate::dials::Dial;
use crate::family::Engine;
use crate::fm::STRETCH;
use crate::shape::{glide, left};
use crate::sounds::SOUNDS;
use crate::synth::{BLOCK, KNOBS};
use prime_osc::note_to_freq;
use prime_signal::{low_pass_coefficient, low_pass_step};
use score_voices::{Instrument, Key, Knobs, LiveNote, Setting};
use std::f32::consts::TAU;
use std::sync::LazyLock;

/// How many places a knob has whose setting can't change during a note. Every place of one is set up with every place
/// of the others, so three such knobs in a sound need fewer. A pitch gets the most, because a step in it is heard first.
/// The number never changes later: a saved song has where the knob is, and would sound different.
pub(crate) const PLACES: usize = 24;
/// Seconds that a held sound takes to fade after its key, from Quickly to Slowly.
const FADES: (f32, f32) = (0.05, 4.0);
/// What is left of a sound that counts as gone.
const GONE: f32 = 1e-4;
/// How often a vibrato goes up and down in a second, and the seconds until it is all there. A hand does about that.
const VIBRATO: (f32, f32) = (5.5, 0.3);
/// The key above which a filter goes up with the keys. Below it a bass sounds as its instrument has it.
const FOLLOWS_FROM: f32 = 60.0;
/// How far a wobble closes the filter, in octaves.
const WOBBLE: f32 = 3.0;

/// What a knob moves in a note, also while it sounds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Live {
    /// In octaves from where the instrument has it.
    Filter,
    /// These are times what the instrument has.
    Resonance,
    Bending,
    Detune,
    Drive,
    Air,
    /// From where the instrument has it.
    Position,
}

/// What a knob turns, and how far it goes.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Turns {
    Live(Live, f32, f32),
    /// The filter, for an instrument where that stays in one place whatever the key is. Above [`FOLLOWS_FROM`] it goes up
    /// with the key, or high notes would be over as soon as it has closed.
    Following(f32, f32),
    /// A setting that counts from the next note on. It grows by equal shares, or in equal steps when it starts at 0.
    Setting(&'static str, f32, f32),
    /// One of a list, from the next note on.
    Pick(&'static str, &'static [&'static str]),
    /// How hard the key seems to be hit. It is as loud as before.
    Hardness(f32, f32),
    /// The rest is made here, for what an instrument of Score does not have.
    ///
    /// A gentle filter behind it, in octaves above the key.
    Tone(f32, f32),
    /// How far the pitch goes up and down, in notes. It begins at nothing.
    Vibrato(f32),
    /// How often the filter closes in a second.
    Wobble(f32, f32),
    /// Seconds until it is as loud as it gets.
    Swell(f32, f32),
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Knob {
    pub dial: Dial,
    pub turns: Turns,
    /// Only for a setting.
    pub places: usize,
}

/// How a sound is made from one of the instruments of Score.
#[derive(Debug)]
pub(crate) struct Recipe {
    pub instrument: &'static str,
    /// What differs from the instrument as it comes.
    pub settings: &'static [(&'static str, Setting<'static>)],
    /// Three of them for a held sound, so that the fourth is how it fades.
    pub knobs: &'static [Knob],
    /// Makes it about as loud as the other sounds.
    pub level: f32,
}

/// Equal shares sound like equal steps, but there are none from 0.
fn between((low, high): (f32, f32), value: f32) -> f32 {
    if low > 0.0 {
        low * (high / low).powf(value)
    } else {
        low + (high - low) * value
    }
}

fn moved(what: Live, value: f32, mut knobs: Knobs) -> Knobs {
    let place = match what {
        Live::Filter => &mut knobs.filter,
        Live::Resonance => &mut knobs.resonance,
        Live::Bending => &mut knobs.index,
        Live::Detune => &mut knobs.detune,
        Live::Drive => &mut knobs.drive,
        Live::Air => &mut knobs.air,
        Live::Position => &mut knobs.position,
    };
    *place = value;
    knobs
}

impl Knob {
    /// The same knob with another number of places.
    pub const fn in_places(self, places: usize) -> Self {
        Self { places, ..self }
    }

    /// How many instruments are set up for it.
    fn count(self) -> usize {
        match self.turns {
            Turns::Setting(..) => self.places,
            Turns::Pick(_, choices) => choices.len(),
            _ => 1,
        }
    }

    fn place(self, value: f32) -> usize {
        let last = self.count() - 1;
        let place = match self.turns {
            Turns::Pick(_, choices) => (value * STRETCH * choices.len() as f32) as usize,
            _ => (value * last as f32).round() as usize,
        };
        place.min(last)
    }

    fn setting(self, place: usize) -> Option<(&'static str, Setting<'static>)> {
        match self.turns {
            Turns::Setting(name, low, high) => {
                let value = place as f32 / (self.places - 1) as f32;
                Some((name, between((low, high), value).into()))
            }
            Turns::Pick(name, choices) => choices.get(place).map(|choice| (name, (*choice).into())),
            _ => None,
        }
    }
}

impl Recipe {
    fn count(&self) -> usize {
        self.knobs.iter().map(|knob| knob.count()).product()
    }

    /// Every knob with where it is, from 0 to 1.
    fn turned<'a>(&'a self, knobs: &'a [f32; KNOBS]) -> impl Iterator<Item = (Turns, f32)> {
        let both = self.knobs.iter().zip(knobs);
        both.map(|(knob, value)| (knob.turns, *value))
    }

    /// Which of the instruments that are set up these knobs ask for.
    fn number(&self, knobs: &[f32; KNOBS]) -> usize {
        let both = self.knobs.iter().zip(knobs);
        both.rev().fold(0, |number, (knob, value)| {
            number * knob.count() + knob.place(*value)
        })
    }

    fn set_up(&self, number: usize) -> Option<Instrument> {
        let mut settings: Vec<(&str, Setting)> = self.settings.to_vec();
        self.knobs.iter().fold(number, |rest, knob| {
            settings.extend(knob.setting(rest % knob.count()));
            rest / knob.count()
        });
        Instrument::named(self.instrument, &settings).ok()
    }

    /// What moves during a note, for a pitch that is so many notes away from its key.
    fn live(&self, knobs: &[f32; KNOBS], note: u8, notes: f32) -> Knobs {
        let above = (f32::from(note) + notes - FOLLOWS_FROM).max(0.0) / 12.0;
        let still = Knobs {
            pitch: notes,
            ..Knobs::default()
        };
        self.turned(knobs)
            .fold(still, |live, (turns, value)| match turns {
                Turns::Live(what, low, high) => moved(what, low + (high - low) * value, live),
                Turns::Following(low, high) => {
                    moved(Live::Filter, low + (high - low) * value + above, live)
                }
                _ => live,
            })
    }

    fn hardness(&self, knobs: &[f32; KNOBS]) -> f32 {
        let hardness = self.turned(knobs).find_map(|(turns, value)| match turns {
            Turns::Hardness(low, high) => Some(between((low, high), value)),
            _ => None,
        });
        hardness.unwrap_or(1.0)
    }

    fn hand(&self, knobs: &[f32; KNOBS]) -> Hand {
        self.turned(knobs)
            .fold(Hand::default(), |hand, (turns, value)| match turns {
                Turns::Tone(low, high) => Hand {
                    tone: Some(low + (high - low) * value),
                    ..hand
                },
                Turns::Vibrato(most) => Hand {
                    vibrato: most * value * value,
                    ..hand
                },
                Turns::Wobble(slow, fast) => Hand {
                    wobble: Some(between((slow, fast), value)),
                    ..hand
                },
                Turns::Swell(quick, slow) => Hand {
                    swell: between((quick, slow), value),
                    ..hand
                },
                _ => hand,
            })
    }
}

/// What the knobs ask for that is made here and not by Score.
#[derive(Clone, Copy, Debug, Default)]
struct Hand {
    tone: Option<f32>,
    vibrato: f32,
    wobble: Option<f32>,
    /// It is there at once when this is 0.
    swell: f32,
}

/// Where a note is in all of that.
#[derive(Clone, Copy, Debug, Default)]
struct Moving {
    seconds: f32,
    /// Of the vibrato or the wobble, in turns.
    turn: f32,
    /// How much of its loudness is there.
    swelled: f32,
    /// What came out of the gentle filter last.
    filtered: f32,
}

impl Moving {
    fn swayed(self, hand: Hand, live: Knobs) -> Knobs {
        let there = (self.seconds / VIBRATO.1).min(1.0);
        let closed = f32::midpoint(1.0, -(TAU * self.turn).cos());
        Knobs {
            pitch: live.pitch + hand.vibrato * there * (TAU * self.turn).sin(),
            filter: live.filter - hand.wobble.map_or(0.0, |_| WOBBLE * closed),
            ..live
        }
    }

    /// One block later.
    fn next(self, hand: Hand, seconds: f32) -> Self {
        Self {
            seconds: self.seconds + seconds,
            turn: (self.turn + seconds * hand.wobble.unwrap_or(VIBRATO.0)).fract(),
            swelled: if hand.swell > 0.0 {
                (self.swelled + seconds / hand.swell).min(1.0)
            } else {
                1.0
            },
            ..self
        }
    }
}

/// Seconds until a held sound is gone after its key is let go.
pub(crate) fn fade_seconds([.., fade]: [f32; KNOBS]) -> f32 {
    between(FADES, fade)
}

fn hz(note: u8) -> f32 {
    note_to_freq(f32::from(note))
}

/// Every instrument that a knob can ask for, in the order of `SOUNDS`.
#[derive(Debug)]
pub(crate) struct Instruments(Vec<Vec<Option<Instrument>>>);

static INSTRUMENTS: LazyLock<Instruments> = LazyLock::new(|| {
    let of = |engine: &Engine| match engine {
        Engine::Score(recipe) => (0..recipe.count()).map(|at| recipe.set_up(at)).collect(),
        _ => Vec::new(),
    };
    Instruments(SOUNDS.iter().map(|sound| of(&sound.engine)).collect())
});

impl Instruments {
    /// Sets them up the first time, so it has to be called before anything plays.
    pub fn ready() -> &'static Self {
        &INSTRUMENTS
    }

    fn get(&self, sound: u8, number: usize) -> Option<&Instrument> {
        self.0.get(usize::from(sound))?.get(number)?.as_ref()
    }
}

/// What one voice plays now.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Played {
    pub sound: u8,
    pub recipe: &'static Recipe,
    pub knobs: [f32; KNOBS],
    pub note: u8,
    /// How far its pitch is moved.
    pub notes: f32,
    pub velocity: f32,
    /// Seconds that it takes to go after its key, which never ends for a drum.
    pub fade: f32,
    /// For what is a little different in every hit. The same one gives the same samples.
    pub seed: u32,
}

/// A note of Score in a voice of the deck. It has room for every instrument, so that a new note takes no memory.
#[derive(Debug, Default)]
pub(crate) struct ScoreNote {
    note: Option<LiveNote>,
    /// Which sound it is, or was until it was over.
    sound: Option<u8>,
    /// Makes up for how hard it seems to be hit.
    gain: f32,
    /// What is left of it since its key was let go.
    left: f32,
    moving: Moving,
}

impl ScoreNote {
    pub fn is_playing(&self) -> bool {
        self.note.is_some()
    }

    pub fn is_of(&self, sound: u8) -> bool {
        self.sound == Some(sound)
    }

    pub fn stop(&mut self) {
        *self = Self::default();
    }

    pub fn start(&mut self, instruments: &Instruments, played: &Played, sample_rate: f32) {
        let Played {
            sound,
            recipe,
            knobs,
            ..
        } = played;
        let hardness = recipe.hardness(knobs);
        let key = Key {
            hz: Some(hz(played.note)),
            velocity: played.velocity * hardness,
            seed: played.seed,
        };
        let instrument = instruments.get(*sound, recipe.number(knobs));
        let live = recipe.live(knobs, played.note, played.notes);
        *self = Self {
            note: instrument.map(|one| LiveNote::start(one, key, live, sample_rate)),
            sound: Some(*sound),
            gain: 1.0 / hardness,
            left: 1.0,
            moving: Moving::default(),
        };
    }

    /// The next block. A drum goes on by itself, and the others fade once they are let go.
    pub fn next(&mut self, played: &Played, is_held: bool, block_seconds: f32) -> [f32; BLOCK] {
        let mut out = [0.0; BLOCK];
        let Some(note) = &mut self.note else {
            return out;
        };
        let hand = played.recipe.hand(&played.knobs);
        let live = played.recipe.live(&played.knobs, played.note, played.notes);
        note.turn(self.moving.swayed(hand, live));
        let after = self.moving.next(hand, block_seconds);
        let begins = if hand.swell > 0.0 {
            self.moving.swelled
        } else {
            1.0
        };
        let before = self.left * begins;
        if !is_held {
            self.left *= left(block_seconds, played.fade);
        }
        for (x, faded) in out.iter_mut().zip(glide(before, self.left * after.swelled)) {
            let [left, right] = note.step();
            *x = f32::midpoint(left, right) * faded * self.gain;
        }
        self.moving = after;
        if let Some(octaves) = hand.tone {
            let cutoff = hz(played.note) * (octaves + played.notes / 12.0).exp2();
            let share = low_pass_coefficient(1.0 / (TAU * cutoff), block_seconds / BLOCK as f32);
            for x in &mut out {
                self.moving.filtered = low_pass_step(self.moving.filtered, *x, share);
                *x = self.moving.filtered;
            }
        }
        if self.left < GONE || note.is_over() {
            self.note = None;
        }
        out
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp)]
mod tests {
    use super::*;
    use crate::score_sounds::sets;
    use crate::sounds::LENGTH;
    use std::collections::BTreeSet;

    fn recipes() -> impl Iterator<Item = (u8, bool, &'static Recipe)> {
        let numbered = (0_u8..).zip(&SOUNDS);
        numbered.filter_map(|(number, sound)| match sound.engine {
            Engine::Score(recipe) => Some((number, sound.fades, recipe)),
            _ => None,
        })
    }

    #[test]
    fn score_has_every_instrument_and_setting_that_a_knob_can_ask_for() {
        for (number, _, recipe) in recipes() {
            for at in 0..recipe.count() {
                let found = Instruments::ready().get(number, at);
                assert!(found.is_some(), "{} {at}", recipe.instrument);
            }
        }
    }

    /// The window counts on the fourth knob for this.
    #[test]
    fn a_held_sound_has_three_knobs_before_the_one_that_fades_it() {
        for (_, fades, recipe) in recipes() {
            let count = recipe.knobs.len();
            assert!(if fades { count < KNOBS } else { count == 3 });
        }
    }

    /// In the middle of each place in a list, and at every step of a knob.
    fn stops(knob: Knob) -> Vec<f32> {
        let count = knob.count();
        let at = |place: usize| match knob.turns {
            Turns::Pick(..) => (place as f32 + 0.5) / (count as f32 * STRETCH),
            _ => place as f32 / (count as f32 - 1.0).max(1.0),
        };
        (0..count).map(at).collect()
    }

    #[test]
    fn every_stop_of_the_knobs_has_an_instrument_of_its_own() {
        for (_, _, recipe) in recipes() {
            let of = |knob: usize| {
                let knob = recipe.knobs.get(knob);
                knob.map_or(vec![0.0], |knob| stops(*knob))
            };
            let mut numbers = BTreeSet::new();
            for a in of(0) {
                for b in of(1) {
                    numbers.extend(of(2).iter().map(|c| recipe.number(&[a, b, *c, 0.5])));
                }
            }
            assert!(numbers.into_iter().eq(0..recipe.count()));
        }
    }

    /// They are all made before the first sound, so this is what the start of the app and its memory grow with.
    #[test]
    fn no_sound_needs_very_many_instruments() {
        for (_, _, recipe) in recipes() {
            assert!(recipe.count() <= 2_000, "{}", recipe.instrument);
        }
    }

    #[test]
    fn a_setting_grows_by_equal_shares_and_from_0_in_equal_steps() {
        assert!((between((0.1, 10.0), 0.5) - 1.0).abs() < 1e-5);
        assert_eq!(between((0.0, 10.0), 0.5), 5.0);
        let decay = sets(LENGTH, "decay", 0.5, 2.0);
        assert_eq!(decay.setting(0), Some(("decay", 0.5.into())));
        let last = decay.setting(decay.place(1.0));
        assert_eq!(last, Some(("decay", 2.0.into())));
    }

    #[test]
    fn a_list_gives_the_word_at_its_place() {
        let kind = Knob {
            turns: Turns::Pick("sound", &["flute", "clarinet"]),
            ..sets(LENGTH, "", 0.0, 1.0)
        };
        for (value, word) in [
            (0.0, "flute"),
            (0.48, "flute"),
            (0.5, "clarinet"),
            (1.0, "clarinet"),
        ] {
            assert_eq!(
                kind.setting(kind.place(value)),
                Some(("sound", word.into()))
            );
        }
    }

    #[test]
    fn a_knob_moves_only_what_it_is_for() {
        let all = [
            Live::Filter,
            Live::Resonance,
            Live::Bending,
            Live::Detune,
            Live::Drive,
            Live::Air,
            Live::Position,
        ];
        let of = |knobs: Knobs| {
            [
                knobs.filter,
                knobs.resonance,
                knobs.index,
                knobs.detune,
                knobs.drive,
                knobs.air,
                knobs.position,
            ]
        };
        for (at, what) in all.into_iter().enumerate() {
            let turned = of(moved(what, 0.25, Knobs::default()));
            let usual = of(Knobs::default());
            for (place, (turned, usual)) in turned.into_iter().zip(usual).enumerate() {
                assert_eq!(turned, if place == at { 0.25 } else { usual }, "{what:?}");
            }
        }
    }

    #[test]
    fn a_key_has_its_own_pitch_and_a_fade_its_own_time() {
        assert_eq!([hz(57), hz(69), hz(81)], [220.0, 440.0, 880.0]);
        let fades = [0.0, 1.0].map(|fade| fade_seconds([0.5, 0.5, 0.5, fade]));
        assert!((fades[0] - 0.05).abs() < 1e-6 && (fades[1] - 4.0).abs() < 1e-5);
    }

    #[test]
    fn the_same_key_knobs_and_seed_give_the_same_samples() {
        for (sound, _, recipe) in recipes() {
            let play = |seed| {
                let played = Played {
                    sound,
                    recipe,
                    knobs: [0.4; KNOBS],
                    note: 60,
                    notes: 0.0,
                    velocity: 0.8,
                    fade: 1.0,
                    seed,
                };
                let mut note = ScoreNote::default();
                note.start(Instruments::ready(), &played, 48_000.0);
                (0..400)
                    .flat_map(|_| note.next(&played, true, 0.000_25).map(f32::to_bits))
                    .collect::<Vec<_>>()
            };
            assert_eq!(play(3), play(3), "{}", recipe.instrument);
        }
    }
}
