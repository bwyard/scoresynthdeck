// Writes ui/src/licences.txt: the licence of everything that ends up inside the app.
import { execFile } from 'node:child_process';
import { readFile, writeFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';
import { build } from 'vite';

const path = (from: string) => fileURLToPath(new URL(from, import.meta.url));
const LIST = 'licences.md';
const HEAD = `Synth Deck contains the work of many people. Thank you all.

The sounds come from mi-plaits-dsp, a Rust version of Plaits by Mutable Instruments.
Its licence and all the others are below. Synth Deck itself has the Apache License 2.0.
`;

const rust = async () => {
  const { stdout } = await promisify(execFile)(
    'cargo',
    [
      'about',
      'generate',
      '--locked',
      '-m',
      path('../crates/deck-sim/Cargo.toml'),
      '-c',
      path('about.toml'),
      path('rust.hbs'),
    ],
    { maxBuffer: 64 * 1024 * 1024 },
  );
  return stdout;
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
  if (list?.type !== 'asset') throw new Error('Vite gave no list of licences');
  return String(list.source);
};

const target = path('../ui/src/licences.txt');
const text = [HEAD, await rust(), await ofWindow()].join('\n').replaceAll('\r\n', '\n');
const before = await readFile(target, 'utf8').catch(() => '');
await writeFile(target, text);
console.log(before === text ? 'Nothing changed' : 'Changed: ui/src/licences.txt');
