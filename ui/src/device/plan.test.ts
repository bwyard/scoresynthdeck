import { describe, expect, it } from 'vitest';
import { collisions, stickingOut } from './fit';
import { measured } from './measured';
import { type Area, CASE } from './measurements';
import { caseModel } from './model';
import {
  BOTTOM_SLOTS,
  EDGE_SLOTS,
  FEET,
  FOOT,
  MODULES,
  NUTS,
  PLAN,
  PORT_DEPTH,
  PORTS,
  POSTS,
  slotsOf,
  SOUND_HOLES,
  WIRES,
} from './plan';

const { deck, items, thickness } = PLAN;
const portsAt = (edge: string) => PORTS.filter((port) => port.edge === edge);

describe('the plan of the deck', () => {
  it('has room for everything inside', () => {
    expect(collisions(items)).toEqual([]);
    expect(stickingOut(items, deck)).toEqual([]);
  });

  it('can be held: it is no thicker than 4 cm', () => {
    expect(thickness).toBeLessThanOrEqual(40);
  });

  it.each(['left', 'right'])(
    'has a place for a module on the %s side, with a nut on each side of the socket',
    (edge) => {
      const [socket] = portsAt(edge).filter(({ nuts }) => nuts);
      const nuts = NUTS.filter((nut) => nut.edge === edge).map(({ at }) => at);
      expect(nuts).toHaveLength(2);
      expect(((nuts[0] ?? 0) + (nuts[1] ?? 0)) / 2).toBe(socket?.at);
    },
  );

  it.each(MODULES)('lets $name reach its socket and nuts, and cover no other socket', (module) => {
    const isCovered = ({ at }: { readonly at: number }) =>
      at > module.y && at < module.y + module.height;
    const covered = portsAt(module.edge).filter(isCovered);
    expect(covered.map(({ nuts }) => Boolean(nuts))).toEqual([true]);
    expect(NUTS.filter(({ edge }) => edge === module.edge).every(isCovered)).toBe(true);
    expect(module.y + module.height).toBeLessThanOrEqual(deck.height);
  });

  it.each(PORTS)('has the opening for $name in the height of its edge', ({ opening }) => {
    expect(PORT_DEPTH - opening[1] / 2).toBeGreaterThan(0);
    expect(PORT_DEPTH + opening[1] / 2).toBeLessThan(thickness - 2 * CASE.wall);
  });

  it('has a wire to every socket, and only wires between things that are there', () => {
    const names = PLAN.inside.map(({ name }) => name);
    const joined = WIRES.flatMap(([from, to]) => [from, to]);
    expect(joined.filter((name) => !names.includes(name))).toEqual([]);
    expect(PORTS.filter(({ name }) => !joined.includes(name))).toEqual([]);
  });

  it('stands on feet that cover no slot and no screw', () => {
    const reach = FOOT.across / 2;
    const isBelow = ({ x, y, width, height }: Area) =>
      FEET.some(
        ([footX, footY]) =>
          footX + reach > x &&
          footX - reach < x + width &&
          footY + reach > y &&
          footY - reach < y + height,
      );
    expect([...slotsOf(BOTTOM_SLOTS), ...POSTS].filter(isBelow)).toEqual([]);
  });

  it('has no sound hole under a part that shows', () => {
    const isUnder = SOUND_HOLES.filter(({ x, y }) =>
      deck.front.some(
        (item) => x > item.x && x < item.x + item.width && y > item.y && y < item.y + item.height,
      ),
    );
    expect(isUnder).toEqual([]);
  });
});

describe('the model', () => {
  const model = caseModel();
  const moduleOf = (name: string) =>
    new RegExp(String.raw`module ${name}\(\) \{[^]*?\n\}`).exec(model)?.[0] ?? '';

  it('cuts one hole in the front for everything that shows', () => {
    const front = moduleOf('front');
    expect(deck.front.filter(({ name }) => !front.includes(`// ${name}`))).toEqual([]);
    expect(front.match(/hull\(\)/g)).toHaveLength(deck.front.filter(({ window }) => window).length);
  });

  it('cuts every socket, and closes every bracket', () => {
    const back = moduleOf('back');
    expect(PORTS.filter(({ name }) => !back.includes(`// ${name}`))).toEqual([]);
    expect(model.match(/\{/g)?.length).toBe(model.match(/\}/g)?.length);
    expect(model).not.toMatch(/NaN|undefined/);
  });
});

describe('the measured drawings', () => {
  const page = measured();

  it('are three sheets that name every socket and its use', () => {
    expect(page.match(/<svg /g)).toHaveLength(3);
    const words = PORTS.flatMap(({ name, use }) => [name, use]);
    expect(words.filter((word) => !page.includes(`>${word}<`))).toEqual([]);
    expect(page).not.toMatch(/NaN|undefined/);
  });

  it('say how large the case is', () => {
    expect(page).toContain('The case is 287.1 x 188.3 x 40,');
    expect(slotsOf(EDGE_SLOTS)).toHaveLength(EDGE_SLOTS.count);
  });
});
