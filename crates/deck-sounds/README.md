# deck-sounds

What a sound says about itself: its name, what it is, what its knobs do, and where they are at first.

Every sound is described with this, whichever crate makes it. So a screen, a knob of the deck and a MIDI keyboard can
show and turn any of them without knowing how it is made. It is data only: it makes no sound and knows no screen.

```rust
use deck_sounds::{Sound, between, picks, place_of};

const BUZZ: Sound = Sound {
    name: "Buzz",
    about: "One wave, as sharp as somebody wants it.",
    dials: &[
        picks("Wave", &["Saw", "Square", "Triangle"]),
        between("Brightness", "Dark", "Bright"),
    ],
    knobs: [0.5, 0.7, 0.0, 0.0],
    fades: false,
};

let [wave, brightness] = BUZZ.dials else { unreachable!() };
let waves = wave.choices();
assert_eq!(waves[place_of(BUZZ.knobs[0], waves.len())].name, "Square");
assert_eq!(brightness.ends, ["Dark", "Bright"]);
```

| File | What is in it |
|---|---|
| `sound.rs` | a sound: its name, what it is, its knobs |
| `dial.rs` | what one knob does: its name, its two ends or its list |
| `place.rs` | which one of a list a knob is at, and where on the knob each one is |
