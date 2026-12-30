//! Which synths somebody uses, so that a new version hides none of them.

use crate::app::App;
use crate::sounds;
use deck_core::{Song, first_parts};
use deck_files::disk::Place;
use deck_files::kits;
use deck_files::{Result, Saved};
use deck_recorder::Recorder;
use std::collections::BTreeSet;

fn in_kit(place: Place, name: &str) -> Result<BTreeSet<u8>> {
    let kit = kits::open(place, name)?;
    let keys = first_parts().into_iter().take(1);
    let song = Song {
        parts: keys.chain(kit.pads).collect(),
        ..Song::default()
    };
    Ok(song.synths_used())
}

/// Everything that is kept in this folder: songs, loops, kits and sounds. When one of them can't be read nobody knows
/// what is in it, so that is a problem and not an empty answer.
fn in_folder(place: Place) -> Result<BTreeSet<u8>> {
    let songs = deck_files::names(place, Saved::Song).into_iter();
    let songs = songs.map(|name| Ok(deck_files::look_at_song(place, &name)?.synths_used()));
    let loops = deck_files::names(place, Saved::Loop).into_iter();
    let loops = loops.map(|name| Ok(deck_files::look_at_loop(place, &name)?.1.synths_used()));
    let kits = kits::names(place).into_iter();
    let kits = kits.map(|name| in_kit(place, &name));
    let sounds = sounds::list(place).into_iter().map(|kept| {
        let part = kept.part.ok_or("a kept sound can't be read")?;
        Ok(BTreeSet::from([part.sound]))
    });
    let all: Result<Vec<_>> = songs.chain(loops).chain(kits).chain(sounds).collect();
    Ok(all?.into_iter().flatten().collect())
}

impl App {
    /// The synths that are in anything somebody kept, or in the song that is open.
    pub fn synths_used_in(&self, place: Place) -> Result<BTreeSet<u8>> {
        let open = self.look(Recorder::to_save).synths_used();
        Ok(in_folder(place)?.into_iter().chain(open).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Window;
    use deck_core::{Change, Layer, Note, Part, STEP};
    use deck_files::kits::Kit;
    use serde::Serialize;

    struct Nobody;

    impl Window for Nobody {
        fn tell(&self, _: &str, _: impl Serialize + Clone) {}
    }

    const BEEPBOX: u8 = 54;
    const CHIP: u8 = 51;
    const WIND: u8 = 17;
    const BIG_MONO: u8 = 49;

    fn with(sound: u8) -> Part {
        let [first, ..] = first_parts();
        Part { sound, ..first }
    }

    fn song_on(pad: usize, sound: u8) -> Song {
        let mut song = Song::default();
        song.parts[pad] = with(sound);
        song
    }

    #[test]
    fn a_new_deck_uses_nothing() {
        let folder = tempfile::tempdir().unwrap();
        let app = App::quiet_in(folder.path());
        assert_eq!(
            app.synths_used_in(folder.path().into()).unwrap(),
            BTreeSet::new()
        );
    }

    #[test]
    fn what_is_in_a_song_a_loop_a_kit_or_a_kept_sound_is_used() {
        let folder = tempfile::tempdir().unwrap();
        let place: Place = folder.path().into();
        let app = App::quiet_in(folder.path());
        let note = Note {
            at: 0,
            length: STEP,
            part: 0,
            note: 60,
            velocity: 0.8,
            voice: with(BEEPBOX),
            extra: deck_core::Extra::default(),
        };
        let layer = Layer {
            notes: vec![note],
            ..Layer::default()
        };
        let song = Song {
            layers: vec![layer],
            ..Song::default()
        };
        deck_files::save(place, "song-1766000000", &song).unwrap();
        deck_files::save_loop(place, "Loop".into(), &song_on(2, CHIP)).unwrap();
        kits::keep(place, "Kit", &Kit::of(&song_on(3, WIND)), false).unwrap();
        app.dress(&[(0, with(BIG_MONO))], &Nobody).unwrap();
        let all = BTreeSet::from([WIND, BIG_MONO, CHIP, BEEPBOX]);
        assert_eq!(app.synths_used_in(place).unwrap(), all);
        // Now only the kept sound has it.
        app.keep_sound_in(place, 0, "Mine").unwrap();
        app.dress(&[(0, first_parts()[0])], &Nobody).unwrap();
        assert_eq!(app.synths_used_in(place).unwrap(), all);
    }

    #[test]
    fn a_pad_as_it_comes_is_used_once_the_beat_plays_it() {
        let [_, kick, ..] = first_parts();
        let step = Change::Step {
            part: 1,
            step: 0,
            note: Some(33),
        };
        let song = Song::default().changed(step);
        assert_eq!(song.synths_used(), BTreeSet::from([kick.sound]));
        let between = Change::Hit {
            part: 1,
            at: 160,
            note: Some(33),
        };
        let song = Song::default().changed(between);
        assert_eq!(song.synths_used(), BTreeSet::from([kick.sound]));
    }

    #[test]
    fn a_file_that_can_not_be_read_is_a_problem_and_not_an_empty_answer() {
        for name in [
            "song-1766000000.json",
            "loop-1766000000.json",
            "sound-7.json",
        ] {
            let folder = tempfile::tempdir().unwrap();
            std::fs::write(folder.path().join(name), "{ half").unwrap();
            let app = App::quiet_in(folder.path());
            assert!(app.synths_used_in(folder.path().into()).is_err(), "{name}");
        }
    }
}
