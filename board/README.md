# Board

The audio board as code. What it has to do is in [audio-board.md](../docs/audio-board.md).

| File | What |
|---|---|
| `limits.ts` | The values of the inputs and outputs, and what follows from them |
| `parts.ts` | Contacts and pads of each chip, with its data sheet, and what could not be checked |
| `trial.circuit.tsx` | Four parts, to see whether KiCad accepts what [tscircuit](https://tscircuit.com) writes |
| `check.ts` | Builds a circuit twice, has KiCad check it, and compares schematic, board and KiCad's own footprints |

**The converter board itself is not drawn yet.** What comes next is in [The next step](../docs/audio-board.md#the-next-step).

- Install, in this folder: `pnpm install --ignore-workspace --ignore-scripts`
- Tests, in the folder above: `pnpm vitest run --root board`
- Check: `bun check.ts trial.circuit.tsx`, with `KICAD_CLI` set to the `kicad-cli` of KiCad 10. The results are in `board/out`

tscircuit has a new version almost every day. Ours is fixed, and changed by hand.
