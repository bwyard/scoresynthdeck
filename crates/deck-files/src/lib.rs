//! Songs, kits, samples, shows and sound files on the disk.
//!
//! A song is never lost: a file is written beside the old one and takes its place when it is whole. What can't be read is
//! moved out of the way, and says why.

#![allow(
    clippy::disallowed_types,
    clippy::disallowed_methods,
    clippy::disallowed_macros,
    reason = "nothing here runs on the sound thread"
)]

pub mod disk;
mod export;
pub mod kits;
mod loops;
mod notes;
mod older;
mod opening;
#[cfg(any(test, feature = "pretend"))]
pub mod pretend;
mod recordings;
pub mod samples;
mod saved;
mod saving;
mod sentences;
pub mod shows;
pub mod song_file;
pub mod sound_file;
mod sounds_beside;
#[cfg(test)]
mod tests;
pub mod wav;
mod working;

pub use export::{check_length, save_sound, sound_of, write_sound};
pub use loops::{look_at_loop, open_loop, save_loop};
#[cfg(any(test, feature = "pretend"))]
pub use older::save_as_before;
pub use older::{
    CameOver, FOLDER as OLDER_SONGS, Older, ROOM, bring_all_over, older_songs, put_current_away,
};
#[cfg(any(test, feature = "pretend"))]
pub use opening::open;
pub use opening::{OpenedSong, look_at_song, open_beside, open_for_show};
pub use recordings::has_recordings;
pub use saved::{
    Result, Saved, TOO_NEW, check, folder, free_file, names, new_name, read_page, throw, title_of,
    write_text,
};
pub use saving::{SavedSong, save, save_beside, tidy};
pub use sentences::joined;
pub use sounds_beside::keep_samples;
pub use working::{Last, has_kept, has_only_current, keep, kept, set_aside};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
