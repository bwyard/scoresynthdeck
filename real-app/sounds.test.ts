import { readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { type App, createApp } from './app';
import { hear, hearNothing, saveSong, showSound, SOUNDS, STATUS } from './checks';

const real = createApp({ width: 1280, height: 900 });
let app: App;
beforeAll(async () => {
  app = await real.open();
});
afterAll(() => real.close(app));

const TITLE = '.screen strong';
const PATH = '.device h2';

const hasRoom = async () => {
  expect(await app.textThatDoesNotFit()).toEqual([]);
};
const openGroup = async (group: string) => {
  await app.pressOnScreen('Main');
  await app.pressOnScreen('Sounds');
  await app.pressOnScreen(group);
};
const type = async (letters: string) => {
  await app.pressOnScreen('Clear');
  await letters.split('').reduce(async (before, letter) => {
    await before;
    await app.pressOnScreen(letter);
  }, Promise.resolve());
};
const keptFiles = () => readdirSync(app.songs).filter((name) => /^sound-\d+\.json$/.test(name));
const soundOf = async () => {
  const { name } = await saveSong(app);
  return readFileSync(join(app.songs, `${name}.wav`));
};

describe('a sound that somebody changed', () => {
  it('is kept under a name', async () => {
    await app.press('Note 60');
    await openGroup('Leads');
    await showSound(app, 'Big mono');
    await app.pressOnScreen('Big mono');
    await app.pressOnScreen('Main');
    await app.pressOnScreen('Shape');
    await app.set('Filter', '40');
    await app.set('Start', '20');
    await openGroup('My sounds');
    await expect.poll(() => app.text('.device')).toContain('Nothing is kept yet');
    await hasRoom();
    await app.pressOnScreen('Keep this sound');
    await hasRoom();
    await type('RUST');
    await app.pressOnScreen('Keep it');
    await expect.poll(() => app.text(PATH)).toBe('Piano › My sounds › Rust');
    await hasRoom();
    expect(keptFiles()).toHaveLength(1);
    await app.pressOnScreen('Keep this sound');
    await app.pressOnScreen('Keep it');
    await expect.poll(() => app.text(PATH)).toBe('Piano › My sounds › Rust 2');
    expect(keptFiles()).toHaveLength(2);
    await app.pressOnScreen('Throw away');
    await hasRoom();
    await app.pressOnScreen('Yes, throw away');
    await expect.poll(() => app.texts(SOUNDS)).toEqual(['Rust']);
    expect(keptFiles()).toHaveLength(1);
  });

  it('plays on a pad of a new song, with everything that was changed', async () => {
    await app.press('New');
    await app.press('Pad 5');
    await openGroup('My sounds');
    await hearNothing(app);
    await hear(app, () => app.pressOnScreen('Rust'));
    await app.pressOnScreen('Main');
    await expect.poll(() => app.text(TITLE)).toBe('Rust');
    // The knobs are still those of Shape.
    await expect.poll(() => app.text('.device .knobs')).toMatch(/Start 20.*Filter 40/);
    await app.press('Undo');
    await expect.poll(() => app.text(TITLE)).not.toContain('Rust');
    await openGroup('My sounds');
    await app.pressOnScreen('Rust');
    await hearNothing(app);
    await hear(app, () => app.press('Pad 5'));
  });

  it('stays in the song as it was when it is thrown away', async () => {
    await app.pressOnScreen('Beat');
    await app.pressOnScreen('Step 1 of pad 5');
    const before = await soundOf();
    writeFileSync(join(app.songs, 'sound-7.json'), '{ half');
    await openGroup('My sounds');
    await expect.poll(() => app.texts(SOUNDS)).toHaveLength(2);
    await app.pressOnScreen('Sound without a name');
    await expect.poll(() => app.text('.device')).toContain('the file is damaged');
    await expect.poll(() => app.text(STATUS)).toContain("can't be used");
    await hasRoom();
    await app.pressOnScreen('Rust');
    await app.pressOnScreen('Throw away');
    await app.pressOnScreen('Yes, throw away');
    await expect.poll(() => app.texts(SOUNDS)).toHaveLength(1);
    expect(keptFiles()).toEqual(['sound-7.json']);
    expect((await soundOf()).equals(before)).toBe(true);
    await hearNothing(app);
    await hear(app, () => app.press('Pad 5'));
  });
});
