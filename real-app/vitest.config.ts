import { defineConfig } from 'vitest/config';

export default defineConfig({
  test: {
    // Each test goes on where the last one ended, so after a mistake the rest says nothing.
    bail: 1,
    fileParallelism: false,
    testTimeout: 30_000,
    hookTimeout: 60_000,
    expect: { poll: { timeout: 10_000, interval: 50 } },
  },
});
