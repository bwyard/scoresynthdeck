//! The first recording of a song says how long the loop is. What is outside of a loop that is made shorter stays
//! in the song, but nobody hears it.

use crate::song::{BAR, Layer, MAX_BARS, Note, STEP, Song};
use crate::sweep::Sweep;

/// The longest that a loop can be. A first recording goes on for so long at most.
pub const LONGEST: u8 = MAX_BARS;

/// Who ends a recording on the first beat of the next round often plays that beat too, so this much later is
/// still that.
const LATE: i64 = STEP;

fn begins(layer: &Layer) -> impl Iterator<Item = i64> {
    let lines = layer.lines.iter().map(|line| *line.span().start());
    let turns = layer.sweep.iter().flat_map(Sweep::points);
    let notes = layer.notes.iter().map(|note| note.at);
    notes.chain(lines).chain(turns.map(|point| point.at))
}

/// The layer in a loop that goes round here. A note after that belongs to the next round, unless it is there.
fn closed(layer: Layer, end: i64) -> Layer {
    let (inside, after): (Vec<Note>, Vec<Note>) =
        layer.notes.into_iter().partition(|note| note.at < end);
    let is_there = |late: &Note| {
        let is_same = |note: &Note| (note.part, note.note) == (late.part, late.note);
        inside.iter().any(|note| is_same(note) && note.at < LATE)
    };
    let next: Vec<_> = after
        .into_iter()
        .map(|note| Note {
            at: note.at % end,
            ..note
        })
        .filter(|note| !is_there(note))
        .collect();
    let notes = inside.into_iter().chain(next).map(|note| Note {
        length: note.length.min(end),
        ..note
    });
    let outside = end..=i64::MAX;
    Layer {
        notes: notes.collect(),
        lines: layer
            .lines
            .iter()
            .flat_map(|line| line.without(&outside))
            .collect(),
        ..layer
    }
}

impl Song {
    /// How many bars a first recording is that ended at this moment: the nearest number, but no note that began
    /// before its end is left out, and no knob that still turned.
    pub fn bars_until(&self, end: i64) -> u8 {
        let nearest = (end + BAR / 2).div_euclid(BAR);
        let newest = self.layers.iter().flat_map(begins).max();
        let least = newest.map_or(1, |at| (at - LATE).div_euclid(BAR) + 1);
        nearest.max(least).clamp(1, i64::from(LONGEST)) as u8
    }

    /// The open part as a loop of so many bars, with nothing outside of it.
    #[must_use]
    pub fn closed(self, bars: u8) -> Self {
        let bars = bars.clamp(1, LONGEST);
        let end = i64::from(bars) * BAR;
        Self {
            bars,
            layers: self
                .layers
                .into_iter()
                .map(|layer| closed(layer, end))
                .collect(),
            ..self
        }
    }

    /// Whether anything of the open part would not be heard any more in a loop of so many bars.
    pub fn is_cut_by(&self, bars: u8) -> bool {
        let (end, part) = (i64::from(bars.max(1)) * BAR, self.length());
        self.layers.iter().any(|layer| {
            let round = layer.round(part);
            let is_heard_until = |until: i64| until.min(round) > end;
            let take = layer.take.as_ref().map(|take| take.ticks);
            let lines = layer.lines.iter().map(|line| *line.span().end());
            let is_note_outside = layer
                .notes
                .iter()
                .any(|note| (end..round).contains(&note.at));
            is_note_outside || lines.chain(take).any(is_heard_until)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::line::{Line, Point};
    use crate::synth::first_parts;
    use crate::take::Take;

    fn note(at: i64, length: i64, note: u8) -> Note {
        Note {
            at,
            length,
            part: 0,
            note,
            velocity: 0.7,
            voice: first_parts()[0],
            extra: crate::extra::Extra::default(),
        }
    }

    fn song(layer: Layer) -> Song {
        Song {
            bars: LONGEST,
            layers: vec![layer],
            ..Song::default()
        }
    }

    fn with(notes: &[Note]) -> Song {
        song(Layer {
            notes: notes.to_vec(),
            ..Layer::default()
        })
    }

    fn line(from: i64, to: i64) -> Line {
        let point = |at| Point {
            at,
            pitch: 60.0,
            volume: 0.5,
        };
        Line::unchecked([from, to].map(point).into_iter())
    }

    fn times(song: &Song) -> Vec<(i64, i64)> {
        let notes = song.layers[0].notes.iter();
        notes.map(|note| (note.at, note.length)).collect()
    }

    #[test]
    fn a_first_recording_is_the_nearest_number_of_bars() {
        let song = with(&[note(0, STEP, 60)]);
        let half = BAR / 2;
        let ends = [0, 1, BAR + half - 1, BAR + half, 3 * BAR, 40 * BAR];
        assert_eq!(ends.map(|end| song.bars_until(end)), [1, 1, 1, 2, 3, 8]);
        assert_eq!(Song::default().bars_until(-BAR), 1);
    }

    #[test]
    fn a_note_after_that_makes_it_longer_unless_it_is_the_next_first_beat() {
        let late = |at| with(&[note(0, STEP, 60), note(at, STEP, 62)]).bars_until(2 * BAR + 300);
        assert_eq!(
            [2 * BAR - 1, 2 * BAR, 2 * BAR + LATE - 1, 2 * BAR + LATE].map(late),
            [2, 2, 2, 3]
        );
        let drawn = song(Layer {
            lines: vec![line(2 * BAR + LATE, 3 * BAR)],
            ..Layer::default()
        });
        assert_eq!(drawn.bars_until(2 * BAR + 300), 3);
    }

    #[test]
    fn what_was_played_a_little_late_is_the_begin_of_the_next_round() {
        let played = with(&[
            note(0, 3 * BAR, 60),
            note(2 * BAR + 100, STEP, 60),
            note(2 * BAR + 90, STEP, 64),
        ]);
        let closed = played.closed(2);
        assert_eq!(closed.bars, 2);
        assert_eq!(times(&closed), [(0, 2 * BAR), (90, STEP)]);
        assert_eq!(closed.layers[0].notes[1].note, 64);
        assert!(!closed.is_cut_by(2));
    }

    #[test]
    fn a_line_ends_with_the_loop() {
        let drawn = song(Layer {
            lines: vec![line(BAR, 3 * BAR), line(4 * BAR, 5 * BAR)],
            ..Layer::default()
        });
        let [line] = &drawn.closed(2).layers[0].lines[..] else {
            panic!("one of them is outside")
        };
        assert_eq!(line.span(), BAR..=2 * BAR);
    }

    #[test]
    fn it_is_cut_only_by_a_loop_that_ends_before_something_that_is_heard() {
        let last = with(&[note(3 * BAR, STEP, 60)]);
        assert_eq!(
            [1, 3, 4, 8].map(|bars| last.is_cut_by(bars)),
            [true, true, false, false]
        );
        let outside = Song {
            bars: 2,
            ..last.clone()
        };
        assert!(!outside.is_cut_by(1), "nobody heard that one");
        let short = song(Layer {
            bars: Some(1),
            ..with(&[note(3 * BAR, STEP, 60)]).layers[0].clone()
        });
        assert!(!short.is_cut_by(1));
        let drawn = song(Layer {
            lines: vec![line(0, 2 * BAR)],
            ..Layer::default()
        });
        assert_eq!([1, 2].map(|bars| drawn.is_cut_by(bars)), [true, false]);
        let sung = song(Layer {
            take: Some(Take {
                id: 1,
                ticks: 2 * BAR,
                sample_rate: 8_000,
                sound: vec![0.0; 8].into(),
            }),
            ..Layer::default()
        });
        assert_eq!([1, 2].map(|bars| sung.is_cut_by(bars)), [true, false]);
    }
}
