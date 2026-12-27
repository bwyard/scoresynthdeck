# Board

The audio board as code. What it has to do is in [audio-board.md](../docs/audio-board.md).

| File                         | What                                                                                                       |
| ---------------------------- | ---------------------------------------------------------------------------------------------------------- |
| `converter.ts`               | **The converter board**: every part, what it is connected to, and its place                                |
| `limits.ts`                  | The values of the inputs and outputs, and what follows from them                                           |
| `parts.ts`, `small-parts.ts` | Contacts and pads of each part, with its data sheet, and what could not be checked                         |
| `item.ts`, `footprint.tsx`   | Helpers: a part with its place, and its pads                                                               |
| `converter.circuit.tsx`      | Turns `converter.ts` into a circuit for [tscircuit](https://tscircuit.com)                                 |
| `trial.circuit.tsx`          | Four parts, to see quickly whether a new tscircuit still works                                             |
| `check.ts`                   | Builds twice, has KiCad check it, and compares `converter.ts`, schematic, board and KiCad's own footprints |

**The schematic is complete and all parts have a place. The wires are not drawn.** What comes next is in [The next step](../docs/audio-board.md#the-next-step).

What the tests look at: every contact is connected or left open on purpose, addresses, silence at the start, the way from each converter to its socket,
the protection, capacitors within 5 mm of each supply contact, no two parts in one place, and room for the screws.

What KiCad still says, and why that is fine:

| Message                                                | Why                                                                                                                           |
| ------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------- |
| `unconnected_items` on the board                       | The wires are not drawn yet                                                                                                   |
| `lib_symbol_issues`, `lib_footprint_issues`            | The parts come from our code, not from a library of KiCad                                                                     |
| `unconnected_wire_endpoint`, `same_local_global_label` | Each contact has a short wire with a name instead of a long wire. That the names reach their contacts is compared for all 572 |

- Install, in this folder: `pnpm install --ignore-workspace --ignore-scripts`
- Tests, in the folder above: `pnpm vitest run --root board`
- Check: `bun check.ts`, about a minute, with `KICAD_CLI` set to the `kicad-cli` of KiCad 10. The schematic, the board and the reports are in `board/out`

tscircuit has a new version almost every day. Ours is fixed, and changed by hand.
