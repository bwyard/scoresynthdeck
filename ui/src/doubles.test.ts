import { globSync, readFileSync } from 'node:fs';
import { sep } from 'node:path';
import { describe, expect, it } from 'vitest';
import { complaints, doublesIn, type Allowed } from './test/doubles';

/** Whoever adds one here says why. */
const ALLOWED: readonly Allowed[] = [
  {
    one: 'crates/deck-core/src/sections.rs round',
    other: 'crates/deck-core/src/sections.rs open_round',
    why: 'The part that is open lies in the song itself, the others are of another type',
  },
  {
    one: 'crates/deck-core/src/sweep.rs turns_same',
    other: 'crates/deck-recorder/src/recorder/turning.rs is_of',
    why: 'One line for two types that have nothing else in common',
  },
];

const louder = (name: string, more = '') => `
/// Turns it up.
pub(crate) fn ${name}(sound: &[f32], by: f32) -> Vec<f32> {
    // A comment changes nothing.
    sound.iter().map(|x| (x * by).clamp(-1.0, 1.0)).collect()${more}
}
`;
const file = (path: string, text: string) => ({ path, text });
const names = (...sources: readonly ReturnType<typeof file>[]) =>
  doublesIn(sources).map(({ one, other }) => [one, other]);

describe('functions that are there twice', () => {
  it('are found in two files, whatever they are called', () => {
    expect(names(file('a.rs', louder('up')), file('b.rs', louder('gain')))).toEqual([
      ['a.rs up', 'b.rs gain'],
    ]);
  });

  it('are found inside something else and with other line ends', () => {
    const inside = `impl Sound {\n${louder('gain').replace(/^(?=.)/gm, '    ')}}\n`;
    const windows = inside.replaceAll('\n', '\r\n');
    expect(names(file('a.rs', louder('up')), file('b.rs', windows))).toHaveLength(1);
  });

  it.each([
    [
      'another function',
      'fn quiet(sound: &[f32]) -> bool {\n    sound.iter().all(|x| x.abs() < 1e-4) && !sound.is_empty()\n}\n',
    ],
    [
      'a short one',
      'fn up(x: f32) -> f32 {\n    x + 1.0\n}\nfn more(x: f32) -> f32 {\n    x + 1.0\n}\n',
    ],
    ['the tests in a file', `#[cfg(test)]\nmod tests {\n${louder('gain')}}\n`],
  ])('do not count %s', (_, text) => {
    expect(names(file('a.rs', louder('up')), file('b.rs', text))).toEqual([]);
  });

  it('do not count a file that is only for tests', () => {
    const tests = file('x/faults.rs', louder('gain'));
    const lib = file('x/lib.rs', '#[cfg(test)]\nmod faults;\n');
    expect(names(file('a.rs', louder('up')), tests, lib)).toEqual([]);
    expect(names(file('a.rs', louder('up')), tests)).toHaveLength(1);
  });

  it('are fine when somebody said why, and that has to stay true', () => {
    const twice = doublesIn([file('a.rs', louder('up')), file('b.rs', louder('gain'))]);
    const why = 'Two crates that may not know each other';
    const allowed = [{ one: 'b.rs gain', other: 'a.rs up', why }];
    expect(complaints(twice, [])).toEqual(['There twice: a.rs up and b.rs gain']);
    expect(complaints(twice, allowed)).toEqual([]);
    expect(complaints([], allowed)).toHaveLength(1);
  });

  /** It compares whole functions. What is the same inside of two long ones it can't see. */
  it('are nowhere in the Rust code', () => {
    const sources = globSync('crates/*/src/**/*.rs')
      .map((path) => path.split(sep).join('/'))
      .toSorted()
      .map((path) => file(path, readFileSync(path, 'utf8')));
    expect(sources.length).toBeGreaterThan(100);
    expect(complaints(doublesIn(sources), ALLOWED)).toEqual([]);
  });
});
