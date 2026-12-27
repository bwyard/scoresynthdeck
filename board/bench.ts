import { createHash } from 'node:crypto';
import { readFileSync, writeFileSync } from 'node:fs';
import { checks, fits } from './bench/checks';
import { FOLDER } from './bench/deck';
import { holds } from './bench/finding';
import { comesIn } from './bench/inputs';
import { MAKERS } from './bench/models';
import { outputs } from './bench/outputs';
import { pictures } from './bench/pictures';
import { fingerprint, RESULTS, type Results } from './bench/results';
import { silence } from './bench/silence';
import { supplies } from './bench/supplies';

/**
 * The virtual test bench: `bun bench.ts`. It takes the circuit from the same code as the KiCad project, measures it in
 * ngspice, and writes `bench/results.json` and the curves. Needs `KICAD_CLI`, as for `check.ts`, and `SPICE_MODELS`, the
 * folder with the makers' models. See docs/audio-board-bench.md.
 */
const say = (isGood: boolean, words: string) => {
  console.log(`${isGood ? 'ok ' : 'BAD'} ${words}`);
};
const strange = MAKERS.filter(({ file, sha256 }) => {
  const text = readFileSync(`${FOLDER}/${file}`);
  return createHash('sha256').update(text).digest('hex') !== sha256;
});
if (strange.length > 0)
  throw new Error(`Other files than those we know: ${strange.map(({ file }) => file).join(', ')}`);

const known = checks();
known.forEach((check) => {
  say(fits(check), `${check.part}: ${check.what} ${check.value.toPrecision(4)} ${check.unit}`);
});
if (!known.every(fits)) throw new Error('A model does not do what its data sheet says');

const [out, quiet, into, clean] = [outputs(), silence(), comesIn(), supplies()];
const findings = [out, quiet, into, clean].flatMap((part) => part.findings);
findings.forEach((finding) => {
  say(
    holds(finding),
    `nr ${String(finding.nr)}: ${finding.what} ${finding.value.toPrecision(4)} ${finding.unit}`,
  );
});
const results: Results = { made: fingerprint(), checks: known, findings, ways: quiet.ways };
/** Less than a millionth is nothing. */
const short = (_: string, value: unknown) =>
  typeof value === 'number' ? (Math.abs(value) < 1e-6 ? 0 : Number(value.toPrecision(4))) : value;
writeFileSync(RESULTS, `${JSON.stringify(results, short, 2)}\n`);
writeFileSync(
  new URL('../docs/audio-board-bench.svg', import.meta.url),
  pictures({
    ...{ long: out.curves.long ?? {}, quiet: quiet.curves.quiet },
    ...{ helped: quiet.curves.helped, phantom: into.curves.phantom, clean: clean.curves.clean },
  }),
);
if (!findings.every(holds)) process.exitCode = 1;
