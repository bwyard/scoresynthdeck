//! The app with MIDI devices that only exist in Linux, but that every program there sees as real ones.
//!
//! This needs the sequencer of Linux, and connects to every MIDI device there is. So it only runs when somebody
//! asks for it with `VIRTUAL_MIDI=1`.

use crate::app::{App, locked};
use crate::beat::{BeatState, BeatWay, cables};
use crate::midi;
use deck_core::{Alone, BEAT, Order};
use midir::os::unix::{VirtualInput, VirtualOutput};
use midir::{MidiInput, MidiOutput, MidiOutputConnection};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::{JoinHandle, sleep, spawn};
use std::time::{Duration, Instant};

const LATE: Duration = Duration::from_millis(20);

/// They would hear each other, so only one goes at a time.
static ONE: Mutex<()> = Mutex::new(());

fn is_asked_for() -> Option<MutexGuard<'static, ()>> {
    let is_asked_for = std::env::var_os("VIRTUAL_MIDI").is_some_and(|it| !it.is_empty());
    if !is_asked_for {
        println!("not tested, because VIRTUAL_MIDI is not set");
    }
    is_asked_for.then(|| locked(&ONE))
}

/// When which beat was heard.
type Heard = Arc<Mutex<Vec<(Instant, f64)>>>;

/// A sound card that nobody hears. It asks for 10 ms at a time.
struct Card {
    is_on: Arc<AtomicBool>,
    heard: Heard,
    works: Option<JoinHandle<()>>,
}

impl Card {
    fn new(app: &App) -> Self {
        let (is_on, heard) = (Arc::new(AtomicBool::new(true)), Heard::default());
        let (goes_on, tells, app) = (Arc::clone(&is_on), Arc::clone(&heard), app.clone());
        let works = spawn(move || {
            let mut speakers = app.speakers((48_000, 1), Alone::default());
            let mut output = [0.0_f32; 480];
            let begun = Instant::now();
            let blocks = (1_u32..).map(|block| begun + Duration::from_millis(10) * block);
            for next in blocks.take_while(|_| goes_on.load(Ordering::Relaxed)) {
                sleep(next.saturating_duration_since(Instant::now()));
                speakers.fill(&mut output, &app.wires, (Instant::now(), LATE));
                if let Some(tick) = app.wires.position() {
                    let at = next + LATE + Duration::from_millis(10);
                    locked(&tells).push((at, tick as f64 / BEAT as f64));
                }
            }
        });
        Self {
            is_on,
            heard,
            works: Some(works),
        }
    }
}

impl Drop for Card {
    fn drop(&mut self) {
        self.is_on.store(false, Ordering::Relaxed);
        if let Some(works) = self.works.take() {
            let _ = works.join();
        }
    }
}

fn deck() -> (App, Card) {
    let app = App::quiet_with(cables::Real);
    app.share_beats();
    let names = Arc::default();
    midi::listen(app.reach(), names);
    let card = Card::new(&app);
    (app, card)
}

fn until(what: &str, is_so: impl Fn() -> bool) {
    let end = Instant::now() + Duration::from_secs(10);
    while !is_so() {
        assert!(Instant::now() < end, "never: {what}");
        sleep(Duration::from_millis(5));
    }
}

/// The middle and the worst of them, in milliseconds.
fn spread(mut all: Vec<f64>) -> (f64, f64, f64) {
    all.sort_by(f64::total_cmp);
    let at = |part: usize| all.get(all.len() * part / 100).copied().unwrap_or(0.0) * 1e3;
    (at(50), at(99), all.last().copied().unwrap_or(0.0) * 1e3)
}

/// What came, when, and what the driver says about that in millionths of a second.
type Mail = Arc<Mutex<VecDeque<(Instant, Vec<u8>, u64)>>>;

fn drum_box(name: &str) -> (Mail, impl Sized) {
    let got = Mail::default();
    let into = Arc::clone(&got);
    let input = MidiInput::new(name).unwrap();
    let hear = move |stamp: u64, bytes: &[u8], (): &mut ()| {
        locked(&into).push_back((Instant::now(), bytes.to_vec(), stamp));
    };
    (got, input.create_virtual("in", hear, ()).unwrap())
}

#[test]
fn the_deck_leads_a_device_that_is_plugged_in_and_out() {
    let Some(_alone) = is_asked_for() else {
        return;
    };
    let name = "Pretend drums";
    let (got, cable) = drum_box(name);
    let (app, card) = deck();
    let label = || {
        app.shared_beat()
            .outputs
            .iter()
            .find(|it| it.contains(name))
            .cloned()
    };
    app.use_output(label());
    assert!(
        app.shared_beat().output.is_some(),
        "{:?}",
        app.shared_beat()
    );
    app.share_beat(BeatWay::Leads);
    until("it leads", || app.shared_beat().state == BeatState::Leads);
    sleep(Duration::from_millis(500));
    assert!(locked(&got).is_empty());
    let (count_in, whole) = (true, false);
    app.conduct(Order::Run { count_in, whole });
    sleep(Duration::from_secs(12));
    app.conduct(Order::Stop);
    until("it stops", || {
        locked(&got).back().is_some_and(|it| it.1 == [0xFC])
    });
    let mail = std::mem::take(&mut *locked(&got));
    let starts = mail.iter().filter(|it| it.1 == [0xFA]).count();
    assert_eq!(starts, 1);
    let ticks: Vec<Instant> = mail
        .iter()
        .filter_map(|(at, bytes, _)| (bytes[..] == [0xF8]).then_some(*at))
        .collect();
    let gap = 60.0 / f64::from(app.tempo()) / 24.0;
    let off = |two: &[Instant]| ((two[1] - two[0]).as_secs_f64() - gap).abs();
    let (middle, most, worst) = spread(ticks.windows(2).map(off).collect());
    println!("between ticks: middle {middle:.3} ms off, 99% {most:.3} ms, worst {worst:.3} ms");
    let stamps: Vec<_> = mail
        .iter()
        .filter_map(|(_, bytes, stamp)| (bytes[..] == [0xF8]).then_some(*stamp))
        .collect();
    let off = |two: &[u64]| ((two[1] - two[0]) as f64 / 1e6 - gap).abs();
    let (middle, most, worst) = spread(stamps.windows(2).map(off).collect());
    println!("by its stamps: middle {middle:.3} ms off, 99% {most:.3} ms, worst {worst:.3} ms");
    let heard = locked(&card.heard).clone();
    let place = |at: Instant| {
        let two = heard.windows(2).find(|two| two[1].0 > at)?;
        let part = (at.checked_duration_since(two[0].0)?).as_secs_f64()
            / (two[1].0 - two[0].0).as_secs_f64();
        Some((two[1].1 - two[0].1).mul_add(part, two[0].1))
    };
    let from = |tick: usize| tick as f64 / 24.0 - 4.0;
    let late = ticks.iter().enumerate().filter_map(|(tick, at)| {
        let beats = place(*at)? - from(tick);
        Some((beats * gap * 24.0).abs())
    });
    let (middle, most, worst) = spread(late.collect());
    println!("tick and sound: middle {middle:.3} ms apart, 99% {most:.3} ms, worst {worst:.3} ms");
    assert!(middle < 3.0, "{middle}");

    app.conduct(Order::Run {
        count_in: false,
        whole,
    });
    until("it plays", || locked(&got).len() > 20);
    drop(cable);
    until("nobody is there", || {
        app.shared_beat().state == BeatState::NoDevice
    });
    let (got, _cable) = drum_box(name);
    until("it leads again", || !locked(&got).is_empty());
    sleep(Duration::from_millis(300));
    let first: Vec<_> = locked(&got).iter().map(|it| it.1.clone()).collect();
    assert!(first.iter().any(|bytes| bytes[0] == 0xF2), "{first:?}");
    assert!(first.contains(&vec![0xFB]), "{first:?}");
    app.share_beat(BeatWay::Off);
    until("the others stop", || {
        locked(&got).back().is_some_and(|it| it.1 == [0xFC])
    });
}

/// Sends ticks from a thread of its own, which is as late as any other program.
fn ticks(out: &mut MidiOutputConnection, bpm: f64, seconds: f64) -> Instant {
    let step = 60.0 / bpm / 24.0;
    out.send(&[0xFA]).unwrap();
    let begun = Instant::now() + Duration::from_millis(2);
    for tick in 0..(seconds / step) as u32 {
        let at = begun + Duration::from_secs_f64(f64::from(tick) * step);
        sleep(at.saturating_duration_since(Instant::now()));
        out.send(&[0xF8]).unwrap();
    }
    begun
}

#[test]
fn the_deck_follows_a_device() {
    let Some(_alone) = is_asked_for() else {
        return;
    };
    let output = MidiOutput::new("Pretend clock").unwrap();
    let mut out = output.create_virtual("out").unwrap();
    let (app, card) = deck();
    app.share_beat(BeatWay::Follows);
    // Time to find the device.
    sleep(Duration::from_secs(4));
    assert_eq!(app.shared_beat().state, BeatState::Waits);
    let bpm = 128.0;
    let begun = ticks(&mut out, bpm, 12.0);
    assert_eq!(app.shared_beat().state, BeatState::Follows);
    out.send(&[0xFC]).unwrap();
    until("it stops", || app.wires.position().is_none());
    let heard = locked(&card.heard).clone();
    let off = |(at, beat): &(Instant, f64)| {
        let seconds = at.saturating_duration_since(begun).as_secs_f64();
        (seconds > 3.0).then_some((seconds - beat * 60.0 / bpm).abs())
    };
    let (middle, most, worst) = spread(heard.iter().filter_map(off).collect());
    println!(
        "device and sound: middle {middle:.3} ms apart, 99% {most:.3} ms, worst {worst:.3} ms"
    );
    assert!(heard.len() > 1_000 && middle < 3.0, "{middle}");
    until("it waits again", || {
        app.shared_beat().state == BeatState::Waits
    });
}

#[test]
fn a_deck_follows_a_deck() {
    let Some(_alone) = is_asked_for() else {
        return;
    };
    let output = MidiOutput::new("Pretend cable").unwrap();
    let mut out = output.create_virtual("out").unwrap();
    let input = MidiInput::new("Pretend plug").unwrap();
    let pass = move |_: u64, bytes: &[u8], (): &mut ()| out.send(bytes).unwrap();
    let _cable = input.create_virtual("in", pass, ()).unwrap();
    let ((one, first), (two, second)) = (deck(), deck());
    two.edit(deck_core::Change::Tempo { tempo: 80.0 }).unwrap();
    two.share_beat(BeatWay::Follows);
    let plug = |it: &&String| it.contains("Pretend plug");
    one.use_output(one.shared_beat().outputs.iter().find(plug).cloned());
    one.share_beat(BeatWay::Leads);
    sleep(Duration::from_secs(4));
    let (count_in, whole) = (true, false);
    one.conduct(Order::Run { count_in, whole });
    sleep(Duration::from_secs(8));
    one.edit(deck_core::Change::Tempo { tempo: 126.0 }).unwrap();
    sleep(Duration::from_secs(6));
    let (first, second) = (locked(&first.heard).clone(), locked(&second.heard).clone());
    one.conduct(Order::Stop);
    until("the other one stops", || two.wires.position().is_none());
    // Two seconds after the start and after the other speed.
    let begun = second[0].0;
    let apart = second.iter().filter_map(|(at, beat)| {
        let before = first.windows(2).find(|it| it[1].0 >= *at)?;
        let [(from, low), (to, high)] = *before else {
            return None;
        };
        let part = at.checked_duration_since(from)?.as_secs_f64() / (to - from).as_secs_f64();
        let off = (low + (high - low) * part - beat).abs() * 60.0 / 126.0;
        let since = (*at - begun).as_secs_f64();
        let is_settled = (2.5..5.5).contains(&since) || since > 9.0;
        is_settled.then_some(off)
    });
    let (middle, most, worst) = spread(apart.collect());
    println!("two decks: middle {middle:.3} ms apart, 99% {most:.3} ms, worst {worst:.3} ms");
    assert!(second.len() > 800 && middle < 3.0, "{middle}");
}
