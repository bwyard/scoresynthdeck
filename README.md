# Synth deck

A handheld for playing with sounds and making music. Today it is an app for Windows and Linux. The handheld
itself is [a plan](docs/hardware.md). What comes next is in the [roadmap](docs/roadmap.md), and what it builds on is in the [references](docs/references.md).

## Run it
- `pnpm install`, then `pnpm start`, or `pnpm tauri build --no-bundle` for the app
- Linux needs `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `libasound2-dev` and `librsvg2-dev`
- **Help** in the app, or F1, explains every part and shows it step by step on the deck. How a sound gets from a key to the speakers is in [the mixer](docs/mixer.md)
- `SYNTH_DECK_DEVICE=1` shows only the handheld's screen
- `SYNTH_DECK_FOLDER` changes where songs are saved, with the [samples](docs/sampler.md) and drum kits they use, the sounds you kept, and the list of songs for a show (`show.json`). Otherwise that is `Music/Synth Deck`. Each song is [one file with all its sounds](crates/deck-files/README.md#the-song-file)
- `SYNTH_DECK_PANEL` is a file or device whose bytes are heard as MIDI from the deck's own buttons, for tests on Linux

## Versions
- Finished work goes into `dev` by a pull request of its own. That releases nothing
- For a release, `dev` goes into `main`. Then somebody starts the workflow Release, which opens a pull request with the version that was picked and its notes. Merging that one makes the release
- The notes come from the commit messages (`feat:` and `fix:`), so write those for somebody who plays, not for a programmer
- The app shows them under **Settings, What's new**

## Where things are
| Part | What it is |
|---|---|
| `crates/deck-core` | The instrument: sounds, beats, layers, and songs with their parts |
| `crates/deck-sounds` | What a sound says about itself: its name, what it is, and what its knobs do |
| `crates/deck-synths` | The synths of our own: Big mono, Warm poly, Pocket chip, Little mono, Royal poly, BeepBox FM, and four that the instrument does not play yet |
| `crates/deck-models` | Models of real instruments: sitar, mandolin, whistle, bottle, saxophone and shakers |
| `crates/deck-panel` | What the keys, pads, knobs and buttons send, as MIDI |
| `crates/deck-clock` | Playing in time with other devices, with a MIDI clock: the maths, without any device |
| `crates/deck-files` | Songs, kits, samples, shows and sound files on the disk |
| `crates/deck-recorder` | What is played goes into the song, with undo: no screen, no disk, no sound |
| `crates/deck-controls` | What each button, knob, pad and pedal does: one list of actions, and who has which job |
| `crates/deck-sim` | The app: sound card, MIDI keyboards, the beat it shares with other MIDI devices, files and the window |
| `ui` | What is on the screen (Svelte) |
| `firmware/panel` | The program for the Pico. Only tried on a simulated one |
| `case` | `pnpm case` makes 3D models and drawings of three designs from the sizes in `ui/src/device`, `case/make.ts` the solid files and pictures |

The app has two front pages, and both use the same screen:

| Folder in `ui/src` | What is in it |
|---|---|
| `arcana/pc`, `sigils/pc` | Only for the computer: pads, piano, sliders and buttons to click |
| `arcana/deck` | The screen of the deck. The computer shows it too |
| `sparks`, `glyphs`, `sigils`, `arcana` | Shared parts, from small to large. Each is made of smaller ones |

The linter stops the deck from using anything that is only for the computer.

`pnpm check` runs all checks. See [TESTING.md](TESTING.md).

## Licence
[Apache License 2.0](LICENSE), copyright 2026 AvaPink ([NOTICE](NOTICE)). The sounds come from
[mi-plaits-dsp](https://github.com/sourcebox/mi-plaits-dsp-rs) (MIT) by Oliver Rockstedt ([our copy has two changes](vendor/README.md)), a Rust version of
[Plaits](https://github.com/pichenettes/eurorack) (MIT) by Emilie Gillet of Mutable Instruments, from [Score](https://github.com/bwyard/score-engine) (Apache-2.0), and from our own
`crates/deck-synths`, made from [papers and measurements](docs/references.md). The settings of some of
them were worked out from [BeepBox](https://github.com/johnnesky/beepbox)
(MIT), copyright 2012-2024 John Nesky and contributing authors ([what was taken](docs/beepbox.md)). BeepBox FM
has 91 of its sounds, and how they are made was adapted from its code. `crates/deck-models` was adapted from the
[Synthesis ToolKit](https://github.com/thestk/stk), copyright 1995-2023 Perry R. Cook and Gary P. Scavone
([its licence](crates/deck-models/LICENSE-STK)). The app
lists the licences under "Licences", and the deck under Settings. After changing a package, run
`pnpm licences` (needs Bun and `cargo-about`).
