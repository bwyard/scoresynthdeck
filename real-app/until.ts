import { vi } from 'vitest';

/** Waits until something is so, and says what is wrong when that takes too long. */
export const until = (is: () => boolean | Promise<boolean>, otherwise: () => string) =>
  vi.waitFor(
    async () => {
      if (!(await is())) throw new Error(otherwise());
    },
    { timeout: 15_000, interval: 50 },
  );
