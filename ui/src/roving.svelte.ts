import { inRange } from './notes';

/**
 * Many buttons side by side that Tab goes to only once. After that the arrows go from one to the next, in rows of
 * `columns`.
 */
export const createRoving = (count: () => number, columns: number) => {
  const WAYS: Readonly<Record<string, number>> = {
    ArrowLeft: -1,
    ArrowRight: 1,
    ArrowUp: -columns,
    ArrowDown: columns,
  };
  let now = $state(0);
  return {
    /** Only the one where somebody was last is a stop for Tab. */
    tabindex: (at: number) => (at === now ? 0 : -1),
    /** Which one this key goes to, if it is an arrow. */
    after: (at: number, key: string) => {
      const way = WAYS[key];
      if (way === undefined) return undefined;
      now = inRange(at + way, 0, count() - 1);
      return now;
    },
    stay: (at: number) => {
      now = at;
    },
  };
};
