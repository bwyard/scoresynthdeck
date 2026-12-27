import { expect, test } from 'vitest';
import { BLOCKS, HOLES, ITEMS, SIZE } from './converter';
import { type Item, onBoard, roomOf } from './item';
import { type Box, G6K, type Part, PCM1865, PCM5242 } from './parts';

const the = (name: string) => {
  const item = ITEMS.find((other) => other.name === name);
  if (item === undefined) throw new Error(`There is no ${name}`);
  return item;
};
const netOf = (name: string, pin: string) => the(name).nets[pin];
const namesOf = (part: Part) =>
  ITEMS.filter((item) => item.part.number === part.number).map(({ name }) => name);
/** Parts with two ends: from net to net. */
const joins = (item: Item, a: string, b: string) => {
  const nets = Object.values(item.nets);
  return nets.length === 2 && nets.includes(a) && nets.includes(b);
};
const between = (a: string, b: string) =>
  ITEMS.filter((item) => joins(item, a, b)).map(({ value, part }) => value ?? part.number);

test('every part has its own name, and every contact is connected or left open on purpose', () => {
  expect(new Set(ITEMS.map(({ name }) => name)).size).toBe(ITEMS.length);
  expect(ITEMS.map(({ name, nets }) => [name, Object.keys(nets).toSorted()])).toEqual(
    ITEMS.map(({ name, part }) => [name, part.pins.toSorted()]),
  );
});

test('no net ends at a single contact', () => {
  const nets = ITEMS.flatMap((item) => Object.values(item.nets)).filter((net) => net !== null);
  const alone = [...new Set(nets)].filter((net) => nets.indexOf(net) === nets.lastIndexOf(net));
  expect(alone).toEqual([]);
});

test('the three converters out have their own data and their own address', () => {
  const dacs = namesOf(PCM5242);
  const address = (name: string) =>
    0x4c + (netOf(name, 'ADR1') === 'V3D' ? 1 : 0) + (netOf(name, 'ADR2') === 'V3D' ? 2 : 0);
  expect(dacs.map(address)).toEqual([0x4d, 0x4c, 0x4e]);
  expect(dacs.map((name) => netOf(name, 'DIN'))).toEqual(['DATA_MAIN', 'DATA_HEAD', 'DATA_AMP']);
});

test('all four converters get the same clocks and the same I2C', () => {
  const chips = [...namesOf(PCM5242), ...namesOf(PCM1865)];
  expect(chips).toHaveLength(4);
  const shared = ['BCK', 'LRCK', 'SDA', 'SCL'];
  expect(chips.map((name) => shared.map((pin) => netOf(name, pin)))).toEqual(
    chips.map(() => shared),
  );
});

test('everything is silent until the program says otherwise', () => {
  expect(namesOf(PCM5242).map((name) => netOf(name, 'XSMT'))).toEqual(Array(3).fill('MUTE_N'));
  expect(['MUTE_N', 'MAIN_ON', 'AMP_ON'].map((net) => between(net, 'GND'))).toEqual(
    Array(3).fill(['10000ohm']),
  );
  const relays = namesOf(G6K);
  expect(relays).toHaveLength(3);
  expect(relays.flatMap((name) => [netOf(name, 'REST_A'), netOf(name, 'REST_B')])).toEqual(
    Array(6).fill('GND'),
  );
});

const LEGS = [
  ['MAIN_LN', 'XLR_L_HOT', 'J5', 0],
  ['MAIN_LP', 'XLR_L_COLD', 'J5', 2],
  ['MAIN_RN', 'XLR_R_HOT', 'J6', 0],
  ['MAIN_RP', 'XLR_R_COLD', 'J6', 2],
  ['AMP_LN', 'AMP_TIP', 'J7', 0],
  ['AMP_RN', 'AMP_RING', 'J7', 2],
] as const;
test.each(LEGS)('%s reaches %s, and 48 V from there meets 200 ohm and two diodes', (...row) => {
  const [from, to, socket, contact] = row;
  expect(between(from, `${to}_MID`)).toEqual(['2490ohm']);
  expect(between(`${to}_MID`, `${to}_SUM`)).toEqual(['2490ohm']);
  expect(between(`${to}_SUM`, `${to}_AMP`)).toEqual(['4990ohm', '330pF']);
  expect(between(`${to}_AMP`, `${to}_SAFE`)).toEqual(['49.9ohm']);
  expect(between(`${to}_RELAY`, to)).toEqual(['200ohm']);
  const clamps = ITEMS.filter(({ nets }) => nets.MIDDLE === `${to}_SAFE`).map(({ nets }) => nets);
  expect(clamps).toEqual([{ ANODE: 'VMINUS', CATHODE: 'VPLUS', MIDDLE: `${to}_SAFE` }]);
  const contacts = namesOf(G6K).flatMap((name) =>
    ['A', 'B'].map((half) => [netOf(name, `ON_${half}`), netOf(name, `ARM_${half}`)]),
  );
  expect(contacts).toContainEqual([`${to}_SAFE`, `${to}_RELAY`]);
  expect(Object.values(the(socket).nets)[contact]).toBe(to);
});

test('a surge to a supply has somewhere to go, and each coil has its diode', () => {
  const diodes = (from: string, to: string) =>
    ITEMS.filter(({ nets }) => nets.ANODE === from && nets.CATHODE === to && !('MIDDLE' in nets));
  expect(diodes('GND', 'VPLUS')).toHaveLength(1);
  expect(diodes('VMINUS', 'GND')).toHaveLength(1);
  expect(diodes('GND', 'V5')).toHaveLength(1);
  expect(diodes('MAIN_COIL', 'V5')).toHaveLength(2);
  expect(diodes('AMP_COIL', 'V5')).toHaveLength(1);
});

test('nothing gets 5 V without going through the fuse', () => {
  const direct = ITEMS.filter(({ nets }) => Object.values(nets).includes('V5_PLUG'));
  expect(direct.map(({ name }) => name).toSorted()).toEqual(['F1', 'J3']);
});

test('no two plugs can be swapped, except the two XLR', () => {
  const plugs = BLOCKS.Plugs.filter(({ name }) => name.startsWith('J'));
  const counts = plugs.filter(({ name }) => name !== 'J6').map(({ part }) => part.pins.length);
  expect(new Set(counts).size).toBe(counts.length);
  expect(Object.values(the('J5').nets).map((net) => net?.replace('_L_', '_R_'))).toEqual(
    Object.values(the('J6').nets),
  );
});

/** From one contact to the nearest end of a capacitor on the same net. */
const nearest = (chip: Item, pin: string) => {
  const padAt = (item: Item, name: string) => {
    const [, x = 0, y = 0] = item.part.pads[item.part.pins.indexOf(name)] ?? [];
    return onBoard(item.at, [x, y]);
  };
  const [x, y] = padAt(chip, pin);
  const ends = ITEMS.filter(({ name }) => name.startsWith('C')).flatMap((item) =>
    item.part.pins
      .filter((end) => item.nets[end] === chip.nets[pin])
      .map((end) => padAt(item, end)),
  );
  return Math.min(...ends.map(([a, b]) => Math.hypot(a - x, b - y)));
};
const SUPPLIES = ['V5', 'VPLUS', 'VMINUS', 'V3A', 'V3P', 'V3D'];
const FED = ITEMS.filter(({ name }) => name.startsWith('U')).flatMap((chip) =>
  Object.entries(chip.nets)
    .filter(([pin, net]) => SUPPLIES.includes(net ?? '') && !/^(ADR|MODE|EN)/.test(pin))
    .map(([pin]) => ({ name: `${chip.name} ${pin}`, chip, pin })),
);
test.each(FED)('$name has a capacitor within 5 mm', ({ chip, pin }) => {
  expect(nearest(chip, pin)).toBeLessThan(5);
});

const overlap = ([al, ab, ar, at]: Box, [bl, bb, br, bt]: Box) =>
  al < br && bl < ar && ab < bt && bb < at;
test('no two parts are in the same place', () => {
  const both = ITEMS.flatMap((a, i) =>
    ITEMS.slice(i + 1)
      .filter((b) => overlap(roomOf(a), roomOf(b)))
      .map((b) => `${a.name} ${b.name}`),
  );
  expect(both).toEqual([]);
});

test('every part is on the board, and clear of the screws', () => {
  const [x, y] = [SIZE.width / 2, SIZE.height / 2];
  /** The head of an M2.5 screw is 5 mm wide. */
  const head = 3;
  const isOutside = ([left, bottom, right, top]: Box) =>
    left < -x || right > x || bottom < -y || top > y;
  const screws = [-1, 1].flatMap((a) =>
    [-1, 1].map((b): Box => {
      const [sx, sy] = [a * HOLES.x, b * HOLES.y];
      return [sx - head, sy - head, sx + head, sy + head];
    }),
  );
  const wrong = ITEMS.filter((item) => {
    const room = roomOf(item);
    return isOutside(room) || screws.some((screw) => overlap(room, screw));
  });
  expect(wrong.map(({ name }) => name)).toEqual([]);
});
