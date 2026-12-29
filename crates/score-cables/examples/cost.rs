//! How much of one core each box takes in a chain: `cargo run --release -p score-cables --example cost`.
#![allow(
    clippy::disallowed_macros,
    clippy::expect_used,
    clippy::default_trait_access,
    clippy::cast_precision_loss
)]

use score_cables::{Chain, Clock, End, Held, Host, Module, Now, Patch, Shelf, Stock};
use std::hint::black_box;
use std::time::Instant;

const RATE: f32 = 48_000.0;
const SECONDS: u64 = 5;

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

/// Percent of a core. The best of three, because other programs only slow it down.
fn cost(patch: &Patch, shelf: &mut Shelf) -> f64 {
    let run = |_| {
        let mut chain = Chain::new(RATE, Host::default());
        let start = Instant::now();
        for n in 0..SECONDS * 48_000 {
            let saw = 0.2 * ((n % 436) as f32 / 218.0 - 1.0);
            black_box(chain.step([saw; 2], patch, &at(n), shelf));
        }
        let took = start.elapsed().as_secs_f64();
        // The boxes go back to the shelf.
        for n in 0..4_800 {
            chain.step([0.0; 2], &Patch::default(), &at(n), shelf);
        }
        took
    };
    (0..3).map(run).fold(f64::MAX, f64::min) / SECONDS as f64 * 100.0
}

fn main() {
    let boxes = [
        ("echo", Module::Echo(Default::default())),
        ("reverb", Module::Reverb(Default::default())),
        ("grains", Module::Grains(Default::default())),
        ("resonator", Module::Resonator(Default::default())),
        ("rotary", Module::Rotary(Default::default())),
        ("chorus", Module::Chorus(Default::default())),
        ("flanger", Module::Flanger(Default::default())),
        ("phaser", Module::Phaser(Default::default())),
        ("distortion", Module::Distortion(Default::default())),
        ("svf", Module::Svf(Default::default())),
        ("level", Module::Level(Default::default())),
    ];
    let start = Instant::now();
    let mut shelf = Shelf::new(Stock::default(), RATE);
    println!(
        "a full shelf   {:.0} ms",
        start.elapsed().as_secs_f64() * 1e3
    );
    let plain = Patch::default()
        .join(End::In, End::Out, 1.0)
        .expect("a cable");
    println!("a cable        {:.3}%", cost(&plain, &mut shelf));
    for (name, module) in boxes {
        let (patch, id) = Patch::default().put(module).expect("a box");
        let id = End::Box(id);
        let row = patch
            .join(End::In, id, 1.0)
            .and_then(|patch| patch.join(id, End::Out, 1.0))
            .expect("cables");
        let looped = row.join(id, id, 0.5).expect("a loop");
        let [row, looped] = [row, looped].map(|patch| cost(&patch, &mut shelf));
        println!("{name:14} {row:.3}%, and {looped:.3}% with a loop around it");
    }
}
