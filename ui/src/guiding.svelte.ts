import type { Guide } from './help';

/** Goes through a guide step by step, while the deck can be played. */
export const createCoach = () => {
  let guide = $state.raw<Guide | null>(null);
  let at = $state(0);
  const end = () => {
    guide = null;
  };
  return {
    get guide() {
      return guide;
    },
    get at() {
      return at;
    },
    get step() {
      return guide?.steps[at] ?? '';
    },
    start: (next: Guide) => {
      guide = next;
      at = 0;
    },
    next: () => {
      if (at + 1 < (guide?.steps.length ?? 0)) at = at + 1;
      else end();
    },
    back: () => {
      at = Math.max(at - 1, 0);
    },
    end,
  };
};

export type Coach = ReturnType<typeof createCoach>;
