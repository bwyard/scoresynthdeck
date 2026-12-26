#[path = "../tests/ear/mod.rs"]
mod ear;
use ear::*;
use std::time::Instant;
use std::hint::black_box as bb;
fn sine(hz: f32, gain: f32) -> Vec<f32> { (0..48_001).map(|i| gain * (std::f64::consts::TAU * f64::from(hz) * f64::from(i) / 48_000.0).sin() as f32).collect() }
/// their curve, without the divisions
fn quick(ring: &[f32], newest: usize, delay: f32) -> f32 {
    let length = ring.len();
    if length < 4 || newest >= length { return 0.0; }
    let delay = delay.min((length - 3) as f32).max(1.0);
    let whole = delay as usize;
    let t = delay - whole as f32;
    let ago = |s: usize| { let place = if newest >= s { newest - s } else { newest + length - s }; ring.get(place).copied().unwrap_or(0.0) };
    let [a, b, c, d] = [whole - 1, whole, whole + 1, whole + 2].map(ago);
    let first = c - a / 3.0 - b / 2.0 - d / 6.0;
    let second = f32::midpoint(a, c) - b;
    let third = (d - a) / 6.0 + (b - c) / 2.0;
    ((third * t + second) * t + first) * t + b
}
fn best(f: impl Fn() -> f32) -> f64 { (0..60).map(|_| { let b = Instant::now(); bb(f()); b.elapsed().as_secs_f64() * 1000.0 }).fold(9e9, f64::min) }
fn main() {
    for hz in [1047.0, 4187.0] { for gain in [2.0, 5.0] {
        let x = sine(hz, gain);
        let fold: Vec<f32> = x.windows(2).map(|w| prime_signal::fold_step(w[0], w[1])).collect();
        let bare: Vec<f32> = x[1..].iter().map(|x| (x * std::f32::consts::FRAC_PI_2).sin()).collect();
        let soft: Vec<f32> = x[1..].iter().map(|x| prime_signal::soft_limit(*x, 0.8)).collect();
        println!("{hz} x{gain}: fold {:.1}, sine alone {:.1}, limit {:.1}", 10.0 * beside(&fold, hz).log10(), 10.0 * beside(&bare, hz).log10(), 10.0 * beside(&soft, hz).log10());
    } }
    let ring: Vec<f32> = (0..4096).map(|i| (i % 97) as f32).collect();
    let run = |f: fn(&[f32], usize, f32) -> f32| best(|| (0..48_000).fold(0.0, |s, i| s * 0.5 + f(bb(&ring), i & 4095, bb(100.3))));
    println!("ms for 48000 reads: theirs {:.3}, without divisions {:.3}", run(prime_signal::delay_read), run(quick));
    let x = sine(440.0, 1.3);
    println!("ms for 48000: fold {:.3}, limit {:.3}", best(|| x.windows(2).map(|w| prime_signal::fold_step(w[0], w[1])).sum()), best(|| x.iter().map(|x| prime_signal::soft_limit(*x, 0.8)).sum()));
}
