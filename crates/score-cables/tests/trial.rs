//! What the interface promises, on its worked example: an echo with a filter and a distortion in its loop.
#![allow(clippy::float_cmp, clippy::cast_precision_loss)]

use score_cables::{
    Cause, Chain, ChainOf, Clock, Dial, End, Every, Frame, Held, Hit, Host, Id, Module, Mover, Now,
    Patch, PatchOf, Refused, Shape, Shelf, Stock, SvfSettings, Target,
};
use score_effects::{Curve, DistortionSettings, EchoSettings, ReverbSettings, beats};

const RATE: f32 = 48_000.0;
const SECOND: usize = 48_000;

fn dub(back: f32) -> Result<(Patch, [Id; 3]), Refused> {
    let (patch, echo) = Patch::default().put(Module::Echo(EchoSettings {
        amount: 1.0,
        time: beats(0.75, 120.0),
        repeats: 0.0,
    }))?;
    let (patch, filter) = patch.put(Module::Svf(SvfSettings {
        pitch: 900.0,
        ..SvfSettings::default()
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
            to: Target::Dial(ids[1], Dial::Pitch),
            toward: 3_000.0,
        })?;
    Ok((patch, ids))
}

fn at(sample: u64) -> Now<'static> {
    Now {
        sample,
        clock: Clock {
            beat: 0.0,
            at: 0,
            beats_per_second: 2.0,
        },
        hits: &[],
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

fn play(
    seconds: usize,
    now: impl Fn(u64) -> Now<'static>,
    patch: impl Fn(u64) -> Patch,
) -> Vec<Frame> {
    let (mut shelf, mut chain) = (small(), Chain::new(RATE, Host::default()));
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
fn a_chain_that_was_cleared_is_as_good_as_new() {
    let (patch, _) = dub(0.9).unwrap();
    let (patch, room) = patch
        .put(Module::Reverb(ReverbSettings::default()))
        .unwrap();
    let patch = patch.join(End::In, End::Box(room), 0.5).unwrap();
    let patch = patch.join(End::Box(room), End::Out, 0.5).unwrap();
    // Not one box more than it needs, so that one that is not given back is missing.
    let mut shelf = Shelf::new(Stock::of(&patch, 8), RATE);
    let mut chain = Chain::new(RATE, Host::default());
    let sound = |chain: &mut Chain, shelf: &mut Shelf| -> Vec<Frame> {
        (0..SECOND as u64)
            .map(|n| chain.step(hits(n), &patch, &at(n), shelf))
            .collect()
    };
    let first = sound(&mut chain, &mut shelf);
    chain.clear(&mut shelf);
    assert!(chain.is_silent());
    assert_eq!(sound(&mut chain, &mut shelf), first);
    chain.clear(&mut shelf);
    let mut other = Chain::new(RATE, Host::default());
    assert_eq!(sound(&mut other, &mut shelf), first);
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
    let open = SvfSettings {
        pitch: 20_000.0,
        ..SvfSettings::default()
    };
    let patch = patch.set(filter, Module::Svf(open));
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

fn tone(sample: u64) -> Frame {
    [0.5 * (sample as f32 / RATE * 330.0 * std::f32::consts::TAU).sin(); 2]
}

#[test]
fn a_movement_can_turn_a_cable_and_does_not_click() {
    let patch = Patch::default().join(End::In, End::Out, 1.0).unwrap();
    let cause = Cause::Hit {
        from: 7,
        up: 0.001,
        stay: 0.3,
        down: 0.1,
    };
    let ducked = patch.moving(Mover {
        cause,
        to: Target::Cable(End::In, End::Out),
        toward: 0.0,
    });
    let ducked = ducked.unwrap();
    let play = |patch: &Patch, from: u16| {
        let (mut shelf, mut chain) = (small(), Chain::new(RATE, Host::default()));
        let hit = [Hit { from, hard: 1.0 }];
        let step = |n: u64| {
            let hits: &[Hit] = if n == 24_000 { &hit } else { &[] };
            chain.step(tone(n), patch, &Now { hits, ..at(n) }, &mut shelf)
        };
        (0..60_000).map(step).collect::<Vec<_>>()
    };
    let still = play(&patch, 7);
    assert_eq!(play(&ducked, 3), still, "a hit with another number");
    let moved = play(&ducked, 7);
    let quarter = |at: usize| loudest(&moved[at..at + 6_000]);
    let around = [quarter(12_000), quarter(54_000)];
    assert!(around.iter().all(|x| (x - 0.5).abs() < 0.01), "{around:?}");
    assert!(quarter(30_000) < 1e-3, "{}", quarter(30_000));
    // A step would be a hundred times as much.
    assert!(steepest(&moved) < 0.01, "{}", steepest(&moved));
}

#[test]
fn a_cable_that_goes_takes_its_movement_along() {
    let (patch, [echo, ..]) = dub(0.5).unwrap();
    let own = Target::Cable(End::In, End::Box(echo));
    let mover = Mover {
        cause: Cause::Loudness { up: 0.1, down: 0.1 },
        to: own,
        toward: 1.0,
    };
    let with = patch.moving(mover).unwrap();
    assert_eq!(with.movers().count(), 2);
    assert_eq!(with.cut(End::In, End::Box(echo)).movers().count(), 1);
    assert_eq!(with.remove(echo).movers().count(), 1);
    assert_eq!(with.still(own), patch);
    assert_eq!(patch.remove(echo).moving(mover), Err(Refused::NotThere));
}

/// A host can make a shelf for each new patch, and what stays goes on.
#[test]
fn a_shelf_for_one_patch_brings_only_what_is_new() {
    let (patch, [_, _, warm]) = dub(0.5).unwrap();
    let hall = Module::Reverb(score_effects::ReverbSettings::default());
    let (more, room) = patch.put(hall).unwrap();
    let more = more
        .join(End::Box(warm), End::Box(room), 1.0)
        .and_then(|more| more.join(End::Box(room), End::Out, 0.5))
        .unwrap();
    let change = 3 * SECOND as u64;
    let play = |mut shelf: Shelf, mut next: Option<Shelf>| {
        let mut chain = Chain::new(RATE, Host::default());
        let step = |n: u64| {
            if n == change
                && let Some(next) = next.take()
            {
                shelf = next;
            }
            let patch = if n < change { &patch } else { &more };
            chain.step(hits(n), patch, &at(n), &mut shelf)
        };
        (0..5 * SECOND as u64).map(step).collect::<Vec<_>>()
    };
    let exact = |patch: &Patch| Shelf::new(Stock::of(patch, 8), RATE);
    let swapped = play(exact(&patch), Some(exact(&more)));
    assert!(loudest(&swapped[4 * SECOND..]) > 1e-3);
    assert_eq!(swapped, play(small(), None));
}

#[test]
fn a_host_chooses_how_loud_how_long_and_how_large() {
    let module = Module::Echo(EchoSettings {
        amount: 1.0,
        time: 0.1,
        repeats: 0.0,
    });
    let (patch, echo) = PatchOf::<2, 3, 1, 1>::default().put(module).unwrap();
    let echo = End::Box(echo);
    let patch = patch
        .join(End::In, echo, 1.0)
        .and_then(|patch| patch.join(echo, echo, 1.0))
        .and_then(|patch| patch.join(echo, End::Out, 1.0))
        .unwrap();
    let full = patch.join(End::In, End::Out, 1.0);
    assert_eq!(full, Err(Refused::TooManyCables));
    let host = Host {
        loudest: 0.25,
        patience: 1.0,
    };
    let (mut shelf, mut chain) = (small(), ChainOf::<2, 3, 1, 1>::new(RATE, host));
    let sound: Vec<Frame> = (0..9 * SECOND as u64)
        .map(|n| chain.step(hits(n), &patch, &at(n), &mut shelf))
        .collect();
    assert!(loudest(&sound) <= 0.250_1);
    assert!(loudest(&sound[2 * SECOND..3 * SECOND]) > 0.05);
    assert!(loudest(&sound[8 * SECOND + SECOND / 2..]) < 1e-3);
}

/// A hit makes it silent for a minute.
fn silenced() -> Result<Patch, Refused> {
    let patch = Patch::default().join(End::In, End::Out, 1.0)?;
    patch.moving(Mover {
        cause: Cause::Hit {
            from: 7,
            up: 0.0,
            stay: 60.0,
            down: 0.1,
        },
        to: Target::Cable(End::In, End::Out),
        toward: 0.0,
    })
}

#[test]
fn a_hit_is_over_when_somebody_goes_back_to_before_it() {
    let (patch, hit) = (silenced().unwrap(), [Hit { from: 7, hard: 1.0 }]);
    let (mut shelf, mut chain) = (small(), Chain::new(RATE, Host::default()));
    let mut play = |samples: std::ops::Range<u64>, hits: &[Hit]| {
        let step = |n: u64| {
            let hits = if n == 500_000 { hits } else { &[] };
            chain.step(tone(n), &patch, &Now { hits, ..at(n) }, &mut shelf)
        };
        loudest(&samples.map(step).collect::<Vec<_>>()[24_000..])
    };
    let before = play(460_000..500_000, &[]);
    let ducked = play(500_000..548_000, &hit);
    let back = play(0..48_000, &[]);
    // The old moment comes again, but this time without the hit.
    let again = play(490_000..548_000, &[]);
    assert!((before - 0.5).abs() < 0.01, "{before}");
    assert!(ducked < 1e-3, "{ducked}");
    assert!((back - 0.5).abs() < 0.01, "{back}");
    assert!((again - 0.5).abs() < 0.01, "{again}");
}

#[test]
fn a_hit_in_the_same_moment_as_its_patch_counts() {
    let (patch, hit) = (silenced().unwrap(), [Hit { from: 7, hard: 1.0 }]);
    let still = Patch::default().join(End::In, End::Out, 1.0).unwrap();
    let (mut shelf, mut chain) = (small(), Chain::new(RATE, Host::default()));
    let sound: Vec<_> = (0..48_000)
        .map(|n| {
            let (patch, hits) = match n {
                0..12_000 => (&still, &hit[..0]),
                12_000 => (&patch, &hit[..]),
                _ => (&patch, &hit[..0]),
            };
            chain.step(tone(n), patch, &Now { hits, ..at(n) }, &mut shelf)
        })
        .collect();
    assert!(loudest(&sound[36_000..]) < 1e-3);
}

#[test]
fn a_setting_that_can_not_be_is_put_into_its_range() {
    for (wrong, right) in [
        (f32::NAN, 0.5),
        (f32::INFINITY, 8.0),
        (f32::NEG_INFINITY, 0.5),
        (0.0, 0.5),
        (2.0, 2.0),
    ] {
        let module = |ring| {
            Module::Svf(SvfSettings {
                ring,
                ..SvfSettings::default()
            })
        };
        let (patch, id) = Patch::default().put(module(wrong)).unwrap();
        let ring = |patch: Patch| patch.boxes().next().unwrap().1.value(Dial::Ring);
        assert_eq!(ring(patch), Some(right));
        assert_eq!(ring(patch.set(id, module(3.0))), Some(3.0));
        assert_eq!(ring(patch.set(id, module(wrong))), Some(right));
    }
    let broken = Cause::Hit {
        from: 0,
        up: f32::NAN,
        stay: 0.0,
        down: 0.0,
    };
    let patch = Patch::default().join(End::In, End::Out, 1.0).unwrap();
    let mover = Mover {
        cause: broken,
        to: Target::Cable(End::In, End::Out),
        toward: 0.0,
    };
    assert_eq!(patch.moving(mover), Err(Refused::NotThere));
}

#[test]
fn a_chain_tells_when_the_shelf_had_no_box_left() {
    let hall = Module::Reverb(score_effects::ReverbSettings::default());
    let (one, _) = Patch::default().put(hall).unwrap();
    let (two, _) = one.put(hall).unwrap();
    let (mut shelf, mut chain) = (small(), Chain::new(RATE, Host::default()));
    chain.step([0.0; 2], &one, &at(0), &mut shelf);
    assert!(chain.is_wearing(&one));
    chain.step([0.0; 2], &two, &at(64), &mut shelf);
    assert!(!chain.is_wearing(&two));
}
