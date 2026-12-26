use serde::{Deserialize, Serialize};
use std::ops::RangeInclusive;

/// How far a thinned line may be from what was drawn. 0.03 of a note is 3 cents.
const PITCH_ERROR: f32 = 0.03;
const VOLUME_ERROR: f32 = 0.02;
const HIGHEST: f32 = 108.0;
/// Even a dot can be heard.
const SHORTEST: i64 = 120;

/// Where a hand is on the theremin at a moment of the loop.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
pub struct Point {
    /// Ticks since the loop began.
    #[cfg_attr(feature = "types", ts(type = "number"))]
    pub at: i64,
    /// A note, with everything between two notes too.
    pub pitch: f32,
    pub volume: f32,
}

impl Point {
    fn is_sound(&self) -> bool {
        self.at >= 0 && (0.0..=HIGHEST).contains(&self.pitch) && (0.0..=1.0).contains(&self.volume)
    }

    fn within(self, end: i64) -> Option<Self> {
        (self.pitch.is_finite() && self.volume.is_finite()).then(|| Self {
            at: self.at.clamp(0, end),
            pitch: self.pitch.clamp(0.0, HIGHEST),
            volume: self.volume.clamp(0.0, 1.0),
        })
    }

    /// Between this point and a later one.
    fn towards(self, next: Self, tick: f64) -> Self {
        let part = ((tick - self.at as f64) / (next.at - self.at).max(1) as f64) as f32;
        Self {
            at: tick as i64,
            pitch: self.pitch + (next.pitch - self.pitch) * part,
            volume: self.volume + (next.volume - self.volume) * part,
        }
    }
}

/// What the theremin plays during a part of the loop: at least two points, each later than the last.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
pub struct Line(Vec<Point>);

impl Line {
    /// A line that was drawn by hand, in a loop that is `end` ticks long. Where a hand went back, the
    /// last thing it drew counts.
    pub fn drawn(stroke: &[Point], end: i64) -> Option<Self> {
        let points = stroke
            .iter()
            .filter_map(|point| point.within(end))
            .fold((Vec::new(), None), |(points, last), point| {
                (redrawn(points, last, point), Some(point.at))
            })
            .0;
        Some(Self(thinned(&long_enough(points, end)?)))
    }

    /// What was played by hand while a loop of `length` ticks went round, for every round it went on.
    /// The moments are counted from when the song began to play.
    pub fn played(hand: &[Point], length: i64) -> Vec<Self> {
        let (Some(first), Some(last)) = (hand.first(), hand.last()) else {
            return Vec::new();
        };
        let whole = Self(hand.to_vec());
        // A hand that stops where a round begins was not there in that round.
        let end = (last.at - 1).max(first.at);
        (first.at / length..=end / length)
            .filter_map(|round| {
                let begin = round * length;
                let points = whole
                    .between(begin, begin + length)
                    .into_iter()
                    .map(|point| Point {
                        at: point.at - begin,
                        ..point
                    })
                    .collect();
                Self::drawn(&long_enough(points, length)?, length)
            })
            .collect()
    }

    #[cfg(test)]
    pub(crate) fn unchecked(points: impl Iterator<Item = Point>) -> Self {
        Self(points.collect())
    }

    pub fn points(&self) -> &[Point] {
        &self.0
    }

    pub(crate) fn is_sound(&self) -> bool {
        self.0.len() > 1
            && self.0.iter().all(Point::is_sound)
            && self.0.is_sorted_by(|one, next| one.at < next.at)
    }

    /// From its first moment to its last.
    pub(crate) fn span(&self) -> RangeInclusive<i64> {
        let at = |point: Option<&Point>| point.map_or(0, |point| point.at);
        at(self.0.first())..=at(self.0.last())
    }

    /// Where the hand is, if the line goes on at this moment.
    pub fn at(&self, tick: f64) -> Option<Point> {
        let next = self.0.partition_point(|point| point.at as f64 <= tick);
        let before = *self.0.get(next.checked_sub(1)?)?;
        match self.0.get(next) {
            Some(after) => Some(before.towards(*after, tick)),
            None => (before.at as f64 >= tick).then_some(before),
        }
    }

    /// What is left of it without this part of the loop.
    pub(crate) fn without(&self, part: &RangeInclusive<i64>) -> impl Iterator<Item = Self> {
        let whole = self.span();
        [(*whole.start(), *part.start()), (*part.end(), *whole.end())]
            .map(|(from, to)| self.between(from, to))
            .into_iter()
            .filter(|points| points.len() > 1)
            .map(Self)
    }

    fn between(&self, from: i64, to: i64) -> Vec<Point> {
        if from >= to {
            return Vec::new();
        }
        let inside = self
            .0
            .iter()
            .filter(|point| from < point.at && point.at < to);
        self.at(from as f64)
            .into_iter()
            .chain(inside.copied())
            .chain(self.at(to as f64))
            .collect()
    }
}

/// Adds a point, and takes away what the hand went over on its way there.
fn redrawn(mut points: Vec<Point>, last: Option<i64>, point: Point) -> Vec<Point> {
    let last = last.unwrap_or(point.at);
    let (from, to) = if last < point.at {
        (last + 1, point.at)
    } else {
        (point.at, last - 1)
    };
    let first = points.partition_point(|old| old.at < from.min(point.at));
    let end = points
        .partition_point(|old| old.at <= to.max(point.at))
        .max(first);
    points.splice(first..end, [point]);
    points
}

/// The points, or a short straight line for a dot.
fn long_enough(points: Vec<Point>, end: i64) -> Option<Vec<Point>> {
    let first = *points.first()?;
    let last = *points.last()?;
    if last.at - first.at >= SHORTEST || end < SHORTEST {
        return (points.len() > 1).then_some(points);
    }
    if last.at + SHORTEST <= end {
        let after = Point {
            at: first.at + SHORTEST,
            ..last
        };
        return Some(points.into_iter().chain([after]).collect());
    }
    let before = Point {
        at: last.at - SHORTEST,
        ..first
    };
    Some([before].into_iter().chain(points).collect())
}

/// The slopes that a straight line from one point may have.
#[derive(Clone, Copy)]
struct Cone {
    pitch: (f32, f32),
    volume: (f32, f32),
}

impl Cone {
    const OPEN: Self = Self {
        pitch: (f32::NEG_INFINITY, f32::INFINITY),
        volume: (f32::NEG_INFINITY, f32::INFINITY),
    };

    /// Only what also passes close by this point.
    fn past(self, from: Point, by: Point) -> Self {
        let time = (by.at - from.at).max(1) as f32;
        let narrowed = |(low, high): (f32, f32), change: f32, error: f32| {
            (
                low.max((change - error) / time),
                high.min((change + error) / time),
            )
        };
        Self {
            pitch: narrowed(self.pitch, by.pitch - from.pitch, PITCH_ERROR),
            volume: narrowed(self.volume, by.volume - from.volume, VOLUME_ERROR),
        }
    }

    fn has(self, from: Point, to: Point) -> bool {
        let time = (to.at - from.at).max(1) as f32;
        let is_in = |(low, high): (f32, f32), change: f32| (low..=high).contains(&(change / time));
        is_in(self.pitch, to.pitch - from.pitch) && is_in(self.volume, to.volume - from.volume)
    }
}

/// Leaves out every point that a straight line between two others passes close by.
fn thinned(points: &[Point]) -> Vec<Point> {
    let Some((first, rest)) = points.split_first() else {
        return Vec::new();
    };
    let mut kept = vec![*first];
    let (mut from, mut last, mut cone) = (*first, None, Cone::OPEN);
    for point in rest {
        if let Some(before) = last.filter(|_| !cone.has(from, *point)) {
            kept.push(before);
            from = before;
            cone = Cone::OPEN;
        }
        cone = cone.past(from, *point);
        last = Some(*point);
    }
    kept.extend(last);
    kept
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    const LOOP: i64 = 7_680;

    fn point(at: i64, pitch: f32, volume: f32) -> Point {
        Point { at, pitch, volume }
    }

    /// Points in time, as somebody plays them.
    fn hand() -> impl Strategy<Value = Vec<Point>> {
        prop::collection::vec((1_i64..200, 48.0_f32..84.0, 0.0_f32..=1.0), 2..120).prop_map(
            |steps| {
                steps
                    .into_iter()
                    .scan(0, |at, (by, pitch, volume)| {
                        *at += by;
                        Some(point(*at, pitch, volume))
                    })
                    .collect()
            },
        )
    }

    proptest! {
        #[test]
        fn a_thinned_line_stays_within_a_few_cents(points in hand()) {
            let whole = Line(points.clone());
            let thin = Line(thinned(&points));
            prop_assert!(thin.is_sound());
            prop_assert_eq!(thin.span(), whole.span());
            for tick in whole.span() {
                let (Some(was), Some(is)) = (whole.at(tick as f64), thin.at(tick as f64)) else {
                    return Err(TestCaseError::fail("a gap"));
                };
                prop_assert!((was.pitch - is.pitch).abs() < 0.04, "{} is not {}", is.pitch, was.pitch);
                prop_assert!((was.volume - is.volume).abs() < 0.03);
            }
        }

        #[test]
        fn a_line_is_sound_wherever_a_hand_goes(
            stroke in prop::collection::vec(
                (-500_i64..9_000, prop::num::f32::ANY, prop::num::f32::ANY),
                1..80,
            )
        ) {
            let stroke: Vec<Point> = stroke.into_iter().map(|(at, p, v)| point(at, p, v)).collect();
            if let Some(line) = Line::drawn(&stroke, LOOP) {
                prop_assert!(line.is_sound());
                prop_assert!(*line.span().end() <= LOOP);
            }
        }

        #[test]
        fn what_goes_on_past_the_end_goes_on_at_the_beginning(points in hand(), length in 1_000_i64..5_000) {
            let whole = Line(points.clone());
            let rounds = Line::played(&points, length);
            let first = points[0].at / length;
            for tick in points[0].at..points[points.len() - 1].at {
                let line = rounds.get((tick / length - first) as usize);
                prop_assert!(line.is_some_and(|line| line.at((tick % length) as f64).is_some()));
            }
            for (round, line) in (first..).zip(&rounds) {
                prop_assert!(line.is_sound() && *line.span().end() <= length);
                for tick in line.span().step_by(7) {
                    let Some(was) = whole.at((round * length + tick) as f64) else { continue };
                    let is = line.at(tick as f64);
                    prop_assert!(is.is_some_and(|is| (is.pitch - was.pitch).abs() < 0.05));
                }
            }
        }

        #[test]
        fn a_part_that_is_taken_out_is_gone_and_the_rest_stays(points in hand(), from in 0_i64..9_000, long in 0_i64..4_000) {
            let whole = Line(points);
            let part = from..=from + long;
            let left: Vec<Line> = whole.without(&part).collect();
            for tick in whole.span() {
                let is: Vec<Point> = left.iter().filter_map(|line| line.at(tick as f64)).collect();
                if tick > from && tick < from + long {
                    prop_assert!(is.is_empty());
                } else if tick < from || tick > from + long {
                    let was = whole.at(tick as f64);
                    prop_assert!(!is.is_empty());
                    prop_assert!(is.iter().all(|is| was.is_some_and(|was| (was.pitch - is.pitch).abs() < 1e-3)));
                }
            }
            prop_assert!(left.iter().all(Line::is_sound));
        }
    }

    #[test]
    fn a_straight_line_needs_only_its_ends() {
        let points: Vec<Point> = (0..500)
            .map(|n| point(n * 5, 50.0 + n as f32 * 0.02, 0.7))
            .collect();
        assert_eq!(thinned(&points).len(), 2);
    }

    #[test]
    fn going_back_draws_over_what_was_there() {
        let stroke = [
            point(0, 50.0, 0.5),
            point(1_000, 60.0, 0.5),
            point(2_000, 70.0, 0.5),
            point(500, 80.0, 0.5),
        ];
        let line = Line::drawn(&stroke, LOOP).unwrap();
        let times: Vec<i64> = line.points().iter().map(|point| point.at).collect();
        assert_eq!(times, [0, 500, 2_000]);
        assert_eq!(line.at(1_250.0).map(|point| point.pitch), Some(75.0));
    }

    fn times(line: &Line) -> Vec<i64> {
        line.points().iter().map(|point| point.at).collect()
    }

    fn spans(lines: &[Line]) -> Vec<(i64, i64)> {
        let spans = lines.iter().map(Line::span);
        spans.map(|span| (*span.start(), *span.end())).collect()
    }

    #[test]
    fn going_back_and_on_again_keeps_only_the_last_way() {
        let stroke = [(0, 50.0), (1_000, 60.0), (400, 80.0), (1_500, 55.0)];
        let line = Line::drawn(&stroke.map(|(at, pitch)| point(at, pitch, 0.5)), LOOP).unwrap();
        assert_eq!(times(&line), [0, 400, 1_500]);
    }

    #[test]
    fn a_hand_that_goes_straight_up_ends_at_the_top() {
        let stroke = [
            (0, 50.0),
            (500, 50.0),
            (500, 60.0),
            (500, 70.0),
            (900, 70.0),
        ];
        let line = Line::drawn(&stroke.map(|(at, pitch)| point(at, pitch, 0.5)), LOOP).unwrap();
        assert_eq!(line.at(500.0).map(|point| point.pitch), Some(70.0));
        assert_eq!(times(&line), [0, 500, 900]);
    }

    #[test]
    fn what_is_drawn_outside_the_loop_stays_at_its_edge() {
        let stroke = [
            point(-50, 200.0, 2.0),
            point(1_000, f32::NAN, 0.5),
            point(2_000, 60.0, f32::INFINITY),
            point(LOOP + 50, -3.0, -1.0),
        ];
        let line = Line::drawn(&stroke, LOOP).unwrap();
        assert_eq!(
            line.points(),
            [point(0, HIGHEST, 1.0), point(LOOP, 0.0, 0.0)]
        );
    }

    #[test]
    fn a_line_that_crosses_the_end_goes_on_in_every_round() {
        let hand = [point(500, 50.0, 0.2), point(2_500, 70.0, 0.6)];
        let lines = Line::played(&hand, 1_000);
        assert_eq!(spans(&lines), [(500, 1_000), (0, 1_000), (0, 500)]);
        let ends = |line: &Line| [0, line.0.len() - 1].map(|at| line.0[at].pitch.round() as i32);
        let pitches: Vec<[i32; 2]> = lines.iter().map(ends).collect();
        assert_eq!(pitches, [[50, 55], [55, 65], [65, 70]]);
    }

    #[test]
    fn a_hand_that_stops_at_the_end_leaves_nothing_at_the_beginning() {
        let until = |end| Line::played(&[point(500, 60.0, 0.5), point(end, 60.0, 0.5)], 1_000);
        assert_eq!(spans(&until(1_000)), [(500, 1_000)]);
        assert_eq!(spans(&until(2_000)), [(500, 1_000), (0, 1_000)]);
        assert_eq!(spans(&until(1_300)), [(500, 1_000), (0, 300)]);
        assert_eq!(Line::played(&[], 1_000), []);
        assert_eq!(
            spans(&Line::played(&[point(1_000, 60.0, 0.5)], 1_000)),
            [(0, SHORTEST)]
        );
    }

    #[test]
    fn taking_out_a_part_keeps_what_is_beside_it() {
        let line = Line(vec![
            point(100, 50.0, 0.5),
            point(500, 54.0, 0.5),
            point(900, 58.0, 0.5),
        ]);
        let left = |from, to| spans(&line.without(&(from..=to)).collect::<Vec<_>>());
        assert_eq!(left(300, 600), [(100, 300), (600, 900)]);
        assert_eq!(left(500, 700), [(100, 500), (700, 900)]);
        assert_eq!(left(0, 500), [(500, 900)]);
        assert_eq!(left(500, 2_000), [(100, 500)]);
        for (from, to) in [(100, 900), (0, 2_000)] {
            assert_eq!(left(from, to), []);
        }
        for (from, to) in [(0, 100), (0, 50), (900, 950), (1_000, 2_000)] {
            assert_eq!(left(from, to), [(100, 900)]);
        }
        let first = line.without(&(300..=600)).next().unwrap();
        assert_eq!(first.0, [point(100, 50.0, 0.5), point(300, 52.0, 0.5)]);
    }

    #[test]
    fn only_a_line_that_can_be_played_is_sound() {
        let ok = point(0, 60.0, 0.5);
        for end in [point(1, 0.0, 0.0), point(i64::MAX, HIGHEST, 1.0)] {
            assert!(Line(vec![ok, end]).is_sound());
        }
        let broken = [
            vec![],
            vec![ok],
            vec![ok, ok],
            vec![point(10, 60.0, 0.5), ok],
            vec![point(-1, 60.0, 0.5), ok],
            vec![ok, point(1, 108.1, 0.5)],
            vec![ok, point(1, -0.1, 0.5)],
            vec![ok, point(1, f32::NAN, 0.5)],
            vec![ok, point(1, 60.0, 1.1)],
            vec![ok, point(1, 60.0, -0.1)],
            vec![ok, point(1, 60.0, f32::NAN)],
        ];
        for points in broken {
            assert!(!Line(points.clone()).is_sound(), "{points:?}");
        }
    }

    #[test]
    fn only_what_is_too_short_to_hear_is_made_longer() {
        let drawn = |from, to| {
            let stroke = [point(from, 60.0, 0.5), point(to, 70.0, 0.5)];
            spans(&[Line::drawn(&stroke, LOOP).unwrap()])[0]
        };
        assert_eq!(drawn(1_000, 1_000 + SHORTEST), (1_000, 1_000 + SHORTEST));
        assert_eq!(drawn(1_000, 1_050), (1_000, 1_000 + SHORTEST));
        assert_eq!(drawn(LOOP - 150, LOOP - SHORTEST), (LOOP - 150, LOOP - 30));
        assert_eq!(drawn(LOOP - 50, LOOP), (LOOP - SHORTEST, LOOP));
    }

    #[test]
    fn a_dot_can_be_heard_also_at_the_very_end() {
        for at in [0, 3_000, LOOP] {
            let line = Line::drawn(&[point(at, 60.0, 0.5)], LOOP).unwrap();
            assert_eq!(line.span().end() - line.span().start(), SHORTEST);
            assert!(line.is_sound() && *line.span().end() <= LOOP);
        }
        assert_eq!(Line::drawn(&[], LOOP), None);
    }

    #[test]
    fn it_is_silent_before_and_after() {
        let line = Line::drawn(&[point(100, 60.0, 0.5), point(900, 62.0, 0.5)], LOOP).unwrap();
        assert_eq!(line.at(99.0), None);
        assert_eq!(line.at(500.0).map(|point| point.pitch), Some(61.0));
        assert_eq!(line.at(900.5), None);
    }
}
