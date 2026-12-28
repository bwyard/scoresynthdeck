//! What the interface promises, on its worked example: an echo with a filter and a distortion in its loop.
#![allow(clippy::float_cmp, clippy::cast_precision_loss)]

use score_cables::{
    Cause, Chain, Clock, Dial, End, Every, FilterSettings, Frame, Held, Id, Module, Mover, Now,
    Patch, Refused, Shape, Shelf, Stock,
};
use score_effects::{Curve, DistortionSettings, EchoSettings, beats};

const RATE: f32 = 48_000.0;
const SECOND: usize = 48_000;

fn dub(back: f32) -> Result<(Patch, [Id; 3]), Refused> {
    let (patch, echo) = Patch::default().put(Module::Echo(EchoSettings {
        amount: 1.0,
        time: beats(0.75, 120.0),
        repeats: 0.0,
    }))?;
    let (patch, filter) = patch.put(Module::Filter(FilterSettings {
        pitch: 900.0,
        ..FilterSettings::default()
    }))?;
    let (patch, warm) = patch.put(Module::Distortion(DistortionSettings {
        amount: 1.0,
        drive: 0.2,
        curve: Curve::Warm,
    }))?;
    let ids = [echo, filter, warm];
    let [echo, filter, warm] = ids.map(End::Box);
    let patch = patch
        .join(End::In, End::Out, 1.0)?
        .join(End::In, echo, 0.5)?
        .join(echo, filter, 1.0)?
        .join(filter, warm, 1.0)?
        .join(warm, echo, back)?
        .join(warm, End::Out, 0.8)?
        .moving(Mover {
            cause: Cause::Wave {
                shape: Shape::Smooth,
                every: Every::Beats(4.0),
            },
            to: ids[1],
            dial: Dial::Pitch,
            toward: 3_000.0,
        })?;
    Ok((patch, ids))
}

fn at(sample: u64) -> Now {
    Now {
        sample,
        clock: Clock {
            beat: 0.0,
            at: 0,
            beats_per_second: 2.0,
        },
        note: None,
        kick: None,
        held: Held::default(),
    }
}

/// Four soft hits in two seconds, and then nothing.
fn hits(sample: u64) -> Frame {
    if sample >= 2 * SECOND as u64 {
        return [0.0; 2];
    }
    let seconds = (sample % 24_000) as f32 / RATE;
    [0.5 * (seconds * 220.0 * std::f32::consts::TAU).sin() * (-seconds * 12.0).exp(); 2]
}

fn small() -> Shelf {
    let stock = Stock {
        echoes: 2,
        reverbs: 1,
        grains: 1,
        resonators: 1,
        modes: 8,
        rotaries: 1,
        choruses: 1,
        flangers: 1,
        phasers: 1,
        distortions: 1,
    };
    Shelf::new(stock, RATE)
}

fn play(seconds: usize, now: impl Fn(u64) -> Now, patch: impl Fn(u64) -> Patch) -> Vec<Frame> {
    let (mut shelf, mut chain) = (small(), Chain::new(RATE));
    (0..(seconds * SECOND) as u64)
        .map(|n| chain.step(hits(n), &patch(n), &now(n), &mut shelf))
        .collect()
}

fn loudest(sound: &[Frame]) -> f32 {
    sound
        .iter()
        .flatten()
        .fold(0.0, |most, x| x.abs().max(most))
}

fn steepest(sound: &[Frame]) -> f32 {
    let bend = |x: &[Frame]| match x {
        [[a, _], [b, _], [c, _]] => (c - 2.0 * b + a).abs(),
        _ => 0.0,
    };
    sound.windows(3).map(bend).fold(0.0, f32::max)
}

#[test]
fn the_example_echoes_and_ends() {
    let (patch, _) = dub(0.5).unwrap();
    let sound = play(30, at, |_| patch);
    let echo = |n: usize| loudest(&sound[2 * SECOND + n * 18_000..][..18_000]);
    let echoes: Vec<f32> = (0..8).map(echo).collect();
    assert!(echoes[1] > echoes[3] && echoes[3] > 1e-3, "{echoes:?}");
    assert_eq!(loudest(&sound[29 * SECOND..]), 0.0);
}

#[test]
fn a_loop_at_its_loudest_stays_below_the_limit_and_ends() {
    let (patch, [echo, _, warm]) = dub(1.0).unwrap();
    let wild = DistortionSettings {
        amount: 1.0,
        drive: 1.0,
        curve: Curve::Soft,
    };
    let patch = patch.set(warm, Module::Distortion(wild));
    let patch = patch.join(End::Box(echo), End::Box(echo), 1.0).unwrap();
    let sound = play(60, at, |_| patch);
    let each: Vec<f32> = sound.chunks(5 * SECOND).map(loudest).collect();
    assert!(each.iter().all(|x| *x <= 2.0), "{each:?}");
    assert!(each[1] > 0.1, "{each:?}");
    assert_eq!(each[11], 0.0, "{each:?}");
}

#[test]
fn a_new_clock_at_the_same_tempo_changes_nothing() {
    let (patch, _) = dub(0.9).unwrap();
    let late = |sample: u64| Now {
        clock: Clock {
            beat: 2.0,
            at: SECOND as u64,
            beats_per_second: 2.0,
        },
        ..at(sample)
    };
    assert_eq!(play(4, at, |_| patch), play(4, late, |_| patch));
}

#[test]
fn cables_change_without_a_click() {
    let (patch, [echo, filter, warm]) = dub(0.5).unwrap();
    let still = steepest(&play(4, at, |_| patch));
    let [echo_end, filter_end, warm_end] = [echo, filter, warm].map(End::Box);
    let turned = patch
        .cut(filter_end, warm_end)
        .cut(warm_end, echo_end)
        .cut(echo_end, filter_end)
        .join(warm_end, filter_end, 1.0)
        .and_then(|patch| patch.join(echo_end, warm_end, 1.0))
        .and_then(|patch| patch.join(filter_end, End::Out, 1.0))
        .unwrap();
    for (name, other) in [
        ("dry", patch.cut(End::In, End::Out)),
        ("turned", turned),
        ("without a box", patch.remove(filter)),
        ("empty", Patch::default()),
    ] {
        let sound = play(4, at, |n| if n / 5_000 % 2 == 0 { patch } else { other });
        assert!(
            steepest(&sound) < still * 1.5,
            "{name} {} {still}",
            steepest(&sound)
        );
    }
}

#[test]
fn a_held_loop_keeps_its_sound_and_lets_go() {
    let (patch, [_, filter, _]) = dub(0.3).unwrap();
    let open = FilterSettings {
        pitch: 20_000.0,
        ..FilterSettings::default()
    };
    let patch = patch.set(filter, Module::Filter(open));
    let held = |sample: u64| Now {
        held: Held {
            freeze: (96_000..20 * 48_000).contains(&sample),
            throw: false,
        },
        ..at(sample)
    };
    let sound = play(40, held, |_| patch);
    let free = play(40, at, |_| patch);
    let loud = |sound: &[Frame]| loudest(&sound[8 * SECOND..9 * SECOND]);
    assert!(loud(&sound) > 100.0 * loud(&free), "{}", loud(&sound));
    assert_eq!(loudest(&sound[39 * SECOND..]), 0.0);
}

#[test]
fn a_cable_backward_changes_the_order_unless_it_closes_a_loop() {
    let (patch, [echo, _, warm]) = dub(0.5).unwrap();
    let loops = |patch: &Patch| patch.cables().filter(|own| patch.is_loop(*own)).count();
    assert_eq!(loops(&patch), 1);
    let cut = patch.cut(End::Box(echo), End::Box(patch.boxes().nth(1).unwrap().0));
    assert_eq!(
        loops(&cut),
        1,
        "a cable stays what it was until it is laid again"
    );
    let again = cut
        .cut(End::Box(warm), End::Box(echo))
        .join(End::Box(warm), End::Box(echo), 0.5)
        .unwrap();
    assert_eq!(loops(&again), 0);
    let last = again.boxes().last().unwrap().0;
    assert_eq!(last, echo);
}
