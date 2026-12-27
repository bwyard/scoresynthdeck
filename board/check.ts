import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import { type Pad, type Part, PARTS } from './parts';

/**
 * Builds the circuit twice, has KiCad check it, and compares the connections of the schematic with those of the board.
 * `bun check.ts <file.circuit.tsx>`, with KICAD_CLI set to KiCad's command-line program.
 */
const HERE = fileURLToPath(new URL('.', import.meta.url));
const SOURCE = process.argv[2] ?? 'trial.circuit.tsx';
const KICAD = process.env.KICAD_CLI ?? 'kicad-cli';
/** Nothing is routed yet, so open connections are counted and not an error. */
const NOT_YET = ['unconnected_items'];
/** How far, in mm, the middle of our pads may be from those in KiCad's library. Makers and KiCad differ a little. */
const NEAR = 0.17;

const run = (command: string, args: readonly string[]) => {
  const { status, stdout, stderr } = spawnSync(command, args, { cwd: HERE, encoding: 'utf8' });
  if (status !== 0) throw new Error(`${command} ${args.join(' ')}\n${stdout}${stderr}`);
};
const read = (file: string) => readFile(`${HERE}${file}`, 'utf8');

const ID = /[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}/g;
/** The schematic gets new random ids each time. Numbers in the order they appear are the same every time. */
const withoutRandom = (text: string) => {
  const places = new Map([...new Set(text.match(ID) ?? [])].map((id, i) => [id, i]));
  return text.replace(
    ID,
    (id) => `00000000-0000-4000-8000-${String(places.get(id)).padStart(12, '0')}`,
  );
};
type Kind = 'kicad_sch' | 'kicad_pcb';
const build = async (kind: Kind) => {
  const file = `out/board.${kind}`;
  // Through `bun run`, because tscircuit finds React only when it is started that way.
  run('bun', ['run', 'tsci', 'export', SOURCE, '-f', kind, '--disable-parts-engine', '-o', file]);
  const text = withoutRandom(await read(file));
  await writeFile(`${HERE}${file}`, text);
  return createHash('sha256').update(text).digest('hex');
};

type Found = Readonly<{ severity: string; type: string; description: string }>;
type Report = Readonly<{
  violations?: readonly Found[];
  unconnected_items?: readonly Found[];
  sheets?: readonly Readonly<{ violations: readonly Found[] }>[];
}>;
const report = async (kind: 'sch' | 'pcb', check: 'erc' | 'drc') => {
  const file = `out/${check}.json`;
  const board = `out/board.kicad_${kind}`;
  run(KICAD, [kind, check, '--format', 'json', '--severity-all', '-o', file, board]);
  const found = JSON.parse(await read(file)) as Report;
  return [
    ...(found.violations ?? []),
    ...(found.unconnected_items ?? []),
    ...(found.sheets ?? []).flatMap(({ violations }) => violations),
  ];
};
const count = (found: readonly Found[]) => {
  const names = found.map(({ severity, type }) => `${severity} ${type}`);
  return [...new Set(names)].map(
    (name) => `${String(names.filter((other) => other === name).length)} x ${name}`,
  );
};

/** The first group of each place where the pattern fits. */
const allOf = (text: string, pattern: RegExp) => [...text.matchAll(pattern)].map((m) => m[1] ?? '');
/** The pieces that begin with this. What comes before the first one is left out. */
const pieces = (text: string, start: RegExp) => text.split(start).slice(1);
/** Net, part and pin, such as `GND C1 2`. Pins that go nowhere are left out. */
const ofSchematic = (netlist: string) =>
  pieces(netlist, /\(net\s/).flatMap((net) => {
    const name = (allOf(net, /\(name "([^"]*)"/g)[0] ?? '').replace(/^\//, '');
    const nodes = [...net.matchAll(/\(ref "([^"]*)"\)\s*\(pin "([^"]*)"/g)];
    return name.startsWith('unconnected-')
      ? []
      : nodes.map(([, part = '', pin = '']) => `${name} ${part} ${pin}`);
  });
const ofBoard = (board: string) =>
  pieces(board, /\n {2}\(footprint/).flatMap((footprint) => {
    const part = allOf(footprint, /\(property "Reference" "([^"]*)"/g)[0] ?? '';
    return pieces(footprint, /\(pad\s/).flatMap((pad) => {
      const pin = allOf(pad, /^"?([^"\s]+)/g)[0] ?? '';
      return allOf(pad, /\(net \d+ "([^"]+)"/g).map((net) => `${net} ${part} ${pin}`);
    });
  });

const PAD = /\(pad "(\w+)" \w+ \w+\s*\(at (\S+) ([^\s)]+)/g;
/** KiCad gives the contacts of a relay other names than its maker, so there only the places are compared. */
const unlikeKicad = async ({ number, pads, kicad }: Part) => {
  const [folder = '', name = ''] = kicad.split('/');
  const library = `${KICAD.replace(/[\\/]bin[\\/][^\\/]*$/, '')}/share/kicad/footprints`;
  const text = await readFile(`${library}/${folder}.pretty/${name}.kicad_mod`, 'utf8');
  const theirs = [...text.matchAll(PAD)];
  const isNumbered = theirs.every(([, pin = '']) => /^\d+$/.test(pin));
  const isThere = ([ours, x, y]: Pad) =>
    theirs.some(
      ([, pin, atX, atY]) =>
        (!isNumbered || pin === ours) && Math.hypot(x - Number(atX), y + Number(atY)) <= NEAR,
    );
  return pads
    .filter((pad) => !isThere(pad))
    .map(([pin]) => `${number}: pad ${pin} is not where KiCad has it`);
};

await mkdir(`${HERE}out`, { recursive: true });
const first = [await build('kicad_sch'), await build('kicad_pcb')];
const second = [await build('kicad_sch'), await build('kicad_pcb')];
const [erc, drc] = [await report('sch', 'erc'), await report('pcb', 'drc')];
run(KICAD, ['sch', 'export', 'netlist', '-o', 'out/board.net', 'out/board.kicad_sch']);
const schematic = ofSchematic(await read('out/board.net')).toSorted();
const board = ofBoard(await read('out/board.kicad_pcb')).toSorted();

console.log('Schematic, SHA-256', second[0]);
console.log('Board, SHA-256    ', second[1]);
console.log('KiCad on the schematic:', count(erc).join(', ') || 'nothing');
console.log('KiCad on the board:', count(drc).join(', ') || 'nothing');
console.log(`Connected pins: ${String(schematic.length)} and ${String(board.length)}`);

const isSame = board.length > 0 && schematic.join() === board.join();
const wrong = [
  ...(first.join() === second.join() ? [] : ['Two builds are not the same']),
  ...(isSame ? [] : ['The schematic and the board are not connected the same way']),
  ...[...erc, ...drc]
    .filter(({ severity, type }) => severity === 'error' && !NOT_YET.includes(type))
    .map(({ type, description }) => `${type}: ${description}`),
  ...(await Promise.all(PARTS.map(unlikeKicad))).flat(),
];
if (wrong.length > 0) console.error(wrong.join('\n'));
process.exitCode = wrong.length > 0 ? 1 : 0;
