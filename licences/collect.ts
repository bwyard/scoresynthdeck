// Writes ui/src/licences.txt: the licence of every package that ends up inside the app.
import { execFile } from 'node:child_process';
import { readdir, readFile, writeFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';
import { build } from 'vite';

type Package = { name: string; version: string; identifier: string };

const path = (from: string) => fileURLToPath(new URL(from, import.meta.url));
const LIST = 'packages.json';
const LINE = '='.repeat(64);
const HEAD = `Synth Deck contains the work of many people. Thank you all.

The sounds come from mi-plaits-dsp, a Rust version of Plaits by Mutable Instruments,
and from Score (github.com/bwyard/score-studio, Apache License 2.0).
MP3, FLAC and AIFF files are read by Symphonia by Philip Deljanov (Mozilla Public License 2.0).
It is used unchanged, and its source is at github.com/pdeljanov/Symphonia.
The settings of some of the sounds were worked out from BeepBox by John Nesky,
and the synth BeepBox FM was adapted from its code.
Their licences and all the others are in this list. Synth Deck itself has the Apache License 2.0.
`;

/** As they are called in the texts of the Rust packages. */
const NAMES: Readonly<Record<string, string>> = {
  MIT: 'MIT License',
  'Apache-2.0 OR MIT': 'Apache License 2.0 or MIT License',
};
const entry = (licence: string, user: string, texts: readonly string[]) =>
  [LINE, licence, `Used by: ${user}`, '', ...texts].join('\n');

const ofRust = async () => {
  const about = ['about', 'generate', '--locked', '-m', path('../crates/deck-sim/Cargo.toml')];
  const { stdout } = await promisify(execFile)(
    'cargo',
    [...about, '-c', path('about.toml'), path('rust.hbs')],
    { maxBuffer: 64 * 1024 * 1024 },
  );
  return stdout;
};

/** What was taken over by hand, so that no list of packages names it. */
const ofBeepBox = async () => {
  const text = await readFile(path('beepbox.txt'), 'utf8');
  return entry('MIT License', 'BeepBox FM and settings of other sounds from BeepBox', [text]);
};

/** All licence files of a package, in the same order on every system. */
const ofPackage = async ({ name, version, identifier }: Package) => {
  const folder = path(`../node_modules/${name}/`);
  const files = (await readdir(folder)).filter((it) => /^licen[cs]e/i.test(it)).sort();
  if (!files.length) throw new Error(`${name} has no licence file`);
  const licence = NAMES[identifier];
  if (!licence) throw new Error(`${name} has a licence without a name here: ${identifier}`);
  const texts = await Promise.all(files.map((it) => readFile(folder + it, 'utf8')));
  return entry(licence, `${name} ${version}`, texts);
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
const text = [HEAD, await ofBeepBox(), await ofRust(), await ofWindow()]
  .join('\n')
  .replaceAll('\r\n', '\n');
const before = await readFile(target, 'utf8').catch(() => '');
await writeFile(target, text);
console.log(before === text ? 'Nothing changed' : 'Changed: ui/src/licences.txt');
