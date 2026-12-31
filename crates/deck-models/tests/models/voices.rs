//! What every instrument has to do, whatever it is.

use crate::measure::{self, cents, corner, held, named, note, peak, pitch, play, waves};
use deck_models::{Hands, INSTRUMENTS, Instrument, KNOBS, Knobs, Note, Player, Voice, lines};
use proptest::prelude::*;

/// A few places for every knob an instrument has.
fn corners(instrument: &Instrument) -> impl Iterator<Item = Knobs> {
    let count = instrument.sound.dials.len();
    let ends = (0..1_usize << count)
        .map(move |bits| std::array::from_fn(|knob| if bits >> knob & 1 == 1 { 1.0 } else { 0.0 }));
    ends.chain([[0.5; KNOBS], instrument.sound.knobs])
}

/// Keys over the whole range, a little less than a fifth apart.
fn keys(instrument: &Instrument) -> impl Iterator<Item = f32> {
    let (lowest, highest) = instrument.keys();
    (0_u8..12)
        .map(move |step| lowest * 1.48_f32.powi(i32::from(step)))
        .take_while(move |hz| *hz < highest)
        .chain([highest])
}

fn blown() -> impl Iterator<Item = Instrument> {
    INSTRUMENTS
        .into_iter()
        .filter(|instrument| !instrument.sound.fades)
}

/// How far a note is from its pitch, once it has settled.
fn off(instrument: &Instrument, note: Note, knobs: Knobs) -> f32 {
    let wanted = note.hz * instrument.transposes;
    let rate = note.sample_rate;
    let sound = held(instrument, note, knobs, 0.6);
    // The sitar slides for a quarter of a second, and high notes of the mandolin are soon over.
    let from = if instrument.sound.name == "Sitar" {
        0.3
    } else {
        0.15
    };
    let settled = &sound[(from * rate) as usize..];
    pitch(settled, rate, wanted).map_or(f32::INFINITY, |hz| cents(hz, wanted))
}

#[test]
fn strings_and_saxophone_play_in_tune_with_every_knob() {
    for name in ["Sitar", "Mandolin", "Saxophone"] {
        let instrument = named(name);
        for (hz, sample_rate) in keys(&instrument).flat_map(|hz| [(hz, 44_100.0), (hz, 48_000.0)]) {
            for knobs in corners(&instrument) {
                let knobs = match name {
                    // Two strings far apart have no single pitch, and a short note soon has none.
                    "Mandolin" => [knobs[0], 0.0, knobs[2], knobs[3].max(0.3)],
                    "Sitar" => {
                        // The highest are over before they have slid into place, unless they are long.
                        let shortest = if hz > 2_000.0 { 1.0 } else { 0.3 };
                        [knobs[0], knobs[1], knobs[2].max(shortest), 0.0]
                    }
                    _ => knobs,
                };
                let note = Note {
                    sample_rate,
                    ..note(hz)
                };
                let off = off(&instrument, note, knobs);
                assert!(
                    off.abs() < 10.0,
                    "{name} {hz} Hz {sample_rate} {knobs:?}: {off}"
                );
            }
        }
    }
}

#[test]
fn saxophone_keeps_its_note_when_tone_is_turned() {
    let saxophone = named("Saxophone");
    for hz in keys(&saxophone) {
        for (seed, [breath, air]) in (0..).zip([[0.0, 0.0], [0.5, 0.0], [1.0, 0.5], [0.0, 1.0]]) {
            for (from, to) in [(0.5, 0.0), (1.0, 0.0), (0.0, 1.0)] {
                let sound = play(&saxophone, Note { seed, ..note(hz) }, 0.8, |at| Hands {
                    knobs: [breath, air, if at < 0.3 { from } else { to }, 0.0],
                    held: true,
                });
                let heard = pitch(&sound[26_400..], measure::RATE, hz).unwrap();
                assert!(
                    cents(heard, hz).abs() < 10.0,
                    "{hz} Hz {breath} {air} {to}: {heard}"
                );
            }
        }
    }
}

#[test]
fn bottle_is_in_tune_and_wanders_a_little_when_breathy() {
    let bottle = named("Blown bottle");
    for (hz, sample_rate) in keys(&bottle).flat_map(|hz| [(hz, 44_100.0), (hz, 48_000.0)]) {
        for (air, most) in [(0.0, 10.0), (0.4, if hz < 200.0 { 25.0 } else { 10.0 })] {
            for breath in [0.0, 0.5, 1.0] {
                let note = Note {
                    sample_rate,
                    ..note(hz)
                };
                let off = off(&bottle, note, [breath, air, 0.0, 0.0]);
                assert!(
                    off.abs() < most,
                    "{hz} Hz {sample_rate} {breath} {air}: {off}"
                );
            }
        }
    }
}

#[test]
fn whistle_trembles_around_the_right_pitch() {
    let whistle = named("Whistle");
    for (hz, sample_rate) in keys(&whistle).flat_map(|hz| [(hz, 44_100.0), (hz, 48_000.0)]) {
        for (breath, pea, roll) in [
            (0.0, 0.0, 0.0),
            (0.7, 0.5, 0.4),
            (1.0, 1.0, 0.0),
            (0.0, 1.0, 1.0),
        ] {
            let note = Note {
                sample_rate,
                ..note(hz)
            };
            let sound = held(&whistle, note, [breath, 0.0, pea, roll], 2.0);
            let off = cents(waves(&sound[9_600..], sample_rate), hz * whistle.transposes);
            assert!(
                off.abs() < 10.0,
                "{hz} Hz {sample_rate} {breath} {pea} {roll}: {off}"
            );
        }
    }
}

#[test]
fn every_note_is_heard_and_never_too_loud() {
    for instrument in INSTRUMENTS {
        for hz in [instrument.keys().0, 261.6, instrument.keys().1] {
            for (seed, knobs) in (0..).zip(corners(&instrument)) {
                let hardest = Note {
                    velocity: 1.0,
                    seed,
                    ..note(hz)
                };
                let loudest = peak(&held(&instrument, hardest, knobs, 0.5));
                assert!(
                    (0.03..1.0).contains(&loudest),
                    "{} {hz} Hz {knobs:?}: {loudest}",
                    instrument.sound.name
                );
            }
        }
    }
}

#[test]
fn harder_is_louder() {
    for instrument in INSTRUMENTS {
        let at = |velocity| {
            let note = Note {
                velocity,
                ..note(330.0)
            };
            measure::loudness(&held(&instrument, note, instrument.sound.knobs, 0.5))
        };
        assert!(at(0.9) > 1.4 * at(0.3), "{}", instrument.sound.name);
        assert_eq!(at(0.0), 0.0, "{}", instrument.sound.name);
    }
}

#[test]
fn a_note_starts_without_a_click() {
    for instrument in INSTRUMENTS {
        for hz in [110.0, 440.0] {
            let sound = held(&instrument, note(hz), instrument.sound.knobs, 0.5);
            assert!(
                sound[0].abs() < 0.01,
                "{}: {}",
                instrument.sound.name,
                sound[0]
            );
        }
    }
    for instrument in blown() {
        let sound = held(&instrument, note(220.0), instrument.sound.knobs, 0.8);
        let (start, rest) = sound.split_at(2_400);
        assert!(
            corner(start) < 1.2 * corner(rest),
            "{}",
            instrument.sound.name
        );
    }
}

#[test]
fn letting_go_does_not_click() {
    for instrument in INSTRUMENTS
        .into_iter()
        .filter(|instrument| instrument.in_tune)
    {
        let knobs = instrument.sound.knobs;
        let sound = play(&instrument, note(330.0), 1.0, |at| Hands {
            knobs,
            held: at < 0.5,
        });
        let (before, after) = (corner(&sound[19_200..24_000]), corner(&sound[24_000..]));
        assert!(
            after < 1.2 * before,
            "{}: {before} {after}",
            instrument.sound.name
        );
    }
}

/// The hits of a shaker are clicks themselves, so this is for the others.
#[test]
fn a_knob_that_jumps_does_not_click() {
    for instrument in INSTRUMENTS
        .into_iter()
        .filter(|instrument| instrument.in_tune)
    {
        for knob in 0..instrument.sound.dials.len() {
            let at = |place| {
                let mut knobs = instrument.sound.knobs;
                knobs[knob] = place;
                knobs
            };
            for (from, to) in [(0.0, 1.0), (1.0, 0.0)] {
                let still =
                    |place| corner(&held(&instrument, note(330.0), at(place), 0.6)[14_400..]);
                let moved = play(&instrument, note(330.0), 0.6, |now| Hands {
                    knobs: at(if now < 0.4 { from } else { to }),
                    held: true,
                });
                let most = [0.0, 0.25, 0.5, 0.75, 1.0]
                    .map(still)
                    .into_iter()
                    .fold(0.0, f32::max);
                let heard = corner(&moved[14_400..]);
                let name = instrument.sound.dials[knob].name;
                assert!(
                    heard < 1.5 * most,
                    "{} {name}: {most} {heard}",
                    instrument.sound.name
                );
            }
        }
    }
}

/// How many seconds a player needs until it says that a note is over.
fn seconds_until_over(player: &mut Player) -> f32 {
    let mut block = [0.0; 480];
    let hundredths = (0_u16..4_000).take_while(|_| {
        player.fill(&mut block);
        !player.is_over()
    });
    f32::from(hundredths.count() as u16) / 100.0
}

#[test]
fn every_note_ends_in_silence() {
    for instrument in INSTRUMENTS {
        for (hz, knobs) in corners(&instrument).flat_map(|knobs| [(60.0, knobs), (900.0, knobs)]) {
            let mut player = Player::new(measure::RATE);
            player.start(&instrument, note(hz), knobs);
            let mut block = vec![0.0; 4_800];
            player.fill(&mut block);
            player.release();
            let seconds = seconds_until_over(&mut player);
            assert!(
                seconds < 1.5,
                "{} {hz} {knobs:?}: {seconds}",
                instrument.sound.name
            );
            player.fill(&mut block);
            assert!(player.is_over() && block.iter().all(|x| *x == 0.0));
        }
    }
}

#[test]
fn some_fade_by_themselves_and_the_others_last() {
    for instrument in INSTRUMENTS {
        let mut player = Player::new(measure::RATE);
        player.start(&instrument, note(220.0), instrument.sound.knobs);
        let seconds = seconds_until_over(&mut player);
        assert_eq!(
            seconds < 15.0,
            instrument.sound.fades,
            "{}: {seconds}",
            instrument.sound.name
        );
    }
}

#[test]
fn a_used_player_sounds_like_a_new_one() {
    for (first, second) in INSTRUMENTS.iter().zip(INSTRUMENTS.iter().rev()) {
        let heard = |player: &mut Player| {
            let mut block = vec![0.0; 4_800];
            player.start(second, note(200.0), second.sound.knobs);
            player.fill(&mut block);
            block
        };
        let mut used = Player::new(48_000.0);
        used.start(first, note(300.0), first.sound.knobs);
        used.fill(&mut vec![0.0; 3_000]);
        assert_eq!(heard(&mut used), heard(&mut Player::new(48_000.0)));
    }
}

fn some_knobs() -> impl Strategy<Value = Knobs> {
    prop::array::uniform4(0.0_f32..=1.0)
}

fn some_note() -> impl Strategy<Value = Note> {
    (
        30.0_f32..3_000.0,
        0.0_f32..=1.0,
        any::<u32>(),
        40_000.0_f32..100_000.0,
    )
        .prop_map(|(hz, velocity, seed, sample_rate)| Note {
            hz,
            velocity,
            seed,
            sample_rate,
        })
}

fn one() -> impl Strategy<Value = Instrument> {
    prop::sample::select(INSTRUMENTS.to_vec())
}

/// Any bits at all, also those that are no number.
fn anything() -> impl Strategy<Value = f32> {
    prop_oneof![
        any::<u32>().prop_map(f32::from_bits),
        prop::sample::select(vec![
            f32::NAN,
            f32::INFINITY,
            f32::NEG_INFINITY,
            0.0,
            -0.0,
            f32::MAX
        ]),
        0.0_f32..=1.0,
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(150))]

    #[test]
    fn blocks_of_any_size_sound_the_same(
        instrument in one(),
        note in some_note(),
        [before, after] in prop::array::uniform2(some_knobs()),
        sizes in prop::collection::vec(1_usize..700, 2..20),
        (turned, released) in (0_usize..10, 0_usize..20),
    ) {
        let mut player = Player::new(note.sample_rate);
        player.start(&instrument, note, before);
        let mut voice = Voice::start(&instrument, note, before, lines(note.sample_rate));
        for (at, size) in sizes.into_iter().enumerate() {
            if at == turned { player.turn(after) }
            if at == released { player.release() }
            let hands = Hands {
                knobs: if at >= turned { after } else { before },
                held: at < released,
            };
            let mut block = vec![0.0; size];
            player.fill(&mut block);
            for x in block {
                let (next, sound) = voice.step(hands);
                voice = next;
                prop_assert_eq!(x.to_bits(), sound.to_bits());
            }
        }
    }

    #[test]
    fn a_copy_goes_on_in_the_same_way(
        instrument in one(),
        note in some_note(),
        knobs in some_knobs(),
        frames in 0_usize..6_000,
    ) {
        let hands = Hands { knobs, held: true };
        let first = Voice::start(&instrument, note, knobs, lines(note.sample_rate));
        let voice = (0..frames).fold(first, |voice, _| voice.step(hands).0);
        let rest = |voice: Voice| {
            (0..2_000).scan(Some(voice), |voice, _| {
                let (next, sound) = voice.take()?.step(hands);
                *voice = Some(next);
                Some(sound.to_bits())
            }).collect::<Vec<_>>()
        };
        prop_assert_eq!(rest(voice.clone()), rest(voice));
    }

    #[test]
    fn nonsense_never_gives_nonsense(
        instrument in one(),
        [hz, velocity, sample_rate] in prop::array::uniform3(anything()),
        seed in any::<u32>(),
        turns in prop::collection::vec((prop::array::uniform4(anything()), any::<bool>()), 1..8),
    ) {
        let note = Note { hz, velocity, seed, sample_rate };
        let mut voice = Voice::start(&instrument, note, turns[0].0, lines(sample_rate));
        for (knobs, held) in turns {
            for _ in 0..1_500 {
                let (next, sound) = voice.step(Hands { knobs, held });
                voice = next;
                prop_assert!(sound.abs() < 1.0, "{}", sound);
            }
        }
    }
}

/// The lowest and highest C of a piano, unless it does not sound good there.
#[test]
fn a_key_sounds_as_itself_over_most_of_a_piano() {
    for (name, lowest, highest) in [
        ("Sitar", 32.7, 4_186.0),
        ("Mandolin", 32.7, 4_186.0),
        ("Blown bottle", 55.0, 4_186.0),
        ("Saxophone", 32.7, 4_186.0),
    ] {
        let (low, high) = named(name).keys();
        assert!(low <= lowest && high >= highest, "{name}: {low} {high}");
    }
}

#[test]
fn length_is_heard_on_the_highest_mandolin_notes() {
    let mandolin = named("Mandolin");
    let left = |length| {
        let sound = held(&mandolin, note(4_186.0), [0.35, 0.3, 0.5, length], 0.2);
        measure::loudness(&sound[7_200..])
    };
    let (short, long) = (left(0.0), left(1.0));
    assert!(long > 10.0 * short && long > 0.002, "{short} {long}");
}

#[test]
fn a_note_stays_around_its_middle() {
    for instrument in INSTRUMENTS
        .into_iter()
        .filter(|instrument| instrument.sound.fades && instrument.in_tune)
    {
        for hz in keys(&instrument) {
            let sound = &held(&instrument, note(hz), instrument.sound.knobs, 0.6)[9_600..];
            let aside = sound.iter().sum::<f32>() / sound.len() as f32;
            let loud = measure::loudness(sound);
            assert!(
                aside.abs() < 0.1 * loud,
                "{} {hz} Hz: {aside} {loud}",
                instrument.sound.name
            );
        }
    }
}
