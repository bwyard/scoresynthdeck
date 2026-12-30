# deck-dials

What a knob does, in plain words, and what it picks from.

Every sound describes its knobs with this, whichever crate makes the sound. So a screen, a knob of the deck and a MIDI
keyboard can all show and turn any of them without knowing the sound. It is data only: it makes no sound and knows no
screen.

```rust
use deck_dials::{Dial, between, picks, place_of};

const BRIGHTNESS: Dial = between("Brightness", "Dark", "Bright");
const WAVE: Dial = picks("Wave", &["Saw", "Square", "Triangle"]);

assert_eq!(BRIGHTNESS.ends, ["Dark", "Bright"]);
assert!(!BRIGHTNESS.is_list());

let waves = WAVE.choices();
assert_eq!(waves[place_of(0.5, waves.len())].name, "Square");
```

| File | What is in it |
|---|---|
| `dial.rs` | a knob: its name, its two ends or its list |
| `place.rs` | which one of a list a knob is at, and where on the knob each one is |
