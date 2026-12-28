import { describe, expect, it } from 'vitest';
import { DECKS } from './decks';
import { collide, collisions, deepest, stickingOut, thickness } from './fit';
import { ARROW_KEYS, BUTTONS, CASE, KEYS, KNOBS, PADS, PICTURE_BOX, SCREEN } from './measurements';
import { paper } from './paper';

describe('the deck', () => {
  it('has every key, pad, button and knob the panel reads', () => {
    expect([KEYS, PADS, [...BUTTONS, ...ARROW_KEYS], KNOBS].map((items) => items.length)).toEqual([
      25, 16, 12, 5,
    ]);
  });
});

describe('the front', () => {
  const { window } = SCREEN;

  it('shows the whole picture and at most 1 mm of the black border', () => {
    const sides = [
      PICTURE_BOX.x - window.x,
      PICTURE_BOX.y - window.y,
      window.x + window.width - PICTURE_BOX.x - PICTURE_BOX.width,
      window.y + window.height - PICTURE_BOX.y - PICTURE_BOX.height,
    ];
    expect(Math.min(...sides)).toBeGreaterThan(0);
    expect(Math.max(...sides)).toBeLessThanOrEqual(1);
  });

  it('holds the screen on every side', () => {
    expect(window.x).toBeGreaterThan(SCREEN.x);
    expect(window.y).toBeGreaterThan(SCREEN.y);
    expect(window.x + window.width).toBeLessThan(SCREEN.x + SCREEN.width);
    expect(window.y + window.height).toBeLessThan(SCREEN.y + SCREEN.height);
  });
});

describe('the check', () => {
  const moved = { ...SCREEN, name: 'Other', x: SCREEN.x + SCREEN.width };

  it('finds two things in one place, but lets them touch', () => {
    expect(collide(SCREEN, moved)).toBe(false);
    expect(collisions([SCREEN, { ...moved, x: moved.x - 1 }])).toEqual([['Screen', 'Other']]);
    expect(collide(SCREEN, { ...SCREEN, y: SCREEN.y + SCREEN.height })).toBe(false);
    expect(collide(SCREEN, { ...SCREEN, z: SCREEN.depth })).toBe(false);
  });

  it('finds what sticks out of the case', () => {
    const { wall, width, height } = CASE;
    const inside = {
      ...SCREEN,
      x: wall,
      y: wall,
      width: width - 2 * wall,
      height: height - 2 * wall,
    };
    expect(stickingOut([inside], CASE)).toEqual([]);
    const out = [
      { ...inside, name: 'Left', x: wall - 0.1 },
      { ...inside, name: 'Top', y: wall - 0.1 },
      { ...inside, name: 'Right', width: inside.width + 0.1 },
      { ...inside, name: 'Bottom', height: inside.height + 0.1 },
    ];
    expect(stickingOut(out, CASE)).toEqual(['Left', 'Top', 'Right', 'Bottom']);
  });

  it('knows what makes the case thick', () => {
    const deep = { ...SCREEN, name: 'Deep', depth: 30 };
    expect(deepest([SCREEN, deep]).name).toBe('Deep');
    expect(thickness([SCREEN, deep])).toBe(30 + 2 * CASE.wall);
  });
});

describe.each(DECKS.map((deck) => ({ inches: deck.panel.inches, deck })))(
  'the drawings with a screen of $inches inch',
  ({ deck }) => {
    it('are at real size, on as much paper as it needs', () => {
      const page = paper(deck);
      const isWide = deck.width > 270;
      expect(page).toContain(isWide ? 'viewBox="0 0 215.9 279.4"' : 'viewBox="0 0 279.4 215.9"');
      expect(page).toContain(isWide ? 'width: 215.9mm' : 'width: 279.4mm');
      expect(page.match(/<svg /g)).toHaveLength(isWide ? 2 : 1);
      expect(page.match(/<text x=/g)).toHaveLength(deck.front.length);
      expect(page.includes('Cut one sheet')).toBe(isWide);
    });
  },
);
