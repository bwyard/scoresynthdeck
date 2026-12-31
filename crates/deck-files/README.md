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
| `notes.rs` | the notes and settings of a song as text, and the number of its format |
| `working.rs` | the song that is being made |
| `opening.rs`, `saving.rs` | the songs in the list |
| `sounds_beside.rs` | the sounds in the folder that a song uses |
| `sentences.rs` | what somebody reads about missing sounds |
| `loops.rs` | kept loops |
| `older.rs` | songs of older versions, and how each becomes one file |
| `song_file.rs`, `song_file/` | a song with all its sounds in one file |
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
| `mimetype` | one line that says what this is. It is written first, and read wherever it is | the file is refused |
| `song.json` | the notes and settings, packed | the song is lost |
| `recordings/<number>.wav` | what the microphone heard | that layer is silent, and it says so |
| `samples/<number>.<ending>` | each sample, byte for byte as it came in | its notes are silent, and it says so |
| `about.json` | the front page for lists: name, tempo, length, parts, synths, sounds, and which of them are missing or damaged | it is made again |
| `read me.txt` | the same in plain words, for whoever opens the zip | nothing |

- The front page is written after the sounds, because only then it is known what is missing. It is read alone all the same
- `write_new` never takes the place of another song. `write_over` does, and what only the old file has comes along: sounds
  that nobody else has, also damaged ones, and files that this app does not know. A file that can't be read, or is from a
  newer app, stays
- `Opened::has_unknown` says that something in the file is not known here. Such a song is saved as a new one beside it.
  So is one whose file is damaged or from a newer app by now, and a message says why
- A power cut can leave a file that ends in `.new`. At the next start it goes when the song has a whole file, and becomes
  the song when it is whole itself. Otherwise it stays, and the next save under that name writes over it
- All samples of a song share one limit of the memory. What does not fit is silent and says so, and stays in the file. A
  recording counts only with what it grows when it is unpacked, so what the app recorded always fits
- `FORMAT` goes up with every change to what is in a file. A newer file is refused, and still says its name, tempo and length
- A new file is written beside the old one, opened again and compared. Only then it takes the place of the old one
- Nothing in a file is ever written to the disk under a name that the file gives

## In the folder

| File | What |
|---|---|
| `song-<number>.synthdeck` | a saved song. It is written by saving, exporting, going to another song and closing, and only when something changed |
| `working.json` | the song that is being made, every two seconds, without its sounds. At the next start it is there again, and a saved song gets what its file did not have yet |
| `microphone-<number>.wav` | what the microphone heard, written once and right away |
| `samples` | every sample that was used, for all songs. Those of a song from somebody else are copied there, and are not in the list |
| `Older songs` | the notes of songs from older versions, after they became one file. Nothing in it is used |

- A sound comes from the song's own file first, then from the folder. A sample that another program changed gets a new
  number and goes into the file as it is now
- A song of an older version (`song-<number>.json`) gets its new file under another name. That is opened again and
  compared, notes and every byte of the sounds. Then it gets its name, and only then the old file moves. After a stop in
  between it goes on at the next start. What can't be read stays where it is, and a message names it
- Before that, a file of 200 MB is written and removed again afterwards, so new recordings still have room. When it or a
  song does not fit, the rest of the songs stay as they are until the next start, and a message says how much is needed
- To go back to an older version, move the songs from `Older songs` to the folder above it
- An older version that is started later sees no songs, and begins with an empty one. It writes `current.json` and
  `song-<number>.json`, never `working.json` or a file of this version. What it saved comes over at the next start. When
  its song has the name of another one, it gets the next free number, and both are in the list

It knows no window and no sound thread. Which kept loops and sounds are shown, and what is wrong with them, is up to the
app.
