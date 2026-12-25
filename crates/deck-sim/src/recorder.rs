use deck_core::{Event, PARTS, Part, Take, Timed, changed, first_parts};
use std::sync::Arc;

struct Recording {
    parts: [Part; PARTS],
    began: u64,
    events: Vec<Timed>,
}

enum Tape {
    Idle,
    /// Waits for the first note, so that a recording never begins with silence.
    Armed,
    Running(Box<Recording>),
}

pub struct Recorder {
    pub parts: [Part; PARTS],
    tape: Tape,
    /// All of them are kept, so that the sound thread never frees one.
    takes: Vec<Arc<Take>>,
}

impl Recorder {
    pub fn new() -> Self {
        Self {
            parts: first_parts(),
            tape: Tape::Idle,
            takes: Vec::new(),
        }
    }

    pub fn last(&self) -> Option<Arc<Take>> {
        self.takes.last().cloned()
    }

    pub fn arm(&mut self) {
        self.tape = Tape::Armed;
    }

    pub fn hear(&mut self, at: u64, event: Event) {
        if matches!(self.tape, Tape::Armed) && matches!(event, Event::NoteOn { .. }) {
            self.tape = Tape::Running(Box::new(Recording {
                parts: self.parts,
                began: at,
                events: Vec::new(),
            }));
        }
        if let Tape::Running(recording) = &mut self.tape {
            recording.events.push(Timed {
                at: at.saturating_sub(recording.began),
                event,
            });
        }
        self.parts = changed(self.parts, event);
    }

    /// Ends the recording. Nothing is kept when no note was played.
    pub fn finish(&mut self, now: u64, sample_rate: u32) {
        if let Tape::Running(recording) = std::mem::replace(&mut self.tape, Tape::Idle) {
            self.takes.push(Arc::new(Take {
                sample_rate,
                parts: recording.parts.to_vec(),
                length: now.saturating_sub(recording.began),
                events: recording.events,
            }));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ON: Event = Event::NoteOn {
        part: 0,
        note: 60,
        velocity: 1.0,
    };

    #[test]
    fn it_begins_at_the_first_note_with_the_sound_of_that_moment() {
        let mut recorder = Recorder::new();
        recorder.arm();
        recorder.hear(100, Event::Sound { part: 0, sound: 5 });
        recorder.hear(1_000, ON);
        recorder.hear(1_500, Event::NoteOff { part: 0, note: 60 });
        recorder.finish(2_000, 48_000);
        let take = recorder.last();
        assert_eq!(take.as_ref().map(|take| take.length), Some(1_000));
        assert_eq!(take.as_ref().map(|take| take.parts[0].sound), Some(5));
        assert_eq!(
            take.map(|take| take.events.iter().map(|timed| timed.at).collect()),
            Some(vec![0, 500])
        );
    }

    #[test]
    fn nothing_is_kept_without_a_note() {
        let mut recorder = Recorder::new();
        recorder.arm();
        recorder.finish(5_000, 48_000);
        assert!(recorder.last().is_none());
        recorder.hear(6_000, ON);
        recorder.finish(7_000, 48_000);
        assert!(recorder.last().is_none());
    }
}
