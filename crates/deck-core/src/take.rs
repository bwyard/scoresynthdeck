use crate::deck::finish;
use crate::synth::{BLOCK, Event, PARTS, Part, Synth, first_parts};
use serde::{Deserialize, Serialize};

const LONGEST_TAIL_SECONDS: u64 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Timed {
    /// Frames since the recording began.
    pub at: u64,
    pub event: Event,
}

/// A recording: what was played, not how it sounded. The sound is worked out again from it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Take {
    pub sample_rate: u32,
    /// What every part played when the recording began.
    pub parts: Vec<Part>,
    pub events: Vec<Timed>,
    /// Frames.
    pub length: u64,
}

impl Take {
    pub(crate) fn first(&self) -> [Part; PARTS] {
        self.parts
            .as_slice()
            .try_into()
            .unwrap_or_else(|_| first_parts())
    }
}

/// The sound of a recording, with everything ringing out at the end.
pub fn render(take: &Take) -> Vec<f32> {
    let mut synth = Synth::new(take.sample_rate, take.first());
    let mut events = take.events.iter().peekable();
    let longest = take.length + LONGEST_TAIL_SECONDS * u64::from(take.sample_rate);
    let mut sound = Vec::new();
    let mut now = 0;
    let mut ended = false;
    while now < longest && !(ended && synth.is_silent()) {
        while let Some(timed) = events.next_if(|timed| timed.at <= now) {
            synth.apply(timed.event);
        }
        if now >= take.length && !ended {
            synth.apply(Event::AllOff);
            ended = true;
        }
        let mut mix = [0.0; BLOCK];
        synth.render(&mut mix);
        sound.extend(mix.map(finish));
        now += BLOCK as u64;
    }
    sound
}
