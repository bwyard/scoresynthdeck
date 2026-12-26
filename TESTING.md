# Testing

`pnpm check` runs lint, types and these tests:

| What | Where |
|---|---|
| The window, with a pretend deck | `ui/src/App.test.ts` |
| Note names, song changes, arrows and OK | `ui/src/pure.test.ts`, `ui/src/steer.test.ts` |
| Everything fits on the handheld | `ui/src/device/device.test.ts` |
| The instrument: every sound is heard, notes start in time, nothing gets too loud | `crates/deck-core/tests` |
| Every key plays its own note, and the sliders do what their words say | `crates/deck-core/tests/sounds.rs` |
| Files, recording, MIDI | inside the files in `crates` |

The Rust tests also write the types in `ui/src/types`. Change those in the Rust code.

- The firmware builds with `cargo build --release` in `firmware/panel` (needs
  `rustup target add thumbv6m-none-eabi`). Its test on a simulated Pico is started by hand:
  see `firmware/panel/simulate`
- `cargo run --release --example speed -p deck-core` measures how much time the sound takes

Not tested: sound on Linux, a MIDI keyboard, a real Pi, Pico or screen.
