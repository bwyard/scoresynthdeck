# Synth deck

A handheld for playing with sounds and making music. For now it is a demo that runs in a window on a PC.

| Part | What it is |
|---|---|
| `crates/deck-core` | The instrument: sounds, beats, layers, songs. Knows nothing about screens or systems |
| `crates/deck-panel` | What the keys, pads, knobs and buttons send, as MIDI |
| `crates/deck-sim` | The app: sound card, MIDI keyboards, saved songs and the window |
| `ui` | What is on the screen (Svelte) |
| `firmware/panel` | The program for the Pico that reads the keys, pads, knobs and buttons |
| `ui/src/device` | The size and place of everything on the real deck, and a check that it fits |
| `case` | Turns those sizes into a 3D model and a print at real size |
| `docs/hardware.md` | Wiring and open questions |

## Run it
- `pnpm install`, then `pnpm start` while working on it, or `pnpm tauri build --no-bundle` for the app
- Linux needs `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `libasound2-dev` and `librsvg2-dev` to build
- `SYNTH_DECK_DEVICE=1` shows it as on the deck itself: full screen, without the keys, pads and piano
- `SYNTH_DECK_FOLDER` changes where songs are saved. Otherwise that is `Music/Synth Deck`

## Check it
- `pnpm check` does everything: lint, types, the tests of the window and the tests of the Rust code
- The Rust tests also write the types in `ui/src/types`. Change them in the Rust code, never there
- In `firmware/panel`: `cargo build --release`. Needs `rustup target add thumbv6m-none-eabi`

## The case
`pnpm case` writes `case/out/deck.scad` (open it with OpenSCAD) and `case/out/paper.html` (print it at 100%).
It also says how thick the case gets and whether two parts want the same place. Most sizes are still guesses,
marked `guess` in `ui/src/device/measurements.ts`. "See the real deck" in the app uses the same sizes.

The sounds come from [mi-plaits-dsp](https://github.com/sourcebox/mi-plaits-dsp-rs) (MIT), a Rust version
of Plaits by Mutable Instruments.
