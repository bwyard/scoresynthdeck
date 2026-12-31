use super::*;
use crate::app::pretend::speaker::{Plugs, RATE, USUAL, filled, on};
use crate::app::pretend::window::told;
use crate::second_core::SecondCore;
use deck_core::{Alone, Event, Heard, KEYS, Order, loudest};
use serde_json::{Value, json};
use std::thread::sleep;
use std::time::Duration;

#[test]
fn a_speaker_that_is_pulled_out_is_told_once_and_nothing_plays_any_more() {
    for (kind, is_lost) in [
        (cpal::ErrorKind::DeviceNotAvailable, true),
        (cpal::ErrorKind::StreamInvalidated, true),
        (cpal::ErrorKind::Xrun, false),
        (cpal::ErrorKind::DeviceChanged, false),
        (cpal::ErrorKind::BackendError, false),
    ] {
        let app = App::quiet();
        app.wires.order(Order::Run {
            count_in: false,
            whole: false,
        });
        let mut speakers = app.speakers((RATE, 2), Alone::default());
        filled(&mut speakers, &app.wires, 480);
        assert!(app.wires.position().is_some());
        while app.wires.heard.pop().is_some() {}
        app.wires.pulse.complain(cpal::Error::new(kind));
        let wanted = is_lost.then(|| ("lost".to_owned(), json!(LOST)));
        assert_eq!(told(&app), Vec::from_iter(wanted), "{kind:?}");
        assert_eq!(told(&app), []);
        assert_eq!(app.wires.position().is_none(), is_lost);
        assert_eq!(app.problem().is_some(), is_lost);
    }
}

const RUN: Order = Order::Run {
    count_in: true,
    whole: false,
};

/// How many steps of the song the window hears of, and nothing about a sound that is gone.
fn steps(app: &App) -> usize {
    let told = told(app);
    let is_calm = |what: &str| what != "lost" && what != "stopped";
    assert!(told.iter().all(|(what, _)| is_calm(what)), "{told:?}");
    told.iter().filter(|(what, _)| what == "step").count()
}

/// On Linux this came about once in ten times when the app began. The song stopped, and the window said that it
/// was still counting in.
#[test]
fn a_song_goes_on_after_a_complaint_when_the_sound_does() {
    let plugs = Plugs::default();
    plugs.are(&[USUAL]);
    let app = plugs.app();
    app.first_sound();
    app.wires.order(RUN);
    let complain = || {
        let unclear = cpal::ErrorKind::BackendError;
        app.wires.pulse.complain(cpal::Error::new(unclear));
    };
    let mut heard = 0;
    for _ in 0..80 {
        plugs.hear(&app, 4_800);
        complain();
        heard += steps(&app);
        sleep(Duration::from_millis(10));
        app.look_for_sound();
    }
    assert!(heard > 30, "only {heard} steps");

    let looks = (0..200).find_map(|look| {
        sleep(Duration::from_millis(10));
        let told = told(&app);
        (!told.is_empty()).then_some((look, told))
    });
    let (look, told) = looks.unwrap();
    assert!(look >= 25, "{look}");
    assert_eq!(told, [("lost".to_owned(), json!(LOST))]);
}

#[test]
fn what_is_begun_without_a_speaker_is_said_not_to_play() {
    let plugs = Plugs::default();
    plugs.are(&[USUAL]);
    let app = plugs.app();
    app.first_sound();
    plugs.pull_out(&app);
    app.conduct(RUN);
    assert_eq!(told(&app), [("stopped".to_owned(), json!(LOST))]);
    assert_eq!(told(&app), []);
}

/// Another speaker begins without the song, whoever asked for it.
#[test]
fn a_song_that_the_deck_does_not_play_any_more_is_told_once() {
    let plugs = Plugs::default();
    plugs.are(&[USUAL, "headphones"]);
    let app = plugs.app();
    app.first_sound();
    let look = |app: &App| {
        plugs.hear(app, 480);
        steps(app)
    };
    app.conduct(RUN);
    assert!((0..100).map(|_| look(&app)).sum::<usize>() > 0);
    app.use_speaker(Some("headphones".into())).unwrap();
    let all: Vec<_> = (0..10)
        .flat_map(|_| {
            plugs.hear(&app, 480);
            told(&app)
        })
        .collect();
    assert_eq!(all, [("stopped".to_owned(), json!(null))]);
}

#[test]
fn a_song_that_is_begun_and_ended_by_somebody_is_never_said_to_have_stopped() {
    let plugs = Plugs::default();
    plugs.are(&[USUAL]);
    let app = plugs.app();
    app.first_sound();
    let whole = Order::Run {
        count_in: false,
        whole: true,
    };
    let from = Order::RunFrom {
        from: 0,
        place: None,
    };
    for order in [RUN, Order::Stop, from, RUN, whole, Order::Stop, Order::Stop] {
        app.conduct(order);
        // Also while the deck did not hear of it yet.
        (0..5).for_each(|_| assert_eq!(steps(&app), 0));
        for _ in 0..30 {
            plugs.hear(&app, 480);
            steps(&app);
        }
    }
}

/// The deck takes an order while it makes a piece of sound, and says where the song is after that.
#[test]
fn the_deck_gets_the_time_to_begin_and_a_song_that_is_over_has_not_stopped() {
    let app = App::quiet();
    app.wires.order(RUN);
    app.wires.orders.pop();
    for _ in 0..2 {
        assert_eq!(told(&app), []);
        app.wires.pulse.beat();
    }
    assert_eq!(told(&app), [("stopped".to_owned(), json!(null))]);

    app.wires.order(RUN);
    app.wires.orders.pop();
    app.wires.heard.force_push(Heard::End);
    assert_eq!(told(&app), [("end".to_owned(), json!(null))]);
    (0..5).for_each(|_| app.wires.pulse.beat());
    assert_eq!(told(&app), []);
}

#[test]
fn a_new_speaker_does_not_play_what_was_asked_while_there_was_none() {
    let app = App::quiet();
    (40..90).for_each(|note| app.wires.order(on(note)));
    // There is no sound card in this test, so it can't begin.
    assert!(app.sound_from(None).is_err());
    let mut speakers = app.speakers((RATE, 2), Alone::default());
    let sound = filled(&mut speakers, &app.wires, 4_800);
    assert!(sound.iter().all(|x| x.to_bits() == 0));
}

fn back() -> (String, Value) {
    ("lost".to_owned(), json!(null))
}

#[test]
fn the_sound_comes_back_with_the_speaker_as_it_was_and_without_old_keys() {
    let plugs = Plugs::default();
    plugs.are(&[USUAL]);
    let app = plugs.app();
    app.first_sound();
    app.set_volume(0.3);
    let organ = Event::Sound {
        part: KEYS,
        sound: 9,
    };
    app.wires.order(Order::Play(organ));
    plugs.hear(&app, 4_800);
    told(&app);
    let before = plugs.key(&app);
    told(&app);

    plugs.pull_out(&app);
    (40..90).for_each(|note| app.wires.order(on(note)));
    app.look_for_sound();
    assert_eq!((plugs.name(), told(&app)), (None, vec![]));
    assert!(app.problem().is_some());

    plugs.are(&[USUAL]);
    app.look_for_sound();
    assert_eq!((app.problem(), told(&app)), (None, vec![back()]));
    let silence = plugs.hear(&app, 4_800);
    assert!(silence.iter().all(|x| x.to_bits() == 0), "old keys sound");
    let [before, now] = [before, plugs.key(&app)].map(|sound| loudest(&sound));
    assert!(
        before > 0.01 && (now / before - 1.0).abs() < 0.05,
        "{before} {now}"
    );

    // Nothing is begun again while it works.
    told(&app);
    app.look_for_sound();
    assert_eq!(told(&app), []);
}

#[test]
fn a_speaker_that_was_missing_at_the_start_is_used_when_it_comes() {
    let plugs = Plugs::default();
    let app = plugs.app();
    app.first_sound();
    assert!(app.problem().is_some());
    app.look_for_sound();
    assert_eq!(told(&app), []);
    plugs.are(&[USUAL]);
    app.look_for_sound();
    assert_eq!((app.problem(), told(&app)), (None, vec![back()]));
    assert_eq!(plugs.name().as_deref(), Some(USUAL));
}

/// Somebody who pulls out headphones does not want everybody to hear it.
#[test]
fn the_sound_does_not_jump_from_headphones_to_the_loudspeakers() {
    let plugs = Plugs::default();
    plugs.are(&[USUAL, "headphones"]);
    let app = plugs.app();
    app.first_sound();
    app.use_speaker(Some("headphones".into())).unwrap();
    plugs.pull_out(&app);
    plugs.are(&[USUAL]);
    app.look_for_sound();
    assert_eq!(plugs.name(), None);
    plugs.are(&[USUAL, "headphones"]);
    app.look_for_sound();
    assert_eq!(plugs.name().as_deref(), Some("headphones"));
}

#[test]
fn a_helper_that_breaks_gives_silence_and_a_word_and_no_endless_wait() {
    let app = App::quiet();
    app.wires.order(on(60));
    let mut speakers = app.speakers((RATE, 2), SecondCore::after(|| panic!("on purpose")));
    let (tell, told_sound) = channel();
    let wires = Arc::clone(&app.wires);
    spawn(move || {
        let sound = [480, 4_800].map(|frames| filled(&mut speakers, &wires, frames));
        tell.send(sound.concat())
    });
    let sound = told_sound.recv_timeout(Duration::from_secs(20));
    let sound = sound.expect("the sound thread waits for a helper that is gone");
    assert!(sound.iter().all(|x| x.to_bits() == 0));
    assert_eq!(told(&app)[0], ("lost".to_owned(), json!(LOST)));
}
