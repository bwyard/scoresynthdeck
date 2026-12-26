#[path = "../tests/ear/mod.rs"]
mod ear;
use deck_synths::{BLOCK, Kind, Voice};
use ear::*;
use std::time::Instant;
fn time(kind: Kind, knobs: [f32; 4], hz: f32) -> f64 {
    let mut all: Vec<f64> = (0..60).map(|_| {
        let mut voice = Voice::new(RATE).play(kind, note(hz));
        let begun = Instant::now();
        for _ in 0..4000 {
            let mut out = [0.0; BLOCK];
            voice = voice.render(std::hint::black_box(knobs), &mut out);
            std::hint::black_box(out);
        }
        begun.elapsed().as_secs_f64() * 1000.0
    }).collect();
    all.sort_by(f64::total_cmp);
    all[5]
}
fn main() {
    for kind in [Kind::Comb, Kind::BigAnalog, Kind::SyncLead] {
        let mut worst = 0.0_f64;
        for rate in [44_100.0, RATE] {
            for key in (24..=108).step_by(7) {
                let s = played(kind, hz_of(key), plain(kind), rate, 1.3);
                worst = worst.max(cents_off(&s[samples(0.3, rate)..], hz_of(key), rate).abs());
            }
        }
        print!("{kind:?}: {worst:.4} cents;");
        for key in [36, 60, 84] {
            let s = played(kind, hz_of(key), kind.sound().knobs, RATE, 0.5);
            print!(" {:.4}/{:.4}", loudness(&s[2000..12_000]), loudest(&s));
        }
        println!();
        let cases: &[[f32; 4]] = match kind {
            Kind::Comb => &[[0.7, 1.0, 0.0, 0.0], [1.0, 1.0, 0.0, 0.0]],
            Kind::BigAnalog => &[[0.5, 0.0, 1.0, 0.0], [1.0, 0.0, 1.0, 1.0], [0.5, 0.0, 0.3, 1.0]],
            _ => &[[0.1, 0.0, 1.0, 0.0], [0.5, 0.0, 1.0, 0.0], [0.7, 0.0, 1.0, 0.0], [1.0, 0.0, 1.0, 0.0]],
        };
        for knobs in cases {
            print!("  {knobs:?} false:");
            for hz in [523.0, 1047.0, 2093.0, 4187.0] {
                let s = played(kind, hz, *knobs, RATE, 1.5);
                print!(" {:.1}", 10.0 * beside(&s[24_000..], hz).log10());
            }
            println!();
        }
        println!("  ms: first {:.2}, up {:.2}, 1760 Hz {:.2}", time(kind, kind.sound().knobs, 220.0), time(kind, [1.0; 4], 220.0), time(kind, kind.sound().knobs, 1760.0));
    }
}
