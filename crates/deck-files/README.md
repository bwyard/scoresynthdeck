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
| `song_file.rs`, `song_file/` | a song with all its sounds in one file. The app does not use it yet |
| `recordings.rs` | what the microphone heard |
| `export.rs` | a song as a sound file |
| `kits.rs` | drum kits |
| `samples.rs` | the samples that are kept beside the songs, and how one is found again |
| `shows.rs` | the songs of a show and their order |
| `sound_file.rs`, `wav.rs` | reading WAV, MP3, FLAC and AIFF files that somebody opens |
| `pretend.rs` | a disk in memory that can fail at any step or lose its power. Only for tests, with the feature `pretend` |

## The song file

A zip with fixed names inside. Its ending is only for people: a file is known by what is in it.

| Name in the file | What | When it is gone |
|---|---|---|
| `mimetype` | one line that says what this is, always first | the file is refused |
| `song.json` | the notes and settings, packed | the song is lost |
| `recordings/<number>.wav` | what the microphone heard | that layer is silent, and it says so |
| `samples/<number>.<ending>` | each sample, byte for byte as it came in | its notes are silent, and it says so |
| `about.json` | the front page for lists: name, tempo, length, parts, synths, sounds and what is missing | it is made again |
| `read me.txt` | the same in plain words, for whoever opens the zip | nothing |

- The front page is written after the sounds, because only then it is known what is missing. It is read alone all the same
- `FORMAT` goes up with every change to what is in a file. A newer file is refused, and still says its name, tempo and length
- A new file is written beside the old one, opened again and compared. Only then it takes the place of the old one
- Nothing in a file is ever written to the disk under a name that the file gives

It knows no window and no sound thread. Which kept loops and sounds are shown, and what is wrong with them, is up to the
app.
