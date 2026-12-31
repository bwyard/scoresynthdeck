//! A part that is different in one place of the song only.

use deck_core::{
    Arrange, BAR, BLOCK, Change, Extra, Layer, Level, Note, NoteChange, Output, STEP, Section,
    SectionName, Song, SoundGroup, Source, Span, SpanChange, Speakers, Take, Track, first_parts,
    render,
};
use proptest::prelude::*;
use std::sync::Arc;

const RATE: u32 = 48_000;
const BASS: usize = 0;
const ORGAN: usize = 1;

fn note(at: i64, note: u8) -> Note {
    Note {
        at,
        length: STEP,
        part: 0,
        note,
        velocity: 0.8,
        voice: first_parts()[0],
        extra: Extra::default(),
    }
}

fn layer(first: u8) -> Layer {
    Layer {
        notes: vec![note(0, first), note(2 * STEP, first + 4)],
        ..Layer::default()
    }
}

/// As the deck does it: after every change, what is different in one place goes with the rest.
fn edit(song: &Song, change: Change) -> Song {
    let next = song.clone().changed(change);
    match change {
        Change::Split { .. } => next,
        _ => next.followed_from(song),
    }
}

fn arrange(song: &Song, how: Arrange) -> Song {
    edit(song, Change::Arrange { how })
}

fn all(song: Song, changes: &[Arrange]) -> Song {
    changes.iter().fold(song, |song, how| arrange(&song, *how))
}

fn mute(layer: usize) -> Change {
    Change::Mute {
        layer: Some(layer),
        muted: true,
    }
}

fn step(part: u8, step: u8) -> Change {
    Change::Step {
        part,
        step,
        note: Some(40),
    }
}

/// A chorus with a bass, an organ and a kick that is played three times, with a verse in between.
fn song() -> Song {
    let chorus = Song {
        tempo: 240.0,
        bars: 1,
        layers: vec![layer(40), layer(60)],
        ..Song::default()
    };
    let chorus = arrange(
        &edit(&chorus, step(1, 0)),
        Arrange::Name {
            name: Some(SectionName::Chorus),
        },
    );
    let changes = [
        Arrange::Copy,
        Arrange::Again { section: 0 },
        Arrange::Again { section: 0 },
        Arrange::Open { section: 0 },
    ];
    let song = all(chorus, &changes);
    // The only name was taken from the only part.
    all(
        song,
        &[Arrange::Name {
            name: Some(SectionName::Chorus),
        }],
    )
}

/// The same song, open where the third place is only for itself.
fn different() -> Song {
    arrange(&song(), Arrange::Here { place: 2 })
}

/// The parts as they are played, without what only tells them apart.
fn played(song: &Song) -> Vec<Section> {
    let order = song.order.iter().map(|place| place.section);
    order.map(|section| part(song, section)).collect()
}

fn part(song: &Song, section: usize) -> Section {
    let opened = song.clone().changed(Change::Arrange {
        how: Arrange::Open { section },
    });
    let bare = |layer: Layer| Layer { id: 0, ..layer };
    Section {
        name: opened.name,
        of: None,
        bars: opened.bars,
        steps: opened.steps,
        between: opened.between,
        special: opened.special,
        layers: opened.layers.into_iter().map(bare).collect(),
        beat: opened.beat,
    }
}

fn sound(song: &Song) -> Vec<f32> {
    render(&Arc::new(song.clone()), RATE, 1)
}

fn sections(song: &Song) -> Vec<usize> {
    song.order.iter().map(|place| place.section).collect()
}

fn followers(song: &Song) -> Vec<Option<usize>> {
    (0..song.sections().count()).map(|at| song.of(at)).collect()
}

#[test]
fn it_is_open_at_once_and_plays_the_same_until_something_is_changed() {
    let (before, now) = (song(), different());
    assert_eq!(sections(&now), [0, 1, 2, 0]);
    assert_eq!(followers(&now), [None, None, Some(0)]);
    assert_eq!(now.open(), 2);
    assert_eq!(played(&now), played(&before));
    assert_eq!(sound(&now), sound(&before));
}

#[test]
fn a_layer_is_silent_in_one_place_and_plays_in_all_others() {
    let before = different();
    let now = edit(&before, mute(ORGAN));
    let is_off: Vec<_> = played(&now)
        .iter()
        .map(|part| part.layers[ORGAN].muted)
        .collect();
    assert_eq!(is_off, [false, false, true, false]);
    let (before, now) = (sound(&before), sound(&now));
    // Bars of one second. The sound is the same up to the third.
    let third = 2 * RATE as usize;
    let first = before
        .iter()
        .zip(&now)
        .position(|(a, b)| a.to_bits() != b.to_bits());
    // Notes begin with the block that they are in.
    let block = third - BLOCK..=third;
    assert!(
        first.is_some_and(|first| block.contains(&first)),
        "{first:?}"
    );
    let bar = |sound: &[f32]| sound[third..][..RATE as usize / 4].to_vec();
    assert_ne!(bar(&before), bar(&now));
}

#[test]
fn a_change_everywhere_goes_along_except_for_what_is_different_here() {
    let here = [
        mute(ORGAN),
        Change::Bars { bars: 2 },
        step(1, 4),
        Change::Note {
            how: NoteChange::Remove { layer: 0, index: 0 },
        },
    ]
    .iter()
    .fold(different(), |song, change| edit(&song, *change));
    let there = arrange(&here, Arrange::Everywhere);
    assert_eq!((there.open(), &there.order), (0, &here.order));
    let now = [
        Change::Loudness {
            layer: Some(ORGAN),
            volume: 0.5,
        },
        Change::Note {
            how: NoteChange::Pitch {
                layer: ORGAN,
                index: 0,
                note: 72,
            },
        },
        // These three were changed here too, so they stay as they are.
        Change::Note {
            how: NoteChange::Pitch {
                layer: BASS,
                index: 1,
                note: 50,
            },
        },
        step(1, 8),
        Change::Bars { bars: 3 },
        // This one was not.
        step(3, 8),
        Change::Loudness {
            layer: None,
            volume: 1.5,
        },
    ]
    .iter()
    .fold(there, |song, change| edit(&song, *change));
    let (usual, here) = (part(&now, 0), part(&now, 2));
    assert_eq!((usual.bars, here.bars), (3, 2));
    assert_eq!(here.layers[ORGAN].notes, usual.layers[ORGAN].notes);
    assert_eq!(here.layers[ORGAN].notes[0].note, 72);
    let levels = |part: &Section| {
        let layer = &part.layers[ORGAN];
        (layer.muted, layer.volume)
    };
    assert_eq!((levels(&usual), levels(&here)), ((false, 0.5), (true, 0.5)));
    assert_eq!(here.layers[BASS].notes, [note(2 * STEP, 44)]);
    let hits = |part: &Section, row: usize| -> Vec<usize> {
        (0..16)
            .filter(|at| part.steps[row][*at].is_some())
            .collect()
    };
    assert_eq!((hits(&usual, 1), hits(&here, 1)), (vec![0, 8], vec![0, 4]));
    assert_eq!((hits(&usual, 3), hits(&here, 3)), (vec![8], vec![8]));
    assert!((here.beat.volume - 1.5).abs() < f32::EPSILON);
    // The verse has nothing to do with it.
    assert_eq!(part(&now, 1), part(&song(), 1));
}

#[test]
fn how_long_a_layer_is_goes_along_unless_it_is_different_here() {
    let long = edit(
        &arrange(&different(), Arrange::Everywhere),
        Change::Bars { bars: 4 },
    );
    let here = arrange(&long, Arrange::Here { place: 2 });
    let round = |layer, bars| Change::Round {
        layer,
        bars: Some(bars),
    };
    let here = edit(&here, round(ORGAN, 2));
    let there = arrange(&here, Arrange::Everywhere);
    let there = edit(&edit(&there, round(ORGAN, 1)), round(BASS, 3));
    let bars = |section| {
        let part = part(&there, section);
        [BASS, ORGAN].map(|layer| part.layers[layer].bars)
    };
    assert_eq!(bars(0), [Some(3), Some(1)]);
    assert_eq!(bars(2), [Some(3), Some(2)]);
}

#[test]
fn layers_that_come_and_go_everywhere_come_and_go_here_too() {
    let at_first = arrange(&different(), Arrange::Open { section: 0 });
    let more = edit(&at_first, Change::NewLayer);
    let more = edit(
        &more,
        Change::Note {
            how: NoteChange::Add {
                layer: 2,
                at: 0,
                length: STEP,
                part: 2,
                note: 80,
            },
        },
    );
    assert_eq!(part(&more, 2), part(&more, 0));
    assert_eq!(part(&more, 2).layers.len(), 3);
    let less = edit(&more, Change::RemoveLayer { layer: BASS });
    assert_eq!(part(&less, 2), part(&less, 0));
    assert_eq!(part(&less, 2).layers.len(), 2);
    assert_eq!(part(&less, 1).layers.len(), 2);
}

#[test]
fn a_layer_with_other_notes_here_stays_when_it_is_taken_out_everywhere_else() {
    let changed = edit(
        &different(),
        Change::Note {
            how: NoteChange::Pitch {
                layer: BASS,
                index: 0,
                note: 30,
            },
        },
    );
    // The organ is only off here, so nothing that was made is lost with it.
    let changed = edit(&changed, mute(ORGAN));
    let there = arrange(&changed, Arrange::Everywhere);
    let there = edit(&there, Change::RemoveLayer { layer: ORGAN });
    let there = edit(&there, Change::RemoveLayer { layer: BASS });
    assert_eq!(part(&there, 0).layers, []);
    let left = part(&there, 2).layers;
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].notes[0].note, 30);
}

#[test]
fn what_is_added_or_taken_out_here_is_so_only_here() {
    let changed = edit(&different(), Change::RemoveLayer { layer: BASS });
    let changed = edit(&changed, Change::NewLayer);
    let there = arrange(&changed, Arrange::Everywhere);
    let there = edit(&there, mute(BASS));
    let there = edit(&there, Change::NewLayer);
    let here = part(&there, 2);
    let first = |layer: &Layer| layer.notes.first().map(|note| note.note);
    let notes: Vec<_> = here.layers.iter().map(first).collect();
    // The organ, the new one of everywhere and the one that is only here.
    assert_eq!(notes, [Some(60), None, None]);
    assert_eq!(part(&there, 0).layers.len(), 3);
}

#[test]
fn the_beats_and_the_layers_say_whether_they_are_different_here() {
    let says = |song: &Song| [None, Some(BASS), Some(ORGAN)].map(|at| song.is_different(at));
    let first = different();
    assert_eq!(says(&first), [false; 3]);
    let off = edit(&first, mute(ORGAN));
    assert_eq!(says(&off), [false, false, true]);
    assert_eq!(says(&edit(&off, step(2, 2))), [true, false, true]);
    let added = edit(&off, Change::NewLayer);
    assert!(added.is_different(Some(2)) && !added.is_different(Some(9)));
    let usual = arrange(&off, Arrange::Everywhere);
    assert_eq!(says(&usual), [false; 3]);
}

#[test]
fn it_is_as_elsewhere_again_and_the_song_is_exactly_what_it_was() {
    let changed = edit(&different(), mute(ORGAN));
    assert_eq!(arrange(&changed, Arrange::AsElsewhere), song());
    // Without a change there is nothing to keep, so the way back needs no second button.
    assert_eq!(arrange(&different(), Arrange::Everywhere), song());
    for how in [Arrange::AsElsewhere, Arrange::Everywhere] {
        assert_eq!(arrange(&song(), how), song());
    }
}

#[test]
fn one_place_has_to_stay_the_usual_one() {
    let here = |song: &Song, place| arrange(song, Arrange::Here { place });
    let empty = Song::default();
    assert_eq!(here(&empty, 0), empty);
    let song = song();
    for place in [1, 4, usize::MAX] {
        assert_eq!(here(&song, place), song, "place {place}");
    }
    let one = here(&song, 0);
    let two = here(&one, 2);
    assert_eq!(followers(&two), [None, None, Some(0), Some(0)]);
    assert_eq!(here(&two, 3), two);
    assert_eq!(here(&two, 0), two);
}

#[test]
fn when_the_usual_one_is_played_nowhere_the_first_different_one_takes_its_place() {
    let two = arrange(&edit(&different(), mute(ORGAN)), Arrange::Here { place: 0 });
    let two = edit(&two, mute(BASS));
    let before = played(&two);
    let gone = arrange(&two, Arrange::Remove { place: 3 });
    assert_eq!(played(&gone), before[..3]);
    assert_eq!(followers(&gone).iter().flatten().count(), 1);
    assert!(gone.is_sound());
    let last = [1, 0].iter().fold(gone, |song, place| {
        arrange(&song, Arrange::Remove { place: *place })
    });
    assert!(!last.has_only_here() && last.is_sound());
    assert!(last.layers.iter().all(|layer| layer.id == 0));
}

#[test]
fn playing_a_different_place_again_makes_another_one_of_its_own() {
    let changed = edit(&different(), mute(ORGAN));
    let again = arrange(&changed, Arrange::Again { section: 2 });
    assert_eq!(sections(&again), [0, 1, 2, 0, 3]);
    assert_eq!(followers(&again), [None, None, Some(0), Some(0)]);
    assert_eq!(part(&again, 3), part(&again, 2));
    let louder = Change::Loudness {
        layer: Some(BASS),
        volume: 2.0,
    };
    let other = edit(&again, louder);
    assert_ne!(part(&other, 3), part(&other, 2));
    let copy = arrange(&changed, Arrange::Copy);
    assert_eq!(followers(&copy), [None, None, Some(0), None]);
    assert_eq!(part(&copy, 3).layers, part(&copy, 2).layers);
}

#[test]
fn its_name_is_that_of_the_usual_one() {
    let name = Some(SectionName::Solo);
    let song = arrange(&different(), Arrange::Name { name });
    let names: Vec<_> = song.sections().map(|(name, _)| name).collect();
    assert_eq!(names, [name, None, name]);
}

#[test]
fn sixteen_parts_can_be_there_and_be_different_in_all_other_places() {
    let parts = all(song(), &[Arrange::Copy; 20]);
    assert_eq!(parts.sections().count(), 16);
    let more = (0..70).fold(parts, |song, _| {
        arrange(&song, Arrange::Again { section: 0 })
    });
    assert_eq!(more.order.len(), 64);
    let different = (0..64).fold(more, |song, place| arrange(&song, Arrange::Here { place }));
    assert_eq!(different.sections().count(), 64);
    assert!(different.is_sound());
    let full = arrange(&different, Arrange::Again { section: 20 });
    assert_eq!(full, different);
    assert_eq!(arrange(&different, Arrange::Copy), different);
    let muted = edit(&arrange(&different, Arrange::Everywhere), mute(ORGAN));
    let is_off = |section: &usize| part(&muted, *section).layers[ORGAN].muted;
    assert_eq!((0..64).filter(is_off).count(), 49);
}

#[test]
fn a_song_that_follows_a_part_that_is_not_there_is_refused() {
    let good = different();
    assert!(good.is_sound());
    for of in [2, 7] {
        let broken = Song {
            of: Some(of),
            ..good.clone()
        };
        assert!(!broken.is_sound(), "{of}");
    }
}

#[test]
fn a_song_that_somebody_wrote_without_numbers_plays_and_can_be_changed() {
    let bare = |mut song: Song| {
        for layer in &mut song.layers {
            layer.id = 0;
        }
        song
    };
    let song = edit(&bare(different()), mute(ORGAN));
    assert!(song.is_sound());
    assert!(edit(&bare(arrange(&song, Arrange::Everywhere)), mute(BASS)).is_sound());
}

fn change() -> impl Strategy<Value = Change> {
    let layer = 0_usize..4;
    let at = 0..2 * BAR;
    let output = Output {
        group: SoundGroup::One,
        speakers: Speakers::Left,
    };
    prop_oneof![
        3 => (0_u8..6, 0_u8..16, proptest::option::of(20_u8..90))
            .prop_map(|(part, step, note)| Change::Step { part, step, note }),
        1 => (1_u8..4).prop_map(|bars| Change::Bars { bars }),
        1 => (proptest::option::of(layer.clone()), any::<bool>())
            .prop_map(|(layer, muted)| Change::Mute { layer, muted }),
        1 => (proptest::option::of(layer.clone()), 0.0_f32..2.0)
            .prop_map(|(layer, volume)| Change::Loudness { layer, volume }),
        1 => layer.clone().prop_map(|layer| Change::RemoveLayer { layer }),
        2 => layer.clone().prop_map(|layer| Change::Split { layer }),
        1 => (layer.clone(), proptest::option::of(1_u8..4))
            .prop_map(|(layer, bars)| Change::Round { layer, bars }),
        1 => layer.clone().prop_map(move |layer| Change::Output { source: Source::Layer { layer }, output }),
        1 => Just(Change::NewLayer),
        2 => (layer.clone(), at.clone(), 20_u8..90).prop_map(|(layer, at, note)| {
            let how = NoteChange::Add { layer, at, length: STEP, part: 1, note };
            Change::Note { how }
        }),
        1 => (layer.clone(), 0_usize..3).prop_map(|(layer, index)| {
            let how = NoteChange::Remove { layer, index };
            Change::Note { how }
        }),
        1 => (layer, at.clone(), at).prop_map(|(layer, from, to)| {
            let track = Track::Layer { layer };
            let how = SpanChange::Higher { span: Span { track, from, to }, by: 1 };
            Change::Notes { how }
        }),
    ]
}

fn arranging() -> impl Strategy<Value = Arrange> {
    let place = 0_usize..7;
    prop_oneof![
        4 => place.clone().prop_map(|place| Arrange::Here { place }),
        4 => place.clone().prop_map(|section| Arrange::Open { section }),
        1 => Just(Arrange::Everywhere),
        1 => Just(Arrange::AsElsewhere),
        1 => Just(Arrange::Copy),
        1 => place.clone().prop_map(|place| Arrange::Add { place }),
        1 => place.clone().prop_map(|section| Arrange::Again { section }),
        1 => place.clone().prop_map(|place| Arrange::Remove { place }),
        1 => (place.clone(), place).prop_map(|(from, to)| Arrange::Move { from, to }),
    ]
}

fn changes() -> impl Strategy<Value = Vec<Change>> {
    let one = prop_oneof![
        3 => change(),
        2 => arranging().prop_map(|how| Change::Arrange { how }),
    ];
    proptest::collection::vec(one, 0..40)
}

/// Whether the layers and the beat of a part are the same.
fn is_same(one: &Section, other: &Section) -> bool {
    (one.bars, one.beat, &one.steps, &one.layers)
        == (other.bars, other.beat, &other.steps, &other.layers)
}

proptest! {
    #[test]
    fn a_change_here_is_heard_nowhere_else(before in changes(), change in change(), place in 0_usize..7) {
        let song = before.iter().fold(song(), |song, change| edit(&song, *change));
        let song = arrange(&song, Arrange::Here { place });
        prop_assume!(song.of(song.open()).is_some());
        let now = edit(&song, change);
        prop_assert_eq!(&now.order, &song.order);
        for section in (0..song.sections().count()).filter(|at| *at != song.open()) {
            prop_assert_eq!(part(&now, section), part(&song, section));
        }
        prop_assert!(now.is_sound());
    }

    #[test]
    fn a_change_everywhere_is_in_every_place_that_was_the_same(before in changes(), change in change()) {
        let song = before.iter().fold(song(), |song, change| edit(&song, *change));
        let open = song.open();
        prop_assume!(song.of(open).is_none());
        let now = edit(&song, change);
        let (was, is) = (part(&song, open), part(&now, open));
        for section in (0..song.sections().count()).filter(|at| *at != open) {
            let (old, new) = (part(&song, section), part(&now, section));
            if song.of(section) != Some(open) {
                prop_assert_eq!(old, new);
                continue;
            }
            if is_same(&old, &was) {
                prop_assert!(is_same(&new, &is));
            }
            for (row, old_row) in old.steps.iter().enumerate() {
                let wanted = if old_row == &was.steps[row] { &is.steps[row] } else { old_row };
                prop_assert_eq!(&new.steps[row], wanted);
            }
            prop_assert_eq!(new.bars, if old.bars == was.bars { is.bars } else { old.bars });
        }
    }

    #[test]
    fn whatever_is_done_every_different_place_is_played_once_and_can_go_back(changes in changes()) {
        let song = changes.iter().fold(song(), |song, change| edit(&song, *change));
        prop_assert!(song.is_sound());
        for section in 0..song.sections().count() {
            let places = song.order.iter().filter(|place| place.section == section).count();
            let is_right = if song.of(section).is_some() { places == 1 } else { places > 0 || song.order.is_empty() };
            prop_assert!(is_right, "part {section} has {places} places");
            let numbers: Vec<_> = numbers(&song, section);
            let many: std::collections::BTreeSet<_> = numbers.iter().collect();
            prop_assert_eq!(many.len(), numbers.len());
        }
        let plain = (0..song.sections().count()).rev().fold(song, |song, section| {
            all(song, &[Arrange::Open { section }, Arrange::AsElsewhere])
        });
        prop_assert!(!plain.has_only_here());
        prop_assert!(plain.all_layers().all(|layer| layer.id == 0));
    }
}

/// The numbers of its layers, where they matter.
fn numbers(song: &Song, section: usize) -> Vec<u32> {
    let has_family = song.of(section).is_some() || followers(song).contains(&Some(section));
    let opened = song.clone().changed(Change::Arrange {
        how: Arrange::Open { section },
    });
    let ids = opened.layers.iter().map(|layer| layer.id);
    ids.filter(|_| has_family).collect()
}

#[test]
fn a_voice_and_the_level_of_the_beat_can_be_different_here_too() {
    let take = Take {
        id: 5,
        ticks: BAR,
        sample_rate: RATE,
        sound: Arc::from(vec![0.2; RATE as usize]),
    };
    let song = song();
    let layers = song.layers.iter().cloned().chain([Layer {
        take: Some(take),
        ..Layer::default()
    }]);
    let song = Song {
        layers: layers.collect(),
        ..song.clone()
    };
    let here = arrange(&song, Arrange::Here { place: 2 });
    let here = edit(&here, mute(2));
    let here = edit(
        &here,
        Change::Mute {
            layer: None,
            muted: true,
        },
    );
    let parts = played(&here);
    assert_eq!(
        parts[2].beat,
        Level {
            muted: true,
            volume: 1.0,
            ..Level::default()
        }
    );
    assert_eq!(parts[0].beat, Level::default());
    let voices: Vec<_> = [0, 2, 3]
        .map(|at| {
            (
                parts[at].layers[2].muted,
                parts[at].layers[2].take.is_some(),
            )
        })
        .to_vec();
    assert_eq!(voices, [(false, true), (true, true), (false, true)]);
}

#[test]
fn a_sound_changed_in_one_place_and_a_note_added_everywhere_still_make_a_song() {
    let [first, other] = [first_parts()[4], first_parts()[5]];
    let waits = Song::default().changed(Change::NewSound { voice: first });
    let twice = arrange(&waits, Arrange::Again { section: 0 });
    let here = arrange(&twice, Arrange::Here { place: 1 });
    let turned = edit(
        &here,
        Change::Voice {
            layer: 0,
            voice: other,
            knob: None,
        },
    );
    let usual = arrange(&turned, Arrange::Open { section: 0 });
    let how = NoteChange::Add {
        layer: 0,
        at: 0,
        length: STEP,
        part: 0,
        note: 60,
    };
    let added = edit(&usual, Change::Note { how });
    assert!(added.is_sound());
}
