import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { setTimeout } from 'node:timers/promises';
import { afterAll, beforeAll, expect, it } from 'vitest';
import { readNotes } from '../ui/src/click-report';
import { type App, createApp } from './app';

const real = createApp({ width: 1280, height: 900, isDrawn: true });
let app: App;
beforeAll(async () => {
  app = await real.open();
});
afterAll(() => real.close(app));

const file = () => join(app.songs, 'click-notes.jsonl');
const notes = () => (existsSync(file()) ? readNotes(readFileSync(file(), 'utf8')) : []);
const press = (names: readonly string[]) =>
  names.reduce(async (before, name) => {
    await before;
    await app.pressOnScreen(name);
  }, Promise.resolve());

it('writes click notes to one file, only while they are on, until they are thrown away', async () => {
  await press(['Song effects', 'Settings', 'Click notes']);
  expect(existsSync(file())).toBe(false);
  await press(['Write click notes: off', 'Main', 'Song effects']);
  await app.press('▼');
  await app.press('Play');
  await expect.poll(() => notes().map(({ name }) => name)).toContain('Play');
  const seen = notes().map(({ page, name, by, did }) => [page, name, by, did].join(' / '));
  expect(seen[0]).toBe('Click notes / Main / touch / true');
  expect(seen).toContain('Main / Song effects / touch / true');
  expect(seen).toContain('Main / Play / touch / true');
  expect(notes().filter(({ by }) => by === 'arrows')).toHaveLength(1);

  await app.press('Play');
  await press(['Settings', 'Click notes', 'Write click notes: on']);
  await expect.poll(() => notes().at(-1)?.name).toBe('Click notes');
  await press(['Throw the notes away', 'Yes, throw away']);
  await expect.poll(() => existsSync(file())).toBe(false);
  await press(['Main', 'Song effects']);
  // Longer than it takes until notes are written.
  await setTimeout(3_000);
  expect(existsSync(file())).toBe(false);
});
