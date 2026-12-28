import { describe, expect, it } from 'vitest';
import { ALL_GRIDS, BEAT, gridText, lengthName, LENGTHS } from './lengths';
import { GRIDS, gridText as listText } from './listing';

describe('the words for how long something is', () => {
  it('are these, for every step of the beat, a roll and pulling into time', () => {
    expect(ALL_GRIDS.map(gridText)).toEqual([
      'Quarter',
      'Quarter Triplet',
      'Eighth',
      'Eighth Triplet',
      '16th',
      '16th Triplet',
      '32nd',
      '32nd Triplet',
    ]);
    expect(LENGTHS.map(({ name }) => name)).toEqual(['Quarter', 'Eighth', '16th', '32nd']);
  });

  it('are the same in the list of notes', () => {
    expect(GRIDS.map((_, grid) => listText(grid))).toEqual([
      'Quarter',
      'Eighth',
      'Eighth Triplet',
      '16th',
      '16th Triplet',
      '32nd',
      '32nd Triplet',
      '64th',
    ]);
  });

  it('say when a length is dotted: half as long again', () => {
    const dotted = [3, 3 / 2, 3 / 4, 3 / 8].map((beats) => lengthName(beats * BEAT));
    expect(dotted).toEqual(['Dotted Half', 'Dotted Quarter', 'Dotted Eighth', 'Dotted 16th']);
  });
});
