# deck-files

Songs, kits, samples, shows and sound files on the disk.

Nothing is lost here. A file is written beside the old one, and takes its place when it is whole. What can't be read is
moved out of the way and says why. Songs of every older version open.

```rust
use deck_core::Song;
use deck_files::{Saved, look_at_song, names, new_name, save};

# fn main() -> deck_files::Result<()> {
let folder = tempfile::tempdir()?;
let place = folder.path();
let name = new_name(place, Saved::Song)?;
save(place, &name, &Song::default())?;
assert_eq!(names(place, Saved::Song), [name.clone()]);
assert_eq!(look_at_song(place.into(), &name)?, Song::default());
# Ok(())
# }
```

| File in `src` | What is in it |
|---|---|
| `disk.rs` | a folder on a disk, and how a file is written without losing the old one |
| `saved.rs` | the small files in the folder: their names, their kinds and the head of each |
| `songs.rs` | songs and kept loops |
| `recordings.rs` | what the microphone heard |
| `export.rs` | a song as a sound file |
| `kits.rs` | drum kits |
| `samples.rs` | the samples that are kept beside the songs, and how one is found again |
| `shows.rs` | the songs of a show and their order |
| `sound_file.rs`, `wav.rs` | reading WAV, MP3, FLAC and AIFF files that somebody opens |
| `pretend.rs` | a disk in memory that can fail at any step or lose its power. Only for tests, with the feature `pretend` |

It knows no window and no sound thread. Which kept loops and sounds are shown, and what is wrong with them, is up to the
app.
