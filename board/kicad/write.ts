import { mkdir, writeFile } from 'node:fs/promises';
import { HOLES, ITEMS } from '../converter';
import { footprintLibrary } from './footprints';
import { boardNode } from './pcb';
import { schematics, symbolLibrary } from './schematic';
import { type Node, PROJECT, text, write } from './text';

const table = (kind: 'sym' | 'fp', file: string): Node => [
  ...[`${kind}_lib_table`, ['version', 7]],
  [
    ...['lib', ['name', text(PROJECT)], ['type', text('KiCad')]],
    ...[
      ['uri', text(`\${KIPRJMOD}/${file}`)],
      ['options', text('')],
    ],
    ['descr', text('Every part of this board')],
  ],
];
const files = (): readonly (readonly [string, string])[] =>
  (
    [
      ...schematics(),
      [`${PROJECT}.kicad_sym`, symbolLibrary()],
      [`${PROJECT}.kicad_pcb`, boardNode()],
      ...footprintLibrary(
        ITEMS.map(({ part }) => part),
        HOLES.diameter,
      ).map(([name, node]) => [`${PROJECT}.pretty/${name}`, node] as const),
      ['sym-lib-table', table('sym', `${PROJECT}.kicad_sym`)],
      ['fp-lib-table', table('fp', `${PROJECT}.pretty`)],
    ] as const
  ).map(([name, node]) => [name, `${write(node)}\n`]);

/**
 * What the board may not go below. The numbers of a common factory for four layers, with some room:
 * https://jlcpcb.com/capabilities/pcb-capabilities. All of KiCad's own checks stay on, at their own weight.
 */
const RULES = {
  ...{ min_clearance: 0.127, min_track_width: 0.127, min_copper_edge_clearance: 0.3 },
  ...{ min_through_hole_diameter: 0.2, min_via_diameter: 0.45, min_via_annular_width: 0.1 },
  ...{ min_hole_clearance: 0.2, min_hole_to_hole: 0.45, min_silk_clearance: 0 },
  ...{ min_text_height: 1, min_text_thickness: 0.15, solder_mask_to_copper_clearance: 0 },
};
const settings = () =>
  `${JSON.stringify(
    {
      board: { design_settings: { meta: { version: 2 }, rules: RULES } },
      meta: { filename: `${PROJECT}.kicad_pro`, version: 3 },
    },
    null,
    2,
  )}
`;

/** Writes the whole KiCad project into this folder, and gives back all of its text. */
export const writeProject = async (folder: string) => {
  await mkdir(`${folder}/${PROJECT}.pretty`, { recursive: true });
  const all = [...files(), [`${PROJECT}.kicad_pro`, settings()] as const];
  await Promise.all(all.map(([name, content]) => writeFile(`${folder}/${name}`, content)));
  return all.map(([name, content]) => `${name}\n${content}`).join('');
};
