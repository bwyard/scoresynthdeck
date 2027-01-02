import { describe, expect, it } from 'vitest';
import { CHOSEN_DECK, CHOSEN_PLAN } from './chosen';
import { reachOf } from './decks';
import { collide, collisions, stickingOut } from './fit';
import { LAYOUTS } from './layouts';
import type { Area, Item } from './measurements';

const namesOf = (items: readonly Item[]) => items.map(({ name }) => name).toSorted();
const flat = (area: Area) => ({ ...area, z: 0, depth: 1 });

describe.each(LAYOUTS)('layout $title', ({ deck, items }) => {
  it('has everything the design has, and all of it fits', () => {
    expect(namesOf(items)).toEqual(namesOf(CHOSEN_PLAN.items));
    expect(collisions(items)).toEqual([]);
    expect(stickingOut(items, deck)).toEqual([]);
    expect(namesOf(deck.front)).toEqual(namesOf(CHOSEN_DECK.front));
    expect(namesOf(deck.buttons)).toEqual(namesOf(CHOSEN_DECK.buttons));
  });

  it('keeps the caps of the sliders and the free place away from everything', () => {
    const { sliders, front, free, soundHoles, glass } = deck;
    const others = front.filter((item) => !sliders.includes(item) && item.name !== 'Screen');
    const reaches = sliders.map((slider) => ({ name: slider.name, ...flat(reachOf(slider)) }));
    const kept = free ? [{ name: 'free', ...flat(free) }] : [];
    const near = [...reaches, ...kept].flatMap((one) =>
      [...others, ...reaches, ...kept]
        .filter(({ name }) => name !== one.name)
        .filter((other) => collide(one, flat(other)))
        .map(({ name }) => `${one.name} and ${name}`),
    );
    expect(near).toEqual([]);
    const holes = soundHoles.map(({ x, y }) => flat({ x, y, width: 0.1, height: 0.1 }));
    const covered = [...others, ...reaches, glass].filter((item) =>
      holes.some((hole) => collide(hole, flat(item))),
    );
    expect(covered).toEqual([]);
  });

  it('counts pads, knobs, keys and sliders from left to right', () => {
    const isSorted = (list: readonly Item[]) =>
      list.every(({ x }, at) => at === 0 || x > (list[at - 1]?.x ?? 0));
    const rows = [0, 1, 2, 3].map((row) => deck.pads.slice(row * 4, row * 4 + 4));
    const uprights = deck.sliders.filter(({ name }) => name !== 'Crossfader');
    const lowest = Math.max(...deck.keys.map(({ y }) => y));
    const white = deck.keys.filter(({ y }) => y === lowest);
    const black = deck.keys.filter(({ y }) => y < lowest);
    expect([...rows, deck.knobs, white, black, uprights].map(isSorted)).not.toContain(false);
    expect(deck.arrows.map(({ name }) => name)).toEqual(['▲', '◀', 'OK', '▶', '▼']);
    const [up, left, ok, right, down] = deck.arrows;
    expect([left, up, right].map((it) => it?.x)).toEqual(
      [left, up, right].map((it) => it?.x).toSorted((a = 0, b = 0) => a - b),
    );
    expect([up?.x, down?.x]).toEqual([ok?.x, ok?.x]);
  });

  it('has each knob under its own place on the screen', () => {
    const { picture, knobs, knobsFrom } = deck;
    const placeOf = ({ x, width }: Item) =>
      Math.floor(((x + width / 2 - picture.x) / picture.width) * 5);
    expect(knobs.map(placeOf)).toEqual(knobs.map((_, at) => at + knobsFrom));
  });
});

it('the last one is the one before it in a mirror', () => {
  const [, byHand, mirrored] = LAYOUTS.map(({ deck }) => deck);
  const middle = (name: string, deck = byHand) => {
    const item = deck?.front.find((one) => one.name === name);
    return (item?.x ?? 0) + (item?.width ?? 0) / 2;
  };
  ['Play', 'Undo', 'Octave +', 'Scroll knob', 'Crossfader', 'Screen'].forEach((name) => {
    expect(middle(name, mirrored)).toBeCloseTo(CHOSEN_DECK.width - middle(name), 5);
  });
});
