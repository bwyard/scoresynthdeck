//! Records one round of the loop from the microphone.

use crate::audio::Moment;
use crate::gear::{self, Kind};
use cpal::traits::{DeviceTrait, StreamTrait};
use cpal::{ErrorKind, FromSample, Sample, SampleFormat, SizedSample, Stream, StreamConfig};
use crossbeam_queue::ArrayQueue;
use deck_core::Take;
use std::error::Error;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, OnceLock};
use std::thread::spawn;
use std::time::Instant;

/// The app looks every few milliseconds, so this is plenty.
const WAITING_SECONDS: usize = 2;
/// Anything softer is the noise of the microphone itself.
const SILENT: f32 = 0.003;
const LOUD_ENOUGH: f32 = 0.7;
const MOST_GAIN: f32 = 8.0;
/// Keeps the ends of a recording from clicking.
const FADE_SECONDS: f32 = 0.005;

/// What the microphone thread shares with the rest. None of it ever waits.
pub struct Ear {
    pub sample_rate: u32,
    pub sound: ArrayQueue<f32>,
    /// When the first sample was in the air.
    pub began: OnceLock<Instant>,
    /// The microphone stopped, because it was unplugged for example.
    pub lost: AtomicBool,
}

impl Ear {
    pub fn new(sample_rate: u32) -> Self {
        Self {
            sample_rate,
            sound: ArrayQueue::new(sample_rate.max(1) as usize * WAITING_SECONDS),
            began: OnceLock::new(),
            lost: AtomicBool::new(false),
        }
    }

    /// Keeps what came in, with all channels as one. It is lost when nobody takes it away.
    fn hear<T: Sample>(&self, input: &[T], channels: usize)
    where
        f32: FromSample<T>,
    {
        for frame in input.chunks(channels) {
            let sum: f32 = frame.iter().map(|x| f32::from_sample(*x)).sum();
            let _ = self.sound.push(sum / channels as f32);
        }
    }
}

/// An open microphone. It closes when this is dropped.
pub struct Microphone {
    pub ear: Arc<Ear>,
    _open: Sender<()>,
}

#[cfg(test)]
impl Microphone {
    pub fn pretend(ear: Arc<Ear>) -> Self {
        Self {
            ear,
            _open: channel().0,
        }
    }
}

/// Opens it on a thread that keeps it, because not every system lets it move.
pub fn open(chosen: Option<String>) -> Result<Microphone, String> {
    let (tell, told) = channel();
    let (keep_open, closed) = channel::<()>();
    spawn(move || match start(chosen.as_deref()) {
        Ok((ear, stream)) => {
            let _ = tell.send(Ok(ear));
            let _kept = stream;
            // Nothing is ever sent. It ends when the other side is dropped.
            let _ = closed.recv();
        }
        Err(error) => {
            let _ = tell.send(Err(error.to_string()));
        }
    });
    let ear = told.recv().unwrap_or_else(|error| Err(error.to_string()))?;
    Ok(Microphone {
        ear,
        _open: keep_open,
    })
}

fn start(chosen: Option<&str>) -> Result<(Arc<Ear>, Stream), Box<dyn Error>> {
    let device = gear::find(Kind::Microphone, chosen)?;
    let config = device.default_input_config()?;
    let ear = Arc::new(Ear::new(config.sample_rate()));
    let stream = match config.sample_format() {
        SampleFormat::F32 => listen::<f32>(&device, config.into(), &ear),
        SampleFormat::I16 => listen::<i16>(&device, config.into(), &ear),
        SampleFormat::I32 => listen::<i32>(&device, config.into(), &ear),
        other => {
            return Err(format!("the microphone gives {other}, which is not supported").into());
        }
    }?;
    stream.play()?;
    Ok((ear, stream))
}

fn listen<T: SizedSample>(
    device: &cpal::Device,
    config: StreamConfig,
    ear: &Arc<Ear>,
) -> Result<Stream, cpal::Error>
where
    f32: FromSample<T>,
{
    let channels = usize::from(config.channels).max(1);
    let (hears, loses) = (Arc::clone(ear), Arc::clone(ear));
    device.build_input_stream(
        config,
        move |input: &[T], info: &cpal::InputCallbackInfo| {
            hears.began.get_or_init(|| {
                let times = info.timestamp();
                let now = Instant::now();
                now.checked_sub(times.callback.duration_since(times.capture))
                    .unwrap_or(now)
            });
            hears.hear(input, channels);
        },
        move |error| {
            eprintln!("microphone: {error}");
            if is_the_end(error.kind()) {
                loses.lost.store(true, Ordering::Relaxed);
            }
        },
        None,
    )
}

/// Whether nothing comes from the microphone any more. After a hiccup it goes on.
fn is_the_end(kind: ErrorKind) -> bool {
    !matches!(
        kind,
        ErrorKind::Xrun | ErrorKind::DeviceChanged | ErrorKind::RealtimeDenied
    )
}

/// One round of the loop.
#[derive(Clone, Copy, Debug)]
struct Round {
    from: i64,
    begins: Instant,
    ends: Instant,
}

/// Collects what the microphone hears, and finds the round of the loop in it.
#[derive(Debug)]
pub struct Catch {
    sample_rate: u32,
    /// The length of the loop.
    ticks: i64,
    began: Option<Instant>,
    sound: Vec<f32>,
    round: Option<Round>,
    /// The last moment that was seen.
    seen: i64,
}

/// The moment a tick is heard, seen from another one.
fn moment_of(tick: i64, seen: Moment, seconds_per_tick: f64) -> Instant {
    let seconds = (tick - seen.tick) as f64 * seconds_per_tick;
    let far = std::time::Duration::from_secs_f64(seconds.abs());
    if seconds < 0.0 {
        seen.heard.checked_sub(far).unwrap_or(seen.heard)
    } else {
        seen.heard + far
    }
}

impl Catch {
    pub fn new(sample_rate: u32, ticks: i64) -> Self {
        Self {
            sample_rate,
            ticks: ticks.max(1),
            began: None,
            sound: Vec::new(),
            round: None,
            seen: i64::MIN,
        }
    }

    pub fn hear(&mut self, began: Option<Instant>, sound: impl IntoIterator<Item = f32>) {
        self.began = self.began.or(began);
        self.sound.extend(sound);
    }

    /// Waits for the next round when the loop got another length.
    pub fn fit(&mut self, ticks: i64) {
        let ticks = ticks.max(1);
        if self.ticks != ticks {
            self.ticks = ticks;
            self.round = None;
        }
    }

    /// Follows the loop. The round is the first one that begins from now on, also when the loop was
    /// begun again.
    pub fn follow(&mut self, seen: Moment, seconds_per_tick: f64) {
        if seen.tick < self.seen {
            self.round = None;
        }
        self.seen = seen.tick;
        let when = |tick| moment_of(tick, seen, seconds_per_tick);
        let from = self.round.map_or_else(
            || (seen.tick.max(0) + self.ticks - 1) / self.ticks * self.ticks,
            |round| round.from,
        );
        let begins = match self.round {
            Some(round) if seen.tick > from => round.begins,
            _ => when(from),
        };
        self.round = Some(Round {
            from,
            begins,
            ends: when(from + self.ticks),
        });
    }

    /// Which sample was in the air then. Below zero when that was before the microphone opened.
    fn sample_at(&self, when: Instant) -> Option<i64> {
        let began = self.began?;
        let late = when.saturating_duration_since(began).as_secs_f64();
        let early = began.saturating_duration_since(when).as_secs_f64();
        Some(((late - early) * f64::from(self.sample_rate)).round() as i64)
    }

    fn samples(&self) -> Option<(i64, i64)> {
        let round = self.round?;
        Some((self.sample_at(round.begins)?, self.sample_at(round.ends)?))
    }

    fn length(&self) -> i64 {
        i64::try_from(self.sound.len()).unwrap_or(i64::MAX)
    }

    pub fn is_done(&self) -> bool {
        self.samples()
            .is_some_and(|(_, last)| self.length() >= last)
    }

    /// The round that was recorded, at a good loudness. Nothing when there was nothing to hear.
    pub fn take(&self, id: u64) -> Option<Take> {
        let (first, last) = self.samples()?;
        let heard = first.max(0)..last.min(self.length());
        let fade = FADE_SECONDS * self.sample_rate as f32;
        let sample = |at: i64| {
            let x = usize::try_from(at).ok().and_then(|at| self.sound.get(at));
            let to_an_end = (at - heard.start).min(heard.end - at).max(0) as f32;
            x.map_or(0.0, |x| x * (to_an_end / fade).min(1.0))
        };
        let sound: Vec<f32> = (first..last).map(sample).collect();
        let loudest = sound.iter().fold(0.0_f32, |most, x| most.max(x.abs()));
        if loudest < SILENT {
            return None;
        }
        let gain = (LOUD_ENOUGH / loudest).min(MOST_GAIN);
        Some(Take {
            id,
            ticks: self.ticks,
            sample_rate: self.sample_rate,
            sound: sound.into_iter().map(|x| x * gain).collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    const RATE: u32 = 1_000;
    const LOOP: i64 = 2_000;
    /// One tick is one millisecond, and so is one sample.
    const PER_TICK: f64 = 0.001;

    fn after(start: Instant, milliseconds: u64) -> Instant {
        start + Duration::from_millis(milliseconds)
    }

    /// A microphone that opened at `start` and hears one knock.
    fn knock(start: Instant, at: usize, length: usize) -> Catch {
        let mut catch = Catch::new(RATE, LOOP);
        let sound = (0..length).map(|x| if x == at { 0.5 } else { 0.0 });
        catch.hear(Some(start), sound);
        catch
    }

    fn loudest_at(take: &Take) -> Option<usize> {
        take.sound.iter().position(|x| *x > 0.5)
    }

    #[test]
    fn a_knock_is_where_it_was_heard_in_the_loop() {
        let start = Instant::now();
        // The count-in is heard until 700 ms after the microphone opened.
        let mut catch = knock(start, 1_200, 2_700);
        for tick in (-600..2_000).step_by(100) {
            let heard = after(start, (700 + tick) as u64);
            catch.follow(Moment { heard, tick }, PER_TICK);
        }
        assert!(catch.is_done());
        let take = catch.take(7).unwrap();
        assert_eq!((take.id, take.ticks, take.sound.len()), (7, LOOP, 2_000));
        assert_eq!(loudest_at(&take), Some(500));
    }

    #[test]
    fn while_the_song_plays_it_waits_for_the_next_round() {
        let start = Instant::now();
        let mut catch = knock(start, 1_100, 1_500);
        let seen = Moment {
            heard: start,
            tick: LOOP * 3 + 1_000,
        };
        catch.follow(seen, PER_TICK);
        assert!(!catch.is_done());
        // Ended early: the rest of the round is silent.
        let take = catch.take(1).unwrap();
        assert_eq!(take.sound.len(), 2_000);
        assert_eq!(loudest_at(&take), Some(100));
    }

    #[test]
    fn a_loop_that_begins_again_begins_the_round_again() {
        let start = Instant::now();
        let mut catch = knock(start, 0, 0);
        let mut see = |at, tick| {
            let heard = after(start, at);
            catch.follow(Moment { heard, tick }, PER_TICK);
        };
        see(0, LOOP * 40 + 100);
        see(100, -500);
        see(600, 0);
        assert_eq!(catch.samples(), Some((600, 2_600)));
    }

    #[test]
    fn a_change_of_tempo_during_the_round_moves_only_its_end() {
        let start = Instant::now();
        let mut catch = knock(start, 0, 0);
        let mut see = |at, tick, per_tick| {
            let heard = after(start, at);
            catch.follow(Moment { heard, tick }, per_tick);
        };
        see(0, 0, PER_TICK);
        see(1_000, 1_000, PER_TICK * 2.0);
        assert_eq!(catch.samples(), Some((0, 3_000)));
    }

    #[test]
    fn a_loop_of_another_length_begins_a_new_round() {
        let start = Instant::now();
        let mut catch = knock(start, 4_500, 8_000);
        let seen = |tick: i64| Moment {
            heard: after(start, tick as u64),
            tick,
        };
        catch.follow(seen(0), PER_TICK);
        catch.follow(seen(1_000), PER_TICK);
        catch.fit(LOOP * 2);
        catch.follow(seen(1_100), PER_TICK);
        assert_eq!(catch.samples(), Some((4_000, 8_000)));
        let take = catch.take(1).unwrap();
        assert_eq!((take.ticks, loudest_at(&take)), (LOOP * 2, Some(500)));
    }

    #[test]
    fn all_channels_become_one_and_too_much_is_let_go() {
        let ear = Ear::new(4);
        ear.hear(&[0.5_f32, 0.25, -1.0, 0.0], 2);
        ear.hear(&[i16::MIN], 1);
        let heard: Vec<f32> = std::iter::from_fn(|| ear.sound.pop()).collect();
        assert_eq!(heard, [0.375, -0.5, -1.0]);
        ear.hear(&[0.1_f32; 100], 1);
        assert_eq!(ear.sound.len(), 4 * WAITING_SECONDS);
    }

    fn at_zero(start: Instant) -> Moment {
        Moment {
            heard: start,
            tick: 0,
        }
    }

    #[test]
    fn a_round_is_done_with_its_last_sample_and_not_before() {
        let start = Instant::now();
        let mut catch = knock(start, 0, 1_999);
        catch.follow(at_zero(start), PER_TICK);
        assert!(!catch.is_done());
        catch.hear(None, [0.0]);
        assert!(catch.is_done());
    }

    #[test]
    fn a_round_that_begins_right_now_is_not_skipped() {
        let start = Instant::now();
        for (tick, samples) in [(LOOP, (0, 2_000)), (LOOP + 1, (1_999, 3_999))] {
            let mut catch = knock(start, 0, 0);
            catch.follow(Moment { heard: start, tick }, PER_TICK);
            assert_eq!(catch.samples(), Some(samples));
        }
    }

    #[test]
    fn a_loop_that_keeps_its_length_keeps_its_round() {
        let start = Instant::now();
        let mut catch = knock(start, 0, 0);
        catch.follow(at_zero(start), PER_TICK);
        catch.fit(LOOP);
        assert_eq!(catch.samples(), Some((0, 2_000)));
    }

    #[test]
    fn what_was_missed_is_silent_and_both_ends_of_the_sound_are_soft() {
        let start = Instant::now();
        let mut catch = Catch::new(RATE, LOOP);
        // The microphone opened 100 ms after the round began, and hears more than the round.
        catch.hear(Some(after(start, 100)), vec![0.7; 2_500]);
        catch.follow(at_zero(start), PER_TICK);
        let sound = catch.take(1).unwrap().sound;
        assert!(sound[..=100].iter().all(|x| *x == 0.0));
        let near = |at: usize, wanted: f32| (sound[at] - wanted).abs() < 1e-3;
        assert!(near(101, 0.14) && near(104, 0.56) && near(105, 0.7));
        assert!(near(1_995, 0.7) && near(1_996, 0.56) && near(1_999, 0.14));
    }

    #[test]
    fn a_hiccup_does_not_end_the_recording_but_unplugging_does() {
        assert!(!is_the_end(ErrorKind::Xrun));
        assert!(!is_the_end(ErrorKind::DeviceChanged));
        assert!(is_the_end(ErrorKind::DeviceNotAvailable));
        assert!(is_the_end(ErrorKind::StreamInvalidated));
    }

    #[test]
    fn nothing_is_kept_when_nothing_was_heard() {
        let start = Instant::now();
        assert!(knock(start, 10, 100).take(1).is_none());
        let mut catch = knock(start, 5_000, 2_100);
        let seen = Moment {
            heard: start,
            tick: 0,
        };
        catch.follow(seen, PER_TICK);
        assert!(catch.is_done());
        assert!(catch.take(1).is_none());
    }

    #[test]
    fn a_soft_voice_is_made_louder_but_noise_is_not_blown_up() {
        let start = Instant::now();
        let loudness = |level: f32| {
            let mut catch = Catch::new(RATE, LOOP);
            catch.hear(Some(start), vec![level; 2_000]);
            let seen = Moment {
                heard: start,
                tick: 0,
            };
            catch.follow(seen, PER_TICK);
            let take = catch.take(1).unwrap();
            take.sound.iter().fold(0.0_f32, |most, x| most.max(*x))
        };
        assert!((loudness(0.2) - LOUD_ENOUGH).abs() < 1e-3);
        assert!((loudness(0.01) - 0.08).abs() < 1e-3);
    }
}
