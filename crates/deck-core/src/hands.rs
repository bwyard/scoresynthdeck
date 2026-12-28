//! The hands on the piano keys: turns what they press into the notes that sound, now and later.
//! Every note that begins also ends, whatever is changed in between.

use crate::easy::{Arpeggio, Easy, NOTES, Notes};
use crate::synth::{Event, KEYS};

/// Enough for ten fingers with a chord each.
const WAITING: usize = 40;
/// How much of its time a note of an arpeggio sounds.
const SHARE: f64 = 0.8;

/// How time goes by for the hands.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Moment {
    /// Where the song is, if it plays.
    pub now: Option<f64>,
    /// How much of it goes by.
    pub ticks: f64,
    pub seconds: f32,
}

/// A note of a strummed chord that is still to come.
#[derive(Clone, Copy, Debug)]
struct Waiting {
    key: u8,
    note: u8,
    velocity: f32,
    seconds: f32,
}

/// Where the arpeggio is.
#[derive(Clone, Copy, Debug, Default)]
struct Walk {
    last: Option<u8>,
    is_falling: bool,
    sounding: Option<u8>,
    /// Ticks until the next note, and until this one ends.
    next: f64,
    end: f64,
    chance: u32,
}

impl Walk {
    fn higher(self, notes: Notes) -> Option<u8> {
        let last = self.last?;
        notes.each().find(|note| *note > last)
    }

    fn lower(self, notes: Notes) -> Option<u8> {
        let last = self.last?;
        notes.each().rfind(|note| *note < last)
    }

    fn up_and_down(self, notes: Notes) -> (Option<u8>, bool) {
        let (up, down) = (self.higher(notes), self.lower(notes));
        let is_falling = if self.is_falling {
            down.is_some()
        } else {
            up.is_none() && down.is_some()
        };
        (if is_falling { down } else { up }, is_falling)
    }

    /// Any of them, but not the same one twice.
    fn any(self, notes: Notes) -> Option<u8> {
        let others = notes.without(self.last.map_or(Notes::NONE, Notes::of));
        let count = others.count().max(1);
        others
            .each()
            .nth((self.chance >> 16) as usize % count as usize)
    }

    /// The note after the last one.
    fn after(self, order: Arpeggio, notes: Notes) -> Self {
        let (note, is_falling) = match order {
            Arpeggio::Off | Arpeggio::Up => (self.higher(notes), false),
            Arpeggio::Down => (self.lower(notes).or(notes.each().next_back()), true),
            Arpeggio::UpDown => self.up_and_down(notes),
            Arpeggio::Random => (self.any(notes), false),
        };
        Self {
            last: note.or(notes.each().next()),
            is_falling,
            chance: self
                .chance
                .wrapping_mul(1_664_525)
                .wrapping_add(1_013_904_223),
            ..self
        }
    }
}

/// Ticks until the next note of an arpeggio. While the song plays it falls on the beat. One that
/// would come right after this one is left out.
fn until_next(interval: f64, late: f64, now: Option<f64>) -> f64 {
    let Some(now) = now else {
        return interval + late;
    };
    let left = interval - now.rem_euclid(interval);
    if left < interval / 2.0 {
        left + interval
    } else {
        left
    }
}

#[derive(Debug)]
pub(crate) struct Hands {
    easy: Easy,
    held: Notes,
    /// What sounds because of each key.
    sounding: [Notes; NOTES as usize],
    waiting: [Option<Waiting>; WAITING],
    walk: Walk,
    velocity: f32,
}

fn off(note: u8) -> Event {
    Event::NoteOff { part: KEYS, note }
}

fn on(note: u8, velocity: f32) -> Event {
    Event::NoteOn {
        part: KEYS,
        note,
        velocity,
    }
}

impl Hands {
    pub fn new(easy: Easy) -> Self {
        Self {
            easy,
            held: Notes::NONE,
            sounding: [Notes::NONE; NOTES as usize],
            waiting: [None; WAITING],
            walk: Walk::default(),
            velocity: 0.0,
        }
    }

    pub fn walks(&self) -> bool {
        self.easy.arpeggio != Arpeggio::Off
    }

    /// Plays them in another way from now on. What sounds goes on until its key is let go, except
    /// when an arpeggio begins or ends.
    pub fn set(&mut self, easy: Easy, tell: &mut impl FnMut(Event)) {
        let walked = self.walks();
        self.easy = easy;
        if walked == self.walks() {
            return;
        }
        self.silence(tell);
        if !walked {
            self.walk = Walk {
                chance: self.walk.chance,
                ..Walk::default()
            };
        }
    }

    pub fn press(&mut self, key: u8, velocity: f32, tell: &mut impl FnMut(Event)) {
        if key >= NOTES {
            return;
        }
        self.velocity = velocity;
        let was_empty = self.held.is_empty();
        self.held = self.held.with(Notes::of(key));
        if self.walks() {
            if was_empty {
                self.walk.last = None;
                self.walk.is_falling = false;
                self.walk.next = 0.0;
            }
            return;
        }
        let notes = self.easy.notes(key);
        self.forget(key);
        self.end(key, self.sounding_for(key).without(notes), tell);
        let gap = self.easy.strum.seconds();
        for (at, note) in notes.each().enumerate() {
            let next = Waiting {
                key,
                note,
                velocity,
                seconds: at as f32 * gap,
            };
            if next.seconds <= 0.0 || !self.put_off(next) {
                self.begin(next, tell);
            }
        }
    }

    pub fn lift(&mut self, key: u8, tell: &mut impl FnMut(Event)) {
        self.held = self.held.without(Notes::of(key));
        self.forget(key);
        let sounding = self.sounding_for(key);
        if sounding.is_empty() && self.easy == Easy::default() {
            // Nobody pressed it here, but letting go is always passed on.
            if !self.is_wanted(key) {
                tell(off(key));
            }
            return;
        }
        self.end(key, sounding, tell);
        if self.held.is_empty() {
            self.stop_walking(tell);
        }
    }

    /// Ends all that sounds, also for keys that are still held.
    pub fn let_all_go(&mut self, tell: &mut impl FnMut(Event)) {
        self.silence(tell);
        self.held = Notes::NONE;
    }

    /// Whether anything of a key is still heard, or comes later.
    pub fn plays(&self, key: u8, is_heard: impl Fn(u8) -> bool) -> bool {
        let is_its = |waiting: &Waiting| waiting.key == key;
        self.walks()
            || self.waiting.iter().flatten().any(is_its)
            || self.sounding_for(key).each().any(is_heard)
    }

    /// Plays what comes in this piece of time.
    pub fn pass(&mut self, moment: Moment, tell: &mut impl FnMut(Event)) {
        if self.held.is_empty() {
            return;
        }
        if self.walks() {
            self.walk_on(moment, tell);
        } else if self.waiting.iter().any(Option::is_some) {
            self.strum_on(moment.seconds, tell);
        }
    }

    fn strum_on(&mut self, seconds: f32, tell: &mut impl FnMut(Event)) {
        for at in 0..WAITING {
            let Some(place) = self.waiting.get_mut(at) else {
                continue;
            };
            let Some(waiting) = place else {
                continue;
            };
            waiting.seconds -= seconds;
            if waiting.seconds <= 0.0 {
                let due = *waiting;
                *place = None;
                self.begin(due, tell);
            }
        }
    }

    fn walk_on(&mut self, moment: Moment, tell: &mut impl FnMut(Event)) {
        let (next, end) = (self.walk.next, self.walk.end);
        if next <= 0.0 || end <= 0.0 {
            self.stop_walking(tell);
        }
        if next <= 0.0 {
            let notes = self
                .held
                .each()
                .map(|key| self.easy.notes(key))
                .fold(Notes::NONE, Notes::with);
            let walk = self.walk.after(self.easy.arpeggio, notes);
            let left = until_next(self.easy.pace.ticks() as f64, next, moment.now);
            self.walk = Walk {
                sounding: walk.last,
                next: left,
                end: left * SHARE,
                ..walk
            };
            walk.last
                .into_iter()
                .for_each(|note| tell(on(note, self.velocity)));
        }
        self.walk.next -= moment.ticks;
        self.walk.end -= moment.ticks;
    }

    fn stop_walking(&mut self, tell: &mut impl FnMut(Event)) {
        self.walk
            .sounding
            .take()
            .into_iter()
            .for_each(|note| tell(off(note)));
    }

    fn silence(&mut self, tell: &mut impl FnMut(Event)) {
        self.waiting = [None; WAITING];
        self.stop_walking(tell);
        let all = self.sounding.iter().copied().fold(Notes::NONE, Notes::with);
        self.sounding = [Notes::NONE; NOTES as usize];
        all.each().for_each(|note| tell(off(note)));
    }

    fn sounding_for(&self, key: u8) -> Notes {
        self.sounding
            .get(usize::from(key))
            .copied()
            .unwrap_or_default()
    }

    fn is_wanted(&self, note: u8) -> bool {
        self.sounding.iter().any(|notes| notes.has(note))
    }

    fn begin(&mut self, waiting: Waiting, tell: &mut impl FnMut(Event)) {
        let Waiting {
            key,
            note,
            velocity,
            ..
        } = waiting;
        if let Some(sounding) = self.sounding.get_mut(usize::from(key)) {
            *sounding = sounding.with(Notes::of(note));
            tell(on(note, velocity));
        }
    }

    /// Ends notes of a key, unless another key wants them too.
    fn end(&mut self, key: u8, notes: Notes, tell: &mut impl FnMut(Event)) {
        if let Some(sounding) = self.sounding.get_mut(usize::from(key)) {
            *sounding = sounding.without(notes);
        }
        for note in notes.each() {
            if !self.is_wanted(note) {
                tell(off(note));
            }
        }
    }

    /// Keeps a note for later, if there is room.
    fn put_off(&mut self, waiting: Waiting) -> bool {
        let place = self.waiting.iter_mut().find(|place| place.is_none());
        place.map(|place| *place = Some(waiting)).is_some()
    }

    fn forget(&mut self, key: u8) {
        for place in &mut self.waiting {
            if place.is_some_and(|waiting| waiting.key == key) {
                *place = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::easy::{Chord, Pace, Scale, Strum};
    use proptest::prelude::*;

    const BLOCK_SECONDS: f32 = 0.00025;
    /// At 120 beats per minute.
    const BLOCK_TICKS: f64 = 0.48;

    struct Played {
        hands: Hands,
        events: Vec<Event>,
        /// The song, if it plays.
        now: Option<f64>,
    }

    impl Played {
        fn with(easy: Easy) -> Self {
            Self {
                hands: Hands::new(easy),
                events: Vec::new(),
                now: None,
            }
        }

        fn press(&mut self, key: u8) {
            self.hands
                .press(key, 0.8, &mut |event| self.events.push(event));
        }

        fn lift(&mut self, key: u8) {
            self.hands.lift(key, &mut |event| self.events.push(event));
        }

        fn set(&mut self, easy: Easy) {
            self.hands.set(easy, &mut |event| self.events.push(event));
        }

        fn wait(&mut self, blocks: usize) {
            for _ in 0..blocks {
                let moment = Moment {
                    now: self.now,
                    ticks: BLOCK_TICKS,
                    seconds: BLOCK_SECONDS,
                };
                self.hands
                    .pass(moment, &mut |event| self.events.push(event));
                self.now = self.now.map(|now| now + BLOCK_TICKS);
            }
        }

        fn begun(&self) -> Vec<u8> {
            self.events
                .iter()
                .filter_map(|event| match event {
                    Event::NoteOn { note, .. } => Some(*note),
                    _ => None,
                })
                .collect()
        }

        /// What still sounds. Fails when a note ends that did not sound.
        fn left(&self) -> Notes {
            self.events
                .iter()
                .fold(Notes::NONE, |sounding, event| match event {
                    Event::NoteOn { note, .. } => sounding.with(Notes::of(*note)),
                    Event::NoteOff { note, .. } => {
                        assert!(sounding.has(*note), "{note} ends without a beginning");
                        sounding.without(Notes::of(*note))
                    }
                    _ => sounding,
                })
        }
    }

    fn chords() -> Easy {
        Easy {
            scale: Scale::Major,
            chord: Chord::Simple,
            ..Easy::default()
        }
    }

    fn walking(arpeggio: Arpeggio) -> Easy {
        Easy {
            arpeggio,
            ..chords()
        }
    }

    /// Half a beat.
    const STEP_BLOCKS: usize = 1_000;

    #[test]
    fn without_help_a_key_is_passed_on_as_it_is() {
        let mut played = Played::with(Easy::default());
        played.press(61);
        played.press(61);
        played.wait(10);
        played.lift(61);
        played.lift(70);
        assert_eq!(played.events, [on(61, 0.8), on(61, 0.8), off(61), off(70)]);
    }

    #[test]
    fn a_chord_ends_with_its_key_also_when_the_help_has_changed() {
        let mut played = Played::with(chords());
        played.press(60);
        assert_eq!(played.begun(), [60, 64, 67]);
        played.set(Easy::default());
        played.lift(60);
        assert!(played.left().is_empty());
    }

    #[test]
    fn a_note_of_two_keys_sounds_until_both_are_let_go() {
        let mut played = Played::with(Easy {
            chord: Chord::Off,
            ..chords()
        });
        played.press(60);
        played.press(61);
        played.lift(60);
        assert!(played.left().has(60));
        played.lift(61);
        assert!(played.left().is_empty());
    }

    #[test]
    fn a_strum_plays_one_after_another_and_stops_with_its_key() {
        let mut played = Played::with(Easy {
            strum: Strum::Medium,
            ..chords()
        });
        played.press(60);
        assert_eq!(played.begun(), [60]);
        played.wait(230);
        assert_eq!(played.begun(), [60]);
        played.wait(20);
        assert_eq!(played.begun(), [60, 64]);
        played.lift(60);
        played.wait(1_000);
        assert_eq!(played.begun(), [60, 64]);
        assert!(played.left().is_empty());
    }

    #[test]
    fn an_arpeggio_goes_through_the_chord_in_its_order() {
        for (arpeggio, wanted) in [
            (Arpeggio::Up, [60, 64, 67, 60, 64, 67]),
            (Arpeggio::Down, [67, 64, 60, 67, 64, 60]),
            (Arpeggio::UpDown, [60, 64, 67, 64, 60, 64]),
        ] {
            let mut played = Played::with(walking(arpeggio));
            played.press(60);
            played.wait(STEP_BLOCKS * 6 - 5);
            assert_eq!(played.begun(), wanted, "{arpeggio:?}");
            played.lift(60);
            assert!(played.left().is_empty());
            played.wait(STEP_BLOCKS * 2);
            assert_eq!(played.begun().len(), 6);
        }
    }

    #[test]
    fn any_order_never_plays_the_same_note_twice_in_a_row() {
        let mut played = Played::with(walking(Arpeggio::Random));
        played.press(60);
        played.wait(STEP_BLOCKS * 60);
        let begun = played.begun();
        assert!(begun.windows(2).all(|two| two[0] != two[1]));
        assert!([60, 64, 67].iter().all(|note| begun.contains(note)));
    }

    #[test]
    fn with_the_song_an_arpeggio_falls_on_the_beat() {
        for start in [0.0, 100.0, 300.0, 479.0, -700.0] {
            let mut played = Played::with(walking(Arpeggio::Up));
            played.now = Some(start);
            played.press(60);
            let mut times = Vec::new();
            for _ in 0..STEP_BLOCKS * 5 {
                let (before, now) = (played.begun().len(), played.now);
                played.wait(1);
                if played.begun().len() > before {
                    times.extend(now);
                }
            }
            assert!((times[0] - start).abs() < 1e-9);
            assert!(times[1] - times[0] >= 239.0, "{times:?}");
            for time in &times[1..] {
                assert!(time.rem_euclid(480.0) < 2.0 * BLOCK_TICKS, "{times:?}");
            }
        }
    }

    #[test]
    fn an_arpeggio_that_is_turned_on_or_off_leaves_nothing_behind() {
        let mut played = Played::with(chords());
        played.press(60);
        played.set(walking(Arpeggio::Up));
        assert!(played.left().is_empty());
        played.wait(10);
        assert_eq!(played.left().count(), 1);
        played.set(chords());
        assert!(played.left().is_empty());
        played.lift(60);
        assert!(played.left().is_empty());
    }

    #[test]
    fn a_strum_keeps_the_same_gap_between_all_its_notes() {
        for (strum, blocks) in [
            (Strum::Quick, 100),
            (Strum::Medium, 240),
            (Strum::Slow, 560),
        ] {
            let mut played = Played::with(Easy {
                strum,
                chord: Chord::Rich,
                ..chords()
            });
            played.press(60);
            for count in 2..=4 {
                played.wait(blocks - 5);
                assert_eq!(played.begun().len(), count - 1, "{strum:?}");
                played.wait(5 + usize::from(count == 2));
                assert_eq!(played.begun().len(), count, "{strum:?}");
            }
        }
    }

    #[test]
    fn letting_go_of_one_key_leaves_the_strum_of_another() {
        let mut played = Played::with(Easy {
            strum: Strum::Slow,
            ..chords()
        });
        played.press(48);
        played.press(60);
        played.lift(48);
        played.wait(1_200);
        assert_eq!(played.begun(), [48, 60, 64, 67]);
        played.lift(60);
        assert!(played.left().is_empty());
    }

    #[test]
    fn more_strummed_notes_than_there_is_room_for_all_sound_and_end() {
        let mut played = Played::with(Easy {
            strum: Strum::Slow,
            chord: Chord::Rich,
            ..chords()
        });
        let keys = (0..20).map(|key| 30 + key * 3);
        keys.clone().for_each(|key| played.press(key));
        // The first of each, and those that found no room to wait.
        assert_eq!(played.begun().len(), 20 * 4 - WAITING);
        played.wait(1_800);
        assert_eq!(played.begun().len(), 20 * 4);
        keys.for_each(|key| played.lift(key));
        assert!(played.left().is_empty());
    }

    #[test]
    fn a_key_pressed_again_in_another_way_ends_what_it_no_longer_plays() {
        let mut played = Played::with(chords());
        played.press(60);
        played.set(Easy {
            scale: Scale::Minor,
            ..chords()
        });
        assert_eq!(played.left().count(), 3);
        played.press(60);
        assert_eq!(played.left().each().collect::<Vec<_>>(), [60, 63, 67]);
        played.lift(60);
        assert!(played.left().is_empty());
    }

    #[test]
    fn a_key_that_midi_does_not_have_does_nothing() {
        for easy in [Easy::default(), chords(), walking(Arpeggio::Up)] {
            let mut played = Played::with(easy);
            played.press(NOTES);
            played.press(u8::MAX);
            played.wait(100);
            assert_eq!(played.events, []);
        }
    }

    #[test]
    fn a_note_of_an_arpeggio_ends_before_the_next_one_begins() {
        let mut played = Played::with(walking(Arpeggio::Up));
        played.press(60);
        played.wait(STEP_BLOCKS * 3 / 4);
        assert_eq!(played.left().count(), 1);
        played.wait(STEP_BLOCKS / 10);
        assert!(played.left().is_empty());
        assert_eq!(played.begun(), [60]);
    }

    #[test]
    fn another_key_joins_an_arpeggio_that_goes_on() {
        let mut played = Played::with(Easy {
            chord: Chord::Off,
            ..walking(Arpeggio::Up)
        });
        played.press(60);
        played.wait(STEP_BLOCKS / 2);
        played.press(67);
        played.press(64);
        played.wait(10);
        assert_eq!(played.begun(), [60]);
        played.wait(STEP_BLOCKS * 2);
        assert_eq!(played.begun(), [60, 64, 67]);
        played.lift(64);
        played.wait(STEP_BLOCKS * 2);
        assert_eq!(played.begun(), [60, 64, 67, 60, 67]);
        played.lift(60);
        played.lift(67);
        assert!(played.left().is_empty());
    }

    #[test]
    fn an_arpeggio_begins_at_once_and_from_the_start_when_all_keys_were_let_go() {
        for (arpeggio, first) in [(Arpeggio::Up, 60), (Arpeggio::UpDown, 60)] {
            let mut played = Played::with(walking(arpeggio));
            played.press(60);
            played.wait(STEP_BLOCKS * 3 + 100);
            played.lift(60);
            let before = played.begun().len();
            played.press(60);
            played.wait(1);
            assert_eq!(played.begun()[before..], [first]);
            played.wait(STEP_BLOCKS + 5);
            assert_eq!(played.begun()[before..], [first, 64]);
        }
    }

    #[test]
    fn an_arpeggio_without_the_song_does_not_drift() {
        let mut played = Played::with(Easy {
            pace: Pace::Four,
            ..walking(Arpeggio::Up)
        });
        // A step that is no whole number of blocks: 240 ticks in pieces of 7.
        let mut times = Vec::new();
        played.press(60);
        for block in 0..4_000 {
            let before = played.events.len();
            let moment = Moment {
                now: None,
                ticks: 7.0,
                seconds: 0.004,
            };
            let events = &mut played.events;
            played.hands.pass(moment, &mut |event| events.push(event));
            if matches!(played.events[before..], [.., Event::NoteOn { .. }]) {
                times.push(f64::from(block) * 7.0);
            }
        }
        assert!(times.len() > 100);
        for (step, time) in times.iter().enumerate() {
            let late = time - step as f64 * 240.0;
            assert!((0.0..7.0).contains(&late), "{step}: {late}");
        }
    }

    fn any_easy() -> impl Strategy<Value = Easy> {
        (
            prop::sample::select(&Scale::ALL[..]),
            0_u8..12,
            prop::sample::select(vec![
                Chord::Off,
                Chord::Simple,
                Chord::Rich,
                Chord::Strong,
                Chord::Wide,
            ]),
            prop::sample::select(vec![Strum::Off, Strum::Quick, Strum::Medium, Strum::Slow]),
            prop::sample::select(vec![
                Arpeggio::Off,
                Arpeggio::Off,
                Arpeggio::Up,
                Arpeggio::Down,
                Arpeggio::UpDown,
                Arpeggio::Random,
            ]),
            prop::sample::select(vec![Pace::One, Pace::Two, Pace::Three, Pace::Four]),
        )
            .prop_map(|(scale, home, chord, strum, arpeggio, pace)| Easy {
                scale,
                home,
                chord,
                strum,
                arpeggio,
                pace,
            })
    }

    #[derive(Clone, Copy, Debug)]
    enum Doing {
        Press(u8),
        Lift(u8),
        Set(Easy),
        Wait(usize),
        /// The song starts here, or stops.
        Song(Option<f64>),
        LetAllGo,
    }

    /// Close together, so that their chords share notes, and at both ends.
    fn any_key() -> impl Strategy<Value = u8> {
        prop_oneof![6 => 60_u8..70, 1 => 0_u8..3, 1 => 125_u8..=NOTES]
    }

    fn anything() -> impl Strategy<Value = Doing> {
        prop_oneof![
            5 => any_key().prop_map(Doing::Press),
            4 => any_key().prop_map(Doing::Lift),
            2 => prop_oneof![Just(Easy::default()), any_easy()].prop_map(Doing::Set),
            3 => (1_usize..700).prop_map(Doing::Wait),
            1 => prop::option::of(-1_920.0..4_000.0).prop_map(Doing::Song),
            1 => Just(Doing::LetAllGo),
        ]
    }

    impl Played {
        /// Does it, and gives what sounds after that. Only letting go of a key may end a note that
        /// does not sound, and only its own.
        fn after(&mut self, doing: Doing, sounds: Notes) -> Notes {
            self.events.clear();
            match doing {
                Doing::Press(key) => self.press(key),
                Doing::Lift(key) => self.lift(key),
                Doing::Set(easy) => self.set(easy),
                Doing::Wait(blocks) => self.wait(blocks),
                Doing::Song(now) => self.now = now,
                Doing::LetAllGo => self.hands.let_all_go(&mut |event| self.events.push(event)),
            }
            self.events
                .iter()
                .fold(sounds, |sounds, event| match event {
                    Event::NoteOn { note, .. } => sounds.with(Notes::of(*note)),
                    Event::NoteOff { note, .. } => {
                        let is_passed_on = matches!(doing, Doing::Lift(key) if key == *note);
                        assert!(sounds.has(*note) || is_passed_on, "{note} did not sound");
                        sounds.without(Notes::of(*note))
                    }
                    _ => sounds,
                })
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(400))]

        #[test]
        fn nothing_sounds_without_a_key_that_is_held(
            easy in any_easy(),
            all in prop::collection::vec(anything(), 1..60),
        ) {
            let mut played = Played::with(easy);
            let mut fingers = Notes::NONE;
            let mut sounds = Notes::NONE;
            let lifts = (0..=NOTES).map(Doing::Lift);
            for doing in all.into_iter().chain(lifts).chain([Doing::Wait(3_000)]) {
                fingers = match doing {
                    Doing::Press(key) => fingers.with(Notes::of(key)),
                    Doing::Lift(key) => fingers.without(Notes::of(key)),
                    Doing::LetAllGo => Notes::NONE,
                    _ => fingers,
                };
                sounds = played.after(doing, sounds);
                prop_assert!(
                    !fingers.is_empty() || sounds.is_empty(),
                    "{sounds:?} after {doing:?}"
                );
                let known = played.hands.sounding.iter().copied().fold(
                    played.hands.walk.sounding.map_or(Notes::NONE, Notes::of),
                    Notes::with,
                );
                prop_assert_eq!(known, sounds, "after {:?}", doing);
            }
        }
    }
}
