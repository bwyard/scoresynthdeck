# deck-recorder

What somebody plays goes into the song, and undo takes it out again.

It has no screen, no disk and no sound. Whoever uses it says what was played and where the song was. So a mouse, a MIDI
keyboard, a pedal and the buttons of the deck are all the same to it.

## Recorder

Holds the song and what is being recorded into it. Every step gives the next one back, and the one before stays as it
was.

```rust
use deck_core::{Event, STEP};
use deck_recorder::Recorder;

let key = Event::NoteOn { part: 0, note: 60, velocity: 0.8 };
let recorder = Recorder::default()
    .started()
    .heard(Some(0), key)
    .heard(Some(2 * STEP), Event::NoteOff { part: 0, note: 60 })
    .finished(Some(4 * STEP));
assert_eq!(recorder.song().layers[0].notes.len(), 1);
assert!(recorder.undone().song().is_empty());
```

| File in `src/recorder` | What is in it |
|---|---|
| `edit.rs` | changes that somebody makes by hand |
| `recording.rs` | a recording from its begin to its end |
| `hearing.rs` | notes, holds and a hand on the theremin |
| `turning.rs` | knobs that are turned while it records |
| `undo.rs` | what undo goes back to |

## Keeper

Holds the recorder for the app, and every song that the sound thread may still have, so that the sound thread never has
to free one. It also knows the song from before somebody began to play live, and what is only tried.
