//! Where a sound goes: groups, speakers, the mixer and effects.

use super::*;
use deck_core::{BoxKind, Rig};

#[test]
fn notes_are_pasted_with_the_effect_they_were_copied_with() {
    let what = Sent::Part { part: 3 };
    let put = |kind_of_box| Change::Effects {
        what,
        how: RigChange::Put { kind_of_box },
    };
    let out = Change::Effects {
        what,
        how: RigChange::TakeOut { id: Some(0) },
    };
    let pad = |velocity| Event::NoteOn {
        part: 3,
        note: 40,
        velocity,
    };
    let let_go = Event::NoteOff { part: 3, note: 40 };
    let recorder = played(
        Recorder::default().edited(put(BoxKind::Filter)).started(),
        &[(0, pad(0.8)), (90, let_go)],
    )
    .finished(Some(100));
    let filter: Rig = recorder.song().rigs[0];
    let track = Track::Layer { layer: 0 };
    let span = Span {
        track,
        from: 0,
        to: 100,
    };
    let copied = recorder.copied(span);
    assert_eq!(copied.clip().count(), 1);
    // Its place goes to another effect before it is pasted.
    let without = copied
        .edited(Change::RemoveLayer { layer: 0 })
        .edited(out)
        .edited(put(BoxKind::Echo))
        .edited(Change::NewLayer);
    assert_ne!(without.song().rigs[0], filter);
    let pasted = without.pasted(track, 200);
    let way = pasted.song().layers[0].way();
    assert_eq!(
        pasted.song().rigs.get(usize::from(way.rig) - 1),
        Some(&filter)
    );
}

#[test]
fn a_new_layer_goes_where_the_sound_goes_that_it_was_played_with() {
    use SoundGroup::{One, Two};
    use Speakers::{Both, Left, Right};
    let ready = Recorder::default()
        .edited(to(Source::Keys, One, Left))
        .edited(to(Source::Theremin, Two, Right));
    let pad = |velocity| Event::NoteOn {
        part: 3,
        note: 40,
        velocity,
    };
    let let_go = Event::NoteOff { part: 3, note: 40 };
    for (played_with, group, speakers) in [
        ([on(60), off(60)], One, Left),
        ([pad(0.8), let_go], One, Both),
        ([hand(60.0), AWAY], Two, Right),
    ] {
        let [begin, end] = played_with;
        let recorder = played(ready.clone().started(), &[(0, begin), (90, end)]);
        let layers = &recorder.song().layers;
        assert_eq!(layers.len(), 1);
        assert_eq!(layers[0].output, Output { group, speakers });
    }
    let take = Take {
        id: 5,
        ticks: 100,
        sample_rate: 8_000,
        sound: vec![0.5].into(),
    };
    let sung = ready.with_take(take);
    assert_eq!(sung.song().layers[0].output, Output::default());
}

/// How far to the right it is, from -1 to 1.
fn side_of(sound: &[f32]) -> f32 {
    let [left, right] = [0, 1].map(|side| {
        let one = sound.iter().skip(side).step_by(2);
        one.fold(0.0_f32, |top, x| top.max(x.abs()))
    });
    assert!(left.max(right) > 0.01, "{left} {right}");
    (right - left) / left.max(right)
}

/// Where it is while a hand plays it, before anything is recorded.
fn side_by_hand(recorder: &Recorder, event: Event) -> f32 {
    // Only the song that is saved says where its pads are.
    let song = Arc::new(recorder.to_save());
    let mut deck = Deck::new(48_000, song, Alone::default());
    let mut orders = vec![Order::Play(event), Order::Click(false)];
    let mut sound = vec![0.0; 28_800];
    deck.fill(&mut sound, 2, || orders.pop(), |_| {});
    side_of(&sound)
}

#[test]
fn what_is_recorded_is_where_it_was_heard() {
    const KICK: (u8, u8) = (1, 33);
    const HAT: (u8, u8) = (6, 72);
    const PIANO: (u8, u8) = (0, 60);
    let place = |recorder: Recorder, part, value| {
        let dial = StripDial::Place;
        recorder.heard(None, Event::Strip { part, dial, value })
    };
    let ready = Recorder::default()
        .edited(to(Source::Beat, SoundGroup::Two, Speakers::Left))
        .edited(to(Source::Keys, SoundGroup::Two, Speakers::Right));
    // The hat follows Groups, and the others have a place of their own.
    let ready = place(place(ready, KICK.0, 1.0), PIANO.0, 0.2);
    let press = |(part, note)| Event::NoteOn {
        part,
        note,
        velocity: 0.8,
    };
    let by_hand = |key| side_by_hand(&ready, press(key));
    assert!(by_hand(KICK) > 0.99 && by_hand(HAT) < -0.99);
    for keys in [
        vec![KICK],
        vec![PIANO],
        vec![KICK, HAT, PIANO],
        vec![HAT, KICK, PIANO],
        vec![HAT, PIANO, HAT],
        vec![PIANO, HAT, KICK],
    ] {
        let recorded = (0..)
            .zip(&keys)
            .fold(ready.clone().started(), |it, (at, key)| {
                let (part, note) = *key;
                let end = Event::NoteOff { part, note };
                played(it, &[(at * 480, press(*key)), (at * 480 + 200, end)])
            });
        let song = recorded.song();
        assert_eq!(song.layers[0].notes.len(), keys.len());
        for (note, key) in song.layers[0].notes.iter().zip(&keys) {
            let layer = Layer {
                notes: vec![Note { at: 0, ..*note }],
                ..song.layers[0].clone()
            };
            let alone = Song {
                layers: vec![layer],
                ..Song::clone(song)
            };
            let side = side_of(&render_sides(&Arc::new(alone), 48_000, 1));
            let hand = by_hand(*key);
            assert!(
                (side - hand).abs() < 0.01,
                "{key:?} of {keys:?}: {side} {hand}"
            );
        }
    }
}

#[test]
fn a_recorded_pad_keeps_its_place_and_its_effect() {
    const KICK: (u8, u8) = (1, 33);
    const HAT: (u8, u8) = (6, 72);
    let ready = [(KICK.0, 1, 1.0), (HAT.0, 2, 0.0)].into_iter().fold(
        Recorder::default().edited(to(Source::Beat, SoundGroup::Two, Speakers::Left)),
        |it, (part, rig, value)| {
            let dial = StripDial::Place;
            let what = Sent::Part { part };
            let to = Through { rig, share: 0.7 };
            it.heard(None, Event::Strip { part, dial, value })
                .edited(Change::Through { what, to })
        },
    );
    for keys in [[KICK, HAT], [HAT, KICK]] {
        let recorded = (0..)
            .zip(keys)
            .fold(ready.clone().started(), |it, (at, key)| {
                let (part, note) = key;
                let velocity = 0.8;
                let press = Event::NoteOn {
                    part,
                    note,
                    velocity,
                };
                let end = Event::NoteOff { part, note };
                played(it, &[(at * 480, press), (at * 480 + 200, end)])
            });
        let song = recorded.song();
        let layer = &song.layers[0];
        assert_eq!(layer.notes.len(), 2);
        for (note, key) in layer.notes.iter().zip(keys) {
            let (rig, right) = if key == KICK { (1, true) } else { (2, false) };
            let strips = [note.voice.strip, layer.strip];
            let to = strips.map(|strip| strip.through).into_iter();
            let to: Vec<_> = to.filter(|through| through.rig > 0).collect();
            assert_eq!(to, [Through { rig, share: 0.7 }], "{key:?} of {keys:?}");
            let layer = Layer {
                notes: vec![Note { at: 0, ..*note }],
                ..layer.clone()
            };
            let alone = Song {
                layers: vec![layer],
                ..Song::clone(song)
            };
            let side = side_of(&render_sides(&Arc::new(alone), 48_000, 1));
            assert!(
                side.abs() > 0.99 && (side > 0.0) == right,
                "{key:?}: {side}"
            );
        }
    }
}

#[test]
fn a_layer_keeps_the_side_of_groups_while_no_sound_has_a_place_of_its_own() {
    let ready = Recorder::default().edited(to(Source::Keys, SoundGroup::Two, Speakers::Left));
    let recorder = played(ready.started(), &[(0, on(60)), (90, off(60))]);
    let song = recorder.song();
    assert_eq!(song.layers[0].output.speakers, Speakers::Left);
    assert_eq!(song.layers[0].notes[0].voice.strip, Strip::default());
}

#[test]
fn undo_takes_back_another_group_and_leaves_the_sliders() {
    let layer = Source::Layer { layer: 0 };
    let recorded = recording(&[(0, on(60)), (10, off(60))]).finished(None);
    let moved = recorded
        .clone()
        .edited(to(layer, SoundGroup::One, Speakers::Left))
        .edited(to(Source::Beat, SoundGroup::Two, Speakers::Both))
        .edited(Change::Mix {
            dial: MixDial::Fade,
            value: 0.2,
        });
    let once = moved.undone();
    assert_eq!(once.song().mix.beat, recorded.song().mix.beat);
    assert_eq!(once.song().layers[0].output.speakers, Speakers::Left);
    let twice = once.undone();
    assert_eq!(twice.song().layers, recorded.song().layers);
    assert!((twice.song().mix.levels.fade - 0.2).abs() < f32::EPSILON);
}

#[test]
fn undo_takes_back_a_strip_and_what_is_off_and_leaves_the_mixer_of_the_song() {
    let strip = |dial, value| Change::Strip {
        layer: 0,
        dial,
        value,
    };
    let recorded = recording(&[(0, on(60)), (10, off(60))]).finished(None);
    let turned = recorded
        .clone()
        .edited(strip(StripDial::Reverb, 0.6))
        .edited(strip(StripDial::Reverb, 0.8))
        .edited(strip(StripDial::Echo, 0.3))
        .edited(Change::Off { part: 1, off: true })
        .edited(Change::MakeRoom { on: true })
        .edited(Change::Mixer {
            dial: MixerDial::Room,
            value: 0.4,
        });
    let now = |recorder: &Recorder| {
        let song = recorder.song();
        assert!((song.mixer.room - 0.4).abs() < f32::EPSILON && song.mixer.is_making_room);
        let strip = song.layers[0].strip;
        (song.mixer.off, strip.echo > 0.0, strip.reverb > 0.5)
    };
    let undone = std::iter::successors(Some(turned), |now| Some(now.clone().undone()));
    let steps: Vec<_> = undone.take(4).map(|it| now(&it)).collect();
    let all = [
        (2, true, true),
        (0, true, true),
        (0, false, true),
        (0, false, false),
    ];
    assert_eq!(steps, all);
}

#[test]
fn undo_takes_back_the_way_of_a_pad_and_a_whole_turn_at_once() {
    let sent = |rig, share| Change::Through {
        what: Sent::Part { part: 4 },
        to: Through { rig, share },
    };
    let ready = Change::Rig {
        rig: 0,
        how: RigChange::Ready { ready: Some(0) },
    };
    let first = Recorder::default().edited(ready);
    let turned = first.clone().edited(sent(1, 1.0));
    let turned = turned.edited(sent(1, 0.6)).edited(sent(1, 0.4));
    let way = |recorder: &Recorder| recorder.parts()[4].strip.through;
    assert_eq!(way(&turned), Through { rig: 1, share: 0.4 });
    let once = turned.undone();
    assert_eq!(way(&once), Through::default());
    assert_eq!(once.song().rigs, first.song().rigs);
    assert_eq!(once.undone().song().rigs, []);
}

#[test]
fn a_sound_from_elsewhere_brings_its_effect_and_undo_takes_both_away() {
    let there = Song::default().changed(Change::Rig {
        rig: 2,
        how: RigChange::Ready { ready: Some(3) },
    });
    let mut part = first_parts()[5];
    part.strip.through = Through { rig: 3, share: 0.5 };
    let with = Recorder::default().with_parts_and_rigs(&[(5, part)], &[], &there.rigs);
    assert_eq!(
        with.parts()[5].strip.through,
        Through { rig: 1, share: 0.5 }
    );
    assert_eq!(with.song().rigs, [there.rigs[2]]);
    let undone = with.undone();
    assert_eq!(undone.song().rigs, []);
    assert_eq!(undone.parts(), &first_parts());
}

/// A sound from elsewhere that goes through an effect of its own, which is different for every number.
fn from_elsewhere(part: usize, number: u8) -> (Part, Vec<Rig>) {
    let change = |how| Change::Rig { rig: 0, how };
    let there = Song::default()
        .changed(change(RigChange::Ready { ready: Some(3) }))
        .changed(change(RigChange::Slider {
            slider: 0,
            value: f32::from(number) / 40.0,
        }));
    let mut voice = first_parts()[part];
    voice.knobs[0] = (f32::from(number) + 0.25) / 40.0;
    voice.strip.through = Through { rig: 1, share: 1.0 };
    (voice, there.rigs)
}

fn effect_of(recorder: &Recorder, part: usize) -> Option<Rig> {
    let rig = recorder.parts()[part].strip.through.rig;
    let at = usize::from(rig).checked_sub(1)?;
    recorder.song().rigs.get(at).copied()
}

fn tried(recorder: Recorder, number: u8) -> Recorder {
    let (voice, rigs) = from_elsewhere(3, number);
    recorder.with_parts_and_rigs(&[(3, voice)], &[], &rigs)
}

#[test]
fn many_sounds_can_be_tried_and_each_has_its_effect_and_so_has_the_first_one_again() {
    let first = tried(Recorder::default(), 0);
    let old = first.parts()[3];
    let many = (1..30).fold(first.clone(), |recorder, number| {
        let next = tried(recorder, number);
        let (_, rigs) = from_elsewhere(3, number);
        assert_eq!(effect_of(&next, 3), rigs.first().copied(), "{number}");
        next
    });
    let back = many.with_parts_back(&[(3, old)], &[]);
    assert_eq!(effect_of(&back, 3), effect_of(&first, 3));
    assert_eq!(back.parts()[3].knobs, old.knobs);
}

/// What a ready-made sound does: another synth on the same pad, which is no step for undo.
fn ready_made(recorder: Recorder, part: u8) -> Recorder {
    let to = Part {
        sound: 1,
        ..recorder.parts()[usize::from(part)]
    };
    recorder.heard(None, Event::Part { part, to })
}

#[test]
fn going_back_brings_the_effect_as_it_was_last_and_not_an_older_one() {
    let on = |part, how| Change::Effects {
        what: Sent::Part { part },
        how,
    };
    let put = |part, kind_of_box| on(part, RigChange::Put { kind_of_box });
    let other = Recorder::default()
        .edited(put(3, BoxKind::Echo))
        .edited(on(3, RigChange::TakeOut { id: Some(0) }))
        .edited(put(3, BoxKind::Filter));
    let turned = Recorder::default()
        .edited(on(3, RigChange::Ready { ready: Some(0) }))
        .edited(put(5, BoxKind::Level))
        .edited(on(
            3,
            RigChange::Slider {
                slider: 0,
                value: 0.9,
            },
        ));
    for first in [other, turned] {
        let (old, effect) = (first.parts()[3], effect_of(&first, 3));
        let looked = ready_made(first, 3);
        let back = looked.clone().with_parts_back(&[(3, old)], &[]);
        assert_eq!((back.parts()[3], effect_of(&back, 3)), (old, effect));
        let many = (1..30).fold(looked, tried);
        let back = many.clone().with_parts_back(&[(3, old)], &[]);
        assert_eq!(effect_of(&back, 3), effect);
        // Steps that change no effect are no reason to forget it.
        let other = Part {
            sound: 2,
            ..many.parts()[3]
        };
        let more = many.with_parts(&[(3, other)], &[]).edited(Change::NewLayer);
        let back = more.with_parts_back(&[(3, old)], &[]);
        assert_eq!(effect_of(&back, 3), effect);
    }
}

#[test]
fn a_kit_takes_the_places_of_the_one_before_it() {
    let kit = |from: u8| {
        let pads = (1..6_u8).map(|pad| (pad, from_elsewhere(pad.into(), from + pad)));
        let rigs: Vec<_> = pads.clone().map(|(_, (_, rigs))| rigs[0]).collect();
        let parts = pads.map(|(pad, (mut voice, _))| {
            voice.strip.through.rig = pad;
            (pad, voice)
        });
        (parts.collect::<Vec<_>>(), rigs)
    };
    let ((one, rigs), (two, others)) = (kit(0), kit(10));
    let with = Recorder::default()
        .with_parts_and_rigs(&one, &[], &rigs)
        .with_parts_and_rigs(&two, &[], &others);
    for (pad, rig) in (1..).zip(&others) {
        assert_eq!(effect_of(&with, pad), Some(*rig), "{pad}");
    }
    let undone = with.undone();
    for (pad, rig) in (1..).zip(&rigs) {
        assert_eq!(effect_of(&undone, pad), Some(*rig), "{pad}");
    }
}

#[test]
fn an_effect_of_a_layer_is_not_taken_from_a_pad_that_got_it_just_now() {
    let what = Sent::Layer { layer: 0 };
    let put = |kind_of_box| Change::Effects {
        what,
        how: RigChange::Put { kind_of_box },
    };
    let recorder = Recorder::default()
        .edited(Change::NewLayer)
        .edited(put(BoxKind::Filter));
    // The song has not heard yet that the pad goes the same way.
    let mut voice = recorder.parts()[5];
    voice.strip.through = recorder.song().layers[0].strip.through;
    let shared = recorder.heard(None, Event::Part { part: 5, to: voice });
    assert_ne!(shared.song().parts[5], voice);
    let filter = effect_of(&shared, 5);
    let changed = shared.edited(put(BoxKind::Echo));
    assert_eq!(effect_of(&changed, 5), filter);
    assert_eq!(changed.song().layers[0].strip.through.rig, 2);
}

#[test]
fn notes_bring_the_effect_of_their_layer_and_keep_their_number_in_the_same_one() {
    let layer = |layer| Track::Layer { layer };
    let span = |from| Span {
        track: layer(0),
        from,
        to: from + BEAT,
    };
    let put = |what| Change::Effects {
        what,
        how: RigChange::Put {
            kind_of_box: BoxKind::Filter,
        },
    };
    let pad = Sent::Part { part: 2 };
    let of_layer = Sent::Layer { layer: 0 };
    // Two effects that are the same, so that the number says which one it is.
    let two = two_notes().edited(put(pad)).edited(put(of_layer));
    let way = two.song().layers[0].strip.through;
    assert_eq!(way.rig, 2);
    let again = two.clone().copied(span(0)).pasted(layer(0), 0);
    assert_eq!(again.song().layers, two.song().layers);
    let other = two
        .copied(span(0))
        .edited(Change::NewLayer)
        .pasted(layer(1), 0);
    assert_eq!(other.song().layers[1].way(), way);
}

#[test]
fn a_new_song_has_no_effects_of_layers_that_are_gone() {
    let recorder = Recorder::default()
        .edited(Change::NewLayer)
        .edited(Change::Effects {
            what: Sent::Layer { layer: 0 },
            how: RigChange::Put {
                kind_of_box: BoxKind::Filter,
            },
        });
    assert_eq!(recorder.song().rigs.len(), 1);
    assert_eq!(recorder.begun().song().rigs, []);
}

#[test]
fn the_kick_is_guessed_from_the_pads_as_they_sound_now() {
    let mut parts = first_parts();
    parts.swap(1, 7);
    parts.swap(2, 8);
    let set: Vec<_> = (0..).zip(parts).collect();
    let events = set.iter().map(|(part, to)| Event::Part {
        part: *part,
        to: *to,
    });
    let recorder = events.fold(Recorder::default(), |it, event| it.heard(None, event));
    let on = recorder.edited(Change::MakeRoom { on: true });
    assert_eq!(on.song().mixer.kick, Some(7));
}

#[test]
fn a_change_of_a_note_and_of_its_group_are_undone_one_by_one() {
    let layer = Source::Layer { layer: 0 };
    let changed = two_notes()
        .edited(pitch(0, 70))
        .edited(to(layer, SoundGroup::One, Speakers::Left))
        .edited(pitch(0, 71))
        .edited(Change::Mix {
            dial: MixDial::Fade,
            value: 0.2,
        })
        .edited(pitch(0, 72));
    let now = |recorder: &Recorder| {
        let first = &recorder.song().layers[0];
        (first.notes[0].note, first.output.speakers)
    };
    assert_eq!(now(&changed), (72, Speakers::Left));
    let undone: Vec<_> = std::iter::successors(Some(changed), |now| Some(now.clone().undone()))
        .take(5)
        .collect();
    let steps: Vec<_> = undone.iter().map(now).collect();
    let (left, both) = (Speakers::Left, Speakers::Both);
    assert_eq!(
        steps,
        [(72, left), (71, left), (70, left), (70, both), (60, both)]
    );
    for recorder in undone {
        assert!((recorder.song().mix.levels.fade - 0.2).abs() < f32::EPSILON);
    }
}

#[test]
fn a_pad_gets_an_effect_and_undo_goes_back_one_step_at_a_time() {
    let effects = |how| Change::Effects {
        what: Sent::Part { part: 4 },
        how,
    };
    let slid = |value| effects(RigChange::Slider { slider: 0, value });
    let ready = effects(RigChange::Ready { ready: Some(0) });
    let first = Recorder::default().edited(ready);
    assert_eq!(first.parts()[4].strip.through.rig, 1);
    assert_eq!(first.song().parts[4], first.parts()[4]);
    let turned = first.clone().edited(slid(0.7)).edited(slid(0.9));
    assert_ne!(turned.song().rigs, first.song().rigs);
    let once = turned.undone();
    assert_eq!(once.song().rigs, first.song().rigs);
    assert_eq!(once.parts()[4].strip.through.rig, 1);
    let none = once.undone();
    assert_eq!(none.song().rigs, []);
    assert_eq!(none.parts(), &first_parts());
    // What can't be done is no step.
    let out = effects(RigChange::TakeOut { id: Some(9) });
    assert!(!none.edited(out).can_undo());
}

#[test]
fn a_first_turn_of_a_shared_effect_is_one_step_with_the_rest_of_the_turn() {
    let sent = |part| Change::Through {
        what: Sent::Part { part },
        to: Through { rig: 1, share: 1.0 },
    };
    let ready = Change::Rig {
        rig: 0,
        how: RigChange::Ready { ready: Some(0) },
    };
    let both = [ready, sent(4), sent(5)];
    let shared = both.into_iter().fold(Recorder::default(), Recorder::edited);
    let slid = |value| Change::Effects {
        what: Sent::Part { part: 4 },
        how: RigChange::Slider { slider: 0, value },
    };
    let turned = shared.clone().edited(slid(0.7)).edited(slid(0.9));
    let ways = |it: &Recorder| [4, 5].map(|part| it.parts()[part].strip.through.rig);
    assert_eq!(ways(&turned), [2, 1]);
    let once = turned.undone();
    assert_eq!(ways(&once), [1, 1]);
    assert_eq!(once.song().rigs, shared.song().rigs);
}
