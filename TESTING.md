# Testing

## What can hurt somebody

How likely and how bad go from 1 to 3. The highest product comes first. "Not covered" is a gap, not a plan.

| What goes wrong | Likely | Bad | Covered by | Not covered |
|---|---|---|---|---|
| A song is lost or damaged | 2 | 3 | Files: `files.rs`, `app.rs` | Full disk, no permission, a file that another program holds, a power cut between two steps, and whether anybody is told |
| A note hangs | 3 | 2 | Notes: `hold.rs`, `hands.rs`; the end of every sound: `playing.rs` | A keyboard that is pulled out while a key is down |
| The sound is gone and nobody says so | 3 | 2 | No sound at the start: `app.rs`, the window tests | A speaker that is pulled out while it plays |
| A sudden loud sound | 2 | 3 | Nothing goes above full: `playing.rs`, `effects.rs`, `volume.rs` | Damaged settings that lose the volume, old keys that all sound when a speaker comes back |
| It crackles | 2 | 2 | Clicks and jumps: `playing.rs`, `volume.rs`, `effects.rs`; two cores give the same: `second_core.rs` | Whether the sound thread makes memory or waits, how fast it is, a real sound card |
| Wrong pitch or time | 2 | 2 | `sounds.rs`, `playing.rs`, `sections.rs`, the real app on Linux | Whether a whole song still sounds as before |
| The app freezes or stops | 1 | 3 | Lints that forbid a panic | Rubbish in a song, in the settings or from a MIDI device, a sound helper that dies |
| The window shows something else than the deck does | 2 | 2 | The types come from the Rust code; the real app on Linux | Whether the pretend deck of the window tests does what the real one does |
| The microphone listens without being asked | 1 | 3 | Only a button opens it: `app-recording.test.ts`, `app-settings.test.ts`, `app.rs` | Another program can't tell; the real app never opens one in a test |
| An update fails | 1 | 3 | Songs from every older version open: `files.rs` | There is no installer yet, so neither is a test for one |

## All tests

`pnpm check` runs lint, types and these tests:

| What | Where |
|---|---|
| The window, with a pretend deck | `ui/src/App.test.ts` |
| Accessibility mistakes on every page, found by axe | `ui/src/a11y.test.ts` |
| The list of steps, and changing one note | `ui/src/app-steps.test.ts`, `ui/src/listing.test.ts`, `crates/deck-core/tests/notes.rs` |
| Writing with the keys, playing from a step, many lines at once, finer steps | `ui/src/app-steps-more.test.ts`, `crates/deck-core/tests/spans.rs` |
| Note names, song changes, arrows and OK | `ui/src/pure.test.ts`, `ui/src/steer.test.ts` |
| Everything fits on the handheld, with each of the three screens | `ui/src/device/*.test.ts` |
| Drawing, easier playing, effects, Shape and Move | the test with that name in `ui/src` |
| The instrument: every sound is heard, notes start in time, nothing gets too loud | `crates/deck-core/tests` |
| Every key plays its own note, and the sliders do what their words say | `crates/deck-core/tests/sounds.rs` |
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

It saves and opens a song, and checks that all text fits, with each of the three screens too. It uses a screen and a sound card that are not real, and never a microphone. It
only runs on Linux, and needs
`tauri-driver` and the packages that `.github/workflows/ci.yml` installs. After a change in `real-app` only,
`pnpm vitest run --root real-app` is enough.

The Rust tests also write the types in `ui/src/types`. Change those in the Rust code.

- The firmware builds with `cargo build --release` in `firmware/panel` (needs
  `rustup target add thumbv6m-none-eabi`). Its test on a simulated Pico is started by hand:
  see `firmware/panel/simulate`
- `cargo run --release --example speed -p deck-core` measures how much time the sound takes

Not tested: a real sound card on Linux, a MIDI keyboard or any other MIDI device, a real Pi, Pico or screen.
