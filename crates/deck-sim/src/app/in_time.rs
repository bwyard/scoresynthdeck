//! The whole app beside other MIDI devices, in a time of its own that runs as fast as the computer can.
//!
//! What could go wrong, and the test that would show it:
//!
//! 1. The others hear another beat than what is heard: `every_tick_goes_out_when_its_sound_is_heard`
//! 2. A device is opened that nobody chose: `only_the_chosen_device_is_opened_and_only_to_lead`
//! 3. A device that is pulled out or comes later is out of step: `a_device_can_be_plugged_in_and_out_while_it_plays`
//! 4. Shaky ticks make the sound shake: `it_stays_with_a_shaky_clock_and_does_not_shake_itself`
//! 5. The song keeps the speed of the other device: the same test
//! 6. Start, stop, continue and position go to the wrong place: `it_plays_and_stops_with_the_other_device`
//! 7. A lost tick leaves the deck behind: `a_lost_tick_leaves_nothing_behind`
//! 8. A clock that is gone stops the show, or comes back in the wrong place: `it_plays_on_without_a_clock`
//! 9. Play on the deck comes between two beats: `play_waits_for_the_next_bar_of_the_other_device`
//! 10. Rubbish makes it stop, hang or run away: `whatever_comes_it_plays_on`
//! 11. Two decks drift apart in hours: `two_decks_stay_together_for_hours`
//! 12. Without a shared beat anything is different: `off_changes_nothing`
//!
//! What can go wrong with a pushed speed and in a show is in `in_time/shows.rs`.

mod shows;

use super::{App, locked};
use crate::audio::Speakers;
use crate::beat::cables::pretend::Pretend;
use crate::beat::{BeatState, BeatWay, SharedBeat};
use deck_core::{Alone, Arrange, BEAT, Change, Order, STEP, Song};
use proptest::prelude::*;
use serde_json::Value;
use std::collections::VecDeque;
use std::time::{Duration, Instant};

const RATE: u32 = 48_000;
const FRAMES: usize = 480;
const LATE: Duration = Duration::from_millis(20);
/// How often the beat has its turn.
const TURN: f64 = 0.001;
const DRUMS: &str = "Drums";

type Mail = VecDeque<(f64, Vec<u8>)>;

/// An app with a pretend sound card, which can count a little faster or slower than the right time.
struct Show {
    app: App,
    devices: Pretend,
    speakers: Speakers<Alone>,
    base: Instant,
    now: f64,
    next_sound: f64,
    sound_every: f64,
    /// When which beat was heard. A loop goes on counting.
    heard: Vec<(f64, f64)>,
    sound: Vec<f32>,
    /// What was sent to other devices, and when.
    sent: Mail,
}

fn song(bars: u8) -> Song {
    let steps = (0..16).step_by(4).map(|step| Change::Step {
        part: 1,
        step,
        note: Some(36),
    });
    let song = Song {
        tempo: 120.0,
        bars,
        ..Song::default()
    };
    steps.fold(song, Song::changed)
}

impl Show {
    fn new(song: Song) -> Self {
        let devices = Pretend::default();
        locked(&devices.there).push(DRUMS);
        let app = App::quiet_with(devices.clone());
        app.step(Order::Open, |recorder| recorder.opened(song));
        Self::of(app, devices)
    }

    fn of(app: App, devices: Pretend) -> Self {
        let speakers = app.speakers((RATE, 1), Alone::default());
        app.wires.order(Order::Click(false));
        Self {
            app,
            devices,
            speakers,
            base: Instant::now() + Duration::from_secs(1),
            now: 0.0,
            next_sound: 0.0,
            sound_every: FRAMES as f64 / f64::from(RATE),
            heard: Vec::new(),
            sound: Vec::new(),
            sent: Mail::new(),
        }
    }

    fn at(&self, seconds: f64) -> Instant {
        self.base + Duration::from_secs_f64(seconds)
    }

    /// Goes on until then, and gets this mail meanwhile.
    fn pass(&mut self, until: f64, mail: &mut Mail) {
        while self.now < until {
            while let Some((at, bytes)) = mail.pop_front_if(|(at, _)| *at <= self.now) {
                let stamp = ((at + 1_000.0) * 1e6) as u64;
                let now = self.at(at);
                self.app.beat.post(DRUMS, now, stamp, &bytes);
            }
            if self.now >= self.next_sound {
                let mut output = [0.0_f32; FRAMES];
                // The thread of the sound never comes at exactly the right moment.
                let shake = (self.now * 7_919.0).sin().abs() * 0.0008;
                let now = self.at(self.next_sound + shake);
                self.speakers
                    .fill(&mut output, &self.app.wires, (now, LATE));
                self.next_sound += self.sound_every;
                if let Some(tick) = self.app.wires.position() {
                    let heard = self.next_sound + LATE.as_secs_f64();
                    self.heard.push((heard, tick as f64 / BEAT as f64));
                }
                self.sound.extend(output);
            }
            self.app.turn_beat(self.at(self.now));
            for (_, bytes) in locked(&self.devices.sent).drain(..) {
                self.sent.push_back((self.now, bytes));
            }
            self.now += TURN;
        }
    }

    fn conduct(&self, order: Order) {
        self.app.conduct_at(order, self.at(self.now));
    }

    fn quietly(&mut self, seconds: f64) {
        self.pass(self.now + seconds, &mut Mail::new());
    }

    fn told(&self) -> Vec<(String, Value)> {
        super::pretend::window::told(&self.app)
    }

    fn state(&self) -> SharedBeat {
        self.app.shared_beat()
    }

    /// How far the sound was from where it should be, in seconds, at its worst since then.
    fn worst(&self, since: f64, bpm: f64, should: impl Fn(f64) -> f64) -> f64 {
        let heard = self.heard.iter().filter(|(at, _)| *at > since);
        let off = heard.map(|(at, beat)| ((beat - should(*at)) * 60.0 / bpm).abs());
        off.fold(0.0, f64::max)
    }
}

/// Ticks from a start on, each with a shake.
fn drums(begins: f64, bpm: f64, seconds: f64, shake: impl Fn(u32) -> f64) -> Mail {
    let step = 60.0 / bpm / 24.0;
    let count = (seconds / step) as u32;
    let ticks = (0..count).map(|tick| (begins + f64::from(tick) * step + shake(tick), vec![0xF8]));
    std::iter::once((begins - 0.001, vec![0xFA]))
        .chain(ticks)
        .collect()
}

fn shaky(tick: u32) -> f64 {
    f64::from(tick * 7_919 % 1_000) * 3e-6
}

fn is(state: &SharedBeat, wanted: BeatState) -> bool {
    let json = serde_json::to_value(state).unwrap();
    json["state"] == serde_json::to_value(wanted).unwrap()
}

fn follower() -> Show {
    let show = Show::new(song(2));
    show.app.share_beat(BeatWay::Follows);
    show
}

fn leader(song: Song) -> Show {
    let show = Show::new(song);
    show.app.use_output(Some(DRUMS.into()));
    show.app.share_beat(BeatWay::Leads);
    show
}

fn run(count_in: bool, whole: bool) -> Order {
    Order::Run { count_in, whole }
}

#[test]
fn every_tick_goes_out_when_its_sound_is_heard() {
    let copy = Change::Arrange { how: Arrange::Copy };
    let mut show = leader(song(1).changed(copy));
    show.quietly(0.5);
    show.conduct(run(true, true));
    show.quietly(3.0);
    show.app.edit(Change::Tempo { tempo: 90.0 }).unwrap();
    show.quietly(10.0);
    let mut beat = -4.0;
    let mut began = 0;
    for (at, bytes) in &show.sent {
        match bytes[..] {
            [0xF8] => {
                let heard = &show.heard;
                let next = heard.iter().position(|(heard, _)| heard > at).unwrap();
                let (before, after) = (heard[next.max(1) - 1], heard[next.max(1)]);
                let part = (at - before.0) / (after.0 - before.0);
                let place = before.1 + (after.1 - before.1) * part;
                // Its turn comes every millisecond, and the place is a whole number of ticks.
                assert!((place - beat).abs() < 0.005, "{place} and not {beat}");
                beat += 1.0 / 24.0;
            }
            [0xFA] => {
                began += 1;
                assert!(beat.abs() < 1e-6, "it began at {beat}");
            }
            [0xFC] => assert!((beat - 8.0).abs() < 1e-6, "it ended at {beat}"),
            _ => panic!("{bytes:?}"),
        }
    }
    assert_eq!(began, 1);
    assert_eq!(show.sent.back().map(|it| it.1.clone()), Some(vec![0xFC]));
}

#[test]
fn a_jump_a_place_in_the_song_and_another_part_are_told() {
    let copy = Change::Arrange { how: Arrange::Copy };
    let mut show = leader(song(1).changed(copy));
    let others = |show: &mut Show| -> Vec<Vec<u8>> {
        let sent = show.sent.drain(..).map(|it| it.1);
        sent.filter(|bytes| bytes[..] != [0xF8]).collect()
    };
    let (from, place) = (BEAT, Some(1));
    show.conduct(Order::RunFrom { from, place });
    show.quietly(1.0);
    // The second bar and one beat, in sixteenths.
    assert_eq!(others(&mut show), [vec![0xF2, 20, 0], vec![0xFB]]);
    show.conduct(Order::RunFrom {
        from: 0,
        place: Some(0),
    });
    show.quietly(0.5);
    assert_eq!(others(&mut show), [vec![0xFC], vec![0xFA]]);
    show.conduct(run(false, false));
    show.quietly(0.5);
    assert_eq!(others(&mut show), [vec![0xFC], vec![0xFA]]);
    // A part that comes at the next bar goes on in time, so nobody has to hear of it.
    show.app.go_on_at(Some(0)).unwrap();
    show.quietly(4.0);
    assert_eq!(others(&mut show), [] as [Vec<u8>; 0]);
    show.conduct(Order::Stop);
    show.quietly(0.5);
    assert_eq!(others(&mut show), [vec![0xFC]]);
    show.quietly(1.0);
    assert!(show.sent.is_empty());
}

#[test]
fn only_the_chosen_device_is_opened_and_only_to_lead() {
    let show = Show::new(song(1));
    let opened = || locked(&show.devices.opened).clone();
    assert!(is(&show.state(), BeatState::Off));
    show.app.share_beat(BeatWay::Leads);
    assert!(is(&show.state(), BeatState::NoDevice));
    show.app.use_output(Some("Synth".into()));
    assert!(is(&show.state(), BeatState::NoDevice));
    show.app.share_beat(BeatWay::Follows);
    show.app.use_output(Some(DRUMS.into()));
    assert!(is(&show.state(), BeatState::Waits));
    assert_eq!(opened(), [] as [&str; 0]);
    show.app.share_beat(BeatWay::Leads);
    assert!(is(&show.state(), BeatState::Leads));
    assert_eq!(opened(), [DRUMS]);
    assert_eq!(locked(&show.app.chosen).beat, show.app.beat.chosen());
}

#[test]
fn a_device_can_be_plugged_in_and_out_while_it_plays() {
    let mut show = leader(song(2));
    show.conduct(run(false, false));
    show.quietly(1.0);
    locked(&show.devices.there).clear();
    show.quietly(1.0);
    show.app.beat.plug();
    assert!(is(&show.state(), BeatState::NoDevice));
    show.sent.clear();
    locked(&show.devices.there).push(DRUMS);
    show.app.beat.plug();
    show.quietly(1.0);
    // It gets the place and not only ticks, and never a stop that is for nothing.
    let first: Vec<_> = show.sent.iter().map(|it| it.1.clone()).collect();
    let begins = first.iter().position(|bytes| bytes[..] == [0xFB]).unwrap();
    assert!(begins < 8 && first[begins - 1][0] == 0xF2);
    assert!(first[..begins - 1].iter().all(|bytes| bytes[..] == [0xF8]));
    show.app.share_beat(BeatWay::Off);
    assert_eq!(
        locked(&show.devices.sent).last().map(|it| it.1.clone()),
        Some(vec![0xFC])
    );
}

#[test]
fn it_stays_with_a_shaky_clock_and_does_not_shake_itself() {
    for bpm in [97.0, 120.0, 151.3] {
        let mut show = follower();
        let mut mail = drums(1.0, bpm, 60.0, shaky);
        show.pass(4.0, &mut mail);
        let mut speeds = Vec::new();
        while show.now < 60.0 {
            show.pass(show.now + 0.02, &mut mail);
            speeds.push(show.app.wires.led().unwrap().speed);
        }
        // Every tick is 1.5 ms late on average.
        let should = |at: f64| (at - 1.0015) * bpm / 60.0;
        let worst = show.worst(4.0, bpm, should);
        let (low, high) = speeds.iter().fold((f64::MAX, 0.0_f64), |(low, high), it| {
            (low.min(*it), high.max(*it))
        });
        println!(
            "at {bpm}: {:.2} ms off, speed {low:.2} to {high:.2}",
            worst * 1e3
        );
        assert!(worst < 0.0025, "{worst}");
        assert!(high / low < 1.006, "{low} to {high}");
        assert!(is(&show.state(), BeatState::Follows));
        // The song keeps its own, and it is heard again.
        assert!((song_tempo(&show) - 120.0).abs() < f32::EPSILON);
        show.app.share_beat(BeatWay::Off);
        assert_eq!(show.app.wires.led(), None);
        let from = show.heard.len();
        show.pass(show.now + 2.0, &mut Mail::new());
        let own = &show.heard[from..];
        let (first, last) = (own[1], own[own.len() - 1]);
        let speed = (last.1 - first.1) / (last.0 - first.0) * 60.0;
        assert!((speed - 120.0).abs() < 0.1, "{speed}");
    }
}

fn song_tempo(show: &Show) -> f32 {
    show.app.look(|recorder| recorder.song().tempo)
}

#[test]
fn it_plays_and_stops_with_the_other_device() {
    let mut show = follower();
    let mut mail = drums(1.0, 120.0, 5.0, |_| 0.0);
    mail.push_back((5.99, vec![0xFC]));
    // From the third bar on, which is the first one of the loop again, and one beat.
    mail.push_back((7.0, vec![0xF2, 36, 0]));
    mail.push_back((7.001, vec![0xFB]));
    mail.extend(drums(7.01, 120.0, 3.0, |_| 0.0).into_iter().skip(1));
    show.pass(5.0, &mut mail);
    for since in [1.0, 1.25, 1.5, 2.0, 2.5, 3.0] {
        let worst = show.worst(since, 120.0, |at| (at - 1.0) * 2.0);
        println!("{since} s: {:.1} ms late", worst * 1e3);
    }
    assert!(show.worst(3.0, 120.0, |at| (at - 1.0) * 2.0) < 0.002);
    show.pass(6.5, &mut mail);
    assert_eq!(show.app.wires.position(), None);
    show.pass(10.0, &mut mail);
    // The loop has two bars, so the deck counts from 1 and the other device from 9.
    let should = |at: f64| (at - 7.01) * 2.0 + 1.0;
    assert!(show.worst(8.8, 120.0, should) < 0.002);
    let led: Vec<_> = show
        .told()
        .into_iter()
        .filter_map(|(what, how)| (what == "led").then_some(how))
        .collect();
    assert_eq!(led, ["part", "stop", "part"]);
}

#[test]
fn it_begins_in_the_whole_song_and_stops_after_its_end() {
    let copy = Change::Arrange { how: Arrange::Copy };
    let mut show = Show::new(song(1).changed(copy));
    show.app.share_beat(BeatWay::Follows);
    show.app.plays_whole(true);
    // Its second part, from the third beat on.
    let mut mail = Mail::from([(0.9, vec![0xF2, 24, 0]), (0.95, vec![0xFB])]);
    mail.extend(drums(1.0, 120.0, 4.0, |_| 0.0).into_iter().skip(1));
    mail.extend([
        (5.1, vec![0xFC]),
        (5.2, vec![0xF2, 64, 0]),
        (5.3, vec![0xFB]),
    ]);
    mail.extend(drums(5.4, 120.0, 1.0, |_| 0.0).into_iter().skip(1));
    show.pass(1.2, &mut mail);
    let place = show.app.wires.position().unwrap();
    assert!((BEAT * 6..BEAT * 7).contains(&place), "{place}");
    show.pass(5.0, &mut mail);
    assert_eq!(show.app.wires.position(), None);
    let begun = show.heard.len();
    show.pass(6.5, &mut mail);
    assert_eq!(show.heard.len(), begun);
}

#[test]
fn a_lost_tick_leaves_nothing_behind() {
    let mut show = follower();
    let mut mail = drums(1.0, 120.0, 20.0, |_| 0.0);
    // One, two at once, and two close together.
    let mut at = 0;
    mail.retain(|_| {
        at += 1;
        ![200, 300, 301, 400, 402].contains(&at)
    });
    show.pass(20.0, &mut mail);
    assert!(show.worst(3.0, 120.0, |at| (at - 1.0) * 2.0) < 0.002);
}

#[test]
fn it_plays_on_without_a_clock() {
    let mut show = follower();
    let mut mail = drums(1.0, 90.0, 40.0, |_| 0.0);
    // The cable is out for three seconds, and the other device plays on.
    mail.retain(|(at, _)| !(10.0..13.0).contains(at));
    show.pass(12.0, &mut mail);
    assert!(is(&show.state(), BeatState::Lost));
    assert!(show.app.wires.position().is_some());
    show.pass(30.0, &mut mail);
    assert!(is(&show.state(), BeatState::Follows));
    let worst = show.worst(3.5, 90.0, |at| (at - 1.0) * 1.5);
    assert!(worst < 0.003, "{worst}");
    // It is gone for good. The speed stays until somebody presses Stop, and then the song has its own again.
    show.quietly(5.0);
    assert!((show.app.wires.led().unwrap().speed - 90.0).abs() < 0.01);
    show.conduct(Order::Stop);
    show.quietly(0.5);
    assert!(is(&show.state(), BeatState::Waits));
    assert_eq!(show.app.wires.led(), None);
    show.conduct(run(false, false));
    show.quietly(0.5);
    assert!(show.app.wires.position().is_some());
    assert_eq!(show.app.wires.led(), None);
}

#[test]
fn play_waits_for_the_next_bar_of_the_other_device() {
    for (order, begins_at) in [
        (run(false, false), 0.0),
        (run(true, false), -4.0),
        (
            Order::RunFrom {
                from: STEP * 5,
                place: None,
            },
            1.25,
        ),
    ] {
        let mut show = follower();
        let mut mail = drums(1.0, 120.0, 20.0, |_| 0.0);
        show.pass(3.3, &mut mail);
        show.conduct(Order::Stop);
        show.pass(3.4, &mut mail);
        assert_eq!(show.app.wires.position(), None);
        show.heard.clear();
        // The other device is in its second bar.
        show.conduct(order);
        show.pass(3.6, &mut mail);
        show.pass(12.0, &mut mail);
        let (first, _) = show.heard[0];
        assert!(first < 5.7, "{first}");
        let should = |at: f64| (at - 1.0) * 2.0;
        // A whole number of bars lies between them.
        let off = |at: f64, beat: f64| {
            let apart = should(at) - beat;
            (apart - (apart / 4.0).round() * 4.0) / 2.0
        };
        assert!(show.heard[0].1 - begins_at < 0.1);
        let late = show.heard.iter().filter(|(at, _)| *at > 7.0);
        let worst = late.fold(0.0_f64, |worst, (at, beat)| {
            worst.max(off(*at, *beat).abs())
        });
        assert!(worst < 0.002, "{worst}");
        assert!(off(show.heard[0].0, show.heard[0].1).abs() < 0.03);
    }
}

#[test]
fn two_decks_stay_together_for_hours() {
    // Every hour takes more than a minute. Give it more with HOURS=4.
    let asked = std::env::var("HOURS").ok();
    let hours = asked.and_then(|it| it.parse().ok()).unwrap_or(0.25);
    let mut one = leader(song(4));
    let mut two = Show::new(song(4).changed(Change::Tempo { tempo: 80.0 }));
    two.app.share_beat(BeatWay::Follows);
    // No two sound cards are equally fast.
    one.sound_every *= 1.0001;
    two.sound_every *= 0.9999;
    one.conduct(run(true, false));
    let mut worst = 0.0_f64;
    while one.now < hours * 3600.0 {
        let next = one.now + 0.01;
        one.pass(next, &mut Mail::new());
        let mut sent = std::mem::take(&mut one.sent);
        two.pass(next, &mut sent);
        assert!(sent.is_empty());
        if one.now > 8.0 {
            let beat_at = |show: &Show| {
                let [.., (at, beat)] = show.heard[..] else {
                    panic!("nothing plays")
                };
                beat - at * 2.0
            };
            worst = worst.max((beat_at(&one) - beat_at(&two)).abs() / 2.0);
        }
        let keep = |show: &mut Show| {
            show.sound.clear();
            show.heard.drain(..show.heard.len().saturating_sub(1));
        };
        keep(&mut one);
        keep(&mut two);
    }
    println!(
        "after {hours} hours never more than {:.2} ms apart",
        worst * 1e3
    );
    assert!(worst < 0.004, "{worst}");
}

#[test]
fn off_changes_nothing() {
    let play = |way: Option<BeatWay>| {
        let mut show = Show::new(song(1));
        if let Some(way) = way {
            show.app.share_beat(way);
            show.app.share_beat(BeatWay::Off);
        }
        show.conduct(run(true, false));
        show.pass(6.0, &mut drums(1.0, 90.0, 5.0, |_| 0.0));
        assert_eq!(show.app.wires.pieces.len(), 0);
        assert_eq!(*locked(&show.devices.opened), [] as [&str; 0]);
        show.sound
    };
    let own = play(None);
    assert!(own.iter().any(|x| x.abs() > 0.01));
    assert_eq!(own, play(Some(BeatWay::Leads)));
    assert_eq!(own, play(Some(BeatWay::Follows)));
}

/// Another device that sends anything at all, also what looks a little like a clock.
fn rubbish() -> impl Strategy<Value = Vec<(f64, Vec<u8>)>> {
    let bytes = prop_oneof![
        4 => Just(vec![0xF8]),
        1 => Just(vec![0xFA]),
        1 => Just(vec![0xFB]),
        1 => Just(vec![0xFC]),
        1 => (0_u8..=255, 0_u8..=255).prop_map(|(low, high)| vec![0xF2, low, high]),
        1 => prop::collection::vec(any::<u8>(), 1..7),
    ];
    let wait = prop_oneof![8 => 0.0..0.03, 1 => 0.0..0.0001, 1 => 0.0..1.0];
    prop::collection::vec((wait, bytes), 1..300)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    #[test]
    fn whatever_comes_it_plays_on(mail in rubbish(), whole in any::<bool>()) {
        let mut show = follower();
        show.app.plays_whole(whole);
        show.conduct(run(false, false));
        let mut at = 0.1;
        let mut mail: Mail = mail.into_iter().map(|(wait, bytes)| {
            at += wait;
            (at, bytes)
        }).collect();
        while show.now < at + 0.1 {
            show.pass(show.now + 0.05, &mut mail);
            if let Some(led) = show.app.wires.led() {
                prop_assert!((25.0..=340.0).contains(&led.speed), "{led:?}");
            }
        }
        show.quietly(1.0);
        show.conduct(Order::Stop);
        show.quietly(0.1);
        prop_assert_eq!(show.app.wires.position(), None);
        show.conduct(run(false, false));
        show.quietly(0.5);
        prop_assert!(show.app.wires.position().is_some());
        prop_assert!(show.sound.iter().all(|x| x.is_finite() && x.abs() <= 1.0));
    }
}

/// How even the ticks are on this computer, without the way through a driver. It says so with `--nocapture`.
#[test]
#[ignore = "it measures for 20 seconds, and says nothing about a computer that does something else meanwhile"]
fn how_even_the_ticks_are() {
    let mut show = leader(song(2));
    show.app.share_beats();
    show.app.conduct(run(false, false));
    let begun = Instant::now();
    for block in 1..2_000_u32 {
        let next = begun + Duration::from_millis(10) * block;
        std::thread::sleep(next.saturating_duration_since(Instant::now()));
        let now = (Instant::now(), LATE);
        let mut output = [0.0_f32; FRAMES];
        show.speakers.fill(&mut output, &show.app.wires, now);
    }
    let sent = std::mem::take(&mut *locked(&show.devices.sent));
    let ticks: Vec<_> = sent.iter().filter(|it| it.1 == [0xF8]).collect();
    let gap = |two: &[&(Instant, Vec<u8>)]| {
        ((two[1].0 - two[0].0).as_secs_f64() * 1e3 - 1_000.0 / 48.0).abs()
    };
    let mut gaps: Vec<_> = ticks.windows(2).map(gap).collect();
    gaps.sort_by(f64::total_cmp);
    let (middle, most) = (gaps[gaps.len() / 2], gaps[gaps.len() * 99 / 100]);
    let worst = gaps[gaps.len() - 1];
    println!(
        "{} ticks: {middle:.3} ms off, 99% {most:.3} ms, worst {worst:.3} ms",
        ticks.len()
    );
}
