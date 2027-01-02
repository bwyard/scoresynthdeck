//! What the sound thread and its helper may never do, whatever is played: ask for memory, give it back, or wait
//! for a lock. Any of those can take longer than the sound card waits.

use crate::app::{App, Window};
use crate::audio::Speakers;
use crate::beat::BeatWay;
use crate::mic::Ear;
use crate::second_core::SecondCore;
use deck_core::{
    Ahead, Arpeggio, Arrange, BAR, BEAT, BoxKind, Change, Chord, Cut, Easy, EffectDial, Event,
    Extra, GROUPS, Grid, Group, HowFar, KEYS, KNOBS, Layer, Led, MixDial, MixerDial, MovementDial,
    Note, NoteChange, Order, Output, PADS, Part, Play, Point, Pull, RigCause, RigChange, RigFrom,
    RigTarget, SAMPLE, SOUNDS, STEP, Sample, Sent, Shape, ShapeDial, Solo, Song, SoundGroup,
    Source, StripDial, Strum, SweepDial, Take, Through, Track, Wave, first_parts,
};
use deck_watch::{Tally, Watched, watch};
use serde::Serialize;
use std::sync::Arc;
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

#[global_allocator]
static MEMORY: Watched = Watched;

const RATE: u32 = 48_000;
/// What a sound card asks for at once: about 10 ms.
const FRAMES: usize = 480;
const LATE: Duration = Duration::from_millis(20);

pub struct Nobody;

impl Window for Nobody {
    fn tell(&self, _: &str, _: impl Serialize + Clone) {}
}

/// The whole app without a sound card, with a look at the two threads that make the sound.
struct Playing {
    app: App,
    speakers: Speakers<SecondCore>,
    output: Vec<f32>,
    sound: &'static Tally,
    helper: &'static Tally,
}

impl Playing {
    fn new(song: Song) -> Self {
        Self::with(App::quiet(), song)
    }

    fn with(app: App, song: Song) -> Self {
        let tally = || -> &'static Tally { Box::leak(Box::default()) };
        let (sound, helper) = (tally(), tally());
        app.step(Order::Open, |recorder| recorder.opened(song));
        let speakers = app.speakers((RATE, 2), SecondCore::after(move || watch(Some(helper))));
        let mut playing = Self {
            app,
            speakers,
            output: vec![0.0; FRAMES * 2],
            sound,
            helper,
        };
        // The helper begins, and with it the count.
        playing.fill();
        playing.sound.take();
        playing.helper.take();
        playing
    }

    fn fill(&mut self) {
        watch(Some(self.sound));
        let now = (Instant::now(), LATE);
        self.speakers.fill(&mut self.output, &self.app.wires, now);
        watch(None);
    }

    fn order(&self, orders: impl IntoIterator<Item = Order>) {
        orders
            .into_iter()
            .for_each(|order| self.app.wires.order(order));
    }

    fn play(&self, events: impl IntoIterator<Item = Event>) {
        self.order(events.into_iter().map(Order::Play));
    }

    /// Goes on for so many tenths of a second. The recorder follows meanwhile, as in the app.
    fn pass(&mut self, tenths: usize, what: &str) {
        for _ in 0..tenths * 10 {
            self.fill();
            self.app.pass_on(&Nobody);
        }
        let asked = (self.sound.take(), self.helper.take());
        assert_eq!(
            asked,
            (0, 0),
            "sound thread and helper asked for memory: {what}"
        );
    }
}

fn on(part: u8, note: u8) -> Event {
    let velocity = 0.8;
    Event::NoteOn {
        part,
        note,
        velocity,
    }
}

fn off(part: u8, note: u8) -> Event {
    Event::NoteOff { part, note }
}

const CHORD: [u8; 4] = [36, 60, 67, 100];

fn turns(part: u8, value: f32) -> impl Iterator<Item = Event> {
    let knobs = (0..KNOBS as u8).map(move |knob| Event::Knob { part, knob, value });
    let shapes = [
        ShapeDial::Attack,
        ShapeDial::Release,
        ShapeDial::Cutoff,
        ShapeDial::Resonance,
    ];
    let moves = [
        MovementDial::What,
        MovementDial::Amount,
        MovementDial::Speed,
        MovementDial::Kind,
    ];
    knobs
        .chain(shapes.map(|dial| Event::Shape { part, dial, value }))
        .chain(moves.map(|dial| Event::Movement { part, dial, value }))
        .chain([Event::Volume { part, value }])
        .chain(STRIP.map(|dial| Event::Strip { part, dial, value }))
}

const STRIP: [StripDial; 3] = [StripDial::Place, StripDial::Echo, StripDial::Reverb];

#[test]
fn it_asks_for_no_memory_for_any_sound_or_knob() {
    let mut playing = Playing::new(Song::default());
    for (sound, about) in (0_u8..).zip(&SOUNDS) {
        playing.play([Event::Sound { part: KEYS, sound }]);
        playing.play(CHORD.map(|note| on(KEYS, note)));
        for value in [0.0, 0.5, 1.0] {
            playing.play(turns(KEYS, value));
            playing.pass(1, about.name);
        }
        playing.play(CHORD.map(|note| off(KEYS, note)));
        playing.pass(1, about.name);
    }
    playing.play([Event::AllOff]);
    playing.pass(20, "the end of all of them");
}

#[test]
fn it_asks_for_no_memory_for_any_ready_made_sound_on_the_pads() {
    let mut playing = Playing::new(Song::default());
    let all = GROUPS.iter().flat_map(Group::presets);
    for (at, preset) in all.enumerate() {
        let part = (at % PADS) as u8 + 1;
        playing.play([Event::Ready {
            part,
            sound: preset.sound,
            knobs: preset.knobs,
            shape: preset.shape,
        }]);
        playing.order([1.0, 0.0].map(|velocity| Order::Hit { part, velocity }));
        playing.pass(1, preset.name);
    }
}

/// Pads that play a sample in every way there is, stop each other, get another one, and lose it while it plays.
#[test]
fn it_asks_for_no_memory_whatever_a_sample_does() {
    let sample = |id: u64, rate: u32| Sample {
        id,
        name: format!("{id}"),
        wave: Arc::new(Wave::new(
            rate,
            (0..60_000_u16)
                .map(|n| (f32::from(n) * 0.05).sin() * 0.3)
                .collect(),
        )),
        is_changed: false,
    };
    let part = |id, play, backwards| Part {
        sound: SAMPLE,
        sample: Some(Cut {
            id,
            root: 60,
            fine: 0.2,
            play,
            backwards,
            piece: 0,
        }),
        note: 60,
        stops: 0b11,
        ..first_parts()[1]
    };
    let mut playing = Playing::new(Song::default());
    for play in [Play::Once, Play::Held, Play::Round, Play::Toggle] {
        for backwards in [false, true] {
            let new = [(KEYS, 1), (1, 1), (2, 2)].map(|(at, id)| (at, part(id, play, backwards)));
            let samples = [sample(1, 48_000), sample(2, 96_000)];
            let what = format!("{play:?} {backwards}");
            let change = |playing: &Playing| {
                playing
                    .app
                    .step(Order::Song, |recorder| recorder.with_parts(&new, &samples));
                playing.play(new.map(|(part, to)| Event::Part { part, to }));
            };
            change(&playing);
            playing.play(CHORD.map(|note| on(KEYS, note)));
            playing.order([1, 2, 1].map(|part| Order::Hit {
                part,
                velocity: 0.8,
            }));
            playing.pass(2, &what);
            playing.play(turns(1, 0.4));
            playing.order([1, 2].map(|part| Order::Hit {
                part,
                velocity: 0.0,
            }));
            playing.play(CHORD.map(|note| off(KEYS, note)));
            playing.pass(2, &what);
            let undone = playing.app.undo(&Nobody).parts;
            playing.pass(2, "a sample is taken away while it plays");
            assert_ne!(undone[1], new[1].1);
            change(&playing);
            playing.order([Order::Hit {
                part: 1,
                velocity: 0.8,
            }]);
            playing.pass(1, "it is there again");
            playing.play([Event::AllOff]);
            playing.pass(12, "the end");
            playing
                .app
                .step(Order::Open, |recorder| recorder.opened(Song::default()));
        }
    }
}

/// A part with everything there can be in one.
fn full() -> Song {
    let song = Song::default();
    let voice = song.parts[usize::from(KEYS)];
    let note = |at: i64| Note {
        at: at * STEP,
        length: STEP * 2,
        part: (at % 17) as u8,
        note: 48 + (at % 24) as u8,
        velocity: 0.7,
        voice,
        extra: Extra {
            chance: 60,
            ..Extra::default()
        },
    };
    let take = Take {
        id: 1,
        ticks: BAR * 2,
        sample_rate: 44_100,
        sound: (0..44_100_u16)
            .map(|n| (f32::from(n) * 0.05).sin() * 0.3)
            .collect(),
    };
    let layers = vec![
        Layer {
            notes: (0..32).map(note).collect(),
            ..Layer::default()
        },
        Layer {
            take: Some(take),
            ..Layer::default()
        },
    ];
    let beat = (0..17_u8).flat_map(|part| {
        (0..16).step_by(2).map(move |step| Change::Step {
            part,
            step,
            note: Some(40 + part),
        })
    });
    let between = [120, 160, 320, 80].map(|at| Change::Hit {
        part: 3,
        at,
        note: Some(45),
    });
    let chances = (0..17_u8).map(|part| Change::Note {
        how: NoteChange::HitChance {
            part,
            at: 0,
            chance: 50,
        },
    });
    beat.chain(between)
        .chain(chances)
        .fold(Song { layers, ..song }, Song::changed)
        .drawn(&[0, 1].map(|beat| Point {
            at: beat * BEAT * 6,
            pitch: 60.0 + beat as f32 * 12.0,
            volume: 0.8,
        }))
        .unwrap()
}

fn slow(layer: Option<usize>, dial: SweepDial) -> Change {
    Change::Sweep {
        layer,
        dial,
        from: 0.1,
        to: 0.9,
        bars: 1,
    }
}

const FILTER: SweepDial = SweepDial::Shape {
    dial: ShapeDial::Cutoff,
};
const ECHO: SweepDial = SweepDial::Effect {
    dial: EffectDial::Echo,
};

fn song() -> Song {
    let copy = Change::Arrange { how: Arrange::Copy };
    let moves = [
        slow(Some(0), FILTER),
        slow(Some(0), SweepDial::Knob { knob: 1 }),
        slow(None, FILTER),
        slow(None, ECHO),
    ];
    let changes = [copy, Change::Bars { bars: 1 }, copy].into_iter();
    changes.chain(moves).fold(full(), Song::changed)
}

#[test]
fn it_asks_for_no_memory_while_a_whole_song_plays_and_is_changed() {
    let mut playing = Playing::new(song());
    playing.order([Order::Run {
        count_in: true,
        whole: true,
    }]);
    playing.pass(60, "counting in and the first part");
    let one = Output {
        group: SoundGroup::One,
        ..Output::default()
    };
    let changes = [
        Change::Tempo { tempo: 240.0 },
        Change::Effect {
            dial: EffectDial::Echo,
            value: 1.0,
        },
        Change::Effect {
            dial: EffectDial::Reverb,
            value: 1.0,
        },
        Change::Effect {
            dial: EffectDial::EchoTime,
            value: 0.0,
        },
        Change::Effect {
            dial: EffectDial::Room,
            value: 1.0,
        },
        Change::Mix {
            dial: MixDial::Fade,
            value: 0.2,
        },
        Change::Output {
            source: Source::Beat,
            output: one,
        },
        Change::Output {
            source: Source::Layer { layer: 0 },
            output: one,
        },
        Change::Mute {
            layer: Some(1),
            muted: true,
        },
        Change::NewLayer,
        Change::Note {
            how: NoteChange::Add {
                layer: 0,
                at: 0,
                length: STEP,
                part: 0,
                note: 72,
            },
        },
        Change::Arrange {
            how: Arrange::Remove { place: 0 },
        },
        Change::ClearLines,
        Change::Clear,
    ];
    for change in changes {
        playing.app.edit(change).unwrap();
        playing.pass(5, &format!("{change:?}"));
        playing
            .app
            .step(Order::Song, deck_recorder::Recorder::undone);
        playing.pass(3, &format!("{change:?} is undone"));
    }
    playing.pass(300, "to the end of the song");
}

#[test]
fn it_asks_for_no_memory_whatever_the_mixer_does() {
    let mut playing = Playing::new(song());
    playing.order([Order::Run {
        count_in: false,
        whole: true,
    }]);
    let mixer = |dial| Change::Mixer { dial, value: 0.9 };
    let strips = [0, 1, 2].map(|layer| {
        STRIP.map(|dial| Change::Strip {
            layer,
            dial,
            value: 0.8,
        })
    });
    let whole = [
        Change::MakeRoom { on: true },
        mixer(MixerDial::Room),
        Change::Kick { part: 2 },
        Change::Off { part: 3, off: true },
        Change::StripEverywhere { layer: 1 },
        Change::MakeRoom { on: false },
    ];
    for change in strips.into_iter().flatten().chain(whole) {
        playing.app.edit(change).unwrap();
        playing.pass(2, &format!("{change:?}"));
    }
    for solo in [
        Some(Solo::Part { part: 1 }),
        Some(Solo::Layer { layer: 1 }),
        None,
    ] {
        playing.app.solo(solo);
        playing.pass(3, "only one is heard");
    }
    playing.order([Order::Panic]);
    playing.pass(5, "panic");
    playing.pass(100, "it rings out");
}

#[test]
fn it_asks_for_no_memory_whatever_the_effects_made_of_boxes_do() {
    const RUN: Order = Order::Run {
        count_in: false,
        whole: true,
    };
    let mut playing = Playing::new(song());
    playing.order([Order::Run {
        count_in: false,
        whole: true,
    }]);
    let ready = |rig, ready| Change::Rig {
        rig,
        how: RigChange::Ready { ready: Some(ready) },
    };
    let how = |how| Change::Rig { rig: 0, how };
    let sent = |what, rig, share| Change::Through {
        what,
        to: Through { rig, share },
    };
    let goes_on = |rig, to| Change::Rig {
        rig,
        how: RigChange::GoOn {
            to: Through {
                rig: to,
                share: 0.8,
            },
        },
    };
    let group = SoundGroup::One;
    let changes = [
        ready(0, 0),
        ready(1, 9),
        ready(2, 16),
        sent(Sent::Part { part: 1 }, 1, 1.0),
        sent(Sent::Layer { layer: 0 }, 2, 0.5),
        sent(Sent::Layer { layer: 1 }, 2, 1.0),
        sent(Sent::Group { group }, 3, 0.7),
        sent(Sent::Song, 1, 1.0),
        how(RigChange::Slider {
            slider: 2,
            value: 1.0,
        }),
        how(RigChange::Add {
            kind_of_box: BoxKind::Grains,
            after: Some(0),
        }),
        how(RigChange::Remove { id: 1 }),
        goes_on(0, 2),
        goes_on(1, 3),
        goes_on(0, 0),
        goes_on(2, 1),
        how(RigChange::Move {
            what: RigTarget::Cable {
                from: None,
                to: Some(0),
            },
            toward: 0.0,
            cause: RigCause::Hit {
                from: RigFrom::Part { part: 1 },
                up: 0.0,
                stay: 0.1,
                down: 0.1,
            },
        }),
        sent(Sent::Song, 0, 1.0),
        ready(0, 13),
        how(RigChange::Ready { ready: None }),
    ];
    for change in changes {
        playing.app.edit(change).unwrap();
        playing.pass(6, &format!("{change:?}"));
    }
    for held in [true, false] {
        playing.order([Order::HoldEffect {
            rig: 1,
            throw: held,
            freeze: held,
        }]);
        playing.pass(6, "a button of an effect");
    }
    for change in [ready(0, 0), sent(Sent::Song, 1, 1.0)] {
        playing.app.edit(change).unwrap();
    }
    playing.pass(6, "effects that sound at the end");
    playing.order([Order::Stop, RUN]);
    playing.pass(6, "it begins again while they ring");
    playing.order([Order::Stop, RUN, Order::Stop, RUN]);
    playing.pass(6, "it begins again, and again");
    playing.order([Order::Panic]);
    playing.pass(5, "panic");
    playing.order([Order::Stop]);
    playing.pass(100, "it rings out");
    playing.order([RUN]);
    playing.pass(6, "it begins again when nothing rings");
}

#[test]
fn it_asks_for_no_memory_whatever_is_done_to_a_row_of_effects() {
    let mut playing = Playing::new(song());
    playing.order([Order::Run {
        count_in: false,
        whole: true,
    }]);
    let put = |kind_of_box| RigChange::Put { kind_of_box };
    let changes = [
        put(BoxKind::Filter),
        put(BoxKind::Echo),
        RigChange::Shift {
            id: Some(0),
            later: true,
        },
        RigChange::Off {
            id: Some(1),
            off: true,
        },
        RigChange::TakeOut { id: Some(0) },
        RigChange::TakeOut { id: None },
    ];
    for how in changes {
        let what = Sent::Part { part: 2 };
        playing.app.edit(Change::Effects { what, how }).unwrap();
        playing.pass(6, &format!("{how:?}"));
    }
    playing.order([Order::Stop]);
    playing.pass(100, "it rings out");
}

#[test]
fn it_asks_for_no_memory_while_a_layer_is_split_and_plays_in_turns() {
    let sounds = GROUPS.iter().flat_map(Group::presets).step_by(15);
    let voices: Vec<_> = sounds
        .map(|preset| Part {
            sound: preset.sound,
            knobs: preset.knobs,
            ..first_parts()[0]
        })
        .collect();
    let note = |(nth, voice): (u8, &Part)| Note {
        at: i64::from(nth % 7) * STEP,
        length: BEAT,
        part: KEYS,
        note: 40 + nth,
        velocity: 0.7,
        voice: *voice,
        extra: Extra::default(),
    };
    let layer = Layer {
        notes: (0..60).zip(voices.iter().cycle()).map(note).collect(),
        ..Layer::default()
    };
    let layers = vec![layer];
    let mut playing = Playing::new(Song {
        layers,
        ..Song::default()
    });
    playing.order([Order::Run {
        count_in: false,
        whole: false,
    }]);
    playing.pass(3, "all in one layer");
    playing.app.edit(Change::Split { layer: 0 }).unwrap();
    let count = playing.app.look(|recorder| recorder.song().layers.len());
    assert!(count > 9, "{count}");
    playing.pass(50, "every sound has a layer");
    playing.app.undo(&Nobody);
    playing.pass(10, "one layer again");
}

#[test]
fn it_asks_for_no_memory_while_knobs_are_turned_and_the_song_turns_them_back() {
    let mut playing = Playing::new(full());
    playing.order([Order::Run {
        count_in: false,
        whole: false,
    }]);
    playing
        .app
        .step(Order::Song, deck_recorder::Recorder::started);
    for step in 0..40_u8 {
        let value = f32::from(step) / 40.0;
        playing.play(turns(1, value));
        let dial = EffectDial::Reverb;
        playing.app.edit(Change::Effect { dial, value }).unwrap();
        playing.pass(1, "a turn is recorded");
    }
    let end = playing.app.wires.position();
    playing.app.step(Order::Song, |it| it.finished(end));
    let has_moves = playing.app.look(|recorder| recorder.song().has_sweeps());
    assert!(has_moves, "nothing was recorded");
    playing.pass(60, "the song turns them");
    playing.play(turns(1, 0.5));
    playing.pass(20, "a hand takes them");
    playing.order([Order::Stop]);
    playing.pass(120, "it rings out");
}

#[test]
fn it_asks_for_no_memory_when_it_begins_anywhere_or_gets_another_song() {
    let mut playing = Playing::new(song());
    let only = |track| [Order::Only(track)];
    playing.order([Order::RunFrom {
        from: BEAT,
        place: None,
    }]);
    playing.order(only(Some(Track::Layer { layer: 0 })));
    playing.pass(10, "one layer from a beat on");
    playing.order(only(Some(Track::Beat { part: 1 })));
    playing.pass(10, "one beat");
    playing.order(only(None));
    playing.order([
        Order::RunFrom {
            from: 0,
            place: Some(1),
        },
        Order::Click(false),
        Order::Volume(0.3),
        Order::Hear(full().layers[0].notes[0], Output::default().into()),
    ]);
    playing.pass(10, "a place in the whole song");
    playing
        .app
        .step(Order::Open, |recorder| recorder.opened(full()));
    playing.pass(10, "another song");
    playing.order([Order::Next(Some(0)), Order::Panic]);
    playing.pass(30, "all quiet, and then another part");
    playing.order([Order::Stop]);
    playing.pass(10, "after it stopped");
    let (count_in, whole) = (false, false);
    for held in [true, false] {
        playing.play([if held { on(KEYS, 60) } else { off(KEYS, 60) }]);
        playing.order([Order::Run { count_in, whole }]);
        playing.pass(5, "from its start again");
        playing.order([Order::Stop, Order::Run { count_in, whole }]);
        playing.pass(5, "and again, while it still rings");
    }
}

#[test]
fn it_asks_for_no_memory_while_hands_play_and_are_recorded() {
    let mut playing = Playing::new(full());
    playing.order([Order::Run {
        count_in: false,
        whole: false,
    }]);
    playing
        .app
        .step(Order::Song, deck_recorder::Recorder::started);
    let pull = Pull {
        grid: Grid::default(),
        how_far: HowFar::FULLY,
    };
    playing.app.step(Order::Song, |it| it.pulling(Some(pull)));
    // More than there is room for, so that some are forgotten.
    let ahead = |note| Ahead {
        part: KEYS,
        note,
        at: 0,
    };
    playing.order((0..40).map(|note| Order::Ahead(ahead(note))));
    // The keys and a pad say words.
    let robot = SOUNDS.iter().position(|sound| sound.name == "Robot voice");
    let robot = u8::try_from(robot.unwrap()).unwrap();
    for part in [KEYS, 2] {
        let says = Event::Ready {
            part,
            sound: robot,
            knobs: [0.585, 0.5, 0.3, 0.4],
            shape: Shape::default(),
        };
        playing.play([says]);
    }
    let ways = [
        (Chord::Off, Strum::Off, Arpeggio::Off),
        (Chord::Rich, Strum::Slow, Arpeggio::Off),
        (Chord::Wide, Strum::Off, Arpeggio::Random),
        (Chord::Simple, Strum::Off, Arpeggio::UpDown),
    ];
    for (chord, strum, arpeggio) in ways {
        let easy = Easy {
            chord,
            strum,
            arpeggio,
            ..Easy::default()
        };
        playing.app.edit(Change::Easy { easy }).unwrap();
        for hold in [true, false] {
            playing.order([Order::Hold(hold), Order::Bend(2.0), Order::Mod(1.0)]);
            playing.order([Order::Repeat(hold.then(Grid::default))]);
            playing.order([Order::NextWords(hold), Order::ChosenWords]);
            playing.order([Order::Hit {
                part: 2,
                velocity: 0.7,
            }]);
            playing.play((40..80).map(|note| on(KEYS, note)));
            playing.order([Order::Bend(-2.0), Order::Mod(0.5)]);
            playing.play([Event::Theremin {
                pitch: 65.5,
                volume: 0.7,
            }]);
            playing.pass(5, &format!("{easy:?}"));
            playing.order([Order::KeysPlay(3)]);
            playing.play([on(KEYS, 90), Event::Tune { part: 3, note: 50 }]);
            playing.play((40..91).map(|note| off(KEYS, note)));
            playing.order([Order::KeysPlay(KEYS)]);
            playing.pass(5, &format!("{easy:?} is let go"));
        }
    }
    let end = playing.app.wires.position();
    playing.app.step(Order::Song, |it| it.finished(end));
    playing.pass(20, "what was recorded");
    let layers = playing.app.look(|recorder| recorder.song().layers.len());
    assert!(layers > full().layers.len(), "nothing was recorded");
}

/// The next song comes in while keys are down and the echo of the one before is long. Its memory is given back later,
/// on another thread.
#[test]
fn it_asks_for_no_memory_when_one_song_of_a_show_follows_another() {
    let folder = tempfile::tempdir().unwrap();
    let mut playing = Playing::with(App::quiet_in(folder.path()), song());
    let loud =
        [EffectDial::Echo, EffectDial::Reverb].map(|dial| Change::Effect { dial, value: 0.8 });
    let songs = [240.0, 180.0, 200.0].map(|tempo| {
        let of = loud.into_iter().chain([Change::Tempo { tempo }]);
        let song = of.fold(song(), Song::changed);
        playing.app.begin_in(folder.path()).unwrap();
        playing
            .app
            .step(Order::Open, |recorder| recorder.opened(song));
        playing.app.save_in(folder.path()).unwrap().0
    });
    let list = deck_files::shows::List {
        songs: songs.to_vec(),
        by_itself: false,
    };
    playing.app.arrange_show(list).unwrap();
    playing.app.begin_show(0).unwrap();
    // It goes round, because here a whole song would be over before the next one is read.
    playing.order([Order::Run {
        count_in: false,
        whole: false,
    }]);
    let at = |playing: &Playing| playing.app.show().unwrap().at;
    for next in 1..3 {
        playing.app.push(1.0);
        playing.play((40..60).map(|note| on(KEYS, note)));
        playing.pass(5, "keys and a push");
        playing.app.push(0.0);
        let since = Instant::now();
        while !playing.app.show().unwrap().is_ready {
            assert!(since.elapsed() < Duration::from_secs(60), "never ready");
            std::thread::sleep(Duration::from_millis(5));
            playing.pass(1, "the next song arrives");
        }
        playing.app.next_song(true).unwrap();
        playing.pass(30, "the next song begins");
        assert_eq!(at(&playing), Some(next));
    }
    playing.pass(210, "the last echo is over");
    playing.app.end_show(false, &Nobody).unwrap();
    playing.pass(10, "the show is over");
}

#[test]
fn it_asks_for_no_memory_while_the_beat_is_shared() {
    for way in [BeatWay::Leads, BeatWay::Follows] {
        let mut playing = Playing::new(song());
        playing.app.share_beat(way);
        let (count_in, whole) = (true, true);
        playing.order([Order::Run { count_in, whole }]);
        playing.pass(10, "nobody takes where the beat is");
        let speeds = (0..40_u32).map(|at| 0.9 + f64::from(at * 7 % 40) / 200.0);
        for speed in speeds {
            let tempo = 120.0;
            let speed = speed * 120.0;
            playing.app.wires.lead(Some(Led { speed, tempo }));
            playing.pass(1, "another speed");
            playing.app.turn_beat(Instant::now());
        }
    }
}

/// Somebody holds every lock of the app, for as long as it takes. The sound has to go on.
#[test]
fn it_goes_on_while_everything_else_is_locked() {
    let mut playing = Playing::new(full());
    playing.app.share_beat(BeatWay::Leads);
    playing.order([Order::Run {
        count_in: false,
        whole: false,
    }]);
    let app = playing.app.clone();
    let (tell, told) = channel();
    let is_done = app.while_locked(|| {
        std::thread::spawn(move || {
            (0..100).for_each(|_| playing.fill());
            let _ = tell.send(playing.output.iter().any(|x| x.abs() > 0.01));
        });
        told.recv_timeout(Duration::from_secs(30))
    });
    assert_eq!(is_done, Ok(true), "the sound waits for a lock");
}

/// The microphone has a thread of its own, with the same rule.
#[test]
fn the_microphone_asks_for_no_memory_even_when_nobody_takes_its_sound() {
    let tally: &'static Tally = Box::leak(Box::default());
    let ear = Arc::new(Ear::new(8_000));
    let sound = [0.5_f32; 480];
    watch(Some(tally));
    (0..100).for_each(|_| ear.hear(&sound, 2));
    watch(None);
    assert_eq!(tally.take(), 0);
}
