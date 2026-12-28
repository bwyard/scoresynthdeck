// Writes ui/src/licences.txt: the licence of every package that ends up inside the app.
import { execFile } from 'node:child_process';
import { readdir, readFile, writeFile } from 'node:fs/promises';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';
import { build } from 'vite';

type RustLicence = {
  name: string;
  text: string;
  used_by: readonly { crate: { name: string; version: string } }[];
};
type RustPackage = {
  name: string;
  version: string;
  manifest_path: string;
  source: string | null;
  publish: readonly string[] | null;
};
type Package = { name: string; version: string; identifier: string };

const path = (from: string) => fileURLToPath(new URL(from, import.meta.url));
const LIST = 'packages.json';
const LINE = '='.repeat(64);
const HEAD = `Synth Deck contains the work of many people. Thank you all.

The sounds come from mi-plaits-dsp by Oliver Rockstedt, a Rust version of Plaits
by Emilie Gillet of Mutable Instruments,
and from Score (github.com/bwyard/score-studio, Apache License 2.0).
MP3, FLAC and AIFF files are read by Symphonia by Philip Deljanov (Mozilla Public License 2.0).
It is used unchanged, and its source is at github.com/pdeljanov/Symphonia.
The same is true for these, with the same licence: cssparser and cssparser-macros
(github.com/servo/rust-cssparser), selectors (github.com/servo/stylo),
dtoa-short (github.com/upsuper/dtoa-short) and option-ext (github.com/soc/option-ext).
The settings of some of the sounds were worked out from BeepBox by John Nesky,
and the synth BeepBox FM was adapted from its code.
Their licences and all the others are in this list. Synth Deck itself has the Apache License 2.0.
`;

/** As they are called for the Rust packages. */
const NAMES: Readonly<Record<string, string>> = {
  MIT: 'MIT License',
  'Apache-2.0 OR MIT': 'Apache License 2.0 or MIT License',
};
/** One line for each work, because there are names with a comma. */
const entry = (licence: string, works: readonly string[], texts: readonly string[]) =>
  [LINE, licence, ...works.map((work) => `Used by: ${work}`), '', ...texts, ''].join('\n');

const run = async (command: string, ...how: readonly string[]) =>
  (await promisify(execFile)(command, how, { maxBuffer: 64 * 1024 * 1024 })).stdout;
const read = (name: string) => readFile(path(name), 'utf8');
const APP = path('../crates/deck-sim/Cargo.toml');

/** What cargo-about puts in a text when it found no licence file. */
const EMPTY_FORM = /<(year|owner|copyright holders)>/;
/** These licences ask to keep the line that says who has the copyright. */
const NEEDS_NAMES = /^(MIT|BSD|zlib)/;
const NO_NAMES = '(The licence file of this work does not say who has the copyright.)';
/** The only ones that get the file of Prime. Another package can have a name like these. */
const PRIME = /^prime-(osc|random|signal) /;

const textOf = async ({ name, text }: RustLicence, works: readonly string[]) => {
  if (EMPTY_FORM.test(text)) {
    // The commit of Prime that is used here has no licence file yet. This is the one it got later.
    if (works.every((work) => PRIME.test(work))) return [await read('prime.txt')];
    throw new Error(
      `${works.join(', ')}: no licence file was found. Say in about.toml where it is`,
    );
  }
  return NEEDS_NAMES.test(name) && !/copyright (\(c\)|©|\d)/i.test(text)
    ? [NO_NAMES, '', text]
    : [text];
};
const ofRust = async () => {
  const how = ['--locked', '--format', 'json', '-m', APP, '-c', path('about.toml')];
  const { licenses } = JSON.parse(await run('cargo', 'about', 'generate', ...how)) as {
    licenses: readonly RustLicence[];
  };
  const entries = licenses.map(async (licence) => {
    const works = licence.used_by.map(({ crate }) => `${crate.name} ${crate.version}`);
    return entry(licence.name, works, await textOf(licence, works));
  });
  return (await Promise.all(entries)).join('\n');
};

/** Score is not published, and cargo-about leaves out what is not. */
const ofScore = async () => {
  const how = ['--locked', '--format-version', '1', '--manifest-path', APP];
  const { packages } = JSON.parse(await run('cargo', 'metadata', ...how)) as {
    packages: readonly RustPackage[];
  };
  const left = packages.filter(({ source, publish }) => source !== null && publish?.length === 0);
  const other = left.find(({ name }) => !name.startsWith('score-'));
  if (other ?? !left[0]) throw new Error(`${other?.name ?? 'Score'} is not in the list`);
  const works = left.map(({ name, version }) => `Score (${name} ${version})`).sort();
  const text = await readFile(join(dirname(left[0].manifest_path), '../../LICENSE'), 'utf8');
  return entry('Apache License 2.0', works, [text]);
};

/** What was taken over by hand or by another package, so that no list of packages names it. */
const byHand = async () => [
  entry(
    'MIT License',
    ['BeepBox FM, and settings of other sounds from BeepBox'],
    [await read('beepbox.txt')],
  ),
  entry('MIT License', ['Plaits by Emilie Gillet'], [await read('plaits.txt')]),
];

/** All licence files of a package, in the same order on every system. */
const ofPackage = async ({ name, version, identifier }: Package) => {
  const folder = path(`../node_modules/${name}/`);
  const files = (await readdir(folder)).filter((it) => /^licen[cs]e/i.test(it)).sort();
  if (!files.length) throw new Error(`${name} has no licence file`);
  const licence = NAMES[identifier];
  if (!licence) throw new Error(`${name} has a licence without a name here: ${identifier}`);
  const texts = await Promise.all(files.map((it) => readFile(folder + it, 'utf8')));
  return entry(licence, [`${name} ${version}`], texts);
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
const text = [HEAD, ...(await byHand()), await ofScore(), await ofRust(), await ofWindow()]
  .join('\n')
  .replaceAll('\r\n', '\n');
const before = await readFile(target, 'utf8').catch(() => '');
await writeFile(target, text);
console.log(before === text ? 'Nothing changed' : 'Changed: ui/src/licences.txt');
