# Testing

`pnpm check` runs lint, types and these tests:

| What | Where |
|---|---|
| The window, with a pretend deck | `ui/src/App.test.ts` |
| Accessibility mistakes on every page, found by axe | `ui/src/a11y.test.ts` |
| The list of steps, and changing one note | `ui/src/app-steps.test.ts`, `ui/src/listing.test.ts`, `crates/deck-core/tests/notes.rs` |
| Writing with the keys, playing from a step, many lines at once, finer steps | `ui/src/app-steps-more.test.ts`, `crates/deck-core/tests/spans.rs` |
| How loud each layer and the beat are, and taking a layer out | `ui/src/layering.test.ts`, `crates/deck-core/tests/levels.rs` |
| A part that is different in one place: what is changed here stays here, the rest goes along, and the way back | `ui/src/only-here.test.ts`, `crates/deck-core/tests/only_here.rs`, inside `crates/deck-sim/src/recorder.rs` |
| Layers of different length: a round sounds as if it were written out, nothing is lost and a voice does not click | `ui/src/rounds.test.ts`, `crates/deck-core/tests/rounds.rs` |
| A loop that is kept for other songs: its own sounds, its length, the speed, hearing it first, throwing it away, a file that is damaged or gone | `ui/src/keeping.test.ts`, `crates/deck-core/tests/kept.rs`, inside `crates/deck-sim/src/loops.rs` |
| A sound file for every layer: all equally long, nothing lost or twice, what is off is named, stopping | `ui/src/apart.test.ts`, `crates/deck-core/tests/stems.rs`, inside `crates/deck-sim/src/apart.rs` |
| Note names, song changes, arrows and OK | `ui/src/pure.test.ts`, `ui/src/steer.test.ts` |
| Everything fits on the handheld, with each of the three screens | `ui/src/device/*.test.ts` |
| Drawing, easier playing, effects, Shape and Move | the test with that name in `ui/src` |
| The instrument: every sound is heard, notes start in time, nothing gets too loud | `crates/deck-core/tests` |
| Every key plays its own note, and the sliders do what their words say | `crates/deck-core/tests/sounds.rs` |
| Our own synths are in tune within 2 cents, without false tones, as loud on every octave, and hold for a minute at every end of their sliders | `crates/deck-synths/tests/proof.rs` |
| The filters of our own synths follow their formula: within 0.5 dB up to 3 kHz, and how much less exactly up to 10 kHz | inside `crates/deck-synths/src/ladder.rs` and `chip.rs` |
| Our own synths are as loud as the others, and one that plays a note at a time slides and goes back to the key below | `crates/deck-core/tests/own.rs` |
| How a part ends: silence, rise and fade | `crates/deck-core/tests/endings.rs`, `ui/src/ending.test.ts` |
| Fills: layers and beats in only the last bar, or in all others | `crates/deck-core/tests/fills.rs` |
| Hearing the change from one part to the next | `crates/deck-core/tests/around.rs`, `ui/src/app-build.test.ts` |
| Files, recording, MIDI | inside the files in `crates` |
| Jobs for MIDI knobs and pedals, with made-up messages | `crates/deck-sim/src/jobs.rs`, `ui/src/app-midi.test.ts` |

`pnpm test` also measures how much of `ui/src` the tests use, and fails when that gets less than the numbers
in `ui/vite.config.ts`. Axe does not look at colours.

`pnpm test:app` builds the real app and presses its buttons, both in the window and with only the deck's
screen. It listens to what is played:

- whether the theremin is in tune, also when it is recorded or drawn
- which notes a scale, a chord and an arpeggio play
- whether the volume of everything makes it softer and silent, and stays when a new song begins
- whether a note that is changed follows the group of its layer and the volume
- whether echo and reverb are heard and end, and whether Move moves the pitch
- whether a note in the list of steps is heard when it is added, changed or gone to

It makes a whole song from empty to sound file with only the page **Notes**, and another one with **Build**. That one
has a layer that goes round every bar and is silent in one place only, a silence, a rise, a fade and a fill. It listens to both files, and to those of
every layer, and puts a loop of it in a song with another speed. A song with two of our own synths, one in a loop
of one bar, is saved and opened again, and its sound file must stay the same to the last byte. It saves
and opens a song, and checks that all text fits, with each of the three screens too. It uses a screen and a sound card that are not real, and never a microphone. It
only runs on Linux, and needs
`tauri-driver` and the packages that `.github/workflows/ci.yml` installs. After a change in `real-app` only,
`pnpm vitest run --root real-app` is enough.

The Rust tests also write the types in `ui/src/types`. Change those in the Rust code.

- The firmware builds with `cargo build --release` in `firmware/panel` (needs
  `rustup target add thumbv6m-none-eabi`). Its test on a simulated Pico is started by hand:
  see `firmware/panel/simulate`
- `cargo run --release --example speed -p deck-core` measures how much time the sound takes

Not tested: a real sound card on Linux, a MIDI keyboard or any other MIDI device, a real Pi, Pico or screen.
