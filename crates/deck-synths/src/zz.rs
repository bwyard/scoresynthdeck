use crate::ladder::{LadderState, ladder_step, tuned};
use crate::waves::falls_step;
const R: f32 = 48_000.0;
fn db(x: f32) -> f32 { 20.0 * x.max(1e-9).log10() }

#[test]
fn ladders() {
    for (cut, edge) in [(200.0, 0.0), (1000.0, 0.5), (1000.0, 1.0), (8000.0, 1.0), (20_000.0, 1.0)] {
        for level in [0.01, 1.0, 3.0] {
            let (mut a, mut b, mut p) = (LadderState::REST, prime_signal::LadderState::REST, 0.0);
            let (mut most, mut loud) = (0.0_f32, 0.0_f32);
            for _ in 0..48_000 {
                let (x, q) = prime_osc::saw_step(p, 110.0, R);
                p = q;
                let (y, s) = ladder_step(a, x * level, tuned(cut, edge, R));
                a = s;
                let (z, t) = prime_signal::ladder_step(b, x * level, cut, 0.975 * edge, R);
                b = t;
                most = most.max((y - z.low_24).abs());
                loud = loud.max(y.abs());
            }
            println!("ladder {cut} {edge} in {level}: loudest {loud}, apart {most:e}");
        }
    }
    // self singing
    let mut s = prime_signal::LadderState::REST;
    let mut out = vec![];
    for at in 0..96_000 {
        let (y, t) = prime_signal::ladder_step(s, if at == 0 { 1.0 } else { 0.0 }, 1000.0, 1.0, R);
        s = t; out.push(y.low_24);
    }
    let l = |r: std::ops::Range<usize>| out[r].iter().fold(0.0_f32, |a, x| a.max(x.abs()));
    println!("sing at 1.0: {} then {}", l(4000..8000), l(90_000..96_000));
}

#[test]
fn delays() {
    let ring: Vec<f32> = (0..4096).map(|i| ((i * 7919) % 4096) as f32 / 2048.0 - 1.0).collect();
    let mut past = crate::past::Past::new(R);
    for x in &ring { past.push(*x); }
    let mut most = 0.0_f32;
    for i in 0..29_000 {
        let d = 2.0 + i as f32 / 10.0 * 1.0007;
        most = most.max((past.read(d) - prime_signal::delay_read(&ring, 4095, d - 1.0)).abs());
    }
    println!("delay apart {most:e}");
    for d in [2.0, 1.5, 1.0, 0.0, f32::NAN] { println!("their read at {d}: {} (ring end {:?})", prime_signal::delay_read(&ring, 4095, d), &ring[4092..]); }
}

#[test]
fn syncs() {
    for hz in [55.0, 440.0, 1047.0, 2093.0, 4187.0] {
        for times in [1.0_f32, 1.5, 2.0, 2.83, 4.0, 5.3, 8.0, 11.3, 20.0] {
            let (mut p, mut q) = (0.0, 0.0);
            let (mut most, mut sq) = (0.0_f32, 0.0_f32);
            for _ in 0..48_000 {
                let whole = (1_u8..=times as u8).map(move |f| (f32::from(f) / times, 1.0));
                let (y, a) = falls_step(p, hz, R, whole.chain([(0.0, times.fract())]));
                let (z, b) = prime_osc::sync_saw_step(q, hz, times, R);
                p = a; q = b;
                most = most.max((y - z).abs()); sq += (y - z) * (y - z);
            }
            println!("sync {hz} x{times} inner {:.0} Hz: apart {most:.4}, {:.0} dB", hz * times, db((sq / 48_000.0).sqrt()));
        }
    }
    // a sweep across whole ratios
    let (mut p, mut last, mut jump) = (0.0, 0.0, 0.0_f32);
    let (mut p2, mut last2, mut jump2) = (0.0, 0.0, 0.0_f32);
    let hz = 55.0;
    for at in 0..48_000 {
        let t = 1.0 + 7.0 * at as f32 / 48_000.0;
        let (z, b) = prime_osc::sync_saw_step(p, hz, t, R); p = b;
        let whole = (1_u8..=t as u8).map(move |f| (f32::from(f) / t, 1.0));
        let (y, a) = falls_step(p2, hz, R, whole.chain([(0.0, t.fract())])); p2 = a;
        if at > 0 { jump = jump.max((z - last as f32).abs()); jump2 = jump2.max((y - last2 as f32).abs()); }
        last = z; last2 = y;
    }
    println!("sweep: biggest step theirs {jump}, ours {jump2}");
}
#[test]
fn odds() {
    use prime_signal::{LadderState as L, fold_step, ladder_step as l, soft_limit};
    println!("rate 0: {:?}", l(L::REST, 0.5, 1000.0, 0.5, 0.0).0);
    println!("svf rate 0: {:?}", prime_signal::svf_step(prime_signal::SvfState::REST, 0.5, 1000.0, 0.7, 0.0).0);
    println!("cutoff NaN {:?} res NaN {:?}", l(L::REST, 0.5, f32::NAN, 0.5, R).0, l(L::REST, 0.5, 1000.0, f32::NAN, R).0);
    println!("sync NaN/inf {:?} {:?} rate0 {:?}", prime_osc::sync_saw_step(0.1, 440.0, f32::NAN, R), prime_osc::sync_saw_step(0.1, 440.0, f32::INFINITY, R), prime_osc::sync_saw_step(0.1, 440.0, 2.0, 0.0));
    let mut most = 0.0_f32;
    for c in [12_000.0, 16_000.0, 21_600.0, 23_520.0] { let mut s = L::REST; for i in 0..48_000 { let x = if (i / 7) % 2 == 0 { 9.0 } else { -9.0 }; let (y, t) = l(s, x, c, 0.975, R); s = t; most = most.max(y.low_24.abs()); } println!("{c}: most {most}"); }
    let mut e = 0.0_f32;
    for k in 0..1280 { let n = k as f32 / 10.0; e = e.max((1200.0 * (prime_osc::note_to_freq(n) / (440.0 * ((n - 69.0) / 12.0).exp2())).log2()).abs()).max(100.0 * (prime_osc::freq_to_note(prime_osc::note_to_freq(n)) - n).abs()); }
    println!("notes {e} cents, limit {} {} fold {}", soft_limit(2.0, 0.8), soft_limit(f32::INFINITY, 0.8), fold_step(0.0, f32::MAX));
    println!("fold nan? {} limit nan {}", fold_step(f32::MAX, -f32::MAX), soft_limit(f32::NAN, 0.8));
}
