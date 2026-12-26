import { describe, expect, it } from 'vitest';
import { DECKS, type DeckSize, ROOM } from './decks';
import { collisions } from './fit';
import {
  ARROW_KEYS,
  BUTTONS,
  CASE,
  type Item,
  KEYS,
  KNOBS,
  PADS,
  PICTURE,
  PICTURE_BOX,
  SCREEN,
} from './measurements';

const partsOf = ({ buttons, arrows, pads, knobs, keys }: DeckSize) => [
  ...buttons,
  ...arrows,
  ...pads,
  ...knobs,
  ...keys,
];
const PARTS = [...BUTTONS, ...ARROW_KEYS, ...PADS, ...KNOBS, ...KEYS];
const looks = ({ name, width, height }: Item) => [name, width, height];
const rounded = ({ x, y, ...rest }: Item) => ({ ...rest, x: x.toFixed(3), y: y.toFixed(3) });
const middleOf = ({ x, width }: Pick<Item, 'x' | 'width'>) => x + width / 2;

it('is the deck as it is measured, with the 5 inch screen', () => {
  const [small] = DECKS;
  expect(small && partsOf(small).map(rounded)).toEqual(PARTS.map(rounded));
  expect(small).toMatchObject({ width: CASE.width, height: CASE.height, picture: PICTURE_BOX });
  expect(small?.glass.width).toBeCloseTo(SCREEN.window.width);
  expect(small?.glass.x).toBeCloseTo(SCREEN.window.x);
});

it('has black bars only on the screen of another shape', () => {
  expect(DECKS.filter(({ hasBars }) => hasBars).map(({ panel }) => panel.inches)).toEqual([8]);
});

describe.each(DECKS.map((deck) => ({ inches: deck.panel.inches, deck })))(
  'the deck with a screen of $inches inch',
  ({ deck }) => {
    const { screen, picture, glass, knobs } = deck;

    it('has all the same parts, in the same order and as large', () => {
      expect(partsOf(deck).map(looks)).toEqual(PARTS.map(looks));
    });

    it('has room for all of them', () => {
      const all = [screen, ...partsOf(deck)];
      expect(collisions(all)).toEqual([]);
      const outside = all.filter(
        ({ x, y, width, height }) =>
          x < CASE.wall ||
          y < CASE.wall ||
          x + width > deck.width - CASE.wall ||
          y + height > deck.height - CASE.wall,
      );
      expect(outside).toEqual([]);
    });

    it('shows the picture in its usual shape, all of it in the hole in the front', () => {
      expect(picture.width / picture.height).toBeCloseTo(PICTURE.width / PICTURE.height, 1);
      expect(picture.x).toBeGreaterThan(glass.x);
      expect(picture.y).toBeGreaterThan(glass.y);
      expect(picture.x + picture.width).toBeLessThan(glass.x + glass.width);
      expect(picture.y + picture.height).toBeLessThan(glass.y + glass.height);
      expect(glass.x).toBeGreaterThan(screen.x);
      expect(glass.y).toBeGreaterThan(screen.y);
    });

    it('has every knob under its words on the screen', () => {
      const share = (knob: Item, box: typeof picture) => (middleOf(knob) - box.x) / box.width;
      knobs.forEach((knob, at) => {
        const measured = KNOBS[at];
        expect(measured && share(knob, picture)).toBeCloseTo(
          measured ? share(measured, PICTURE_BOX) : 0,
        );
      });
    });

    it('has the piano as far from the middle as it was measured', () => {
      const [first] = deck.keys;
      const [measured] = KEYS;
      expect(first && middleOf(first) - deck.width / 2).toBeCloseTo(
        measured ? middleOf(measured) - CASE.width / 2 : 0,
      );
    });

    it('fits in the room for all of them', () => {
      expect(deck.width).toBeLessThanOrEqual(ROOM.width);
      expect(deck.height).toBeLessThanOrEqual(ROOM.height);
    });
  },
);
