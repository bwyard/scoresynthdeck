use crate::app::faults::told;
use crate::app::speaker::{LOST, keep_sound};
use crate::app::{App, locked};
use crate::audio::{self, Wires};
use deck_core::{Alone, Event, KEYS, Order};
use serde_json::json;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const RATE: u32 = 48_000;

const LATE: Duration = Duration::from_millis(20);

pub fn on(note: u8) -> Order {
    Order::Play(Event::NoteOn {
        part: KEYS,
        note,
        velocity: 1.0,
    })
}

pub fn filled<H: deck_core::Helper>(
    speakers: &mut audio::Speakers<H>,
    wires: &Wires,
    frames: usize,
) -> Vec<f32> {
    let mut output = vec![9.0; frames * 2];
    speakers.fill(&mut output, wires, (Instant::now(), LATE));
    output
}

/// The name of a speaker, and what plays on it.
type Playing = Option<(String, audio::Speakers<Alone>)>;

/// Speakers that can be plugged in and pulled out.
#[derive(Clone, Default)]
pub struct Plugs {
    there: Arc<Mutex<Vec<&'static str>>>,
    playing: Arc<Mutex<Playing>>,
}

pub const USUAL: &str = "the usual one";

impl Plugs {
    pub fn app(&self) -> App {
        let (sound, wanted) = channel();
        let app = App {
            sound,
            ..App::quiet()
        };
        let Self { there, playing } = self.clone();
        keep_sound(Arc::clone(&app.wires), wanted, move |_, begin| {
            let name = begin.speaker.unwrap_or_else(|| USUAL.into());
            if !locked(&there).contains(&name.as_str()) {
                return Err("it is not plugged in".into());
            }
            let deck = deck_core::Deck::new(RATE, begin.song, Alone::default());
            let speakers = audio::Speakers::new(deck.at_volume(begin.volume), RATE, 2);
            *locked(&playing) = Some((name, speakers));
            Ok(())
        });
        app
    }

    pub fn are(&self, there: &[&'static str]) {
        *locked(&self.there) = there.to_vec();
    }

    /// Pulls out the one that plays.
    pub fn pull_out(&self, app: &App) {
        self.are(&[]);
        *locked(&self.playing) = None;
        let gone = cpal::ErrorKind::DeviceNotAvailable;
        app.wires.pulse.complain(cpal::Error::new(gone));
        assert_eq!(told(app), [("lost".to_owned(), json!(LOST))]);
    }

    pub fn name(&self) -> Option<String> {
        locked(&self.playing).as_ref().map(|(name, _)| name.clone())
    }

    pub fn hear(&self, app: &App, frames: usize) -> Vec<f32> {
        let mut playing = locked(&self.playing);
        let (_, speakers) = playing.as_mut().expect("there is no speaker");
        filled(speakers, &app.wires, frames)
    }

    /// What a key sounds like from now on, with the sounds and the volume of now.
    pub fn key(&self, app: &App) -> Vec<f32> {
        app.wires.order(on(60));
        self.hear(app, 4_800)
    }
}
