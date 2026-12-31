import type { Store } from './buttons.svelte';

/** Every bank card in the world has this size, in millimetres. */
export const CARD = { width: 85.6, height: 53.98 } as const;
/** Pixels per millimetre. A television has few of them. */
export const SCALES = { least: 0.5, most: 14, usual: 96 / 25.4 } as const;

/** How much larger the card gets with every step of its slider. */
const GROWTH = 1.0025;
export const scaleAt = (step: number) => Math.min(SCALES.most, SCALES.least * GROWTH ** step);
export const stepOf = (scale: number) =>
  Math.round(Math.log(scale / SCALES.least) / Math.log(GROWTH));

const nameOf = ({ width, height }: Pick<Screen, 'width' | 'height'>) =>
  `true size ${String(width)} x ${String(height)}`;

const read = (text: string | null) => {
  const kept = Number(text ?? NaN);
  return kept >= SCALES.least && kept <= SCALES.most ? kept : undefined;
};

/** Knows how large a millimetre is on this monitor, once somebody has held a bank card to it. */
export const createRuler = (
  store: Store,
  monitor: () => Pick<Screen, 'width' | 'height'> = () => window.screen,
) => {
  let kept = $state.raw<Readonly<Record<string, number>>>({});
  return {
    /** Pixels per millimetre. Nothing for a monitor that was not measured. */
    get scale() {
      const name = nameOf(monitor());
      return kept[name] ?? read(store.getItem(name));
    },
    keep: (scale: number) => {
      const name = nameOf(monitor());
      kept = { ...kept, [name]: scale };
      store.setItem(name, String(scale));
    },
  };
};

export type Ruler = ReturnType<typeof createRuler>;
