import { svelte } from '@sveltejs/vite-plugin-svelte';
import { svelteTesting } from '@testing-library/svelte/vite';
import { defineConfig } from 'vitest/config';

export default defineConfig({
  plugins: [svelte(), svelteTesting()],
  clearScreen: false,
  // The packages are one folder up. Without this, the tests can't find them on Linux.
  server: { port: 5199, strictPort: true, fs: { allow: ['..'] } },
  test: { environment: 'happy-dom', setupFiles: './src/test/setup.ts' },
});
