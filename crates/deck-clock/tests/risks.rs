//! What could go wrong, and the test that would show it:
//!
//! 1. Ticks drift in a long song: `an_hour_has_every_tick_at_its_time`
//! 2. A tick is lost or doubled between two blocks: `however_time_is_cut_the_messages_are_the_same`
//! 3. A tick is lost or doubled when the speed changes: `a_change_of_speed_loses_no_tick`
//! 4. Others start at another place: `the_others_start_where_the_song_is`
//! 5. Leading and following do not agree: `following_gives_back_what_leads`
//! 6. The first tick after a start counts as the second: `a_start_is_place_0_with_the_tick_after_it`
//! 7. A stop, a continue or a position goes to the wrong place: `stop_continue_and_position_keep_the_place`
//! 8. Shaky ticks make the speed jump: `shaky_ticks_hardly_change_the_speed`
//! 9. A real change of speed is followed too late: `a_new_speed_is_reached_in_two_beats`
//! 10. A pulled cable is not noticed, or it never recovers: `a_pulled_cable_is_noticed_and_it_recovers`
//! 11. A tick inside another message breaks one of them: `a_tick_can_come_inside_a_position`
//! 12. A message changes on its way: `every_message_survives_its_bytes`
//! 13. Rubbish from a cable stops the app: `no_bytes_and_no_times_break_it`
//! 14. A lost tick leaves it a tick behind for ever: `a_lost_tick_is_counted_and_the_speed_stays`
//! 15. A slower speed is taken for lost ticks: `half_the_speed_is_not_a_lost_tick`
//! 16. A late tick is taken for a lost one: `a_late_tick_is_not_a_lost_one`
//! 17. The place shakes with the ticks: `the_place_hardly_shakes_and_goes_on_after_the_last_tick`
//! 18. The times of a driver make it worse: `the_times_of_a_driver_take_the_waiting_away`,
//!     `times_of_a_driver_that_make_no_sense_are_not_used`, `one_wrong_stamp_moves_no_other_time`
//! 19. A speed of 0 or less, or a number that is none, gives ticks without end: `useless_numbers_give_nothing`

#![allow(clippy::float_cmp, clippy::indexing_slicing)]

use deck_clock::{
    Follow, LAST_POSITION, LOST_AFTER, Lead, Message, Place, Reader, Stamps, State, TICKS_PER_BEAT,
    Timed, read, to_bytes,
};
use proptest::prelude::*;
use std::num::NonZeroU32;

const RATE: f64 = 48_000.0;
const HOUR: f64 = 3600.0;
const FOUR: NonZeroU32 = NonZeroU32::MIN.saturating_add(3);
/// By how much the time between ticks can be wrong when every tick is up to 2 ms off, in seconds.
const SHAKY: f64 = 0.000_123;

fn follow() -> Follow {
    Follow::new(FOUR)
}

fn tick_seconds(bpm: f64) -> f64 {
    60.0 / (bpm * TICKS_PER_BEAT)
}

fn ticks(follow: &Follow, times: impl IntoIterator<Item = f64>) -> Follow {
    times
        .into_iter()
        .fold(*follow, |follow, at| follow.hear(at, &[0xF8]))
}

fn even(from: f64, bpm: f64, count: u32) -> impl Iterator<Item = f64> {
    (0..count).map(move |tick| from + f64::from(tick) * tick_seconds(bpm))
}

fn hear_all(follow: &Follow, sent: &[Timed]) -> Follow {
    sent.iter().fold(*follow, |follow, it| {
        follow.hear(it.at, to_bytes(it.message).as_ref())
    })
}

fn is_near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

fn at(place: Place) -> (State, f64) {
    (place.state, place.beats)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    #[test]
    fn an_hour_has_every_tick_at_its_time(bpm in 20_u32..400, block in 64_u32..5000) {
        let step = RATE * tick_seconds(f64::from(bpm));
        let lead = Lead::new(f64::from(bpm), RATE, 0.0, 0.0).unwrap();
        // Half a tick longer, so that the last tick is not on the edge.
        let end = HOUR * RATE + step / 2.0;
        let blocks = (end / f64::from(block)).ceil() as u32;
        let edge = |n: u32| (f64::from(n) * f64::from(block)).min(end);
        let count = (0..blocks)
            .flat_map(|n| lead.messages(edge(n), edge(n + 1)))
            .filter(|it| it.message == Message::Tick)
            .try_fold(0_u32, |tick, it| {
                is_near(it.at, f64::from(tick) * step).then_some(tick + 1)
            });
        prop_assert_eq!(count, Some(bpm * 60 * 24 + 1));
    }
}

proptest! {
    #[test]
    fn however_time_is_cut_the_messages_are_the_same(
        bpm in 20.0..400.0,
        beats in -8.0..4000.0,
        from in -1e6..1e9,
        rate in prop::sample::select(vec![1.0, 44_100.0, RATE]),
        cuts in prop::collection::vec(0.0..1.0, 0..40),
        on_ticks in prop::collection::vec(0_usize..200, 0..10),
    ) {
        let lead = Lead::new(bpm, rate, from, beats).unwrap();
        let end = from + 4.0 * rate;
        let whole: Vec<_> = lead.messages(from, end).collect();
        prop_assert!(whole.iter().all(|it| (from..end).contains(&it.at)));
        prop_assert!(whole.is_sorted_by(|a, b| a.at <= b.at));
        let at_ticks = on_ticks.iter().filter_map(|n| whole.get(*n)).map(|it| it.at);
        let mut edges: Vec<_> = cuts
            .iter()
            .map(|cut| from + cut * 4.0 * rate)
            .chain(at_ticks)
            .chain([from, end])
            .collect();
        edges.sort_by(f64::total_cmp);
        let pieces: Vec<_> = edges
            .windows(2)
            .flat_map(|edge| lead.messages(edge[0], edge[1]))
            .collect();
        prop_assert_eq!(pieces, whole);
        for edge in edges.windows(2) {
            let mut piece = lead.messages(edge[0], edge[1]);
            prop_assert!(piece.all(|it| (edge[0]..edge[1]).contains(&it.at)));
        }
    }

    #[test]
    fn a_change_of_speed_loses_no_tick(
        first in 20.0..400.0,
        changes in prop::collection::vec((20.0..400.0, 0_u32..200, 0_u32..3), 1..12),
    ) {
        let lead = Lead::new(first, RATE, 0.0, 0.0).unwrap();
        let mut now = 0.0;
        let mut sent = Vec::new();
        let last = changes.into_iter().fold(lead, |lead, (bpm, blocks, edge)| {
            let to = now + f64::from(blocks) * 512.0;
            let on_tick = lead.messages(to, to + RATE).next().unwrap().at;
            // At any time, at a tick, or as soon after it as can be.
            let to = [to, on_tick, on_tick.next_up()][edge as usize];
            let soon = now.next_up().min(to);
            sent.extend(lead.messages(now, soon));
            sent.extend(lead.messages(soon, to));
            now = to;
            let next = lead.with_bpm(bpm, to).unwrap();
            assert_eq!(next.beats_at(to), lead.beats_at(to));
            next
        });
        sent.extend(last.messages(now, now.next_up()));
        sent.extend(last.messages(now.next_up(), now + RATE));
        let sent: Vec<_> = sent.iter().filter(|it| it.message == Message::Tick).collect();
        prop_assert!(sent.is_sorted_by(|a, b| a.at < b.at));
        let place = last.beats_at(now + RATE) * TICKS_PER_BEAT;
        let count = sent.len() as f64;
        prop_assert!((place - 1e-6..place + 1.0 + 1e-6).contains(&count), "{count}, {place}");
    }

    #[test]
    fn following_gives_back_what_leads(
        bpm in 20.0..400.0,
        beats in -4.0..4000.0,
        from in 0.0..1e5,
        length in 3.0..9.0,
    ) {
        let lead = Lead::new(bpm, 1.0, from, beats).unwrap();
        let now = from + length * 60.0 / bpm + if beats < 0.0 { 4.0 * 60.0 / bpm } else { 0.0 };
        let sent: Vec<_> = lead.messages(from, now).collect();
        let place = hear_all(&follow(), &sent).look(now);
        prop_assert_eq!(place.state, State::Running);
        prop_assert!(is_near(place.bpm.unwrap(), bpm), "{place:?}");
        prop_assert!(is_near(place.beats, lead.beats_at(now)), "{place:?}");
        prop_assert!(is_near(place.bar * 4.0 + place.beat, place.beats));
        prop_assert!((0.0..4.0).contains(&place.beat));
    }

    #[test]
    fn shaky_ticks_hardly_change_the_speed(
        bpm in 20.0..300.0,
        shakes in prop::collection::vec(
            prop_oneof![-0.002..0.002, Just(-0.002), Just(0.002)],
            49..200,
        ),
    ) {
        let times: Vec<_> = even(1.0, bpm, 200).zip(&shakes).map(|(at, by)| at + by).collect();
        let (first, later) = times.split_at(48);
        later.iter().fold(ticks(&follow(), first.iter().copied()), |follow, at| {
            let follow = follow.hear(*at, &[0xF8]);
            let heard = follow.look(*at).bpm.unwrap();
            assert!((tick_seconds(heard) - tick_seconds(bpm)).abs() < SHAKY, "{heard}");
            follow
        });
    }

    #[test]
    fn a_new_speed_is_reached_in_two_beats(old in 20.0..300.0, new in 20.0..300.0) {
        let before = ticks(&follow(), even(0.0, old, 100));
        let change = 99.0 * tick_seconds(old);
        let (low, high) = (f64::min(old, new) - 1e-6, f64::max(old, new) + 1e-6);
        let after = even(change, new, 49).skip(1).fold(before, |follow, at| {
            let follow = follow.hear(at, &[0xF8]);
            assert!((low..high).contains(&follow.look(at).bpm.unwrap()));
            follow
        });
        prop_assert!(is_near(after.look(change).bpm.unwrap(), new));
    }

    #[test]
    fn every_message_survives_its_bytes(steps in 0..=LAST_POSITION, dirt in any::<Vec<u8>>()) {
        let dirty = dirt.iter().fold(Reader::Nothing, |reader, byte| read(reader, *byte).0);
        for message in [
            Message::Tick,
            Message::Start,
            Message::Continue,
            Message::Stop,
            Message::Position(steps),
        ] {
            let bytes = to_bytes(message);
            let mut reader = dirty;
            let mut heard = Vec::new();
            for byte in bytes.as_ref() {
                let (next, message) = read(reader, *byte);
                reader = next;
                heard.extend(message);
            }
            prop_assert_eq!(heard, vec![message]);
        }
    }

    #[test]
    fn no_bytes_and_no_times_break_it(
        heard in prop::collection::vec(
            (
                prop_oneof![any::<f64>(), 0.0..10.0],
                prop::collection::vec(prop_oneof![any::<u8>(), 0xF2_u8..=0xFF, Just(0xF8)], 0..60),
            ),
            0..60,
        ),
        now in any::<f64>(),
    ) {
        let follow = heard.iter().fold(follow(), |follow, (at, bytes)| follow.hear(*at, bytes));
        let place = follow.look(now);
        prop_assert!(place.bpm.is_none_or(|bpm| bpm.is_finite() && bpm > 0.0));
        prop_assert!(place.beats.is_finite() && place.beats >= 0.0);
        prop_assert!((0.0..4.0).contains(&place.beat));
    }

    #[test]
    fn useless_numbers_give_nothing(bpm in any::<f64>(), rate in any::<f64>(), time in any::<f64>()) {
        if let Some(lead) = Lead::new(bpm, rate, time, 0.0) {
            prop_assert!(bpm > 0.0 && rate > 0.0 && time.is_finite());
            prop_assert!(lead.messages(time, time).next().is_none());
        }
        for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            prop_assert_eq!(Lead::new(bad, RATE, 0.0, 0.0), None);
            prop_assert_eq!(Lead::new(120.0, bad, 0.0, 0.0), None);
            let lead = Lead::new(120.0, RATE, 0.0, 0.0).unwrap();
            prop_assert_eq!(lead.with_bpm(bad, 1.0), None);
        }
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            prop_assert_eq!(Lead::new(120.0, RATE, bad, 0.0), None);
            prop_assert_eq!(Lead::new(120.0, RATE, 0.0, bad), None);
            let lead = Lead::new(120.0, RATE, 0.0, 0.0).unwrap();
            prop_assert_eq!(lead.messages(0.0, bad).count(), 0);
        }
    }
}

#[test]
fn the_others_start_where_the_song_is() {
    let opening = |beats: f64| {
        let lead = Lead::new(120.0, 1.0, 0.0, beats).unwrap();
        let sent: Vec<_> = lead.messages(0.0, 2.0).collect();
        let before = sent
            .iter()
            .take_while(|it| it.message == Message::Tick)
            .count();
        let messages: Vec<_> = sent[before..].iter().map(|it| it.message).take(3).collect();
        (before, messages)
    };
    let from = |steps| vec![Message::Position(steps), Message::Continue, Message::Tick];
    let start = vec![Message::Start, Message::Tick, Message::Tick];
    assert_eq!(opening(0.0), (0, start.clone()));
    assert_eq!(opening(-1.0), (24, start));
    assert_eq!(opening(2.0), (0, from(8)));
    assert_eq!(opening(2.0 + 1e-10), (0, from(8)));
    assert_eq!(opening(2.0 - 1e-10), (0, from(8)));
    assert_eq!(opening(2.1), (3, from(9)));
    assert_eq!(opening(4095.75), (0, from(LAST_POSITION)));
    assert_eq!(Lead::new(120.0, 1.0, 0.0, 4096.0), None);
}

#[test]
fn a_start_is_place_0_with_the_tick_after_it() {
    let before = ticks(&follow(), even(0.0, 120.0, 30));
    let ready = before.hear(0.7, &[0xFA]);
    assert_eq!(at(ready.look(0.7)), (State::Stopped, 0.0));
    let first = ready.hear(0.71, &[0xF8]);
    assert_eq!(at(first.look(0.71)), (State::Running, 0.0));
    let second = first.hear(0.73, &[0xF8]);
    assert_eq!(at(second.look(0.73)), (State::Running, 1.0 / 24.0));
}

#[test]
fn stop_continue_and_position_keep_the_place() {
    let played = ticks(&follow().hear(0.0, &[0xFA]), even(0.0, 120.0, 49));
    let stopped = ticks(&played.hear(1.01, &[0xFC]), even(1.02, 120.0, 20));
    assert_eq!(at(stopped.look(9.0)), (State::Stopped, 2.0));
    let gone_on = stopped.hear(1.5, &[0xFB]).hear(1.51, &[0xF8]);
    assert_eq!(at(gone_on.look(1.51)), (State::Running, 49.0 / 24.0));
    assert_eq!(gone_on.hear(1.52, &[0xFB]), gone_on);

    let moved = stopped.hear(1.5, &[0xF2, 0x02, 0x01, 0xFB]);
    assert_eq!(at(moved.look(1.5)), (State::Stopped, 32.5));
    let place = moved.hear(1.51, &[0xF8]).look(1.51);
    assert_eq!(at(place), (State::Running, 32.5));
    assert_eq!((place.bar, place.beat), (8.0, 0.5));
}

#[test]
fn a_pulled_cable_is_noticed_and_it_recovers() {
    let played = ticks(&follow().hear(0.0, &[0xFA]), even(0.0, 120.0, 97));
    let end = 2.0;
    assert_eq!(played.look(end + LOST_AFTER - 0.01).state, State::Running);
    let lost = played.look(end + LOST_AFTER + 0.01);
    assert_eq!(lost.state, State::Lost);
    assert!(is_near(lost.bpm.unwrap(), 120.0));
    assert!(lost.beats <= 97.0 / 24.0);

    let back = played.hear(7.0, &[0xF8]);
    assert_eq!(at(back.look(7.0)), (State::Running, 97.0 / 24.0));
    let later = ticks(&back, even(7.0, 90.0, 13).skip(1));
    assert!(is_near(later.look(7.0).bpm.unwrap(), 90.0));
}

#[test]
fn a_tick_can_come_inside_a_position() {
    let bytes = [0xF2, 0xF8, 0x08, 0xFE, 0xF8, 0x00, 0x05];
    let mut reader = Reader::Nothing;
    let heard: Vec<_> = bytes
        .iter()
        .filter_map(|byte| {
            let (next, message) = read(reader, *byte);
            reader = next;
            message
        })
        .collect();
    let wanted = [Message::Tick, Message::Tick, Message::Position(8)];
    assert_eq!(heard, wanted);
    let split = follow().hear(0.0, &[0xF2, 0x08]).hear(0.1, &[0x00]);
    assert_eq!(split.look(0.1).beats, 2.0);
    let broken = follow().hear(0.0, &[0xF2, 0x08, 0x90, 0x3C, 0x7F]);
    assert_eq!(broken.look(0.1).beats, 0.0);
}

/// Ticks at 120 beats per minute from a start on, without the ones in `lost`.
fn with_lost(bpm: f64, count: u32, lost: &[u32]) -> Follow {
    let sent = (0_u32..).zip(even(0.0, bpm, count));
    let heard = sent.filter(|(tick, _)| !lost.contains(tick));
    ticks(&follow().hear(0.0, &[0xFA]), heard.map(|(_, at)| at))
}

proptest! {
    #[test]
    fn a_lost_tick_is_counted_and_the_speed_stays(
        bpm in 40.0..300.0,
        first in 20_u32..80,
        lost in prop::sample::select(vec![&[0][..], &[0, 1], &[0, 2], &[0, 1, 4], &[0, 30]]),
        shakes in prop::collection::vec(-0.0005..0.0005, 200),
    ) {
        let lost: Vec<_> = lost.iter().map(|at| first + at).collect();
        let step = tick_seconds(bpm);
        let sent = (0_u32..).zip(even(0.0, bpm, 200).zip(&shakes).map(|(at, by)| at + by));
        let last = lost[lost.len() - 1];
        let mut follow = follow().hear(-0.001, &[0xFA]);
        for (tick, at) in sent.filter(|(tick, _)| !lost.contains(tick)) {
            follow = follow.hear(at, &[0xF8]);
            let place = follow.look(at);
            if tick > 13 {
                let off = (tick_seconds(place.bpm.unwrap()) - step).abs();
                prop_assert!(off < step * 0.02, "tick {tick}: {off}");
            }
            // Two ticks later it is clear.
            if tick > last + 1 {
                prop_assert_eq!(place.beats, f64::from(tick) / 24.0);
            }
        }
        prop_assert_eq!(follow.begun(), 1);
    }

    #[test]
    fn the_place_hardly_shakes_and_goes_on_after_the_last_tick(
        bpm in 40.0..300.0,
        shakes in prop::collection::vec(-0.002..0.002, 150),
        later in 0.0..0.4,
    ) {
        let shaken = even(0.0, bpm, 150).zip(&shakes).map(|(at, by)| at + by);
        let follow = ticks(&follow().hear(-0.01, &[0xFA]), shaken);
        let now = 149.0 * tick_seconds(bpm) + later;
        let off = (follow.beats_at(now).unwrap() - now * bpm / 60.0) * 60.0 / bpm;
        // A single tick can be 2 ms off, and the line through all of them far less.
        prop_assert!(off.abs() < 0.0012 + later * 0.006, "{off}");
    }

    #[test]
    fn the_times_of_a_driver_take_the_waiting_away(
        waits in prop::collection::vec(prop_oneof![4 => 0.0..0.0004, 1 => 0.0..0.03], 60..300),
        begun in 0.0_f64..1e5,
        drift in -1e-4_f64..1e-4,
        digits in prop::sample::select(vec![1e3_f64, 1e6]),
    ) {
        let mut stamps = Stamps::default();
        let mut last = f64::MIN;
        let mut worst: f64 = 0.0;
        for (tick, wait) in (0_u32..).zip(&waits) {
            let sent: f64 = f64::from(tick) / 48.0;
            let stamp: f64 = ((begun + sent * (1.0 + drift)) * digits).floor() / digits;
            let now = (sent + wait).max(last);
            let (next, at) = stamps.heard(now, stamp);
            stamps = next;
            prop_assert!(at <= now && at >= last);
            last = at;
            if tick > 40 {
                worst = worst.max((at - sent).abs());
            }
        }
        // The driver counts whole milliseconds on Windows.
        prop_assert!(worst < 1.0 / digits + 0.0008, "{worst}");
    }

    #[test]
    fn times_of_a_driver_that_make_no_sense_are_not_used(
        stamps in prop::collection::vec(prop_oneof![Just(0.0), 0.0..1e10], 1..100),
    ) {
        let mut it = Stamps::default();
        for (tick, stamp) in (0_u32..).zip(stamps) {
            let now = f64::from(tick) / 48.0;
            let (next, at) = it.heard(now, stamp);
            it = next;
            prop_assert!(at <= now && now - at <= 0.11, "{at} at {now}");
        }
    }
}

#[test]
fn half_the_speed_is_not_a_lost_tick() {
    for new in [60.0, 40.0, 30.0] {
        let before = with_lost(120.0, 100, &[]);
        let change = 99.0 * tick_seconds(120.0);
        let after = ticks(&before, even(change, new, 100).skip(1));
        assert_eq!(after.look(change).beats, 198.0 / 24.0);
        assert!(is_near(after.look(change).bpm.unwrap(), new));
    }
}

#[test]
fn a_late_tick_is_not_a_lost_one() {
    let step = tick_seconds(120.0);
    for late in [0.5, 0.8, 1.0, 1.9, 2.0, 5.0] {
        let sent = even(0.0, 120.0, 200).enumerate().map(|(tick, at)| {
            // All that come meanwhile wait behind it.
            let end = 100.0 * step + late * step;
            if tick >= 100 { at.max(end) } else { at }
        });
        let follow = ticks(&follow().hear(0.0, &[0xFA]), sent);
        assert_eq!(follow.look(199.0 * step).beats, 199.0 / 24.0, "{late}");
    }
}

#[test]
fn a_start_and_a_position_begin_anew_and_nothing_else_does() {
    let played = with_lost(120.0, 100, &[50]);
    assert_eq!(played.begun(), 1);
    assert!(played.beats_at(2.0).is_some());
    let stopped = played.hear(2.1, &[0xFC]);
    assert_eq!(stopped.beats_at(2.1), None);
    let ready = stopped.hear(2.2, &[0xF2, 8, 0, 0xFB]);
    assert_eq!((ready.begun(), ready.beats_at(2.2)), (1, None));
    let again = ready.hear(2.3, &[0xF8]);
    assert_eq!((again.begun(), again.look(2.3).beats), (2, 2.0));
    // Without ticks while it stands still, the gap counts for nothing.
    let rested = ticks(&again, even(2.32, 120.0, 30)).hear(3.0, &[0xFC]);
    let on = ticks(&rested.hear(3.1, &[0xFB]), even(3.1, 120.0, 5));
    assert_eq!(on.look(3.1).beats, 83.0 / 24.0);
    // Some devices jump while they play.
    let jumped = again.hear(2.31, &[0xF2, 16, 0]).hear(2.32, &[0xF8]);
    assert_eq!((jumped.begun(), jumped.look(2.32).beats), (3, 4.0));
    let started = jumped.hear(2.33, &[0xFA]).hear(2.34, &[0xF8]);
    assert_eq!((started.begun(), started.look(2.34).beats), (4, 0.0));
    // A lost clock that comes back goes on.
    assert_eq!(started.hear(9.0, &[0xF8]).begun(), 4);
}

/// Linux does this about once in a hundred times.
#[test]
fn one_wrong_stamp_moves_no_other_time() {
    for wrong in [-0.004, 0.004] {
        let mut it = Stamps::default();
        for tick in 0_u32..1_000 {
            let sent = f64::from(tick) / 48.0;
            // Every one waits a little, and never longer than a millisecond.
            let now = sent + f64::from(tick * 7_919 % 100) * 1e-5;
            let is_wrong = tick % 97 == 50;
            let stamp = 5.0 + sent + if is_wrong { wrong } else { 0.0 };
            let (next, at) = it.heard(now, stamp);
            it = next;
            assert!(
                is_wrong || (at - sent).abs() < 0.0011,
                "{tick}: {at} and not {sent}"
            );
        }
    }
}
