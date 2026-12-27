# Boards

Our own boards as code. Each board is a folder, and all of them use the same kit.

| Folder | What |
|---|---|
| `audio/` | **The audio board.** What it has to do is in [audio-board.md](../docs/audio-board.md), and why it is made like this in [audio-board-why.md](../docs/audio-board-why.md), with a picture |
| `kit/` | What every board needs. It knows none of them, and a test (`kit/kit.test.ts`) keeps it like that |

## One command

`pnpm board` in the folder above, or `bun kit/all.ts` here. For each board it writes the KiCad project twice, has KiCad check the drawing and the
board, compares every connection with the code, runs the test bench, fills the tables in the documents, and runs the tests. About three minutes.

- `bun kit/all.ts audio`: only that board
- `--no-bench`: without the models of the makers
- `--kicad`: only what needs KiCad

It needs [KiCad 10.0](https://www.kicad.org/download), with `KICAD_CLI` set to its `kicad-cli`. The bench also needs `SPICE_MODELS`, see
[its page](../docs/audio-board-bench.md#do-it-again). When one of them is missing or another version, it says so before it starts.

The project, the circuit as PDF, the list of parts and pictures of the board are then in `board/out/<board>/kicad`.

## The kit

| File | What |
|---|---|
| `board.ts` | What the kit has to know about a board: size, parts, pages of the drawing, wires |
| `parts.ts`, `small-parts.ts` | Contacts and pads of each part, with its data sheet |
| `item.ts` | Helpers: a part with its place |
| `kicad/` | Writes the KiCad project: the drawing, the board, and an own library |
| `check.ts` | Has KiCad check it, and compares code, circuit, board and KiCad's own footprints |
| `board-tests.ts` | What has to be right on every board: contacts, room, marks, names |
| `bench/` | The test bench: gives circuits to ngspice, reads the curves, and draws them. Models of the parts, each compared with its data sheet |
| `picture.ts`, `documents.ts` | A picture of the board, and tables for the documents |
| `tools.ts` | Finds KiCad and the models, and says what is wrong with them |
| `all.ts` | The one command |

## The audio board

| File | What |
|---|---|
| `board.ts` | All of it together, for the kit |
| `converter.ts` | **The converter board**: its size, and all groups together |
| `plugs.ts`, `converters.ts`, `outputs.ts`, `modules.ts`, `supplies.ts` | The groups: every part, what it is connected to, and its place |
| `pages.ts` | The 13 pages of the drawing |
| `limits.ts`, `power.ts` | The sums: sound, protection, supplies, heat. The tests fail when a margin is gone |
| `together.ts` | Which sources can be recorded at the same time |
| `cable.ts` | The cable to the Pi |
| `bench.ts`, `bench/` | The virtual test bench, see [its page](../docs/audio-board-bench.md) |
| `documents.ts` | The tables and the picture in the documents |

**The circuit is complete and all parts have a place. The wires are not drawn.** What comes next is in [The next step](../docs/audio-board.md#the-next-step).

KiCad finds nothing in the circuit. On the board it only finds `unconnected_items`: the wires that are not there yet. **Everything else makes the check
fail**, warnings too. No check of KiCad is switched off.

What its tests look at, on top of those for every board: addresses, silence in every state, left built like right, the way from each converter to its
socket, protection, margins of each supply, capacitors within 5 mm of each supply contact, and documents that say the same as the code.

## The first way

`converter.circuit.tsx`, `trial.circuit.tsx`, `footprint.tsx` and `spike/` are the first way, over [tscircuit](https://tscircuit.com). Nothing uses it any more.
Only for that: `pnpm install --ignore-workspace --ignore-scripts` in this folder.

## When we pick this up again

Everything physical is on hold. Still to do:

- [audio-board.md](../docs/audio-board.md) contradicts itself: the top says that nobody with experience has looked at all of it, "The next step" nr 2 says "done".
  Automatic checks and reviews are done. A person with experience still has to look, before anything is ordered
- The table of margins shows 4.64 V beside a requirement of 4.75 V. Say there that 4.75 V is at the plug J3, and 4.64 V is behind U10 and FB1
- GPIO0 gives a few pulses to the modules while the Pi starts (`PI_PULSE`), and nothing stops them. Compare a free contact with an overlay of our own, one that is
  free with the ready overlay, and passing it on only when `ARMED`
- The plug on the Pi moved by one row puts 5 V into U13, which takes 4.6 V at most. Find something that makes it impossible, not only visible
- The data sheet of SMAJ6.0A and SMAJ6.5A has the name of another one. Say "whole family" beside it in the table of parts
- A job in CI that runs KiCad's checks. Until then only the tests run there, and they notice when the results of the bench are old
- A tiny second board as an example, with wires, to prove that a new board works from nothing. Then the steps for a new board and the list of what to look at before
  ordering, in this file. The kit can already write wires, but no board has any, so that is not tested
- Take out what is left of tscircuit: the three `.tsx` files, the two `.circuit.json` files, `spike/`, the packages of this folder, and its lines in the settings of the linter,
  Prettier and Renovate
