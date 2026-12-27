import { createHash } from 'node:crypto';
import { readdirSync, readFileSync } from 'node:fs';
import { ITEMS } from '../converter';
import type { Check } from './checks';
import type { Finding } from './finding';
import type { Way } from './silence';

/** What the last `bun bench.ts` found. It is in the repo, so the tests can read it on a PC without KiCad. */
export type Results = Readonly<{
  /** Of everything that the results depend on. */
  made: string;
  checks: readonly Check[];
  findings: readonly Finding[];
  ways: readonly Way[];
}>;
export const RESULTS = new URL('results.json', import.meta.url);
export const results = () => JSON.parse(readFileSync(RESULTS, 'utf8')) as Results;

const read = (path: string) =>
  readFileSync(new URL(path, import.meta.url), 'utf8').replaceAll('\r\n', '\n');
/** Changes with every part, value and net of the board, with the limits, and with the bench. */
export const fingerprint = () => {
  const circuit = ITEMS.map(({ name, part, value, nets }) => [name, part.number, value, nets]);
  const bench = readdirSync(new URL('.', import.meta.url))
    .filter((name) => name.endsWith('.ts'))
    .toSorted((a, b) => (a < b ? -1 : 1))
    .map((name) => read(name));
  const words = [JSON.stringify(circuit), read('../limits.ts'), read('../power.ts'), ...bench];
  return createHash('sha256').update(words.join('\n')).digest('hex');
};
