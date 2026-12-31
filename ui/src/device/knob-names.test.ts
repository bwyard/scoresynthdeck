import { describe, expect, it } from 'vitest';
import { sliderOf } from '../dials';
import { knobNames, lastFree } from './knob-names';
import { KNOBS } from './measurements';

const dial = (name: string, knob: number) =>
  sliderOf({ name, ends: ['', ''], choices: [] }, knob, 0.5);
const nothing = (count: number) => Array.from({ length: count }, () => undefined);
const ALL = { count: KNOBS.length, from: 0 };

describe('the names of the knobs', () => {
  it('share the whole width of the screen', () => {
    const widths = knobNames([], ALL).map(({ width }) => width);
    expect(widths).toHaveLength(KNOBS.length);
    expect(widths.reduce((sum, width) => sum + width, 0)).toBeCloseTo(100);
  });

  it('are at the knob that they are for', () => {
    const names = knobNames([dial('Click', 0), dial('Length', 2)], ALL);
    expect(names.map((one) => one.dial?.name)).toEqual([
      'Click',
      undefined,
      'Length',
      ...nothing(KNOBS.length - 3),
    ]);
  });

  it('begin later when the first places have no knob', () => {
    const names = knobNames([dial('Click', 0)], { count: KNOBS.length - 1, from: 1 });
    expect(names.map((one) => one.dial?.name)).toEqual([
      undefined,
      'Click',
      ...nothing(KNOBS.length - 2),
    ]);
  });

  it('leave room at the last knob that does nothing, but not in a row without names', () => {
    const last = KNOBS.at(-1)?.name;
    expect(lastFree(knobNames([dial('Click', 0)], ALL))).toBe(last);
    expect(lastFree(knobNames([], ALL))).toBeUndefined();
  });
});
