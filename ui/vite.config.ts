import { svelte } from '@sveltejs/vite-plugin-svelte';
import { svelteTesting } from '@testing-library/svelte/vite';
import { defineConfig } from 'vitest/config';

const PIXELS_IN_REM = 16;
/**
 * The browser of Linux does not zoom a `rem` with the rest. A pixel it does, so every `rem` is made into those.
 * Without this, "Put on step 1" on Notes is too wide for its button in a window of 960 x 600. Only the test of the
 * real app on Linux finds that.
 */
const remToPixels = {
  postcssPlugin: 'rem-to-pixels',
  Declaration: (declaration: { value: string }) => {
    const value = declaration.value.replace(
      /([0-9.]+)rem(?![a-z])/g,
      (_, size: string) => `${String(Number(size) * PIXELS_IN_REM)}px`,
    );
    if (value !== declaration.value) declaration.value = value;
  },
};

export default defineConfig({
  plugins: [svelte(), svelteTesting()],
  css: { postcss: { plugins: [remToPixels] } },
  clearScreen: false,
  // The packages are one folder up. Without this, the tests can't find them on Linux.
  server: { port: 5199, strictPort: true, fs: { allow: ['..'] } },
  test: {
    environment: 'happy-dom',
    // Only stops a test that hangs. It says nothing about how fast one should be.
    testTimeout: 30_000,
    // Leaves the computer usable while they run.
    maxWorkers: 4,
    setupFiles: './src/test/setup.ts',
    // With the styles, so that a test can see how large everything is.
    css: true,
    coverage: {
      provider: 'v8',
      include: ['src/**/*.{ts,svelte}'],
      exclude: ['src/**/*.test.ts', 'src/test/**', 'src/types/**'],
      reporter: ['text'],
      reportsDirectory: '../node_modules/.coverage',
      // Just under what it is today. When it gets better, make these higher.
      thresholds: { statements: 95, branches: 85, functions: 94, lines: 94 },
    },
  },
});
