//! The deck leads: every tick goes out when the sound of that moment is heard.

use super::sound_clock::SoundClock;
use deck_clock::{Lead, Message};
use std::collections::VecDeque;

/// Beats in a bar, as in every song.
const BAR: f64 = 4.0;
/// Some devices are not ready in time when the first tick comes together with a start.
const BEFORE_THE_FIRST: f64 = 0.001;
/// A song position can name no place from here on.
const FARTHEST: f64 = 4_096.0;
/// Without any sound for so long, the song does not go on.
const SILENT: f64 = 0.5;

/// A piece of sound: when it is heard, in seconds, and where the song is in it, in beats.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stretch {
    pub heard: f64,
    pub seconds: f64,
    pub from: Option<f64>,
    pub until: Option<f64>,
    pub beats_per_second: f64,
}

/// What to send, and when.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sent {
    pub at: f64,
    pub message: Message,
}

/// Its time is counted in beats of the song and not in seconds, so another speed never loses or doubles a tick.
#[derive(Debug, Default)]
pub struct Leading {
    clock: SoundClock,
    lead: Option<(Lead, f64)>,
    /// Where the song goes on, when nothing else was asked for.
    place: Option<f64>,
    waiting: VecDeque<Sent>,
}

impl Leading {
    pub fn is_playing(&self) -> bool {
        self.lead.is_some()
    }

    /// Follows the next piece of sound.
    #[allow(
        clippy::float_cmp,
        reason = "the next piece goes on from exactly the same place"
    )]
    pub fn follow(&mut self, piece: Stretch) {
        let begins = self.clock.heard(piece.heard, piece.seconds);
        if self.lead.is_some() && self.place != piece.from {
            // What begins now comes a little before its first tick, and this comes before that.
            let early = piece.from.map_or(0.0, |_| BEFORE_THE_FIRST);
            self.stop(begins - early);
        }
        self.place = piece.until;
        let Some(from) = piece.from else {
            return;
        };
        let (lead, before) = match self.lead {
            Some(lead) => lead,
            None => match begun(from) {
                Some(lead) => lead,
                None => return,
            },
        };
        self.lead = Some((lead, before));
        let when = |beat: f64| begins + (beat - from) / piece.beats_per_second;
        let end = piece.until.unwrap_or_else(|| ended(from, &piece));
        for it in lead.messages(from - before, end - before) {
            let at = when(it.at + before);
            let early = if it.message == Message::Tick {
                0.0
            } else {
                BEFORE_THE_FIRST
            };
            self.send(at - early, it.message);
        }
        if piece.until.is_none() {
            self.stop(when(end));
        }
    }

    /// The next message, once its time has come.
    pub fn due(&mut self, now: f64) -> Option<Message> {
        self.waiting
            .pop_front_if(|it| it.at <= now)
            .map(|it| it.message)
    }

    /// When the next message has to go.
    pub fn next(&self) -> Option<f64> {
        self.waiting.front().map(|it| it.at)
    }

    /// Stops the others when no sound came for a while.
    pub fn look(&mut self, now: f64) {
        let is_silent = self.clock.next().is_some_and(|next| now - next > SILENT);
        if is_silent && self.is_playing() {
            self.stop(now);
        }
    }

    /// Nobody follows any more. What waits is not sent, and a stop goes at once when the song plays.
    pub fn end(&mut self) -> Option<Message> {
        self.waiting.clear();
        self.place = None;
        self.lead.take().map(|_| Message::Stop)
    }

    /// Goes on for a device that heard nothing yet, or for none.
    pub fn forget(&mut self) {
        self.end();
    }

    fn stop(&mut self, at: f64) {
        self.lead = None;
        self.send(at, Message::Stop);
    }

    /// Everything goes in order, also what should have gone a little earlier.
    fn send(&mut self, at: f64, message: Message) {
        let last = self.waiting.back().map_or(at, |last| last.at);
        let at = at.max(last);
        self.waiting.push_back(Sent { at, message });
    }
}

/// Begins at this beat. Far into a song it counts from a later bar, which is given too.
fn begun(from: f64) -> Option<(Lead, f64)> {
    let before = (from / FARTHEST).floor().max(0.0) * FARTHEST;
    // One beat in a second, so that beats are seconds.
    Lead::new(60.0, 1.0, from - before, from - before).map(|lead| (lead, before))
}

/// The beat at which the song ended in this piece: a bar was over. The tick there is not sent any more, because
/// the others would begin another bar.
fn ended(from: f64, piece: &Stretch) -> f64 {
    let bar = (from / BAR).ceil() * BAR;
    if bar <= from + piece.seconds * piece.beats_per_second {
        bar
    } else {
        from
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PIECE: f64 = 0.005;

    /// Pieces of 5 ms at these speeds, in beats per second, from this beat on.
    fn play(leading: &mut Leading, begins: f64, from: f64, speeds: &[f64]) -> (f64, f64) {
        let each = |(at, beat): (f64, f64), speed: &f64| {
            let until = beat + PIECE * speed;
            leading.follow(Stretch {
                heard: at,
                seconds: PIECE,
                from: Some(beat),
                until: Some(until),
                beats_per_second: *speed,
            });
            (at + PIECE, until)
        };
        speeds.iter().fold((begins, from), each)
    }

    fn quiet(at: f64) -> Stretch {
        Stretch {
            heard: at,
            seconds: PIECE,
            from: None,
            until: None,
            beats_per_second: 2.0,
        }
    }

    fn sent(leading: &mut Leading) -> Vec<(f64, Message)> {
        let all = std::iter::from_fn(|| {
            let at = leading.next()?;
            Some((at, leading.due(at)?))
        });
        all.collect()
    }

    fn all_but_ticks(sent: &[(f64, Message)]) -> Vec<Message> {
        let all = sent.iter().map(|(_, message)| *message);
        all.filter(|message| *message != Message::Tick).collect()
    }

    fn is_near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6
    }

    #[test]
    fn a_start_comes_a_little_before_its_tick_and_the_ticks_are_even() {
        let mut leading = Leading::default();
        play(&mut leading, 10.0, 0.0, &[2.0; 199]);
        let sent = sent(&mut leading);
        assert_eq!(sent[0], (10.0 - BEFORE_THE_FIRST, Message::Start));
        for (tick, (at, message)) in (0_u32..).zip(&sent[1..]) {
            assert_eq!(*message, Message::Tick);
            assert!(is_near(*at, 10.0 + f64::from(tick) / 48.0), "{tick}: {at}");
        }
        assert_eq!(sent.len(), 49);
    }

    #[test]
    fn it_counts_in_with_ticks_alone() {
        let mut leading = Leading::default();
        play(&mut leading, 0.0, -4.0, &[2.0; 420]);
        let sent = sent(&mut leading);
        let start = sent.iter().position(|(_, it)| *it == Message::Start);
        assert_eq!(start, Some(96));
        assert!(is_near(sent[97].0, 2.0));
    }

    #[test]
    fn another_speed_loses_no_tick() {
        let mut leading = Leading::default();
        let speeds: Vec<_> = (0..2_000)
            .map(|at| 1.0 + f64::from(at % 37) * 0.1)
            .collect();
        let (_, beat) = play(&mut leading, 0.0, 0.0, &speeds);
        let sent = sent(&mut leading);
        assert_eq!(sent.len() - 1, (beat * 24.0).ceil() as usize);
        assert!(sent.is_sorted_by(|a, b| a.0 <= b.0));
    }

    #[test]
    fn a_jump_and_a_stop_are_told_in_the_right_order() {
        let mut leading = Leading::default();
        let (at, _) = play(&mut leading, 0.0, 0.0, &[2.0; 101]);
        let (at, _) = play(&mut leading, at, 6.0, &[2.0; 101]);
        leading.follow(quiet(at));
        leading.follow(quiet(at + PIECE));
        let sent = sent(&mut leading);
        let wanted = [
            Message::Start,
            Message::Stop,
            Message::Position(24),
            Message::Continue,
            Message::Stop,
        ];
        assert_eq!(all_but_ticks(&sent), wanted);
        assert_eq!(sent.last(), Some(&(at, Message::Stop)));
        let begins = sent
            .iter()
            .position(|it| it.1 == Message::Continue)
            .unwrap();
        assert!(sent[begins + 1].0 - sent[begins].0 > BEFORE_THE_FIRST * 0.9);
        assert!(!leading.is_playing());
    }

    /// The others would begin another bar with it.
    #[test]
    fn the_end_of_a_song_has_a_stop_and_no_tick() {
        for from in [3.995, 3.999_999_999, 4.0] {
            let mut leading = Leading::default();
            let (at, _) = play(&mut leading, 0.0, 3.0, &[2.0]);
            leading.place = Some(from);
            leading.follow(Stretch {
                until: None,
                from: Some(from),
                ..quiet(at)
            });
            let sent = sent(&mut leading);
            assert_eq!(sent.last().map(|it| it.1), Some(Message::Stop));
            let ticks = sent.iter().filter(|it| it.1 == Message::Tick).count();
            assert_eq!(ticks, 1, "{from}");
        }
    }

    #[test]
    fn it_begins_far_into_a_song_and_stops_when_the_sound_is_gone() {
        let mut leading = Leading::default();
        let (at, _) = play(&mut leading, 0.0, 4_100.0, &[2.0; 10]);
        leading.look(at + 0.4);
        assert!(leading.is_playing());
        leading.look(at + 0.6);
        let sent = all_but_ticks(&sent(&mut leading));
        let wanted = [Message::Position(16), Message::Continue, Message::Stop];
        assert_eq!(sent, wanted);
        play(&mut leading, 9.0, 4.0, &[2.0]);
        assert_eq!(leading.end(), Some(Message::Stop));
        assert_eq!((leading.end(), leading.next()), (None, None));
    }
}
