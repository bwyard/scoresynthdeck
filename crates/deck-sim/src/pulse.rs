//! Whether sound still goes through a speaker or a microphone.
//!
//! The sound system of Linux sometimes only fails to say how late the sound is, and the sound goes on. So after a
//! complaint that can mean anything, only what comes next tells whether it is over.

use cpal::ErrorKind;
use crossbeam_queue::ArrayQueue;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// How long no sound may come after a complaint.
const PATIENCE: Duration = Duration::from_millis(500);
/// Between two looks no more than this counts. When the whole computer stood still, the sound gets the time to
/// go on.
const LONGEST_STEP: Duration = Duration::from_millis(50);
/// The same speaker can complain many times a second.
const SAY_EVERY: Duration = Duration::from_secs(10);
const COMPLAINTS: usize = 16;

/// Whether this can mean that a speaker or microphone stopped. After a hiccup it goes on.
fn is_serious(kind: ErrorKind) -> bool {
    !matches!(
        kind,
        ErrorKind::Xrun | ErrorKind::DeviceChanged | ErrorKind::RealtimeDenied
    )
}

fn is_gone(kind: ErrorKind) -> bool {
    matches!(
        kind,
        ErrorKind::DeviceNotAvailable | ErrorKind::HostUnavailable | ErrorKind::StreamInvalidated
    )
}

/// What the thread of a speaker or microphone tells about itself. It never waits.
#[derive(Debug)]
pub struct Pulse {
    is_lost: AtomicBool,
    is_unsure: AtomicBool,
    beats: AtomicU64,
    complaints: ArrayQueue<cpal::Error>,
}

impl Pulse {
    pub fn new() -> Self {
        Self {
            is_lost: AtomicBool::new(false),
            is_unsure: AtomicBool::new(false),
            beats: AtomicU64::new(0),
            complaints: ArrayQueue::new(COMPLAINTS),
        }
    }

    /// Another piece of sound went through.
    pub fn beat(&self) {
        self.beats.fetch_add(1, Ordering::Release);
    }

    pub fn beats(&self) -> u64 {
        self.beats.load(Ordering::Acquire)
    }

    pub fn lose(&self) {
        self.is_lost.store(true, Ordering::Relaxed);
    }

    /// Takes a complaint of the sound card. When too many wait, the rest is not kept.
    pub fn complain(&self, error: cpal::Error) {
        if is_gone(error.kind()) {
            self.lose();
        } else if is_serious(error.kind()) {
            self.is_unsure.store(true, Ordering::Relaxed);
        }
        let _ = self.complaints.push(error);
    }

    /// For another speaker, which has nothing to do with the complaints of the last one.
    pub fn begin(&self) {
        self.is_lost.store(false, Ordering::Relaxed);
        self.is_unsure.store(false, Ordering::Relaxed);
        self.beat();
    }
}

#[derive(Debug)]
struct Waiting {
    beats: u64,
    looked: Instant,
    waited: Duration,
}

/// Looks after a pulse, from a thread that has time.
#[derive(Debug, Default)]
pub struct Nurse {
    waiting: Option<Waiting>,
    said: Option<Instant>,
}

impl Nurse {
    /// Whether no sound goes through any more. It says so once.
    pub fn is_lost(&mut self, pulse: &Pulse, now: Instant) -> bool {
        let beats = pulse.beats();
        self.waiting.take_if(|waiting| waiting.beats != beats);
        if pulse.is_unsure.swap(false, Ordering::Relaxed) {
            self.waiting.get_or_insert(Waiting {
                beats,
                looked: now,
                waited: Duration::ZERO,
            });
        }
        if let Some(waiting) = &mut self.waiting {
            let step = now.duration_since(waiting.looked);
            waiting.waited += step.min(LONGEST_STEP);
            waiting.looked = now;
        }
        let is_over = self.waiting.take_if(|it| it.waited >= PATIENCE).is_some();
        pulse.is_lost.swap(false, Ordering::Relaxed) || is_over
    }

    /// What to write down of the complaints, which is only one of them now and then.
    pub fn complaint(&mut self, pulse: &Pulse, now: Instant) -> Option<cpal::Error> {
        let first = pulse.complaints.pop()?;
        while pulse.complaints.pop().is_some() {}
        if self
            .said
            .is_some_and(|said| now.duration_since(said) < SAY_EVERY)
        {
            return None;
        }
        self.said = Some(now);
        Some(first)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unclear() -> cpal::Error {
        cpal::Error::new(ErrorKind::BackendError)
    }

    /// Looks every five milliseconds, as the app does, and gives after how many it is lost.
    fn lost_after(
        nurse: &mut Nurse,
        pulse: &Pulse,
        from: Instant,
        each: impl Fn(u64),
    ) -> Option<u64> {
        (0..400).map(|look| look * 5).find(|ms| {
            each(*ms);
            nurse.is_lost(pulse, from + Duration::from_millis(*ms))
        })
    }

    #[test]
    fn only_what_is_unplugged_is_lost_at_once() {
        for (kind, wanted) in [
            (ErrorKind::DeviceNotAvailable, Some(0)),
            (ErrorKind::StreamInvalidated, Some(0)),
            (ErrorKind::HostUnavailable, Some(0)),
            (ErrorKind::BackendError, Some(500)),
            (ErrorKind::DeviceBusy, Some(500)),
            (ErrorKind::Other, Some(500)),
            (ErrorKind::Xrun, None),
            (ErrorKind::DeviceChanged, None),
            (ErrorKind::RealtimeDenied, None),
        ] {
            let (pulse, mut nurse) = (Pulse::new(), Nurse::default());
            pulse.complain(cpal::Error::new(kind));
            let now = Instant::now();
            assert_eq!(
                lost_after(&mut nurse, &pulse, now, |_| {}),
                wanted,
                "{kind:?}"
            );
            // It is said once.
            assert_eq!(lost_after(&mut nurse, &pulse, now, |_| {}), None);
        }
    }

    #[test]
    fn it_goes_on_as_long_as_sound_comes_however_often_it_complains() {
        let (pulse, mut nurse) = (Pulse::new(), Nurse::default());
        let complains_and_plays = |ms: u64| {
            (0..100).for_each(|_| pulse.complain(unclear()));
            // A large piece of sound, as from a slow sound card.
            if ms.is_multiple_of(400) {
                pulse.beat();
            }
        };
        let now = Instant::now();
        assert_eq!(
            lost_after(&mut nurse, &pulse, now, complains_and_plays),
            None
        );
        // More complaints do not give it more time either.
        let complains = |_| pulse.complain(unclear());
        pulse.beat();
        assert_eq!(lost_after(&mut nurse, &pulse, now, complains), Some(500));
    }

    #[test]
    fn a_complaint_is_over_with_the_next_sound() {
        let (pulse, mut nurse) = (Pulse::new(), Nurse::default());
        let now = Instant::now();
        pulse.complain(unclear());
        assert!(!nurse.is_lost(&pulse, now));
        pulse.beat();
        assert_eq!(lost_after(&mut nurse, &pulse, now, |_| {}), None);
        pulse.complain(unclear());
        pulse.begin();
        assert_eq!(lost_after(&mut nurse, &pulse, now, |_| {}), None);
    }

    #[test]
    fn a_computer_that_stood_still_is_not_a_speaker_that_is_gone() {
        let (pulse, mut nurse) = (Pulse::new(), Nurse::default());
        let now = Instant::now();
        pulse.complain(unclear());
        assert!(!nurse.is_lost(&pulse, now));
        let later = now + Duration::from_secs(3_600);
        assert!(!nurse.is_lost(&pulse, later));
        assert_eq!(lost_after(&mut nurse, &pulse, later, |_| {}), Some(450));
    }

    #[test]
    fn many_complaints_are_written_down_as_one() {
        let (pulse, mut nurse) = (Pulse::new(), Nurse::default());
        let now = Instant::now();
        let said = (0..60_000).step_by(5).filter(|ms| {
            (0..100).for_each(|_| pulse.complain(unclear()));
            assert!(pulse.complaints.len() <= COMPLAINTS);
            let now = now + Duration::from_millis(*ms);
            nurse.complaint(&pulse, now).is_some()
        });
        assert_eq!(said.count(), 6);
        assert!(pulse.complaints.is_empty());
    }
}
