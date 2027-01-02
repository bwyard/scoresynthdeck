//! Whatever somebody does by chance, in any order.

use super::*;

fn arranging() -> impl Strategy<Value = Arrange> {
    prop_oneof![
        Just(Arrange::Copy),
        Just(Arrange::Times { place: 0, times: 3 }),
        (0_usize..4).prop_map(|section| Arrange::Open { section }),
        (0_usize..4).prop_map(|place| Arrange::Remove { place }),
        (0_usize..4).prop_map(|place| Arrange::Here { place }),
        (0_usize..4).prop_map(|section| Arrange::Again { section }),
        Just(Arrange::Everywhere),
        Just(Arrange::AsElsewhere),
        (0_usize..4, 0_usize..4).prop_map(|(from, to)| Arrange::Move { from, to }),
    ]
}

fn acts() -> impl Strategy<Value = Vec<Act>> {
    let at = -2 * BAR..20 * BAR;
    let key = (0_u8..20, 0_u8..128);
    let act = prop_oneof![
        (0_u8..20, 0_u8..20, proptest::option::of(any::<u8>()))
            .prop_map(|(part, step, note)| Act::Edit(Change::Step { part, step, note })),
        any::<u8>().prop_map(|bars| Act::Edit(Change::Bars { bars })),
        any::<f32>().prop_map(|tempo| Act::Edit(Change::Tempo { tempo })),
        prop_oneof![any::<f32>(), 0.0_f32..1.0]
            .prop_map(|amount| Act::Edit(Change::Swing { amount })),
        Just(Act::Edit(Change::Clear)),
        Just(Act::Edit(Change::NewLayer)),
        Just(Act::Edit(Change::NewSound {
            voice: Recorder::default().parts()[3]
        })),
        levels().prop_map(Act::Edit),
        (0_usize..3, 0_usize..4, 0_u8..128).prop_map(|(layer, index, note)| {
            let how = NoteChange::Pitch { layer, index, note };
            Act::Edit(Change::Note { how })
        }),
        (0_usize..3, 0_usize..4).prop_map(|(layer, index)| {
            let how = NoteChange::Remove { layer, index };
            Act::Edit(Change::Note { how })
        }),
        (0_usize..3, at.clone(), 0_u8..20, 0_u8..128).prop_map(|(layer, at, part, note)| {
            let how = NoteChange::Add {
                layer,
                at,
                length: STEP,
                part,
                note,
            };
            Act::Edit(Change::Note { how })
        }),
        (0_usize..3, at.clone(), at.clone(), any::<i8>()).prop_map(|(layer, from, to, by)| {
            let track = Track::Layer { layer };
            let span = Span { track, from, to };
            let how = match by {
                100.. => SpanChange::TakeAway { span },
                _ => SpanChange::Higher { span, by },
            };
            Act::Edit(Change::Notes { how })
        }),
        (0_u8..20, at.clone(), at.clone()).prop_map(|(part, from, to)| {
            let track = Track::Beat { part };
            Act::Copy(Span { track, from, to })
        }),
        (0_usize..3, at.clone()).prop_map(|(layer, at)| Act::Paste(Track::Layer { layer }, at)),
        any::<f32>().prop_map(|value| {
            let dial = MixDial::Fade;
            Act::Edit(Change::Mix { dial, value })
        }),
        (0_usize..4).prop_map(|layer| {
            let source = Source::Layer { layer };
            Act::Edit(to(source, SoundGroup::One, Speakers::Left))
        }),
        arranging().prop_map(|how| Act::Edit(Change::Arrange { how })),
        Just(Act::Undo),
        Just(Act::Start),
        at.clone().prop_map(Act::Finish),
        at.clone().prop_map(Act::Pause),
        Just(Act::Resume),
        (at.clone(), key.clone(), 0.0_f32..2.0).prop_map(|(at, (part, note), velocity)| {
            Act::Play(
                at,
                Event::NoteOn {
                    part,
                    note,
                    velocity,
                },
            )
        }),
        (at.clone(), key)
            .prop_map(|(at, (part, note))| Act::Play(at, Event::NoteOff { part, note })),
        (
            at.clone(),
            0_u8..3,
            dials(),
            prop_oneof![any::<f32>(), 0.0_f32..1.0]
        )
            .prop_map(|(at, part, dial, value)| Act::Play(at, turned(part, dial, value))),
        (at.clone(), any::<f32>(), -0.5_f32..1.5)
            .prop_map(|(at, pitch, volume)| Act::Play(at, Event::Theremin { pitch, volume })),
        (at.clone(), at.clone()).prop_map(|(from, to)| Act::Edit(Change::Erase { from, to })),
        Just(Act::Edit(Change::ClearLines)),
        proptest::collection::vec((at, 0.0_f32..130.0, 0.0_f32..1.0), 0..9).prop_map(|stroke| {
            let point = |(at, pitch, volume)| Point { at, pitch, volume };
            Act::Draw(stroke.into_iter().map(point).collect())
        }),
    ];
    proptest::collection::vec(act, 0..60)
}

proptest! {
    #[test]
    fn whatever_is_done_the_song_can_be_played_and_undone(acts in acts()) {
        let recorder = acts.iter().fold(Recorder::default(), done);
        let saved = recorder.to_save();
        prop_assert!(saved.is_sound());
        let text = serde_json::to_string(&saved).expect("text");
        prop_assert_eq!(serde_json::from_str::<Song>(&text).expect("a song"), saved);
        // While it records, undo stays in the part that is open.
        let first = (0..MOST_UNDOS).fold(recorder.finished(None), |recorder, _| recorder.undone());
        prop_assert!(first.song().is_empty());
        prop_assert!(!first.can_undo());
    }

    #[test]
    fn undo_only_goes_back_to_songs_that_were_there_and_in_their_order(acts in acts()) {
        let mut now = Recorder::default().edited(STEP_ON);
        let mut were = vec![now.song().clone()];
        for act in acts.iter().filter(|act| !matches!(act, Act::Undo | Act::Start)) {
            now = done(now, act);
            were.push(now.song().clone());
        }
        let mut left = were.as_slice();
        while now.can_undo() {
            now = now.undone();
            // The sliders and the speed stay as they are.
            let is_it = |old: &Arc<Song>| now.as_now(old) == *now.song();
            let at = left.iter().rposition(is_it);
            prop_assert!(at.is_some() || now.song().is_empty());
            left = &left[..at.unwrap_or_default()];
        }
    }
}
