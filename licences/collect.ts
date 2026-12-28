// Writes ui/src/licences.txt: the licence of every package that ends up inside the app.
import { execFile } from 'node:child_process';
import { readdir, readFile, writeFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';
import { build } from 'vite';

type Package = { name: string; version: string };

const path = (from: string) => fileURLToPath(new URL(from, import.meta.url));
const LIST = 'packages.json';
const LINE = '='.repeat(64);
const HEAD = `Synth Deck contains the work of many people. Thank you all.

The sounds come from mi-plaits-dsp, a Rust version of Plaits by Mutable Instruments,
and from Score (github.com/bwyard/score-engine, Apache License 2.0).
MP3, FLAC and AIFF files are read by Symphonia by Philip Deljanov (Mozilla Public License 2.0).
It is used unchanged, and its source is at github.com/pdeljanov/Symphonia.
The settings of some of the sounds were worked out from BeepBox by John Nesky,
and the synth BeepBox FM was adapted from its code.
The sitar, mandolin, whistle, bottle, saxophone and shakers were adapted from the
Synthesis ToolKit by Perry R. Cook and Gary P. Scavone.
Their licences and all the others are below. Synth Deck itself has the Apache License 2.0.
`;

/** What was taken over by hand, so that no list of packages names it. */
const ofHand = async (file: string, users: string) =>
  [LINE, `Used by: ${users}`, '', await readFile(path(file), 'utf8')].join('\n');

const ofRust = async () => {
  const about = ['about', 'generate', '--locked', '-m', path('../crates/deck-sim/Cargo.toml')];
  const { stdout } = await promisify(execFile)(
    'cargo',
    [...about, '-c', path('about.toml'), path('rust.hbs')],
    { maxBuffer: 64 * 1024 * 1024 },
  );
  return stdout;
};

/** All licence files of a package, in the same order on every system. */
const ofPackage = async ({ name, version }: Package) => {
  const folder = path(`../node_modules/${name}/`);
  const files = (await readdir(folder)).filter((it) => /^licen[cs]e/i.test(it)).sort();
  if (!files.length) throw new Error(`${name} has no licence file`);
  const texts = await Promise.all(files.map((it) => readFile(folder + it, 'utf8')));
  return [LINE, `Used by: ${name} ${version}`, '', ...texts].join('\n');
};

/** Vite knows which packages are really in the window. */
const ofWindow = async () => {
  const built = await build({
    root: path('../ui'),
    logLevel: 'warn',
    build: { write: false, license: { fileName: LIST } },
  });
  const files = [built].flat().flatMap((it) => ('output' in it ? it.output : []));
  const list = files.find((it) => it.fileName === LIST);
  if (list?.type !== 'asset') throw new Error('Vite gave no list of packages');
  const packages = JSON.parse(String(list.source)) as Package[];
  return (await Promise.all(packages.map(ofPackage))).join('\n');
};

const target = path('../ui/src/licences.txt');
const byHand = [
  await ofHand('beepbox.txt', 'BeepBox FM, and settings of other sounds from BeepBox'),
  await ofHand(
    '../crates/deck-models/LICENSE-STK',
    'the sitar, mandolin, whistle, bottle, saxophone and shakers',
  ),
];
const text = [HEAD, ...byHand, await ofRust(), await ofWindow()]
  .join('\n')
  .replaceAll('\r\n', '\n');
const before = await readFile(target, 'utf8').catch(() => '');
await writeFile(target, text);
console.log(before === text ? 'Nothing changed' : 'Changed: ui/src/licences.txt');
