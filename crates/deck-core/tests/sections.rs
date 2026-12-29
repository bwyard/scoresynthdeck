//! The parts of a song and their order.

use deck_core::{
    Alone, Arrange, BAR, BLOCK, Change, Deck, Ending, EndingKind, Extra, Heard, Layer, Note, Order,
    OwnName, Part, Place, STEP, SectionName, Song, render,
};
use proptest::prelude::*;
use std::sync::Arc;

const RATE: u32 = 48_000;
/// At the fastest speed, so that the tests are short.
const TEMPO: f32 = 240.0;
const FRAMES_IN_A_BAR: usize = RATE as usize;

fn arranged(song: Song, changes: &[Arrange]) -> Song {
    changes.iter().fold(song, |song, how| {
        song.changed(Change::Arrange { how: *how })
    })
}

fn step(part: u8) -> Change {
    Change::Step {
        part,
        step: 0,
        note: Some(40),
    }
}

/// A kick, and then a snare that takes the place of it.
fn two_parts() -> Song {
    let first = Song {
        tempo: TEMPO,
        bars: 1,
        ..Song::default()
    }
    .changed(step(1));
    arranged(first, &[Arrange::Copy])
        .changed(Change::Step {
            part: 1,
            step: 0,
            note: None,
        })
        .changed(step(3))
}

fn order(song: &Song) -> Vec<(usize, u8)> {
    song.order
        .iter()
        .map(|place| (place.section, place.times))
        .collect()
}

fn bars(song: &Song) -> Vec<u8> {
    song.sections().map(|(_, bars)| bars).collect()
}

/// What the deck tells of while it plays, without the steps that nothing begins at.
fn listen(song: Song, whole: bool, bars: usize) -> Vec<Heard> {
    let mut deck = Deck::new(RATE, Arc::new(song), Alone::default());
    let mut orders = vec![
        Order::Run {
            count_in: false,
            whole,
        },
        Order::Click(false),
    ];
    let mut heard = Vec::new();
    let mut sound = vec![0.0; BLOCK * 20];
    for _ in 0..bars * FRAMES_IN_A_BAR / sound.len() {
        deck.fill(&mut sound, 1, || orders.pop(), |what| heard.push(what));
    }
    heard.retain(|what| !matches!(what, Heard::Step { .. } | Heard::Live { .. }));
    heard
}

fn hit(part: u8) -> Heard {
    Heard::Loop { part, note: 40 }
}

#[test]
fn a_copy_is_open_and_played_last_and_changes_nothing_of_the_first() {
    let song = two_parts();
    assert_eq!(order(&song), [(0, 1), (1, 1)]);
    assert_eq!(song.open(), 1);
    let first = arranged(song.clone(), &[Arrange::Open { section: 0 }]);
    assert!(first.steps[1][0].is_some() && first.steps[3][0].is_none());
    assert_eq!(arranged(first, &[Arrange::Open { section: 1 }]), song);
}

#[test]
fn the_whole_song_plays_every_place_as_often_as_it_says_and_then_ends() {
    let song = arranged(
        two_parts(),
        &[
            Arrange::Times { place: 0, times: 2 },
            Arrange::Again { section: 0 },
            Arrange::Open { section: 0 },
        ],
    );
    let place = |place| Heard::Place { place };
    let wanted = [
        place(0),
        hit(1),
        hit(1),
        place(1),
        hit(3),
        place(2),
        hit(1),
        Heard::End,
    ];
    assert_eq!(listen(song, true, 6), wanted);
}

#[test]
fn only_the_open_part_goes_round_when_it_is_not_the_whole_song() {
    assert_eq!(listen(two_parts(), false, 3), [hit(3); 3]);
}

#[test]
fn a_song_of_one_part_can_be_played_whole_too() {
    let song = arranged(two_parts(), &[Arrange::Remove { place: 0 }]);
    assert!(!song.is_arranged());
    assert_eq!(
        listen(song, true, 2),
        [Heard::Place { place: 0 }, hit(3), Heard::End]
    );
}

#[test]
fn the_sound_file_of_a_song_with_parts_is_the_whole_song_once() {
    let song = arranged(two_parts(), &[Arrange::Times { place: 1, times: 3 }]);
    let sound = render(&Arc::new(song), RATE, 4);
    let loudest = |bar: usize| {
        sound[bar * FRAMES_IN_A_BAR..][..FRAMES_IN_A_BAR / 4]
            .iter()
            .fold(0.0_f32, |most, x| most.max(x.abs()))
    };
    assert!((0..4).all(|bar| loudest(bar) > 0.05));
    assert!(sound.len() < 6 * FRAMES_IN_A_BAR);
}

/// No jump between two samples is larger where one part goes over into the next than anywhere else.
#[test]
fn there_is_no_gap_between_two_parts() {
    let same = |changes: &[Arrange]| {
        let song = Song {
            tempo: TEMPO,
            bars: 1,
            ..Song::default()
        };
        arranged(song.changed(step(1)), changes)
    };
    let copied = render(&Arc::new(same(&[Arrange::Copy])), RATE, 1);
    let twice = render(&Arc::new(same(&[])), RATE, 2);
    assert_eq!(copied, twice);
}

#[test]
fn a_part_that_is_played_nowhere_goes_away_and_the_others_keep_their_place() {
    let song = arranged(
        two_parts().changed(Change::Bars { bars: 2 }),
        &[Arrange::Copy],
    )
    .changed(Change::Bars { bars: 3 });
    assert_eq!(bars(&song), [1, 2, 3]);
    let without = arranged(song.clone(), &[Arrange::Remove { place: 1 }]);
    assert_eq!(bars(&without), [1, 3]);
    assert_eq!(order(&without), [(0, 1), (1, 1)]);
    assert_eq!((without.open(), without.bars), (1, 3));
    let closed = arranged(song, &[Arrange::Remove { place: 2 }]);
    assert_eq!((bars(&closed), closed.bars), (vec![1, 2], 2));
}

#[test]
fn a_new_song_has_one_part_and_no_names() {
    let name = Some(SectionName::Chorus);
    let song = arranged(two_parts(), &[Arrange::Name { name }]).changed(Change::Clear);
    assert!(song.is_empty() && !song.is_arranged());
    assert_eq!(song.sections().collect::<Vec<_>>(), [(None, 1)]);
}

#[test]
fn a_song_with_a_place_that_leads_nowhere_is_refused() {
    let song = two_parts();
    assert!(song.is_sound());
    let place = |section, times| Song {
        order: vec![Place {
            id: 0,
            section,
            times,
            ending: None,
        }],
        ..song.clone()
    };
    assert!(!place(2, 1).is_sound());
    assert!(!place(0, 0).is_sound());
    assert!(
        !Song {
            order: vec![],
            ..song.clone()
        }
        .is_sound()
    );
}

/// The part that plays is made shorter while it plays. The next one still begins with a bar.
#[test]
fn a_part_that_gets_shorter_while_it_plays_ends_with_a_whole_bar() {
    let long = arranged(two_parts(), &[Arrange::Open { section: 0 }]);
    let short = Arc::new(long.clone());
    let long = Arc::new(long.changed(Change::Bars { bars: 4 }));
    let mut deck = Deck::new(RATE, Arc::clone(&long), Alone::default());
    let mut orders = vec![Order::Run {
        count_in: false,
        whole: true,
    }];
    let mut seen = Vec::new();
    let mut sound = vec![0.0; BLOCK * 20];
    for at in 0..5 * FRAMES_IN_A_BAR / sound.len() {
        if at == 5 * FRAMES_IN_A_BAR / 2 / sound.len() {
            orders.push(Order::Song(Arc::clone(&short)));
        }
        deck.fill(
            &mut sound,
            1,
            || orders.pop(),
            |what| {
                if let Heard::Step { step } = what {
                    seen.push(step);
                }
            },
        );
    }
    let bar = BAR / STEP;
    let starts: Vec<_> = seen.chunks(bar as usize).map(|bar| bar[0] % 16).collect();
    assert!(starts.iter().all(|step| *step == 0), "{starts:?}");
}

/// Plays the whole song, and changes it once after this many bars. Gives the places and what was hit.
fn changed_after(song: Song, bars: f32, change: Arrange) -> Vec<Heard> {
    let next = Arc::new(arranged(song.clone(), &[change]));
    let song = Arc::new(song);
    let mut deck = Deck::new(RATE, Arc::clone(&song), Alone::default());
    let mut orders = vec![
        Order::Run {
            count_in: false,
            whole: true,
        },
        Order::Click(false),
    ];
    let mut heard = Vec::new();
    let mut sound = vec![0.0; BLOCK * 20];
    let piece = sound.len();
    let change_at = (bars * FRAMES_IN_A_BAR as f32) as usize / piece;
    for at in 0..6 * FRAMES_IN_A_BAR / piece {
        if at == change_at {
            orders.push(Order::Song(Arc::clone(&next)));
        }
        deck.fill(&mut sound, 1, || orders.pop(), |what| heard.push(what));
    }
    heard.retain(|what| !matches!(what, Heard::Step { .. }));
    heard
}

/// A kick, a snare and a hat, each a bar long.
fn three_parts() -> Song {
    arranged(two_parts(), &[Arrange::Copy])
        .changed(Change::Step {
            part: 3,
            step: 0,
            note: None,
        })
        .changed(step(5))
}

#[test]
fn a_place_that_plays_goes_on_when_the_order_around_it_changes() {
    let place = |place| Heard::Place { place };
    let start = [place(0), hit(1), place(1), hit(3)];
    let after = |rest: &[Heard]| [&start[..], rest].concat();
    let during_the_second = |change| changed_after(three_parts(), 1.5, change);
    assert_eq!(
        during_the_second(Arrange::Remove { place: 0 }),
        after(&[place(0), place(1), hit(5), Heard::End])
    );
    assert_eq!(
        during_the_second(Arrange::Move { from: 1, to: 2 }),
        after(&[place(2), Heard::End])
    );
    assert_eq!(
        during_the_second(Arrange::Times { place: 0, times: 9 }),
        after(&[place(2), hit(5), Heard::End])
    );
}

#[test]
fn the_next_place_goes_on_in_time_when_the_one_that_plays_is_taken_out() {
    let place = |place| Heard::Place { place };
    let first = [place(0), hit(1)];
    let out = |place| Arrange::Remove { place };
    assert_eq!(
        changed_after(three_parts(), 0.5, out(0)),
        [&first[..], &[place(0), place(1), hit(5), Heard::End]].concat()
    );
    let last = changed_after(three_parts(), 2.5, out(2));
    assert_eq!(last.last(), Some(&Heard::End));
    let only_one_left = changed_after(two_parts(), 1.5, out(1));
    assert_eq!(only_one_left.last(), Some(&Heard::End));
}

/// How loud it still is after the song, or during the count-in of the next one.
#[test]
fn a_long_note_ends_with_the_song_and_when_it_begins_again() {
    let mut song = two_parts();
    let organ = Part {
        sound: 1,
        ..song.parts[0]
    };
    song.layers = vec![Layer {
        notes: vec![Note {
            at: BAR - STEP,
            length: 8 * BAR,
            part: 0,
            note: 60,
            velocity: 1.0,
            voice: organ,
            extra: Extra::default(),
        }],
        ..Layer::default()
    }];
    let song = Arc::new(song);
    let loudest = |sound: &[f32]| sound.iter().fold(0.0_f32, |most, x| most.max(x.abs()));
    let mut deck = Deck::new(RATE, Arc::clone(&song), Alone::default());
    let mut orders = vec![
        Order::Run {
            count_in: false,
            whole: true,
        },
        Order::Click(false),
    ];
    let bar = |deck: &mut Deck<_>, orders: &mut Vec<Order>, bars: f32| {
        let mut sound = vec![0.0; (bars * FRAMES_IN_A_BAR as f32) as usize];
        deck.fill(&mut sound, 1, || orders.pop(), |_| {});
        loudest(&sound)
    };
    assert!(bar(&mut deck, &mut orders, 2.0) > 0.05);
    bar(&mut deck, &mut orders, 1.0);
    assert!(bar(&mut deck, &mut orders, 0.5) < 0.001);
    orders.push(Order::Run {
        count_in: false,
        whole: false,
    });
    assert!(bar(&mut deck, &mut orders, 1.2) > 0.05);
    orders.push(Order::Run {
        count_in: true,
        whole: false,
    });
    // Between two clicks.
    bar(&mut deck, &mut orders, 0.6);
    assert!(bar(&mut deck, &mut orders, 0.1) < 0.001);
}

#[test]
fn a_new_part_is_empty_and_comes_right_after_the_chosen_place() {
    let song = arranged(
        three_parts(),
        &[
            Arrange::Open { section: 0 },
            Arrange::Times { place: 0, times: 2 },
        ],
    )
    .changed(Change::Bars { bars: 3 });
    let added = arranged(song.clone(), &[Arrange::Add { place: 0 }]);
    assert_eq!(order(&added), [(0, 2), (3, 1), (1, 1), (2, 1)]);
    assert_eq!((added.open(), bars(&added)), (3, vec![3, 1, 1, 3]));
    assert!(added.is_sound() && added.layers.is_empty());
    assert!(added.steps.iter().flatten().all(Option::is_none));
    let kept = |song: &Song| arranged(song.clone(), &[Arrange::Open { section: 0 }]).steps;
    assert_eq!(kept(&added), kept(&song));
    let last = arranged(song.clone(), &[Arrange::Add { place: 2 }]);
    assert_eq!(order(&last), [(0, 2), (1, 1), (2, 1), (3, 1)]);
    assert_eq!(arranged(song.clone(), &[Arrange::Add { place: 3 }]), song);
}

#[test]
fn a_song_of_one_part_gets_an_order_with_a_new_one_and_at_most_sixteen() {
    let one = arranged(Song::default(), &[Arrange::Add { place: 0 }]);
    assert_eq!(order(&one), [(0, 1), (1, 1)]);
    let full = arranged(one, &[Arrange::Add { place: 0 }; 20]);
    assert_eq!(full.sections().count(), 16);
}

fn any_change() -> impl Strategy<Value = Arrange> {
    let at = 0..5_usize;
    prop_oneof![
        Just(Arrange::Copy),
        at.clone().prop_map(|place| Arrange::Add { place }),
        at.clone().prop_map(|section| Arrange::Open { section }),
        at.clone().prop_map(|section| Arrange::Again { section }),
        at.clone().prop_map(|place| Arrange::Remove { place }),
        (at.clone(), at.clone()).prop_map(|(from, to)| Arrange::Move { from, to }),
        (at.clone(), any::<u8>()).prop_map(|(place, times)| Arrange::Times { place, times }),
        (at, any::<Option<u8>>()).prop_map(|(place, beats)| Arrange::Ending {
            place,
            ending: beats.map(|beats| Ending {
                kind: EndingKind::Fade,
                beats
            }),
        }),
        Just(Arrange::Name {
            name: Some(SectionName::Verse)
        }),
        "[a-zA-Z0-9]{1,20}".prop_map(|text| Arrange::Name {
            name: OwnName::try_from(text).ok().map(SectionName::Own),
        }),
    ]
}

proptest! {
    #[test]
    fn whatever_is_done_to_the_parts_the_song_can_be_played(
        changes in prop::collection::vec(any_change(), 0..60)
    ) {
        let song = arranged(two_parts(), &changes);
        prop_assert!(song.is_sound());
        let sections = song.sections().count();
        let is_played = |at| song.order.iter().any(|place| place.section == at);
        prop_assert!(!song.is_arranged() || (0..sections).all(is_played));
        prop_assert!(song.open() < sections);
    }
}
