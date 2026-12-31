# deck-song

The song as data, and what can be changed in it. It makes no sound.

It knows no screen, no disk, no MIDI, no clock and no operating system. So the window, the files and the deck itself all
mean the same thing with a step, a scale or a slider of the mixer.

```rust
use deck_song::{BAR, Grid, HowFar, NoteLength, Pull, STEP, Swing};

// A note that was played a little late goes to its step.
let pull = Pull {
    grid: Grid { length: NoteLength::Sixteenth, triplet: false },
    how_far: HowFar::FULLY,
};
assert_eq!(pull.moved(4 * STEP + 30), 4 * STEP);

// With all of its swing the second step is heard later than it is written. The next bar begins as before.
let swing = Swing::new(1.0).unwrap_or_default();
assert_eq!(swing.heard(STEP as f64), 320.0);
assert_eq!(swing.heard(BAR as f64), BAR as f64);
```

| File in `src` | What is in it |
|---|---|
| `time.rs` | ticks: a step, a beat and a bar |
| `parts.rs` | who plays: the keys and the pads |
| `easy.rs` | help for the keys: only notes that fit, chords, strumming, arpeggios |
| `grid.rs`, `pull.rs`, `swing.rs` | where a note falls, and how it gets there |
| `hits.rs`, `extra.rs` | notes of the beat between its steps, and notes that play only sometimes |
| `line.rs`, `take.rs` | what the theremin plays, and what the microphone heard |
| `when.rs`, `ending.rs`, `section_name.rs` | in which bars something is heard, how a place ends, and what a part is called |
| `mix.rs`, `strip.rs`, `mixer.rs` | the groups, where each sound is and how loud, and what the mixer does to all of it |
| `effects.rs`, `shape.rs`, `movement.rs` | the settings of echo and reverb, of how a sound starts and fades, and of how it moves |

What names a sound is not here yet: `Part`, `Note`, `Layer` and `Song` are still in `deck-core`. See
[docs/crates.md](../../docs/crates.md). `deck-core` gives all of this to others too, under the same names.
