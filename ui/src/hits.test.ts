import { describe, expect, it } from 'vitest';
import { beatOf, beatSteps, hitAt, isStepNow, moveHit, pagesOf, showing, stepText } from './hits';
import { ALL_GRIDS, gridText, ticksIn } from './lengths';
import type { Grid } from './types/Grid';

const SIXTEENTH: Grid = { length: 'sixteenth', triplet: false };
const NOTHING = Array.from({ length: 16 }, () => null);
const song = {
  steps: [NOTHING, NOTHING.map((_, step) => (step === 4 ? 33 : null))],
  between: [
    { part: 0, at: 120, note: 60 },
    { part: 1, at: 160, note: 34 },
    { part: 1, at: 1040, note: 35 },
  ],
  special: [],
};
const notes = (...at: readonly number[]) => at.map((at) => ({ at, note: 40 }));

describe('the notes of a beat', () => {
  it('are those on the 16 steps and those between them, in the order of time', () => {
    expect(beatOf(song, 1)).toEqual([
      { at: 160, note: 34 },
      { at: 960, note: 33 },
      { at: 1040, note: 35 },
    ]);
    expect(beatOf(song, 7)).toEqual([]);
  });

  it('are changed as a step where there is one, so that old beats are written as before', () => {
    expect(hitAt(3, 960, 35)).toEqual({ kind: 'step', part: 3, step: 4, note: 35 });
    expect(hitAt(3, 160, null)).toEqual({ kind: 'hit', part: 3, at: 160, note: null });
    expect(moveHit(3, 0, 480)).toEqual({ kind: 'moveStep', part: 3, from: 0, to: 2 });
    expect(moveHit(3, 0, 160)).toEqual({ kind: 'moveHit', part: 3, from: 0, to: 160 });
    expect(moveHit(3, 160, 240)).toEqual({ kind: 'moveHit', part: 3, from: 160, to: 240 });
  });
});

describe('the steps of the page', () => {
  it('say how many notes come before the next one', () => {
    const steps = beatSteps(notes(0, 160, 320, 480), 240);
    expect(steps.slice(0, 3)).toEqual([
      { step: 0, at: 0, note: 40, after: 1 },
      { step: 1, at: 240, note: null, after: 1 },
      { step: 2, at: 480, note: 40, after: 0 },
    ]);
    expect([0, 1, 2].map((after) => stepText({ after }))).toEqual([
      '',
      ', 1 note after it',
      ', 2 notes after it',
    ]);
  });

  it('never leave a note out: it is on a step, or counted at the one before it', () => {
    const straight = Array.from({ length: 64 }, (_, nth) => nth * 60);
    const triplets = Array.from({ length: 48 }, (_, nth) => nth * 80);
    const everywhere = [...new Set([...straight, ...triplets])];
    const alone = everywhere.map((at) => [at]);
    const missed = ALL_GRIDS.flatMap((grid) =>
      [everywhere, ...alone].filter((at) => {
        const steps = beatSteps(notes(...at), ticksIn(grid));
        const right = steps.filter(({ note }) => note !== null).length;
        const after = steps.reduce((sum, one) => sum + one.after, 0);
        const isSaid = showing(notes(...at), grid) !== undefined;
        return right + after !== at.length || isSaid !== after > 0;
      }),
    );
    expect(missed).toEqual([]);
  });

  it('are on as many pages as they need, each with whole beats and no more than 16', () => {
    const pages = ALL_GRIDS.map((grid) => [
      gridText(grid),
      ...pagesOf(grid).map(({ name, from, to, columns }) => {
        const count = (to - from) / ticksIn(grid);
        return `${name}: ${String(count)} in rows of ${String(columns)}`;
      }),
    ]);
    expect(pages).toEqual([
      ['Quarter', 'Beats 1 to 4: 4 in rows of 4'],
      ['Quarter Triplet', 'Beats 1 to 4: 6 in rows of 6'],
      ['Eighth', 'Beats 1 to 4: 8 in rows of 8'],
      ['Eighth Triplet', 'Beats 1 to 4: 12 in rows of 6'],
      ['16th', 'Beats 1 to 4: 16 in rows of 8'],
      ['16th Triplet', 'Beats 1 and 2: 12 in rows of 6', 'Beats 3 and 4: 12 in rows of 6'],
      ['32nd', 'Beats 1 and 2: 16 in rows of 8', 'Beats 3 and 4: 16 in rows of 8'],
      [
        '32nd Triplet',
        'Beat 1: 12 in rows of 6',
        'Beat 2: 12 in rows of 6',
        'Beat 3: 12 in rows of 6',
        'Beat 4: 12 in rows of 6',
      ],
    ]);
  });
});

describe('what the page says about notes that are on no step', () => {
  it.each([
    [[0, 240], undefined],
    [[0, 320, 640], '2 notes between the steps. See Eighth Triplet'],
    [[120], '1 note between the steps. See 32nd'],
    [[60], '1 note between the steps. See Notes in Layers'],
    [[120, 160], '2 notes between the steps. See Notes in Layers'],
  ])('with notes at %j', (at, text) => {
    expect(showing(notes(...at), SIXTEENTH)).toBe(text);
  });
});

it('lights every step that begins while the song is at one of its own', () => {
  const lit = (ticks: number, now: number | null) =>
    beatSteps([], ticks)
      .filter((step) => isStepNow(step, ticks, now))
      .map(({ step }) => step);
  expect(lit(240, 17)).toEqual([1]);
  expect(lit(120, 1)).toEqual([2, 3]);
  expect(lit(480, 1)).toEqual([0]);
  expect(lit(240, null)).toEqual([]);
  expect(lit(240, -2)).toEqual([]);
});
