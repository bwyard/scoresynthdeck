# Synth deck

A handheld for playing with sounds and making music. For now it is a demo that runs in a window on a PC.

| Part | What it is |
|---|---|
| `crates/deck-core` | The instrument: sounds, beats, layers, songs. Knows nothing about screens or systems |
| `crates/deck-panel` | What the keys, pads, knobs and buttons send, as MIDI |
| `crates/deck-sim` | The app: sound card, MIDI keyboards, saved songs and the window |
| `ui` | What is on the screen (Svelte) |
| `firmware/panel` | The program for the Pico that reads the keys, pads, knobs and buttons |
| `docs/hardware.md` | Wiring and open questions |

## Run it
- `pnpm install`, then `pnpm start` while working on it, or `pnpm tauri build --no-bundle` for the app
- Linux needs `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `libasound2-dev` and `librsvg2-dev` to build
- `SYNTH_DECK_DEVICE=1` shows it as on the deck itself: full screen, without the keys, pads and piano
- `SYNTH_DECK_FOLDER` changes where songs are saved. Otherwise that is `Music/Synth Deck`

## Check it
- `cargo test --workspace` and `cargo clippy --workspace --all-targets`
- `pnpm build` checks the window
- In `firmware/panel`: `cargo build --release`. Needs `rustup target add thumbv6m-none-eabi`

The sounds come from [mi-plaits-dsp](https://github.com/sourcebox/mi-plaits-dsp-rs) (MIT), a Rust version
of Plaits by Mutable Instruments.
