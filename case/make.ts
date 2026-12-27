import { execFile } from 'node:child_process';
import { createHash } from 'node:crypto';
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { basename, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';
import { PLANS } from '../ui/src/device/designs';

/**
 * Makes the solid files and the pictures from what `pnpm case` wrote, and checks that nothing changed by chance.
 *
 *   OPENSCAD=... BLENDER=... bun case/make.ts <picture of the screen.png> [folder] [separate, modules or everything]
 *
 * It prints the SHA-256 of the solids: two runs give the same numbers. The pictures look the same too, but a
 * graphics card rounds a little differently each time, so their files are not equal.
 */
const run = promisify(execFile);
const HERE = fileURLToPath(new URL('.', import.meta.url));
const { OPENSCAD = 'openscad', BLENDER = 'blender' } = process.env;
const [screen, out = join(HERE, 'out'), only] = process.argv.slice(2);
if (!screen) throw new Error('Which picture does the screen show?');

/** OpenSCAD gives the triangles of a solid in any order. Sorted, one solid is always one file. */
const sorted = (solid: string) => {
  const triangles = [...solid.matchAll(/facet normal[^]*?endfacet/g)].map(([facet]) => {
    const [normal = '', ...corners] = facet.match(/(?:normal|vertex) [^\n\r]+/g) ?? [];
    const first = corners.indexOf(corners.toSorted()[0] ?? '');
    const turned = [...corners.slice(first), ...corners.slice(0, first)];
    return [`facet ${normal}`, 'outer loop', ...turned, 'endloop', 'endfacet'].join('\n');
  });
  return ['solid deck', ...triangles.toSorted(), 'endsolid deck', ''].join('\n');
};
const made = (name: string, kind: string) => join(HERE, 'out', `${name}.${kind}`);
const makeSolid = async (name: string, half: 'front' | 'back') => {
  const file = join(out, `${name}-${half}.stl`);
  const { stdout, stderr } = await run(OPENSCAD, [
    '-D',
    `show="${half}"`,
    '-o',
    file,
    made(name, 'scad'),
  ]);
  if (!/Simple:\s+yes/.test(stdout + stderr))
    throw new Error(`The ${half} of ${name} is not a closed solid`);
  await writeFile(file, sorted(await readFile(file, 'utf8')));
  return file;
};

await mkdir(out, { recursive: true });
const script = join(HERE, 'picture.py');
const make = async (name: string) => {
  const solids = [await makeSolid(name, 'front'), await makeSolid(name, 'back')];
  const sizes = made(name, 'json');
  await run(BLENDER, ['-b', '--factory-startup', '-P', script, '--', sizes, screen, out], {
    maxBuffer: 2 ** 26,
  });
  return solids;
};
const names = PLANS.filter(({ id }) => !only || id === only).map(
  ({ id, deck }) => `deck-${String(deck.panel.inches)}-${id}`,
);
// One after the other: each of them needs the whole computer.
const files = await names.reduce<Promise<readonly string[]>>(
  async (before, name) => [...(await before), ...(await make(name))],
  Promise.resolve([]),
);
const sums = await Promise.all(
  files.map(async (file) =>
    createHash('sha256')
      .update(await readFile(file))
      .digest('hex'),
  ),
);
console.log(files.map((file, at) => `${sums[at] ?? ''}  ${basename(file)}`).join('\n'));
