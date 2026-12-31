#![allow(clippy::float_cmp)]

use super::*;

const KNOB: u8 = 21;
const PEDAL: u8 = 66;
const UP: f32 = 0.0;
const DOWN: f32 = 1.0;

fn touch(device: &str, kind: HandleKind, number: u8, place: f32) -> Touch {
    let handle = Handle {
        device: device.into(),
        kind,
        channel: 0,
        number,
    };
    Touch {
        handle,
        place,
        usual: None,
    }
}

fn turn(number: u8, place: f32) -> Touch {
    touch("Keys", HandleKind::Control, number, place)
}

fn key(number: u8, place: f32) -> Touch {
    touch("Keys", HandleKind::Note, number, place)
}

fn turn_mod(device: &str, to: f32) -> Touch {
    Touch {
        usual: Some(Usual::Mod(to)),
        ..touch(device, HandleKind::Control, 1, to)
    }
}

fn sustain(device: &str, place: f32) -> Touch {
    Touch {
        usual: Some(Usual::Sustain),
        ..touch(device, HandleKind::Control, 64, place)
    }
}

/// With this job given to that number of the device "Keys".
fn with(jobs: &[(&str, u8, bool)]) -> Jobs {
    let assigned = jobs.iter().map(|(job, number, is_reversed)| Assigned {
        handle: turn(*number, UP).handle,
        job: (*job).into(),
        is_reversed: *is_reversed,
    });
    let mut jobs = Jobs::new(assigned.collect(), USUAL_BEND);
    jobs.plug_in("Keys");
    jobs
}

/// Turns the knob for the volume through these places. The volume follows, as in the app.
fn volume_after(jobs: &mut Jobs, mut volume: f32, places: &[f32]) -> Vec<f32> {
    places
        .iter()
        .map(|place| {
            assert!(jobs.touched(turn(KNOB, *place)));
            for (does, to) in jobs.turns(|_| volume) {
                assert_eq!(does, Does::Volume);
                volume = to;
            }
            volume
        })
        .collect()
}

/// The jobs as they are after they were written down and read again.
fn restarted(jobs: &Jobs) -> Jobs {
    let text = serde_json::to_string(&jobs.assigned()).unwrap();
    let again = Jobs::new(serde_json::from_str(&text).unwrap(), jobs.bend());
    assert_eq!(again.assigned(), jobs.assigned());
    again
}

/// Everything that was asked for since the last time.
#[derive(Debug, Default, PartialEq)]
struct Asked {
    turns: Vec<(Does, f32)>,
    presses: Vec<Command>,
    taps: usize,
    hold: Option<bool>,
    push: Option<f32>,
}

/// After this touch, with whatever it turns in the middle.
fn asked_after(jobs: &mut Jobs, touch: Touch) -> Asked {
    assert!(jobs.touched(touch));
    let presses = jobs.presses();
    assert_eq!(jobs.just_pressed(), presses.last().copied());
    Asked {
        turns: jobs.turns(|_| 0.5),
        presses,
        taps: jobs.taps().len(),
        hold: jobs.new_hold(),
        push: jobs.new_push(),
    }
}

/// What an action asks for when it goes down and comes up again, or is turned to these two places.
fn wanted(does: Does, places: [f32; 2]) -> [Asked; 2] {
    let nothing = Asked::default;
    match does {
        Does::Hold => [true, false].map(|on| Asked {
            hold: Some(on),
            ..nothing()
        }),
        Does::Push(how) => [how, 0.0].map(|how| Asked {
            push: Some(how),
            ..nothing()
        }),
        Does::Tap => [1, 0].map(|taps| Asked { taps, ..nothing() }),
        Does::Command(command) => [vec![command], vec![]].map(|presses| Asked {
            presses,
            ..nothing()
        }),
        _ => places.map(|place| Asked {
            turns: vec![(does, place)],
            ..nothing()
        }),
    }
}

/// Goes over the whole list. Each action is learned, written down, read again and done, and does nothing else.
#[test]
fn every_action_that_can_be_given_away_does_what_it_says() {
    for action in ACTIONS.iter().filter(|action| action.job.is_some()) {
        let mut jobs = Jobs::default();
        jobs.learn(Some(action.id));
        assert_eq!(jobs.shown().learning, Some(action.id));
        let taught = asked_after(&mut jobs, turn(KNOB, 0.5));
        assert_eq!(taught, Asked::default(), "{}", action.id);

        let mut jobs = restarted(&jobs);
        let (first, places) = if action.is_press() {
            (UP, [DOWN, UP])
        } else {
            // Where the thing is, so that the knob takes hold.
            (0.5, [0.75, 0.25])
        };
        asked_after(&mut jobs, turn(KNOB, first));
        let asked = places.map(|place| asked_after(&mut jobs, turn(KNOB, place)));
        assert_eq!(asked, wanted(action.does, places), "{}", action.id);
    }
}

#[test]
fn an_action_that_can_not_be_given_away_is_never_learned_and_not_shown() {
    for action in ACTIONS.iter().filter(|action| action.job.is_none()) {
        let mut jobs = with(&[(action.id, KNOB, false)]);
        assert_eq!(jobs.assigned(), [], "{}", action.id);
        jobs.learn(Some(action.id));
        let shown = jobs.shown();
        assert_eq!(shown.learning, None);
        assert!(shown.jobs.iter().all(|job| job.id != action.id));
    }
}

/// They are in the settings of somebody. More can come, but none may go or get another name.
#[test]
fn the_jobs_that_somebody_has_from_before_are_still_there() {
    let turned = "volume one two fade thisSound knob1 knob2 knob3 knob4 start soundFade filter edge echo echoTime \
                  reverb room speed";
    let pressed = "hold play record undo repeat nextSound previousSound nextPart nextSong tap push pull panic";
    let shown = Jobs::default().shown().jobs;
    for (ids, is_press) in [(turned, false), (pressed, true)] {
        for id in ids.split(' ') {
            let job = shown.iter().find(|job| job.id == id);
            assert_eq!(job.map(|job| job.is_press), Some(is_press), "{id}");
        }
    }
}

#[test]
fn settings_from_before_are_read() {
    let text = r#"[
        {"handle":{"device":"Keys","kind":"control","channel":0,"number":21},"job":"volume"},
        {"handle":{"device":"Pads","kind":"note","channel":9,"number":36},"job":"play","isReversed":true}
    ]"#;
    let volume = Assigned {
        handle: turn(KNOB, UP).handle,
        job: "volume".into(),
        is_reversed: false,
    };
    let play = Assigned {
        handle: Handle {
            channel: 9,
            ..touch("Pads", HandleKind::Note, 36, UP).handle
        },
        job: "play".into(),
        is_reversed: true,
    };
    let jobs = Jobs::new(serde_json::from_str(text).unwrap(), USUAL_BEND);
    assert_eq!(jobs.assigned(), [volume, play]);
}

#[test]
fn a_job_of_a_later_version_is_left_out() {
    let jobs = with(&[("makeCoffee", KNOB, false), ("fade", PEDAL, false)]);
    assert_eq!(jobs.assigned().len(), 1);
}

#[test]
fn a_button_of_the_deck_does_what_the_window_said() {
    let mut jobs = Jobs::default();
    let of = |jobs: &Jobs| ["play", "click", "undo"].map(|button| jobs.job_of_button(button));
    assert_eq!(of(&jobs), [Some(Command::Play), None, None]);
    let said = [("play", "panic"), ("click", "makeCoffee")];
    jobs.set_buttons(said.map(|(a, b)| (a.into(), b.into())).to_vec());
    assert_eq!(of(&jobs), [Some(Command::Panic), None, None]);
}

#[test]
fn the_pitch_goes_as_far_as_somebody_chose_also_while_it_is_bent() {
    let mut jobs = Jobs::default();
    assert_eq!(jobs.new_bend(), None);
    jobs.bent("Keys", 0, 1.0);
    assert_eq!([jobs.new_bend(), jobs.new_bend()], [Some(2.0), None]);
    for (asked, wanted) in [(7, 7), (0, 1), (99, MOST_BEND)] {
        jobs.set_bend(asked);
        assert!(jobs.is_new());
        assert_eq!([jobs.bend(), jobs.shown().bend], [wanted; 2]);
        assert_eq!(jobs.new_bend(), Some(f32::from(wanted)));
    }
    jobs.bent("Keys", 0, 0.0);
    assert_eq!(jobs.new_bend(), Some(0.0));
    assert_eq!(Jobs::new(Vec::new(), 5).bend(), 5);
}

#[test]
fn a_keyboard_that_is_pulled_out_lets_go_of_the_pitch_and_mod() {
    let mut jobs = Jobs::default();
    for device in ["Keys", "Other"] {
        jobs.bent(device, 0, -1.0);
        jobs.touched(turn_mod(device, 1.0));
    }
    assert_eq!((jobs.new_bend(), jobs.new_mod()), (Some(-2.0), Some(1.0)));
    // The other one moved them last.
    jobs.unplug("Keys");
    assert_eq!((jobs.new_bend(), jobs.new_mod()), (None, None));
    jobs.unplug("Other");
    assert_eq!((jobs.new_bend(), jobs.new_mod()), (Some(0.0), Some(0.0)));
}

#[test]
fn a_note_that_ends_bent_on_its_own_channel_leaves_the_next_one_in_tune() {
    let mut jobs = Jobs::default();
    for channel in 1..6 {
        jobs.bent("Keys", channel, 1.0);
        assert_eq!(jobs.new_bend(), Some(2.0));
        // The next note begins on another channel, in the middle.
        jobs.bent("Keys", channel + 1, 0.0);
        assert_eq!(jobs.new_bend(), Some(0.0));
    }
}

#[test]
fn a_keyboard_can_say_that_all_is_as_at_the_start() {
    let mut jobs = Jobs::default();
    jobs.bent("Keys", 0, -1.0);
    jobs.touched(turn_mod("Keys", 1.0));
    assert_eq!((jobs.new_bend(), jobs.new_mod()), (Some(-2.0), Some(1.0)));
    // Another channel and another keyboard have no say in it.
    jobs.all_back("Keys", 3);
    jobs.all_back("Other", 0);
    assert_eq!((jobs.new_bend(), jobs.new_mod()), (None, None));
    jobs.all_back("Keys", 0);
    assert_eq!((jobs.new_bend(), jobs.new_mod()), (Some(0.0), Some(0.0)));
}

#[test]
fn mod_has_its_own_use_until_it_gets_a_job() {
    let mut jobs = Jobs::default();
    assert!(jobs.touched(turn_mod("Keys", 1.0)));
    assert_eq!(jobs.new_mod(), Some(1.0));
    jobs.learn(Some("knob1"));
    assert!(jobs.touched(turn_mod("Keys", 0.5)));
    assert_eq!(jobs.new_mod(), Some(0.0));
    jobs.touched(turn_mod("Keys", 0.75));
    assert_eq!(jobs.turns(|_| 0.5), [(Does::Knob(0), 0.75)]);
    assert_eq!(jobs.new_mod(), None);
    // Another keyboard keeps its own.
    jobs.touched(turn_mod("Other", 1.0));
    assert_eq!(jobs.new_mod(), Some(1.0));
    jobs.unplug("Other");
    jobs.new_mod();
    jobs.forget(None);
    jobs.touched(turn_mod("Keys", 1.0));
    assert_eq!(jobs.new_mod(), Some(1.0));
}

#[test]
fn a_knob_takes_over_when_it_passes_the_place_of_now() {
    for (places, wanted) in [
        // From below, from above, and never.
        ([0.1, 0.3, 0.6, 0.7], [0.5, 0.5, 0.6, 0.7]),
        ([0.9, 0.7, 0.4, 0.45], [0.5, 0.5, 0.4, 0.45]),
        ([0.1, 0.3, 0.4, 0.2], [0.5; 4]),
    ] {
        let mut jobs = with(&[("volume", KNOB, false)]);
        assert_eq!(volume_after(&mut jobs, 0.5, &places), wanted);
    }
}

#[test]
fn a_knob_that_is_already_there_goes_on_at_once() {
    let mut jobs = with(&[("volume", KNOB, false)]);
    let places = [0.5, 0.6, 1.0];
    assert_eq!(volume_after(&mut jobs, 0.5, &places), places);
}

#[test]
fn after_the_mouse_moved_it_the_knob_has_to_come_back_to_it() {
    let mut jobs = with(&[("volume", KNOB, false)]);
    volume_after(&mut jobs, 0.5, &[0.5, 0.8]);
    let after = volume_after(&mut jobs, 0.1, &[0.81, 0.9, 0.5, 0.05, 0.2]);
    assert_eq!(after, [0.1, 0.1, 0.1, 0.05, 0.2]);
}

#[test]
fn a_fast_knob_is_not_lost_while_the_sound_answers_late() {
    let mut jobs = with(&[("knob1", KNOB, false)]);
    let mut sent = vec![0.5];
    for step in 50..=100_u8 {
        let place = f32::from(step) / 100.0;
        jobs.touched(turn(KNOB, place));
        // The sound is still five steps back.
        let now = sent[sent.len().saturating_sub(5)];
        assert_eq!(jobs.turns(|_| now), [(Does::Knob(0), place)]);
        sent.push(place);
    }
}

#[test]
fn only_the_last_place_counts_when_it_turned_many_times() {
    let mut jobs = with(&[("volume", KNOB, false)]);
    for step in 0..=90_u8 {
        jobs.touched(turn(KNOB, f32::from(step) / 100.0));
    }
    assert_eq!(jobs.turns(|_| 0.0), []);
    jobs.touched(turn(KNOB, 0.95));
    assert_eq!(jobs.turns(|_| 0.9), [(Does::Volume, 0.95)]);
    assert_eq!(jobs.turns(|_| 0.0), []);
}

#[test]
fn a_pedal_works_once_for_every_time_it_goes_down_whichever_way_round() {
    for is_reversed in [false, true] {
        let mut jobs = with(&[("play", PEDAL, is_reversed)]);
        let mut press = |places: &[f32]| {
            for place in places {
                let place = if is_reversed { 1.0 - place } else { *place };
                assert!(jobs.touched(turn(PEDAL, place)));
            }
            jobs.presses()
        };
        assert_eq!(press(&[DOWN]), [Command::Play]);
        assert_eq!(press(&[DOWN, 0.8]), []);
        assert_eq!(press(&[UP]), []);
        // One that also knows how far it is down.
        let slowly = [0.2, 0.4, 0.6, DOWN, 0.7, 0.3, UP];
        assert_eq!(press(&slowly), [Command::Play]);
    }
}

#[test]
fn hold_ends_with_the_last_pedal_that_is_down() {
    let mut jobs = with(&[("hold", PEDAL, true)]);
    jobs.touched(turn(PEDAL, UP));
    assert_eq!(jobs.new_hold(), Some(true));
    // The sustain pedal needs no learning, on any device.
    assert!(jobs.touched(sustain("Other keys", DOWN)));
    jobs.touched(turn(PEDAL, DOWN));
    assert_eq!(jobs.new_hold(), None);
    jobs.unplug("Other keys");
    assert_eq!(jobs.new_hold(), Some(false));
    assert_eq!(jobs.new_hold(), None);
}

#[test]
fn the_sustain_pedal_can_get_another_job() {
    let number = sustain("Keys", UP).handle.number;
    let mut jobs = with(&[("record", number, false)]);
    assert!(jobs.touched(sustain("Keys", DOWN)));
    assert_eq!(jobs.new_hold(), None);
    assert_eq!(jobs.presses(), [Command::Record]);
}

#[test]
fn a_job_goes_to_whatever_is_touched_next() {
    let mut jobs = with(&[]);
    jobs.learn(Some("volume"));
    assert_eq!(jobs.shown().learning, Some("volume"));
    // A key can not be turned, so it plays.
    assert!(!jobs.touched(key(60, 0.8)));
    assert!(jobs.touched(turn(KNOB, 0.7)));
    assert_eq!(jobs.shown().learning, None);
    assert_eq!(jobs.assigned()[0].handle.number, KNOB);
    assert_eq!(jobs.turns(|_| 0.1), []);
    // The next one takes it from the first job.
    jobs.learn(Some("fade"));
    jobs.touched(turn(KNOB, 0.71));
    assert_eq!(jobs.assigned().len(), 1);
    assert_eq!(jobs.assigned()[0].job, "fade");
}

#[test]
fn a_key_with_a_job_no_longer_plays() {
    let mut jobs = with(&[]);
    let (down, up) = (key(36, 0.8), key(36, UP));
    jobs.learn(Some("play"));
    assert!(!jobs.touched(up.clone()));
    assert!(jobs.touched(down.clone()));
    assert!(jobs.touched(up.clone()));
    assert_eq!(jobs.presses(), []);
    // However softly it is hit.
    assert!(jobs.touched(key(36, 0.01)));
    assert!(jobs.touched(up));
    assert_eq!(jobs.presses(), [Command::Play]);
    let mut on_another_channel = down.clone();
    on_another_channel.handle.channel = 1;
    for other in [
        key(37, 0.8),
        on_another_channel,
        touch("Other keys", HandleKind::Note, 36, 0.8),
    ] {
        assert!(!jobs.touched(other));
    }
    jobs.forget(None);
    assert!(!jobs.touched(down));
}

#[test]
fn the_way_round_of_a_pedal_is_learned_and_can_be_changed() {
    let mut jobs = with(&[]);
    jobs.learn(Some("record"));
    jobs.touched(turn(PEDAL, UP));
    assert!(jobs.assigned()[0].is_reversed);
    jobs.touched(turn(PEDAL, DOWN));
    assert_eq!(jobs.presses(), []);
    jobs.touched(turn(PEDAL, UP));
    assert_eq!(jobs.presses(), [Command::Record]);
    let handle = jobs.assigned()[0].handle.clone();
    jobs.reverse(&handle);
    assert!(!jobs.assigned()[0].is_reversed);
    jobs.touched(turn(PEDAL, DOWN));
    assert_eq!(jobs.presses(), [Command::Record]);
}

#[test]
fn notes_do_not_sound_on_for_a_pedal_that_lost_its_job() {
    for lose in [
        (|jobs, _| jobs.forget(None)) as fn(&mut Jobs, &Handle),
        |jobs, handle| jobs.forget(Some(handle)),
        Jobs::reverse,
    ] {
        let mut jobs = with(&[("hold", PEDAL, false)]);
        jobs.touched(turn(PEDAL, DOWN));
        assert_eq!(jobs.new_hold(), Some(true));
        let handle = jobs.assigned()[0].handle.clone();
        lose(&mut jobs, &handle);
        assert_eq!(jobs.new_hold(), Some(false));
    }
}

#[test]
fn a_device_that_comes_back_still_has_its_jobs_and_nothing_jumps() {
    let mut jobs = with(&[("volume", KNOB, false), ("play", PEDAL, false)]);
    volume_after(&mut jobs, 0.5, &[0.5, 0.6]);
    jobs.touched(turn(PEDAL, DOWN));
    assert_eq!(jobs.presses(), [Command::Play]);
    jobs.unplug("Keys");
    assert!(jobs.shown().assigned.iter().all(|it| !it.is_plugged));
    jobs.plug_in("Keys");
    assert!(jobs.shown().assigned.iter().all(|it| it.is_plugged));
    // The knob was turned meanwhile.
    let after = volume_after(&mut jobs, 0.6, &[0.1, 0.11, 0.7]);
    assert_eq!(after, [0.6, 0.6, 0.7]);
    // The pedal went up meanwhile.
    jobs.touched(turn(PEDAL, DOWN));
    assert_eq!(jobs.presses(), [Command::Play]);
}

#[test]
fn two_devices_have_jobs_of_their_own() {
    let mut jobs = with(&[("volume", KNOB, false)]);
    jobs.plug_in("Keys 2");
    let second = |place| touch("Keys 2", HandleKind::Control, KNOB, place);
    jobs.learn(Some("speed"));
    jobs.touched(second(0.5));
    jobs.touched(turn(KNOB, 0.5));
    jobs.touched(second(0.75));
    let wanted = [(Does::Volume, 0.5), (Does::Speed, 0.75)];
    assert_eq!(jobs.turns(|_| 0.5), wanted);
}
