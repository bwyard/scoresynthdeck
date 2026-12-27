# Board

The audio board as code. What it has to do is in [audio-board.md](../docs/audio-board.md), and why it is made like this in
[audio-board-why.md](../docs/audio-board-why.md), with a picture.

| File                                                                   | What                                                                                              |
| ---------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------- |
| `converter.ts`                                                         | **The converter board**: its size, and all groups together                                        |
| `plugs.ts`, `converters.ts`, `outputs.ts`, `modules.ts`, `supplies.ts` | The groups: every part, what it is connected to, and its place                                    |
| `limits.ts`, `power.ts`                                                | The sums: sound, protection, supplies, heat. The tests fail when a margin is gone                 |
| `together.ts`                                                          | Which sources can be recorded at the same time                                                    |
| `parts.ts`, `small-parts.ts`                                           | Contacts and pads of each part, with its data sheet                                               |
| `item.ts`                                                              | Helpers: a part with its place                                                                    |
| `kicad/`                                                               | Writes the KiCad project: 13 pages of circuit, the board, and our own library                     |
| `check.ts`                                                             | Builds twice, has KiCad check it, and compares code, circuit, board and KiCad's own footprints    |
| `bench.ts`, `bench/`                                                   | The virtual test bench: the same circuit in ngspice, see [its page](../docs/audio-board-bench.md) |
| `picture.ts`, `documents.ts`                                           | The picture and the tables in the documents                                                       |
| `converter.circuit.tsx`, `trial.circuit.tsx`, `footprint.tsx`          | The first way, over [tscircuit](https://tscircuit.com). Nothing uses it any more                  |

**The circuit is complete and all parts have a place. The wires are not drawn.** What comes next is in [The next step](../docs/audio-board.md#the-next-step).

KiCad finds nothing in the circuit. On the board it only finds `unconnected_items`: the wires that are not there yet. **Everything else makes the check
fail**, warnings too. No check of KiCad is switched off.

What the tests look at: every contact is connected or left open on purpose, addresses, silence in every state, left built like right, the way from each
converter to its socket, protection, margins of each supply, capacitors within 5 mm of each supply contact, no two parts in one place, names and marks that can be seen, and
documents that say the same as the code.

- Tests, in the folder above: `pnpm vitest run --root board`
- Check: `bun check.ts`, about a minute, with `KICAD_CLI` set to the `kicad-cli` of KiCad 10. It needs nothing else. The project, the circuit as PDF, the list of parts and the
  pictures of the board are then in `board/out/kicad`
- Virtual test bench: `bun bench.ts`, about a minute. Again after each change of a part, a value or a limit
- After a change: `bun documents.ts`
- Only for tscircuit: `pnpm install --ignore-workspace --ignore-scripts` in this folder
