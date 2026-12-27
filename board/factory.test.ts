import { expect, test } from 'vitest';
import { ITEMS } from './converter';
import { NAMES } from './kicad/pcb';
import { type Box, CHIPS } from './parts';

/** What the factory and the person with the iron need. */
const PLATES = CHIPS.flatMap(({ number, plate, pads }) => {
  const [, , , width = 0, height = 0] = pads.at(-1) ?? [];
  return plate === undefined ? [] : [{ number, ...plate, width, height }];
});
const areaOf = ([l, b, r, t]: Box) => (r - l) * (t - b);

test('the three chips with a plate are the ones we know of', () => {
  expect(new Set(PLATES.map(({ number }) => number))).toEqual(
    new Set(['PCM5242RHBR', 'TPS65130RGER', 'TPS7A3901DSCR']),
  );
});

test.each(PLATES)('$number gets solder in windows, on 60 to 90 % of its plate', (plate) => {
  const { windows, width, height } = plate;
  expect(windows.length).toBeGreaterThan(1);
  const part = windows.map(areaOf).reduce((a, b) => a + b, 0) / (width * height);
  expect(part).toBeGreaterThan(0.6);
  expect(part).toBeLessThan(0.9);
});

test.each(PLATES)('$number has holes to the ground, and none below solder', ({ vias, windows }) => {
  expect(vias.length).toBeGreaterThan(1);
  // The hole is 0.2 mm wide, and its edge touches the window on the drawings of TI. No more than that.
  const EDGE = 0.099;
  const isBelow = ([x, y]: readonly [number, number]) =>
    windows.some(([l, b, r, t]) => x > l - EDGE && x < r + EDGE && y > b - EDGE && y < t + EDGE);
  expect(vias.filter(isBelow)).toEqual([]);
});

test('0.2 mm of copper or more around every hole for a contact, where the factory asks for 0.15', () => {
  const thin = ITEMS.flatMap(({ name, part }) =>
    part.pads
      .filter(([, , , width, height, drill]) =>
        drill === undefined ? false : (Math.min(width, height) - drill) / 2 < 0.2,
      )
      .map(([pin]) => `${name} ${pin}`),
  );
  expect(thin).toEqual([]);
});

test('every chip, relay, diode, transistor, plug and test point has its name or use printed beside it', () => {
  const printed = NAMES.map(({ name }) => name);
  const wanted = ITEMS.filter(({ name }) => /^(U|K|D|Q|X|J|TP)\d/.test(name));
  expect(wanted.filter(({ name }) => !printed.includes(name)).map(({ name }) => name)).toEqual([]);
});

test('the board with its plugs is not higher than the case allows', () => {
  const [board, below, most] = [1.6, 3.4, 17];
  expect(board + below + Math.max(...ITEMS.map(({ part }) => part.height))).toBeLessThan(most);
});
