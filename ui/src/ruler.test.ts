import { describe, expect, it } from 'vitest';
import { createRuler, scaleAt, SCALES, stepOf } from './ruler.svelte';

const createStore = () => {
  const kept = new Map<string, string>();
  return {
    getItem: (name: string) => kept.get(name) ?? null,
    setItem: (name: string, text: string) => {
      kept.set(name, text);
    },
  };
};

describe('the ruler', () => {
  const small = { width: 1280, height: 720 };
  const large = { width: 2560, height: 1440 };

  it('remembers every size of monitor by itself', () => {
    const store = createStore();
    createRuler(store, () => small).keep(4.5);
    expect(createRuler(store, () => small).scale).toBe(4.5);
    expect(createRuler(store, () => large).scale).toBeUndefined();
    expect(createRuler(store, () => ({ ...small, height: 800 })).scale).toBeUndefined();
  });

  it.each([SCALES.least, SCALES.most])('takes the ends of the slider: %d', (scale) => {
    const store = createStore();
    createRuler(store, () => small).keep(scale);
    expect(createRuler(store, () => small).scale).toBe(scale);
  });

  it.each([
    { inches: 55, wide: 1920 },
    { inches: 75, wide: 1920 },
    { inches: 85, wide: 1920 },
    { inches: 75, wide: 1280 },
  ])('fits a $inches inch monitor that is $wide pixels wide', ({ inches, wide }) => {
    const millimetres = (inches * 25.4 * 16) / Math.hypot(16, 9);
    const scale = wide / millimetres;
    const store = createStore();
    createRuler(store, () => small).keep(scale);
    expect(createRuler(store, () => small).scale).toBe(scale);
  });

  it('knows the size until the window closes when nothing can be stored', () => {
    const ruler = createRuler({ getItem: () => null, setItem: () => undefined }, () => small);
    expect(ruler.scale).toBeUndefined();
    ruler.keep(4.5);
    expect(ruler.scale).toBe(4.5);
  });

  it('has steps that are equally large for a small and a large card, and small ones', () => {
    const growth = [0, 400, stepOf(SCALES.most) - 2].map((at) => scaleAt(at + 1) / scaleAt(at));
    growth.forEach((by) => {
      expect(by).toBeCloseTo(growth[0] ?? 0, 6);
      expect(by).toBeGreaterThan(1);
      expect(by).toBeLessThan(1.003);
    });
    expect(scaleAt(0)).toBe(SCALES.least);
    expect(scaleAt(stepOf(SCALES.most))).toBe(SCALES.most);
    expect(stepOf(scaleAt(777))).toBe(777);
  });

  it.each(['', 'wide', '-3', '0.49', '14.01', 'NaN'])(
    'forgets what can not be right: "%s"',
    (text) => {
      const store = { getItem: () => text, setItem: () => undefined };
      expect(createRuler(store, () => small).scale).toBeUndefined();
    },
  );
});
