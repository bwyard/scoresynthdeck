mod changes;
mod first_loop;
mod moves;
mod notes;
mod only_here;
mod pulling;
mod sides;
mod theremin;
mod whatever;

use super::hearing::STILL;
use super::undo::MOST_UNDOS;
use super::*;
use deck_core::{
    Alone, Arrange, BAR, BEAT, Deck, EffectDial, Ending, EndingKind, Grid, HowFar, LONGEST, Layer,
    Line, MixDial, MixerDial, Note, NoteChange, Order, Output, Point, RigChange, STEP, Sent,
    ShapeDial, SoundGroup, Source, Span, SpanChange, Speakers, Strip, StripDial, SweepDial, Take,
    Through, Track, When, render_sides,
};
use proptest::prelude::*;

pub(super) fn on(note: u8) -> Event {
    Event::NoteOn {
        part: 0,
        note,
        velocity: 1.0,
    }
}

pub(super) fn off(note: u8) -> Event {
    Event::NoteOff { part: 0, note }
}

pub(super) fn played(recorder: Recorder, events: &[(i64, Event)]) -> Recorder {
    events.iter().fold(recorder, |recorder, (at, event)| {
        recorder.heard(Some(*at), *event)
    })
}

pub(super) fn recording(events: &[(i64, Event)]) -> Recorder {
    played(Recorder::default().started(), events)
}

/// Somebody picked the length, so it goes round while the first recording runs.
pub(super) fn in_two_bars() -> Recorder {
    Recorder::default().edited(Change::Bars { bars: 2 })
}

pub(super) fn times(recorder: &Recorder) -> Vec<Vec<(i64, i64)>> {
    let layer = |layer: &Layer| {
        layer
            .notes
            .iter()
            .map(|note| (note.at, note.length))
            .collect()
    };
    recorder.song().layers.iter().map(layer).collect()
}

/// A hit of its own or one that comes by itself, a sixteenth later each, with a little silence after it.
pub(super) fn roll(recorder: Recorder, note: u8, from: i64, count: i64) -> Recorder {
    (0..count).fold(recorder, |recorder, at| {
        let begin = from + at * STEP;
        let recorder = if at == 0 {
            recorder.heard(Some(begin), on(note))
        } else {
            recorder.heard_again(Some(begin), on(note))
        };
        recorder.heard_again(Some(begin + 192), off(note))
    })
}

pub(super) fn pitch(index: usize, note: u8) -> Change {
    let how = NoteChange::Pitch {
        layer: 0,
        index,
        note,
    };
    Change::Note { how }
}

pub(super) fn two_notes() -> Recorder {
    let events = [(0, on(60)), (10, off(60)), (20, on(62)), (30, off(62))];
    played(in_two_bars().started(), &events).finished(None)
}

pub(super) fn whole(layer: usize) -> Span {
    Span {
        track: Track::Layer { layer },
        from: 0,
        to: 2 * BAR,
    }
}

pub(super) fn to(source: Source, group: SoundGroup, speakers: Speakers) -> Change {
    let output = Output { group, speakers };
    Change::Output { source, output }
}

pub(super) fn hand(pitch: f32) -> Event {
    Event::Theremin { pitch, volume: 0.8 }
}

pub(super) const AWAY: Event = Event::Theremin {
    pitch: 60.0,
    volume: 0.0,
};

pub(super) fn point(at: i64, pitch: f32) -> Point {
    Point {
        at,
        pitch,
        volume: 0.8,
    }
}

pub(super) fn lines(recorder: &Recorder) -> Vec<Vec<(i64, f32)>> {
    let line = |line: &Line| line.points().iter().map(|at| (at.at, at.pitch)).collect();
    let layers = recorder.song().layers.iter();
    layers.flat_map(|layer| &layer.lines).map(line).collect()
}

pub(super) fn arrange(recorder: Recorder, how: Arrange) -> Recorder {
    recorder.edited(Change::Arrange { how })
}

#[derive(Clone, Debug)]
pub(super) enum Act {
    Edit(Change),
    Undo,
    Start,
    Finish(i64),
    Pause(i64),
    Resume,
    Play(i64, Event),
    Draw(Vec<Point>),
    Copy(Span),
    Paste(Track, i64),
}

pub(super) const CUTOFF: SweepDial = SweepDial::Shape {
    dial: ShapeDial::Cutoff,
};

pub(super) fn filter(value: f32) -> Event {
    turned(0, CUTOFF, value)
}

pub(super) fn echo(value: f32) -> Event {
    let dial = EffectDial::Echo;
    turned(0, SweepDial::Effect { dial }, value)
}

pub(super) fn dials() -> impl Strategy<Value = SweepDial> {
    prop_oneof![
        (0_u8..6).prop_map(|knob| SweepDial::Knob { knob }),
        Just(CUTOFF),
        Just(SweepDial::Effect {
            dial: EffectDial::Echo
        }),
    ]
}

pub(super) fn turned(part: u8, dial: SweepDial, value: f32) -> Event {
    match dial {
        SweepDial::Knob { knob } => Event::Knob { part, knob, value },
        SweepDial::Shape { dial } => Event::Shape { part, dial, value },
        SweepDial::Effect { dial } => Event::Effect { dial, value },
    }
}

/// How loud a layer or a beat is, and taking a layer out. Some of the layers are not there.
pub(super) fn levels() -> impl Strategy<Value = Change> {
    let layer = proptest::option::of(0_usize..4);
    let value = || prop_oneof![any::<f32>(), 0.0_f32..1.0];
    let slow = (layer.clone(), dials(), value(), value(), any::<u8>());
    prop_oneof![
        slow.prop_map(|(layer, dial, from, to, bars)| Change::Sweep {
            layer,
            dial,
            from,
            to,
            bars
        }),
        any::<f32>().prop_map(|value| Change::Effect {
            dial: EffectDial::Echo,
            value
        }),
        (layer.clone(), any::<bool>()).prop_map(|(layer, muted)| Change::Mute { layer, muted }),
        layer.clone().prop_map(|layer| Change::When {
            layer,
            when: When::LastBar
        }),
        (layer.clone(), prop_oneof![any::<f32>(), 0.0_f32..2.0])
            .prop_map(|(layer, volume)| Change::Loudness { layer, volume }),
        layer.prop_map(|layer| Change::LevelEverywhere { layer }),
        (0_usize..4, prop_oneof![any::<f32>(), 0.0_f32..1.0]).prop_map(|(layer, value)| {
            let dial = StripDial::Reverb;
            Change::Strip { layer, dial, value }
        }),
        (0_usize..4).prop_map(|layer| Change::StripEverywhere { layer }),
        (0_usize..4, 0_usize..4).prop_map(|(layer, part)| Change::Voice {
            layer,
            voice: Recorder::default().parts()[part],
            knob: None
        }),
        (0_usize..4).prop_map(|layer| Change::RemoveLayer { layer }),
        (0_usize..4).prop_map(|layer| Change::Split { layer }),
        (0_usize..4, proptest::option::of(any::<u8>()))
            .prop_map(|(layer, bars)| Change::Round { layer, bars }),
    ]
}

pub(super) fn done(recorder: Recorder, act: &Act) -> Recorder {
    match act {
        Act::Edit(change) => recorder.edited(*change),
        Act::Undo => recorder.undone(),
        Act::Start => recorder.started(),
        Act::Finish(at) => recorder.finished(Some(*at)),
        Act::Pause(at) => recorder.let_go(Some(*at)).paused(),
        Act::Resume => recorder.resumed(),
        Act::Play(at, event) => recorder.heard(Some(*at), *event),
        Act::Draw(stroke) => recorder.drawn(stroke),
        Act::Copy(span) => recorder.copied(*span),
        Act::Paste(track, at) => recorder.pasted(*track, *at),
    }
}

pub(super) const STEP_ON: Change = Change::Step {
    part: 1,
    step: 0,
    note: Some(40),
};
