//! Records from the microphone straight onto the keys or a pad.

use super::{App, Window, locked};
use crate::disk::Place;
use crate::mic::Microphone;
use crate::samples::{self, Kept};
use crate::shown::{Dressed, OverBecause, Recorded, SoFar};
use crate::trim::trimmed;
use crate::wav;
use deck_core::{MOST_FRAMES, Sample};
use std::sync::Arc;
use std::sync::atomic::Ordering;

type Answer<T> = Result<T, String>;

const NAME: &str = "Recording";

/// A sound that is being recorded for the keys or a pad.
pub struct Sampling {
    /// Nothing once it is over. What was heard still has to be kept then.
    microphone: Option<Microphone>,
    sample_rate: u32,
    part: u8,
    sound: Vec<f32>,
}

impl Sampling {
    pub fn new(microphone: Microphone, part: u8) -> Self {
        Self {
            sample_rate: microphone.ear.sample_rate,
            microphone: Some(microphone),
            part,
            sound: Vec::new(),
        }
    }

    /// Takes what the microphone heard since the last time, as far as it fits. Says how it is now, or nothing
    /// when it was over before.
    fn hear(&mut self) -> Option<SoFar> {
        let ear = &self.microphone.as_ref()?.ear;
        let is_lost = ear.lost.load(Ordering::Relaxed);
        let before = self.sound.len();
        let room = MOST_FRAMES.saturating_sub(before);
        self.sound
            .extend(std::iter::from_fn(|| ear.sound.pop()).take(room));
        let new = self.sound.get(before..).unwrap_or_default();
        let loudness = new.iter().fold(0.0_f32, |most, x| most.max(x.abs()));
        let over = if self.sound.len() >= MOST_FRAMES {
            Some(OverBecause::Full)
        } else {
            is_lost.then_some(OverBecause::Lost)
        };
        if over.is_some() {
            self.microphone = None;
        }
        Some(SoFar {
            seconds: self.sound.len() as f32 / self.sample_rate.max(1) as f32,
            loudness,
            over,
        })
    }
}

/// Keeps all of a recording as a sample, and remembers where the sound is in it. Nothing when there is none.
fn keep(place: Place, sampling: &Sampling) -> Answer<Option<(Kept, Sample)>> {
    let Some(trimmed) = trimmed(&sampling.sound, sampling.sample_rate) else {
        return Ok(None);
    };
    let file = wav::made(&trimmed.sound, sampling.sample_rate)?;
    let name = samples::next_name(place, NAME);
    let kept = samples::keep(place, &name, &file)
        .and_then(|kept| {
            samples::change(place, kept.id, |kept| Kept {
                between: Some(trimmed.between),
                ..kept
            })
        })
        .map_err(|error| format!("the recording could not be written: {error}"))?;
    // As it is in the file, so that it sounds the same when the song is opened again.
    let wave = Arc::new(wav::read(&file)?);
    let sample = Sample {
        id: kept.id,
        name: kept.name.clone(),
        wave,
        is_changed: false,
    };
    Ok(Some((kept, sample)))
}

impl App {
    /// Opens the microphone, and records for the keys or this pad until somebody ends it.
    pub fn record_sample(&self, place: Place, part: u8) -> Answer<()> {
        self.keep_recording(place)?;
        if locked(&self.listening).is_some() {
            return Err("it is recording a layer now".into());
        }
        *locked(&self.trying) = None;
        let microphone = self.microphone()?;
        self.sample_with(microphone, part);
        Ok(())
    }

    pub(super) fn sample_with(&self, microphone: Microphone, part: u8) {
        *locked(&self.sampling) = Some(Sampling::new(microphone, part));
    }

    /// Whether the microphone is in use for a sample.
    pub(super) fn is_sampling(&self) -> bool {
        let sampling = locked(&self.sampling);
        sampling.as_ref().is_some_and(|it| it.microphone.is_some())
    }

    /// Says how long and how loud the recording is, and when it ended by itself.
    pub(super) fn tell_sampling(&self, window: &impl Window) {
        let so_far = locked(&self.sampling).as_mut().and_then(Sampling::hear);
        if let Some(so_far) = so_far {
            window.tell("sampling", so_far);
        }
    }

    /// Ends the recording and keeps it. When it can't be written it is still there, for another try.
    fn end_recording(&self, place: Place) -> Answer<Option<(u8, (Kept, Sample))>> {
        // Writing takes a while, so nobody has to wait for it.
        let Some(mut ended) = locked(&self.sampling).take() else {
            return Ok(None);
        };
        ended.hear();
        ended.microphone = None;
        let part = ended.part;
        let kept = keep(place, &ended);
        if kept.is_err() {
            locked(&self.sampling).get_or_insert(ended);
        }
        kept.map(|kept| kept.map(|kept| (part, kept)))
    }

    /// Puts a recording that nobody ended in the list, before the app closes or another one begins.
    pub(super) fn keep_recording(&self, place: Place) -> Answer<()> {
        self.end_recording(place).map(|_| ())
    }

    /// Ends the recording, and plays it from now on with the keys or the pad it is for. Nothing when nothing was
    /// heard.
    pub fn finish_sample(&self, place: Place, window: &impl Window) -> Answer<Option<Recorded>> {
        let Some((part, (kept, sample))) = self.end_recording(place)? else {
            return Ok(None);
        };
        let name = kept.name.clone();
        let (dressed, problem) = match self.pick(part, (kept, sample), window) {
            Ok(dressed) => (dressed, None),
            Err(problem) => (self.dressed(), Some(problem)),
        };
        Ok(Some(Recorded {
            part,
            name,
            dressed,
            problem,
        }))
    }

    pub(super) fn dressed(&self) -> Dressed {
        self.look(|recorder| Dressed {
            parts: *recorder.parts(),
            song: recorder.into(),
        })
    }
}
