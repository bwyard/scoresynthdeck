import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { readFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import { ITEMS } from './converter';
import { PROJECT } from './kicad/text';
import { writeProject } from './kicad/write';
import type { Pad, Part } from './parts';
import { PARTS } from './small-parts';

/**
 * Writes the KiCad project twice, has KiCad check it with all of its rules, and compares the connections that KiCad
 * reads from the drawing with the code. `bun check.ts`, with KICAD_CLI set to KiCad's command-line program.
 */
const FOLDER = fileURLToPath(new URL('out/kicad', import.meta.url));
const KICAD = process.env.KICAD_CLI ?? 'kicad-cli';
/** The only thing that may be said: no wires are drawn on the board yet. Every other error or warning fails. */
const NOT_YET = 'unconnected_items';
/** How far, in mm, the middle of our pads may be from those in KiCad's library. TI's own drawings differ a little. */
const NEAR = 0.25;

const run = (...args: readonly string[]) => {
  const { status, stdout, stderr } = spawnSync(KICAD, args, { cwd: FOLDER, encoding: 'utf8' });
  if (status !== 0) throw new Error(`${KICAD} ${args.join(' ')}\n${stdout}${stderr}`);
};
const read = (file: string) => readFile(`${FOLDER}/${file}`, 'utf8');
const sum = (content: string) => createHash('sha256').update(content).digest('hex');

type Found = Readonly<{
  severity: string;
  type: string;
  description: string;
  items: readonly Readonly<{ description: string }>[];
}>;
type Report = Readonly<{
  violations?: readonly Found[];
  unconnected_items?: readonly Found[];
  schematic_parity?: readonly Found[];
  sheets?: readonly Readonly<{ violations: readonly Found[] }>[];
}>;
const report = async (kind: 'sch' | 'pcb') => {
  const [check, more] = kind === 'sch' ? ['erc', []] : ['drc', ['--schematic-parity']];
  const options = ['--format', 'json', '--severity-all', ...more, '-o', `${check}.json`];
  run(kind, check, ...options, `${PROJECT}.kicad_${kind}`);
  const found = JSON.parse(await read(`${check}.json`)) as Report;
  return [
    ...(found.violations ?? []),
    ...(found.unconnected_items ?? []),
    ...(found.schematic_parity ?? []),
    ...(found.sheets ?? []).flatMap(({ violations }) => violations),
  ];
};
const count = (found: readonly Found[]) => {
  const names = found.map(({ severity, type }) => `${severity} ${type}`);
  return [...new Set(names)]
    .map((name) => `${String(names.filter((other) => other === name).length)} x ${name}`)
    .join(', ');
};

/** The pieces that begin with this. What comes before the first one is left out. */
const pieces = (content: string, start: RegExp) => content.split(start).slice(1);
/** Net, part and contact, such as `GND C1 2`. Contacts that go nowhere are left out. */
const ofDrawing = (netlist: string) =>
  pieces(netlist, /\(net\s/).flatMap((net) => {
    const name = /\(name "([^"]*)"/.exec(net)?.[1] ?? '';
    const nodes = [...net.matchAll(/\(ref "([^"]*)"\)\s*\(pin "([^"]*)"/g)];
    return name.startsWith('unconnected-')
      ? []
      : nodes.map(([, part = '', pin = '']) => `${name} ${part} ${pin}`);
  });
const asked = ITEMS.flatMap(({ name, part, nets }) =>
  part.pins.flatMap((pin, i) => {
    const net = nets[pin];
    return typeof net === 'string' ? [`${net} ${name} ${String(i + 1)}`] : [];
  }),
).toSorted();

/** The rectangle around everything on the layer that keeps other parts away. */
const roomIn = (footprint: string) => {
  const shapes = pieces(footprint, /\n\s+\(fp_/).filter((shape) => shape.includes('F.CrtYd'));
  const points = shapes.flatMap((shape) => [
    ...shape.matchAll(/\((?:start|mid|end|xy) (\S+) ([^\s)]+)\)/g),
  ]);
  const [xs, ys] = [points.map(([, x]) => Number(x)), points.map(([, , y]) => -Number(y))];
  return [Math.min(...xs), Math.min(...ys), Math.max(...xs), Math.max(...ys)];
};
/** Numbers in KiCad's own footprints. */
const PAD = /\(pad "(\w+)" \w+ \w+\s*\(at (\S+) ([^\s)]+)/g;
/** KiCad gives the contacts of a relay other names than its maker, so there only the places are compared. */
const unlikeKicad = async ({ number, pads, room, kicad }: Part) => {
  const [folder = '', name = ''] = kicad.split('/');
  if (folder === 'Own') return [];
  const library = `${KICAD.replace(/[\\/]bin[\\/][^\\/]*$/, '')}/share/kicad/footprints`;
  const text = await readFile(`${library}/${folder}.pretty/${name}.kicad_mod`, 'utf8');
  const theirs = [...text.matchAll(PAD)];
  const isNumbered = theirs.every(([, pin = '']) => /^\d+$/.test(pin));
  const isThere = ([ours, x, y]: Pad) =>
    theirs.some(
      ([, pin, atX, atY]) =>
        (!isNumbered || pin === ours) && Math.hypot(x - Number(atX), y + Number(atY)) <= NEAR,
    );
  // More is fine, for pads that the maker wants larger. The first two sides are to the left and below.
  const isRoomy = roomIn(text).every(
    (side, i) => (i < 2 ? -1 : 1) * ((room[i] ?? 0) - side) > -0.01,
  );
  return [
    ...pads
      .filter((pad) => !isThere(pad))
      .map(([pin]) => `${number}: pad ${pin} is not where KiCad has it`),
    ...(isRoomy ? [] : [`${number}: KiCad leaves more room around it`]),
  ];
};

const [first, second] = [await writeProject(FOLDER), await writeProject(FOLDER)];
const [erc, drc] = [await report('sch'), await report('pcb')];
run('sch', 'export', 'netlist', '-o', 'drawing.net', `${PROJECT}.kicad_sch`);
const drawn = ofDrawing(await read('drawing.net')).toSorted();
// To look at. The drawing has a page for each group, with text that can be searched.
run('sch', 'export', 'pdf', '-o', 'circuit.pdf', `${PROJECT}.kicad_sch`);
run(
  'sch',
  'export',
  'bom',
  '-o',
  'parts.csv',
  '--group-by',
  'MPN',
  '--fields',
  'Reference,${QUANTITY},Value,MPN,Datasheet',
  `${PROJECT}.kicad_sch`,
);
const look = ['pcb', 'export', 'pdf', '--mode-single'];
run(...look, '-l', 'F.Mask,F.SilkS,Edge.Cuts', '-o', 'board.pdf', `${PROJECT}.kicad_pcb`);
run(...look, '-l', 'F.Fab,Edge.Cuts', '-o', 'places.pdf', `${PROJECT}.kicad_pcb`);

console.log('All files, SHA-256   ', sum(second));
console.log('KiCad on the drawing:', count(erc) || 'nothing');
console.log('KiCad on the board:  ', count(drc) || 'nothing');
console.log(`Connected contacts: ${String(drawn.length)} of ${String(asked.length)}`);

const wrong = [
  ...(first === second ? [] : ['Two builds are not the same']),
  ...(drawn.join() === asked.join() ? [] : ['The drawing is not what converter.ts asks for']),
  ...[...erc, ...drc]
    .filter(({ type }) => type !== NOT_YET)
    .map(({ type, description, items }) =>
      [type, description, ...items.map((item) => item.description)].join(': '),
    ),
  ...(await Promise.all(PARTS.map(unlikeKicad))).flat(),
];
if (wrong.length > 0) console.error(wrong.join('\n'));
process.exitCode = wrong.length > 0 ? 1 : 0;
