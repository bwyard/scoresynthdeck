//! The 91 sounds of `BeepBox`: that they sound as they do there, and that none of them breaks.

#![allow(
    clippy::disallowed_macros,
    reason = "it tells what it found when a test fails"
)]
#![allow(clippy::indexing_slicing)]

mod ear;

use deck_synths::{
    KNOBS, Kind, Note, Voice,
    beepbox::data::{FM_SOUNDS, FmSound, LAYOUTS, Moves, Vibrato},
};
use ear::{
    RATE, beside, cents_off, go_on, height, hz_of, later, loudest, loudest_part, loudness, note,
    pick, played, samples, sharpest, tone,
};
use proptest::prelude::*;

const FM: Kind = Kind::BeepBoxFm;
const COUNT: u8 = 91;

fn as_it_is(at: u8) -> [f32; KNOBS] {
    [pick(at, COUNT), 0.5, 0.5, 0.5]
}

fn data(at: u8) -> &'static FmSound {
    &FM_SOUNDS[usize::from(at)]
}

/// Decibels of the first six overtones at middle C, for a fifth of a second from 0.05 and from 1 seconds on. `BeepBox`
/// itself was run for them, at commit 355e510. The loudest is 0.
#[rustfmt::skip]
const OVERTONES: [(u8, [[f64; 6]; 2]); 13] = [
    (0, [[-1.8, -8.7, -19.5, -1.4, -9.2, -10.1], [0.0, -3.6, -16.2, -31.6, -50.0, -70.1]]),
    (2, [[-1.1, -10.8, -27.3, -47.0, -69.1, -92.9], [0.0, -23.7, -53.4, -86.6, -99.0, -99.0]]),
    (7, [[-5.0, -32.0, -55.0, -67.1, 0.0, -99.0], [-6.1, -92.7, -99.0, -99.0, -12.3, -99.0]]),
    (17, [[-1.4, 0.0, -10.7, -32.5, -18.4, -30.2], [-10.4, -17.3, -32.7, -57.6, -45.3, -58.6]]),
    (22, [[-2.7, 0.0, -10.6, -6.4, -28.3, -18.6], [-2.9, -0.2, -6.8, -6.9, -23.0, -24.3]]),
    (28, [[-10.9, -14.9, -2.5, 0.0, -8.7, -7.7], [-16.2, -43.3, -20.1, -21.0, -32.5, -32.9]]),
    (36, [[-2.6, 0.0, -20.8, -2.5, -31.8, -23.3], [-2.6, -1.9, -20.8, -9.3, -31.8, -20.3]]),
    (41, [[0.0, -12.1, -2.2, -4.7, -12.1, -8.6], [-1.4, -15.1, -9.8, -22.4, -24.3, -18.8]]),
    (50, [[-52.9, 0.0, -45.5, -4.0, -44.0, -13.2], [-57.3, -0.1, -55.1, -11.0, -49.2, -18.0]]),
    (56, [[-0.5, -5.5, -9.2, -12.1, -14.4, -16.5], [0.0, -5.7, -9.4, -12.0, -13.9, -15.5]]),
    (62, [[0.0, -13.0, -14.2, -31.8, -14.0, -17.9], [-0.2, -11.7, -12.9, -32.5, -12.5, -16.4]]),
    (70, [[-6.8, 0.0, -1.1, -9.0, -19.1, -25.7], [-8.2, -1.1, -1.1, -8.7, -17.6, -25.6]]),
    (79, [[-8.2, 0.0, -99.0, -10.5, -11.0, -99.0], [-5.0, -2.5, -99.0, -19.6, -24.9, -99.0]]),
];

#[test]
fn the_overtones_are_as_loud_as_in_beepbox() {
    // Softer than this against the loudest, nobody hears it beside the others.
    const HEARD: f64 = -30.0;
    let mut bad = vec![];
    for (at, wanted) in OVERTONES {
        let sound = played(FM, hz_of(60), as_it_is(at), RATE, 1.5);
        let measured = [0.05, 1.0].map(|start| {
            let from = samples(start, RATE);
            [1.0, 2.0, 3.0, 4.0, 5.0, 6.0].map(|times| {
                let hz = f64::from(hz_of(60)) * times;
                20.0 * tone(&sound[from..from + 9600], hz, RATE)
                    .0
                    .max(1e-9)
                    .log10()
            })
        });
        let top = measured
            .as_flattened()
            .iter()
            .copied()
            .fold(f64::MIN, f64::max);
        for (wanted, level) in wanted.as_flattened().iter().zip(measured.as_flattened()) {
            let level = level - top;
            if wanted.max(level) > HEARD && (wanted - level).abs() > 1.0 {
                bad.push(format!("{at}: {level:.1}, not {wanted}"));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// The share of the note that the first wave has. Its pitch stands still unless the sound moves it.
fn first_wave(sound: &FmSound) -> Option<(f32, f32)> {
    let stands = sound.vibrato == Vibrato::None
        && sound
            .envelopes
            .iter()
            .all(|(what, _)| !matches!(what, Moves::Pitch(_)));
    let first = sound.operators[0];
    (stands && first.level > 0).then_some((first.times, first.offset_hz))
}

/// One wave is heard, whatever bends it is a multiple of the note, and there is no chorus.
fn has_one_clear_pitch(sound: &FmSound) -> bool {
    LAYOUTS[usize::from(sound.layout)].heard == 1
        && sound.chorus < 0.01
        && first_wave(sound).is_some()
        && sound
            .operators
            .iter()
            .all(|one| one.level == 0 || (one.offset_hz.abs() < 0.01 && one.times.fract() < 0.01))
}

/// All that bend the first wave belong to it, so that the whole sound repeats with the note. It is measured once
/// it has settled: while waves bend each other less and less, they also turn a little.
#[test]
fn every_key_is_in_tune_where_the_pitch_is_clear() {
    let mut bad = vec![];
    let clear: Vec<_> = (0..COUNT)
        .filter(|at| has_one_clear_pitch(data(*at)))
        .collect();
    let mut measured = vec![];
    for at in clear {
        for key in (30..=108).step_by(6) {
            let hz = hz_of(key);
            let knobs = [pick(at, COUNT), 0.5, 0.0, 0.5];
            let sound = played(FM, hz, knobs, RATE, 8.0);
            let part = &sound[samples(4.0, RATE)..];
            // Some are over by then, and a muffled one can have nothing left up there.
            if tone(part, f64::from(hz), RATE).0 < 1e-4 {
                continue;
            }
            measured.push(at);
            let off = cents_off(part, hz, RATE);
            if off.abs() > 2.0 {
                bad.push(format!("{} {key}: {off:.2} cents", data(at).name));
            }
        }
    }
    measured.dedup();
    println!("{} sounds: {measured:?}", measured.len());
    assert!(measured.len() > 15, "{measured:?}");
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Decibels of all that is no overtone at C6, in what `BeepBox` itself makes. Waves that go too high come back as those.
const WRONG_TONES: [(u8, f64); 9] = [
    (2, -87.0),
    (22, -20.0),
    (54, -15.0),
    (55, -24.0),
    (56, -22.0),
    (57, -20.0),
    (62, -33.0),
    (63, -26.0),
    (65, -37.0),
];

#[test]
fn high_notes_have_no_more_wrong_tones_than_in_beepbox() {
    for (at, there) in WRONG_TONES {
        let sound = played(FM, hz_of(84), as_it_is(at), RATE, 1.5);
        let here = 10.0 * beside(&sound[samples(0.5, RATE)..], hz_of(84)).log10();
        assert!(
            here < there + 1.0,
            "{}: {here:.1}, not {there}",
            data(at).name
        );
    }
}

#[test]
fn all_are_as_loud_as_each_other_on_every_octave() {
    const BASSOON: u8 = 70;
    let mut bad = vec![];
    for at in 0..COUNT {
        let levels = [36, 42, 48, 54, 60, 66, 72, 78, 84, 90, 96]
            .map(|key| loudest_part(&played(FM, hz_of(key), as_it_is(at), RATE, 1.0), RATE));
        let middle = levels[4];
        println!("{at} {}: {levels:.1?}", data(at).name);
        // A filter that stands still can have its peak between two octaves. The bassoon has nothing up there.
        let near = |(place, level): (usize, &f64)| {
            let most = if place % 2 == 0 { 2.0 } else { 5.0 };
            (level - middle).abs() < most || (at == BASSOON && place > 8)
        };
        if !levels.iter().enumerate().all(near) {
            bad.push(format!("{at} {}: {levels:.1?}", data(at).name));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn none_begins_or_ends_with_a_click() {
    let mut bad = vec![];
    for at in 0..COUNT {
        for fades in [0.0, 0.5, 1.0] {
            let [sound, brightness, settles, _] = as_it_is(at);
            let knobs = [sound, brightness, settles, fades];
            let voice = Voice::new(RATE).play(FM, note(110.0));
            let (start, voice) = go_on(voice, knobs, samples(0.5, RATE) + 5);
            let (end, voice) = go_on(voice.release(), knobs, samples(4.0, RATE));
            assert!(voice.is_over(), "{at}");
            let own = sharpest(&start[200..]);
            let begins = sharpest(&[&[0.0; 9], &start[..200]].concat());
            let ends = sharpest(&[&start[start.len() - 9..], &end[..]].concat());
            if begins > own * 1.5 + 0.003 || ends > own * 1.5 + 0.003 {
                bad.push(format!("{at} {fades}: {begins}, {ends}, by itself {own}"));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// As dark as they get, so that a click stands out.
fn dark(at: u8) -> [f32; KNOBS] {
    [pick(at, COUNT), 0.0, 0.5, 0.5]
}

/// A held note, from `before` to `after` when a fifth of a second is over.
fn changed(before: u8, after: u8) -> Vec<f32> {
    let voice = Voice::new(RATE).play(FM, note(110.0));
    let (first, voice) = go_on(voice, dark(before), 9600);
    [first, go_on(voice, dark(after), 4800).0].concat()
}

#[test]
fn another_sound_in_the_middle_of_a_note_does_not_click() {
    let own: Vec<f32> = (0..COUNT)
        .map(|at| sharpest(&changed(at, at)[9000..]))
        .collect();
    let mut most = (0.0, 0, 0);
    let mut bad = vec![];
    for before in 0..COUNT {
        for further in [1, 7, 30, 58] {
            let after = (before + further) % COUNT;
            let corner = sharpest(&changed(before, after)[9000..]);
            let usual = own[usize::from(before)].max(own[usize::from(after)]);
            if corner - usual > most.0 {
                most = (corner - usual, before, after);
            }
            if corner > usual * 1.5 + 0.003 {
                bad.push(format!("{before} to {after}: {corner}, by itself {usual}"));
            }
        }
    }
    println!("at most {most:?} sharper than by itself");
    assert!(bad.is_empty(), "{bad:#?}");
}

/// One held note, with another sound every so many samples, and the voice after it.
fn run_through(sounds: impl IntoIterator<Item = u8>, samples_each: usize) -> (Vec<f32>, Voice) {
    let begin = (vec![], Voice::new(RATE).play(FM, note(110.0)));
    sounds.into_iter().fold(begin, |(before, voice), at| {
        let (some, voice) = go_on(voice, dark(at), samples_each);
        ([before, some].concat(), voice)
    })
}

/// 2, 5 and 17 milliseconds.
const QUICKLY: [usize; 3] = [96, 240, 816];

#[test]
fn a_knob_that_runs_through_all_sounds_does_not_click_and_arrives() {
    let own = (0..COUNT)
        .map(|at| sharpest(&changed(at, at)))
        .fold(0.0, f32::max);
    for each in QUICKLY {
        let (sound, voice) = run_through((0..COUNT).chain((0..COUNT).rev()), each);
        let corner = sharpest(&sound);
        println!("every {each}: {corner}, by themselves at most {own}");
        assert!(corner < own + 0.003, "{each}: {corner}, {own}");
        let (_, voice) = go_on(voice, dark(0), 2400);
        let (arrived, _) = go_on(voice, dark(0), 9600);
        let there = played(FM, 110.0, dark(0), RATE, 1.0);
        let share = height(&arrived) / height(later(&there));
        assert!((0.8..1.25).contains(&share), "{each}: {share}");
    }
}

/// With organs, bowed strings and wind, which do not die away by themselves.
#[test]
fn a_knob_that_never_rests_does_not_silence_the_note() {
    let lasting = || (34..=41).chain(54..=59).chain(62..=70);
    for each in QUICKLY {
        let all = (0..4).flat_map(|_| lasting().chain(lasting().rev()));
        let (sound, _) = run_through(all, each);
        // 40 milliseconds, which are at least two times fading out, waiting and fading in.
        let parts = sound.as_chunks::<1920>().0.iter();
        let quietest = parts.map(|part| loudness(part)).fold(f32::MAX, f32::min);
        println!("every {each}: at least as loud as {quietest}");
        assert!(quietest > 0.03, "{each}: {quietest}");
    }
}

/// Every sound with every knob at both ends, on keys that nobody has. Many of them fade, as the strings that they
/// are, but all are heard at first.
#[test]
fn every_corner_is_heard_and_stays_within_bounds() {
    let mut bad = vec![];
    for at in 0..COUNT {
        for corner in 0..8_u8 {
            let end = |bit: u8| f32::from(corner >> bit & 1);
            let knobs = [pick(at, COUNT), end(0), end(1), end(2)];
            for hz in [8.0, 220.0, 2093.0, 16_000.0] {
                let sound = played(FM, hz, knobs, RATE, 1.5);
                let most = loudest(&sound);
                let level = loudness(&sound[..samples(1.0, RATE)]);
                let is_heard = hz < 20.0 || hz > 10_000.0 || level > 0.004;
                if !sound.iter().all(|x| x.is_finite()) || most > 2.0 || !is_heard {
                    bad.push(format!(
                        "{at} {corner:03b} {hz}: {level:.4}, at most {most:.2}"
                    ));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn the_knobs_do_what_their_words_say() {
    // One sine wave that falls, without a filter. Nothing can make it brighter.
    const KICK: u8 = 88;
    let mut bad = vec![];
    for at in 0..COUNT {
        let with = |knob: usize, value: f32| {
            let mut knobs = as_it_is(at);
            knobs[knob] = value;
            knobs
        };
        let bright = |value| height(&played(FM, 220.0, with(1, value), RATE, 0.5));
        let [dark, open] = [0.0, 1.0].map(bright);
        println!("{at} {}: {:.2} times as bright", data(at).name, open / dark);
        if at != KICK && dark * 1.03 > open {
            bad.push(format!("{at} brightness: {dark} {open}"));
        }
        let fades = |value| {
            let knobs = with(3, value);
            let (_, voice) = go_on(Voice::new(RATE).play(FM, note(220.0)), knobs, 4800);
            let ends =
                |seconds: f32| go_on(voice.clone().release(), knobs, samples(seconds, RATE)).1;
            [0.03, 0.05, 2.9, 3.1].map(|seconds| ends(seconds).is_over())
        };
        if fades(0.0) != [true; 4] || fades(1.0) != [false, false, false, true] {
            bad.push(format!("{at} fades: {:?} {:?}", fades(0.0), fades(1.0)));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// The envelope with the filter of the clavinet closes it, and slowly means later.
#[test]
fn a_note_that_settles_slowly_stays_bright_for_longer() {
    for at in [0, 5, 17, 25] {
        let knobs = |settles| [pick(at, COUNT), 0.5, settles, 0.5];
        let after = |settles| height(later(&played(FM, 220.0, knobs(settles), RATE, 1.0)));
        assert!(after(1.0) > after(0.0) * 1.2, "{at}");
    }
}

/// Two that were: where slow swings below what is heard came on top, and where a filter rings at the note.
#[test]
fn no_sound_is_too_loud_where_it_rings_or_swings() {
    for (at, key, brightness, rate) in [
        (23, 92, 0.402_026_7, 44_100.0),
        (23, 84, 0.4, 44_100.0),
        (78, 101, 0.0, 44_100.0),
        (78, 101, 0.0, RATE),
    ] {
        let knobs = [pick(at, COUNT), brightness, 0.629_230_26, 0.0];
        let sound = played(FM, hz_of(key), knobs, rate, 1.0);
        let top = loudest(&sound);
        assert!(top <= 2.0, "{at} on key {key}: {top}");
    }
}

/// A key that is held while another sound is chosen, and then let go. Also whether it is over at the end.
fn held_and_changed(
    [at, next]: [u8; 2],
    [brightness, settles, fades]: [f32; 3],
    (key, velocity): (u8, f32),
    rate: f32,
) -> (Vec<f32>, bool) {
    let knobs = |at| [pick(at, COUNT), brightness, settles, fades];
    let begin = Note {
        velocity,
        ..note(hz_of(key))
    };
    let (first, voice) = go_on(Voice::new(rate).play(FM, begin), knobs(at), 6000);
    let (second, voice) = go_on(voice, knobs(next), 6000);
    let (last, voice) = go_on(voice.release(), knobs(next), samples(3.2, rate));
    ([first, second, last].concat(), voice.is_over())
}

/// Found by chance once, so they are always tried. One of the two sounds was too loud by itself on that key, so each is
/// also played without the change.
#[test]
fn keys_that_were_too_loud_while_the_sound_changed_are_not() {
    for (sounds, others, press) in [
        ([0, 78], [0.0; 3], (100, 0.781_668_3)),
        ([23, 0], [0.369_335_9, 0.0, 0.0], (82, 0.902_483_64)),
    ] {
        let [at, next] = sounds;
        for both in [[at, next], [at, at], [next, next]] {
            let top = loudest(&held_and_changed(both, others, press, 44_100.0).0);
            assert!(top <= 2.0, "{both:?} on key {}: {top}", press.0);
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(300))]

    #[test]
    fn no_sound_note_or_knob_breaks_it(
        at in 0..COUNT,
        next in 0..COUNT,
        others in prop::array::uniform3(0.0_f32..=1.0),
        key in 0_u8..=127,
        velocity in 0.0_f32..=1.0,
        rate in prop::sample::select(vec![44_100.0_f32, RATE, 96_000.0]),
    ) {
        let once = || held_and_changed([at, next], others, (key, velocity), rate);
        let (sound, is_over) = once();
        prop_assert!(sound.iter().all(|x| x.is_finite()));
        prop_assert!(loudest(&sound) <= 2.0, "{}", loudest(&sound));
        prop_assert!(is_over);
        prop_assert_eq!(once().0, sound);
    }
}
