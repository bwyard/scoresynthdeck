import { expect, test } from 'vitest';
import type { Pad } from './parts';
import { PARTS } from './small-parts';

/** Room between two pads. The factory needs 0.1 mm or more. */
const gap = ([, ax, ay, aw, ah]: Pad, [, bx, by, bw, bh]: Pad) =>
  Math.max(Math.abs(ax - bx) - (aw + bw) / 2, Math.abs(ay - by) - (ah + bh) / 2);

test.each(PARTS)('$number has one name and one pad for each pin', ({ pins, pads }) => {
  expect(new Set(pins).size).toBe(pins.length);
  expect(pads.map(([pin]) => Number(pin)).toSorted((a, b) => a - b)).toEqual(
    pins.map((_, i) => i + 1),
  );
});

test.each(PARTS)('$number has room between its pads', ({ pads }) => {
  const gaps = pads.flatMap((a, i) => pads.slice(i + 1).map((b) => gap(a, b)));
  expect(Math.min(...gaps)).toBeGreaterThan(0.1);
});
