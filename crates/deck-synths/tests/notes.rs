//! How notes begin, slide and end, and that nothing breaks them.

#![allow(
    clippy::disallowed_macros,
    reason = "it tells what it found when a test fails"
)]
#![allow(clippy::indexing_slicing, clippy::float_cmp)]

mod ear;

use deck_synths::{BLOCK, KINDS, KNOBS, Kind, Note, Touch, Voice};
use ear::{
    RATE, cents_off, go_on, later, loudest, loudness, note, pick, pitch, plain, played, samples,
    sharpest, with,
};
use proptest::prelude::*;

/// Where the waves have the fewest corners of their own, so that a click stands out.
fn soft(kind: Kind) -> [f32; KNOBS] {
    match kind {
        Kind::Ring => [0.2, 0.5, 0.0, 1.0],
        Kind::Comb => [0.5, 0.0, 0.0, 0.0],
        Kind::BigMono => [pick(2, 6), 0.0, 0.0, 0.0],
        Kind::SyncLead | Kind::Toy => [0.0; KNOBS],
        Kind::WarmPoly => [pick(1, 5), 0.0, 0.0, 0.0],
        Kind::BeepBoxFm => [pick(2, 91), 0.0, 0.0, 0.0],
        Kind::PocketChip => [pick(3, 9), 0.0, 0.5, 1.0],
        Kind::LittleMono | Kind::RoyalPoly => [pick(1, 7), 0.0, 0.0, 0.0],
    }
}

/// The sharpest corner of the sound while nothing happens to it.
fn own_corners(kind: Kind, hz: f32, knobs: [f32; KNOBS]) -> f32 {
    sharpest(later(&played(kind, hz, knobs, RATE, 1.0)))
}

#[test]
fn a_note_starts_and_ends_without_a_click() {
    for kind in KINDS {
        let knobs = soft(kind);
        let voice = Voice::new(RATE).play(kind, note(110.0));
        let (start, voice) = go_on(voice, knobs, samples(0.5, RATE) + 5);
        let (end, voice) = go_on(voice.release(), knobs, samples(0.3, RATE));
        assert!(voice.is_over(), "{kind:?}");
        assert!(end.ends_with(&[0.0; 100]), "{kind:?}");
        let corner = sharpest(&[vec![0.0; 9], start, end].concat());
        let own = own_corners(kind, 110.0, knobs);
        println!("{kind:?}: {corner}, by itself {own}");
        assert!(corner < own * 1.5 + 0.003, "{kind:?}: {corner}, {own}");
    }
}

#[test]
fn a_voice_that_is_taken_over_does_not_click() {
    for kind in KINDS {
        let own = own_corners(kind, 110.0, soft(kind));
        for before in 0..40 {
            let voice = Voice::new(RATE).play(kind, note(110.0));
            let (first, voice) = go_on(voice, soft(kind), 9000 + before * 11);
            let (second, _) = go_on(voice.play(kind, note(110.0)), soft(kind), 2000);
            let corner = sharpest(&[&first[8000..], &second].concat());
            assert!(corner < own * 1.5 + 0.02, "{kind:?}: {corner}, {own}");
        }
    }
}

#[test]
fn a_moving_knob_does_not_click() {
    for kind in KINDS {
        for knob in 0..kind.sound().dials.len() {
            let at = |value: f32| {
                let mut knobs = soft(kind);
                knobs[knob] = value;
                knobs
            };
            let own = [0.0, 0.25, 0.5, 0.75, 1.0].map(|x| own_corners(kind, 110.0, at(x)));
            let voice = Voice::new(RATE).play(kind, note(110.0));
            let (_, voice) = go_on(voice, at(0.0), 9000);
            let (up, voice) = go_on(voice, at(1.0), 4000);
            let (down, _) = go_on(voice, at(0.0), 4000);
            let corner = sharpest(&[up, down].concat());
            println!("{kind:?} {knob}: {corner}, by itself {own:?}");
            // Another of the 91 sounds is another sound at once, in the middle of a note. It ticks softly.
            let ticks = if (kind, knob) == (Kind::BeepBoxFm, 0) {
                0.02
            } else {
                0.003
            };
            assert!(corner < loudest(&own) * 1.5 + ticks, "{kind:?} {knob}");
        }
    }
}

#[test]
fn a_held_sound_slides_without_a_new_attack() {
    let held = |kind: &Kind| kind.sound().touch == Touch::Held;
    for kind in KINDS.into_iter().filter(held) {
        let voice = Voice::new(RATE).play(kind, note(220.0));
        let (before, voice) = go_on(voice, plain(kind), samples(1.0, RATE));
        let slide = Note {
            glide: 0.5,
            ..note(440.0)
        };
        let (sound, voice) = go_on(voice.play(kind, slide), plain(kind), samples(0.5, RATE));
        let (after, _) = go_on(voice, plain(kind), samples(1.0, RATE));
        let usual = loudness(later(&before));
        for part in sound.as_chunks::<1200>().0 {
            let now = loudness(part) / usual;
            assert!((0.6..1.6).contains(&now), "{kind:?}: {now}");
        }
        let own = [220.0, 330.0, 440.0].map(|hz| own_corners(kind, hz, plain(kind)));
        assert!(sharpest(&sound) < loudest(&own) * 1.5, "{kind:?}");
        let off = cents_off(&after, 440.0, RATE);
        assert!(off.abs() < 1.0, "{kind:?}: {off} cents");
    }
}

#[test]
fn a_struck_sound_begins_again_from_the_old_pitch() {
    let pure = with(Kind::Ring, &[(1, 0.0)]);
    let voice = Voice::new(RATE).play(Kind::Ring, note(220.0));
    let (before, voice) = go_on(voice, pure, samples(1.0, RATE));
    let glide = Note {
        glide: 0.4,
        ..note(880.0)
    };
    let (sound, _) = go_on(voice.play(Kind::Ring, glide), pure, samples(0.6, RATE));
    assert!(loudness(&sound[..2000]) > 3.0 * loudness(&before[before.len() - 2000..]));
    let around = |seconds: f32| {
        let at = samples(seconds, RATE);
        pitch(&sound[at - 700..at + 700])
    };
    assert!((220.0..260.0).contains(&around(0.02)), "{}", around(0.02));
    assert!((420.0..460.0).contains(&around(0.2)), "{}", around(0.2));
    assert!((870.0..890.0).contains(&around(0.5)), "{}", around(0.5));
}

#[test]
fn without_glide_a_held_sound_begins_again() {
    let kind = Kind::BigMono;
    let (_, voice) = go_on(Voice::new(RATE).play(kind, note(220.0)), plain(kind), 9000);
    let (again, _) = go_on(voice.play(kind, note(330.0)), plain(kind), 9000);
    let (fresh, _) = go_on(Voice::new(RATE).play(kind, note(330.0)), plain(kind), 9000);
    let mut apart = again.iter().zip(&fresh).skip(2000);
    assert!(apart.all(|(a, b)| (a - b).abs() < 1e-3));
}

#[test]
fn what_is_no_number_changes_nothing() {
    for kind in KINDS {
        let knobs = kind.sound().knobs;
        let (_, voice) = go_on(Voice::new(f32::NAN).play(kind, note(220.0)), knobs, 5000);
        let broken = Note {
            hz: f32::NAN,
            glide: 1.0,
            ..note(1.0)
        };
        let (same, _) = go_on(voice.clone(), knobs, 5000);
        let voice = voice.play(kind, broken).start(kind, broken);
        assert_eq!(go_on(voice, [f32::NAN; KNOBS], 5000).0, same, "{kind:?}");
    }
}

#[test]
fn a_voice_that_was_never_played_is_silent() {
    let voice = Voice::new(RATE);
    assert!(voice.is_over());
    assert_eq!(go_on(voice.release(), [1.0; KNOBS], 100).0, [0.0; 100]);
}

fn any_kind() -> impl Strategy<Value = Kind> {
    prop::sample::select(KINDS.to_vec())
}

fn any_knobs() -> impl Strategy<Value = [f32; KNOBS]> {
    prop::array::uniform4(prop_oneof![Just(0.0_f32), Just(1.0), 0.0_f32..1.0])
}

prop_compose! {
    fn any_note()(
        hz in prop_oneof![8.0_f32..13_000.0, 20.0_f32..2000.0, Just(-1.0), Just(f32::MAX)],
        velocity in 0.0_f32..=1.0,
        glide in prop_oneof![Just(0.0_f32), 0.0_f32..0.1, Just(f32::MAX)],
        seed: u32,
    ) -> Note {
        Note { hz, velocity, glide, seed }
    }
}

/// A note or not, a release or not, and the knobs for some samples after it.
#[derive(Clone, Debug)]
struct Move {
    note: Option<(Kind, Note)>,
    lets_go: bool,
    knobs: [f32; KNOBS],
    samples: usize,
}

prop_compose! {
    fn any_move()(
        note in prop::option::of((any_kind(), any_note())),
        lets_go in prop::bool::weighted(0.2),
        knobs in any_knobs(),
        samples in 1_usize..2400,
    ) -> Move {
        Move { note, lets_go, knobs, samples }
    }
}

fn any_moves() -> impl Strategy<Value = Vec<Move>> {
    prop::collection::vec(any_move(), 1..12)
}

fn moved(voice: Voice, one: &Move) -> (Vec<f32>, Voice) {
    let voice = match one.note {
        Some((kind, note)) => voice.play(kind, note),
        None => voice,
    };
    let voice = if one.lets_go { voice.release() } else { voice };
    go_on(voice, one.knobs, one.samples)
}

fn all_of(voice: Voice, moves: &[Move]) -> (Vec<f32>, Voice) {
    let begin = (Vec::new(), voice);
    moves.iter().fold(begin, |(before, voice), one| {
        let (sound, voice) = moved(voice, one);
        ([before, sound].concat(), voice)
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(200))]

    #[test]
    fn nothing_makes_it_too_loud_or_broken(
        moves in any_moves(),
        rate in prop::sample::select(vec![0.0_f32, 8000.0, 44_100.0, RATE, 192_000.0, f32::MAX]),
    ) {
        let (sound, voice) = all_of(Voice::new(rate), &moves);
        prop_assert!(sound.iter().all(|x| x.is_finite()));
        prop_assert!(loudest(&sound) <= 2.0, "{}", loudest(&sound));
        // The last knob can make it fade for seconds.
        let (_, voice) = go_on(voice.release(), [1.0, 1.0, 1.0, 0.0], 40_000);
        prop_assert!(voice.is_over());
        prop_assert_eq!(loudest(&go_on(voice, [1.0; KNOBS], 100).0), 0.0);
    }

    #[test]
    fn the_same_moves_give_the_same_sound(moves in any_moves()) {
        let once = || all_of(Voice::new(RATE), &moves).0;
        prop_assert_eq!(once(), once());
    }

    #[test]
    fn pieces_of_any_size_give_the_same_sound(
        kind in any_kind(),
        note in any_note(),
        knobs in any_knobs(),
        sizes in prop::collection::vec(1_usize..100, 1..50),
    ) {
        let voice = Voice::new(RATE).play(kind, note);
        let (whole, _) = go_on(voice.clone(), knobs, sizes.iter().sum());
        let in_pieces = |sizes: &[usize]| {
            let piece = |samples: &usize| Move { note: None, lets_go: false, knobs, samples: *samples };
            all_of(voice.clone(), &sizes.iter().map(piece).collect::<Vec<_>>()).0
        };
        prop_assert_eq!(&in_pieces(&sizes), &whole);
        prop_assert_eq!(&in_pieces(&vec![1; whole.len()]), &whole);
        prop_assert_eq!(&in_pieces(&vec![BLOCK; whole.len() / BLOCK + 1])[..whole.len()], &whole);
    }

    #[test]
    fn a_copy_made_halfway_goes_on_the_same(before in any_moves(), after in any_moves()) {
        let (_, voice) = all_of(Voice::new(RATE), &before);
        let copy = voice.clone();
        prop_assert_eq!(all_of(voice, &after).0, all_of(copy, &after).0);
    }
}
