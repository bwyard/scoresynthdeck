import { describe, expect, it } from 'vitest';
import { CHOSEN, CHOSEN_DECK, COMPARED } from './chosen';
import { CAP, PLANNED_AT, reachOf } from './decks';
import { PLANS } from './designs';
import { collide } from './fit';
import type { Item } from './measurements';
import { PAINT } from './paint';

const plan = PLANS.find(({ id }) => id === CHOSEN);

describe('the deck that is drawn', () => {
  it('is the chosen design, with every place, size and name', () => {
    expect(CHOSEN_DECK).toMatchObject({ ...plan?.deck, soundHoles: plan?.soundHoles });
    expect([CHOSEN_DECK.width, CHOSEN_DECK.height]).toEqual([296.1, 188.3]);
  });

  it('has the holes of a speaker on the left and on the right, and one of the microphone', () => {
    const { soundHoles, width } = CHOSEN_DECK;
    const speakers = soundHoles.filter(({ across }) => across > 2);
    const isLeft = speakers.filter(({ x }) => x < 30);
    const isRight = speakers.filter(({ x }) => x > width - 30);
    expect([isLeft.length, isRight.length, soundHoles.length]).toEqual([35, 35, 71]);
  });

  it('is the one of 8 inch among those to compare', () => {
    expect(COMPARED[PLANNED_AT]).toBe(CHOSEN_DECK);
  });
});

describe('the caps of the sliders', () => {
  const { sliders, front, glass } = CHOSEN_DECK;
  const flat = (area: ReturnType<typeof reachOf>) => ({ ...area, z: 0, depth: 1 });
  const others = front.filter((item) => !sliders.includes(item) && item.name !== 'Screen');

  it.each(sliders)('$name moves over nothing else', (slider: Item) => {
    const reach = flat(reachOf(slider));
    const near = sliders.filter((other) => other !== slider).map((other) => flat(reachOf(other)));
    const touched = others.filter((item) => collide(reach, { ...item, z: 0, depth: 1 }));
    expect(touched.map(({ name }) => name)).toEqual([]);
    expect([...near, flat(glass)].some((other) => collide(reach, other))).toBe(false);
  });

  it('go as far as the real ones do', () => {
    const travels = sliders.map((slider) => {
      const { width, height } = reachOf(slider);
      return Math.max(width, height) - CAP.long;
    });
    expect(travels).toEqual([45, 20, 20, 20]);
  });
});

describe('the colours of the case', () => {
  const lightOf = (colour: string) => {
    const [red = 0, green = 0, blue = 0] = [1, 3, 5].map((at) => {
      const part = parseInt(colour.slice(at, at + 2), 16) / 255;
      return part <= 0.04045 ? part / 12.92 : ((part + 0.055) / 1.055) ** 2.4;
    });
    return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
  };
  const contrast = (one: string, other: string) => {
    const [dark = 0, light = 0] = [lightOf(one), lightOf(other)].toSorted((a, b) => a - b);
    return (light + 0.05) / (dark + 0.05);
  };

  it.each([
    ['words', 'case'],
    ['buttonWords', 'button'],
  ] as const)('let %s be read on the %s', (words, ground) => {
    expect(contrast(PAINT[words], PAINT[ground])).toBeGreaterThan(4.5);
  });

  it.each([
    ['button', 'case'],
    ['slot', 'case'],
    ['black', 'case'],
    ['capLine', 'cap'],
    ['cap', 'slot'],
  ] as const)('let the %s be seen on the %s', (part, ground) => {
    expect(contrast(PAINT[part], PAINT[ground])).toBeGreaterThan(3);
  });
});
