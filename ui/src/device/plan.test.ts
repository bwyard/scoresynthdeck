import { describe, expect, it } from 'vitest';
import { collisions, stickingOut } from './fit';
import { measured } from './measured';
import { PLANS } from './designs';
import { type Area, CASE } from './measurements';
import { caseModel } from './model';
import { FOOT, depthOf } from './plan';

describe.each(PLANS)('the plan of the deck: $title', (plan) => {
  const { deck, items, thickness } = plan;
  const portsAt = (edge: string) => plan.ports.filter((port) => port.edge === edge);

  it('has room for everything inside', () => {
    expect(collisions(items)).toEqual([]);
    expect(stickingOut(items, deck)).toEqual([]);
  });

  it('can be held: it is no thicker than 4.3 cm', () => {
    expect(thickness).toBeLessThanOrEqual(43);
  });

  it.each(plan.ports.filter(({ nuts }) => nuts))(
    'has a nut on each side of the socket $name',
    (socket) => {
      const nuts = plan.nuts.filter((nut) => nut.edge === socket.edge).map(({ at }) => at);
      expect(nuts).toHaveLength(2);
      expect(((nuts[0] ?? 0) + (nuts[1] ?? 0)) / 2).toBe(socket.at);
    },
  );

  it('lets every module reach its socket and nuts, and cover no other socket', () => {
    plan.modules.forEach((module) => {
      const isCovered = ({ at }: { readonly at: number }) =>
        at > module.y && at < module.y + module.height;
      const covered = portsAt(module.edge).filter(isCovered);
      expect(covered.map(({ nuts }) => Boolean(nuts))).toEqual([true]);
      expect(plan.nuts.filter(({ edge }) => edge === module.edge).every(isCovered)).toBe(true);
      expect(module.y + module.height).toBeLessThanOrEqual(deck.height);
    });
  });

  it.each(plan.ports)('has the opening for $name in the height of its edge', (port) => {
    const { opening } = port;
    expect(depthOf(port) - opening[1] / 2).toBeGreaterThan(0);
    expect(depthOf(port) + opening[1] / 2).toBeLessThan(thickness - 2 * CASE.wall);
  });

  it('has a wire to every socket, and only wires between things that are there', () => {
    const names = plan.items.map(({ name }) => name);
    const joined = plan.wires.flatMap(([from, to]) => [from, to]);
    expect(joined.filter((name) => !names.includes(name))).toEqual([]);
    expect(plan.ports.filter(({ name }) => !joined.includes(name))).toEqual([]);
  });

  it('stands on feet that cover no slot and no screw', () => {
    const reach = FOOT.across / 2;
    const isBelow = ({ x, y, width, height }: Area) =>
      plan.feet.some(
        ([footX, footY]) =>
          footX + reach > x &&
          footX - reach < x + width &&
          footY + reach > y &&
          footY - reach < y + height,
      );
    expect([...plan.bottomSlots, ...plan.posts].filter(isBelow)).toEqual([]);
  });

  it('has no sound hole under a part that shows', () => {
    const isUnder = plan.soundHoles.filter(({ x, y }) =>
      deck.front.some(
        (item) => x > item.x && x < item.x + item.width && y > item.y && y < item.y + item.height,
      ),
    );
    expect(isUnder).toEqual([]);
  });
});

describe.each(PLANS)('the model: $title', (plan) => {
  const { deck, ports } = plan;
  const model = caseModel(plan);
  const moduleOf = (name: string) =>
    new RegExp(String.raw`module ${name}\(\) \{[^]*?\n\}`).exec(model)?.[0] ?? '';

  it('cuts one hole in the front for everything that shows', () => {
    const front = moduleOf('front');
    expect(deck.front.filter(({ name }) => !front.includes(`// ${name}`))).toEqual([]);
    expect(front.match(/hull\(\)/g)).toHaveLength(deck.front.filter(({ window }) => window).length);
  });

  it('cuts every socket, and closes every bracket', () => {
    const back = moduleOf('back');
    expect(ports.filter(({ name }) => !back.includes(`// ${name}`))).toEqual([]);
    expect(model.match(/\{/g)?.length).toBe(model.match(/\}/g)?.length);
    expect(model).not.toMatch(/NaN|undefined/);
  });
});

describe.each(PLANS)('the measured drawings: $title', (plan) => {
  const { deck, ports, thickness } = plan;
  const page = measured(plan);

  it('are four sheets that name every socket and its use', () => {
    expect(page.match(/<svg /g)).toHaveLength(4);
    const words = ports.flatMap(({ name, use }) => [name, use]);
    expect(words.filter((word) => !page.includes(`>${word}<`))).toEqual([]);
    expect(page).not.toMatch(/NaN|undefined/);
  });

  it('say how large the case is', () => {
    expect(page).toContain(`The case is ${[deck.width, deck.height, thickness].join(' x ')},`);
  });
});

describe('the three decks', () => {
  it('have the size that their pictures and texts say', () => {
    const sizes = PLANS.map(({ id, deck, thickness }) => [id, deck.width, deck.height, thickness]);
    expect(sizes).toEqual([
      ['separate', 287.1, 188.3, 40],
      ['modules', 296.1, 188.3, 43],
      ['everything', 328.1, 188.3, 43],
    ]);
  });

  it('let air in and out where the Pi is', () => {
    PLANS.forEach(({ parts, edgeSlots, bottomSlots }) => {
      const pi = parts.find(({ name }) => name === 'Raspberry Pi 4');
      const isBesideIt = ({ x, width }: Area) =>
        x < (pi?.x ?? 0) || x + width > (pi?.x ?? 0) + (pi?.width ?? 0);
      expect([...edgeSlots, ...bottomSlots].filter(isBesideIt)).toEqual([]);
    });
  });

  it('have their module sockets at the same place, so that one module fits all', () => {
    const modulesOf = PLANS.map(({ ports }) => ports.filter(({ nuts }) => nuts));
    const places = modulesOf.flatMap((ports) => ports.map((port) => [port.at, depthOf(port)]));
    expect(new Set(places.map(String)).size).toBe(1);
  });
});
