//! What the other devices are told while the player is pushed or tapped to another speed, and when one song of a show
//! follows another. The place in the song is the only thing that counts, and never the speed that is written in it.
//!
//! 1. The clock runs away from the song during a push or after a tap: `the_clock_stays_with_the_song_through_every_push`
//! 2. The others play on in the old song: `the_next_song_begins_for_the_others_too`
//! 3. A note is sent that nobody ends: the same test
//! 4. A place in the next song is told as one of the old song: `a_place_in_the_next_song_is_told_as_its_own`
//! 5. The deck leaves the device that it follows: `the_next_song_stays_with_the_device_that_the_deck_follows`

use super::*;
use deck_core::{BAR, Event, KEYS, Layer, Note, first_parts};
use deck_files::shows::List;
use std::path::Path;
use std::thread::sleep;

/// How often the app looks what happened, in seconds.
const LOOK: f64 = 0.005;

struct OnStage {
    show: Show,
    /// How far somebody pushes the speed.
    push: f32,
    /// The songs are in it.
    _folder: tempfile::TempDir,
}

/// Its own speed, and a long note in every part. The whole song has two parts of so many bars.
fn saved(app: &App, folder: &Path, (tempo, bars): (f32, u8)) -> String {
    let note = |bar: u8| Note {
        at: i64::from(bar) * BAR,
        length: BAR,
        part: KEYS,
        note: 60,
        velocity: 0.8,
        voice: first_parts()[usize::from(KEYS)],
        extra: deck_core::Extra::default(),
    };
    let layer = Layer {
        notes: (0..bars).map(note).collect(),
        ..Layer::default()
    };
    let song = Song {
        tempo,
        layers: vec![layer],
        ..song(bars)
    };
    let how = Arrange::Copy;
    app.begin_in(folder).unwrap();
    app.step(Order::Open, |recorder| {
        recorder.opened(song.changed(Change::Arrange { how }))
    });
    app.save_in(folder).unwrap().0
}

impl OnStage {
    /// A show of these songs has begun, and the second one is ready.
    fn new(songs: &[(f32, u8)], by_itself: bool, way: BeatWay) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let devices = Pretend::default();
        locked(&devices.there).push(DRUMS);
        let app = App {
            folder: Some(folder.path().into()),
            ..App::quiet_with(devices.clone())
        };
        let songs = songs.iter().map(|song| saved(&app, folder.path(), *song));
        let songs = songs.collect();
        app.arrange_show(List { songs, by_itself }).unwrap();
        app.use_output(Some(DRUMS.into()));
        app.share_beat(way);
        let mut on_stage = Self {
            show: Show::of(app, devices),
            push: 0.0,
            _folder: folder,
        };
        on_stage.show.app.begin_show(0).unwrap();
        on_stage.until_ready(&mut Mail::new());
        on_stage
    }

    fn push(&mut self, how: f32) {
        self.push = how;
        self.show.app.push(how);
    }

    /// The window is told meanwhile, as in the app. It says again and again that somebody still pushes, because the
    /// app forgets that after two seconds, and these go by on the clock of the computer.
    fn pass(&mut self, until: f64, mail: &mut Mail) {
        while self.show.now < until {
            if self.push.abs() > 0.0 {
                self.push(self.push);
            }
            self.show.pass(self.show.now + LOOK, mail);
            self.show.told();
        }
    }

    fn quietly(&mut self, seconds: f64) {
        self.pass(self.show.now + seconds, &mut Mail::new());
    }

    /// The next song is read on a thread that has a time of its own.
    fn until_ready(&mut self, mail: &mut Mail) {
        let since = Instant::now();
        while !self.show.app.show().unwrap().is_ready {
            assert!(since.elapsed() < Duration::from_secs(30), "never ready");
            sleep(Duration::from_millis(1));
            self.pass(self.show.now + LOOK, mail);
        }
    }

    fn at(&self) -> Option<usize> {
        self.show.app.show().unwrap().at
    }
}

/// Where the song was at this time. Nothing where another one began.
fn place_at(heard: &[(f64, f64)], at: f64) -> Option<f64> {
    let next = heard.partition_point(|(heard, _)| *heard <= at).max(1);
    let (before, after) = (heard[next - 1], heard.get(next)?);
    let part = (at - before.0) / (after.0 - before.0);
    (after.1 > before.1).then_some(before.1 + (after.1 - before.1) * part)
}

/// Every tick since a start is where the song was then. Gives how many there were after each start.
fn all_in_place(show: &Show) -> Vec<u32> {
    let mut counts = Vec::new();
    for (at, bytes) in &show.sent {
        match (&bytes[..], counts.last_mut()) {
            ([0xFA], _) => counts.push(0),
            ([0xF8], Some(count)) => {
                let beat = f64::from(*count) / 24.0;
                if let Some(place) = place_at(&show.heard, *at) {
                    let off = (place - beat).abs();
                    assert!(off < 0.008, "{place} and not {beat}, at {at} s");
                }
                *count += 1;
            }
            _ => {}
        }
    }
    counts
}

fn all_but_ticks(show: &Show) -> Vec<Vec<u8>> {
    let sent = show.sent.iter().map(|it| it.1.clone());
    sent.filter(|bytes| bytes[..] != [0xF8]).collect()
}

/// Four minutes: at its own speed, pushed both ways for long, tapped to another speed, and pushed from there.
#[test]
fn the_clock_stays_with_the_song_through_every_push() {
    let mut on_stage = OnStage::new(&[(120.0, 2); 2], false, BeatWay::Leads);
    on_stage.show.conduct(run(false, false));
    on_stage.quietly(10.0);
    let mut beats = 20.0;
    for (push, speed) in [(1.0, 124.8), (0.0, 120.0), (-1.0, 115.2)] {
        on_stage.push(push);
        on_stage.quietly(50.0);
        beats += speed * 50.0 / 60.0;
    }
    // At 150 beats in a minute.
    (0..6).for_each(|tap| on_stage.show.app.tap(f64::from(tap) * 0.4));
    on_stage.quietly(40.0);
    beats += 150.0 * 0.96 * 40.0 / 60.0;
    on_stage.push(0.0);
    on_stage.quietly(40.0);
    beats += 150.0 * 40.0 / 60.0;
    assert!((song_tempo(&on_stage.show) - 150.0).abs() < 0.01);
    let show = &on_stage.show;
    let counts = all_in_place(show);
    let (last, _) = *show.sent.back().unwrap();
    let place = place_at(&show.heard, last).unwrap();
    println!("{counts:?} ticks, and the song was at beat {place}");
    assert_eq!(counts.len(), 1);
    // The tick at the place where the song is was the last one.
    assert!((f64::from(counts[0] - 1) / 24.0 - place).abs() < 0.008);
    assert!((place - beats).abs() < 0.2, "{place} and not {beats}");
    assert_eq!(all_but_ticks(show), [[0xFA]]);
}

#[test]
fn the_next_song_begins_for_the_others_too() {
    let songs = [(120.0, 2), (90.0, 3), (150.0, 2)];
    let mut on_stage = OnStage::new(&songs, true, BeatWay::Leads);
    on_stage.show.conduct(run(false, true));
    // Two keys are held all the time, also when the song changes.
    for note in [64, 67] {
        let velocity = 0.8;
        let part = KEYS;
        on_stage.show.app.wires.order(Order::Play(Event::NoteOn {
            part,
            note,
            velocity,
        }));
    }
    // A push that is held goes on in the next song.
    on_stage.push(1.0);
    on_stage.until_ready(&mut Mail::new());
    on_stage.quietly(9.0);
    assert_eq!(on_stage.at(), Some(1));
    on_stage.until_ready(&mut Mail::new());
    on_stage.push(0.0);
    on_stage.quietly(17.0);
    assert_eq!(on_stage.at(), Some(2));
    on_stage.quietly(8.0);
    let show = &on_stage.show;
    assert_eq!(show.app.wires.position(), None);
    // No bar has a tick too many or too few, and each song is told from its own beginning.
    assert_eq!(all_in_place(show), [4 * 96, 6 * 96, 4 * 96]);
    let (start, stop) = (vec![0xFA], vec![0xFC]);
    let both = [start, stop];
    let wanted: Vec<_> = both.iter().cycle().take(6).cloned().collect();
    assert_eq!(all_but_ticks(show), wanted);
    // Nothing else is ever sent, so no note can hang there.
    let is_clock = |bytes: &[u8]| matches!(bytes, [0xF8 | 0xFA | 0xFC]);
    assert!(show.sent.iter().all(|it| is_clock(&it.1)));
    // Some devices need a moment between a start and its tick.
    let sent: Vec<_> = show.sent.iter().collect();
    for three in sent.windows(3).filter(|it| it[1].1 == [0xFA]) {
        assert!(three[2].0 - three[1].0 > 0.0005, "{three:?}");
        assert!(three[1].0 - three[0].0 < 0.03, "{three:?}");
    }
}

#[test]
fn a_place_in_the_next_song_is_told_as_its_own() {
    let songs = [(120.0, 2), (150.0, 1)];
    let mut on_stage = OnStage::new(&songs, false, BeatWay::Leads);
    on_stage.show.conduct(run(false, false));
    on_stage.quietly(3.1);
    on_stage.show.app.next_song(true).unwrap();
    on_stage.quietly(1.5);
    assert_eq!(on_stage.at(), Some(1));
    // One bar and a beat of the first song, then its second bar was over.
    assert_eq!(all_in_place(&on_stage.show)[0], 2 * 96);
    let (from, place) = (BEAT, Some(1));
    on_stage.show.conduct(Order::RunFrom { from, place });
    on_stage.quietly(0.5);
    on_stage.show.conduct(Order::Stop);
    on_stage.quietly(1.0);
    let wanted = [
        vec![0xFA],
        vec![0xFC],
        vec![0xFA],
        vec![0xFC],
        // The second bar and one beat of this one, in sixteenths.
        vec![0xF2, 20, 0],
        vec![0xFB],
        vec![0xFC],
    ];
    assert_eq!(all_but_ticks(&on_stage.show), wanted);
    assert_eq!(on_stage.show.sent.back().unwrap().1, [0xFC]);
}

#[test]
fn the_next_song_stays_with_the_device_that_the_deck_follows() {
    let songs = [(120.0, 2), (170.0, 2)];
    let mut on_stage = OnStage::new(&songs, false, BeatWay::Follows);
    let begins = on_stage.show.now + 1.0;
    let mut mail = drums(begins, 100.0, 30.0, |_| 0.0);
    on_stage.pass(begins + 8.0, &mut mail);
    // The other device says how fast it goes, and a push does nothing.
    on_stage.push(1.0);
    on_stage.show.app.next_song(true).unwrap();
    on_stage.pass(begins + 25.0, &mut mail);
    assert_eq!(on_stage.at(), Some(1));
    let heard = &on_stage.show.heard;
    let changed = heard.windows(2).position(|two| two[1].1 < two[0].1);
    let (_, next) = heard.split_at(changed.unwrap() + 1);
    let should = |at: f64| (at - begins) * 100.0 / 60.0;
    let bars = ((should(next[0].0) - next[0].1) / 4.0).round() * 4.0;
    let off = |(at, beat): &(f64, f64)| ((should(*at) - bars - beat) * 0.6).abs();
    let worst = next.iter().map(off).fold(0.0, f64::max);
    println!("never more than {:.2} ms apart", worst * 1e3);
    assert!(worst < 0.004, "{worst}");
    assert_eq!(all_but_ticks(&on_stage.show), [] as [Vec<u8>; 0]);
}
