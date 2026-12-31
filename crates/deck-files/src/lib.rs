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
#[cfg(any(test, feature = "pretend"))]
pub mod pretend;
mod recordings;
pub mod samples;
mod saved;
pub mod shows;
pub mod song_file;
mod songs;
pub mod sound_file;
#[cfg(test)]
mod tests;
pub mod wav;

pub use export::{check_length, save_sound, sound_of, write_sound};
pub use recordings::{has_recordings, silent};
pub use saved::{
    Result, Saved, TOO_NEW, check, folder, free_file, names, new_name, read_page, throw, title_of,
    write_text,
};
#[cfg(any(test, feature = "pretend"))]
pub use songs::open;
pub use songs::{
    has_kept, keep, kept, look_at_loop, look_at_song, open_beside, open_loop, save, save_loop,
    set_aside,
};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
