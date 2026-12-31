import { setTimeout as pause } from 'node:timers/promises';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { type App, createApp } from './app';
import { hear, hearNothing, STATUS, STEPS_ON, TEXTS } from './checks';

const real = createApp({ width: 1280, height: 900, isDrawn: true });
let app: App;
beforeAll(async () => {
  app = await real.open();
});
afterAll(() => real.close(app));

/** A pad begins in Group 1, and the piano keys in Group 2. */
const PAD = 'Pad 1';
const KEY = 'Key 13';
const ROWS = '.device [aria-label="Sounds in this part"] [role=group] > button:first-child > span';
const SILENT = 0.0005;
const AUDIBLE = 0.02;

const loudnessOf = async (name: string) => {
  await hearNothing(app);
  app.ear.forget();
  await app.press(name, 'window', 300);
  await pause(300);
  return app.ear.most();
};
/** Every slider glides, so a note right after it would still be heard as before. */
const drag = async (name: string, from: number, to: number, says: RegExp | string) => {
  await app.drag(name, from, to);
  await expect.poll(() => app.text(STATUS)).toMatch(says);
  await pause(200);
};

describe('the deck the computer opens with', () => {
  it('plays with its pads and its keys', async () => {
    await expect.poll(() => app.texts('[aria-label^="Pad "]')).toHaveLength(16);
    await hearNothing(app);
    await hear(app, () => app.press(PAD));
    await hearNothing(app);
    await hear(app, () => app.press(KEY, 'window', 300));
  });

  it.each([
    { name: 'Group 1', own: PAD, other: KEY },
    { name: 'Group 2', own: KEY, other: PAD },
  ])('$name makes only its own sounds softer, and silent', async ({ name, own, other }) => {
    const full = await loudnessOf(own);
    await drag(name, 1, 0.3, new RegExp(`${name}: (2[89]|3[0-2])$`));
    const soft = await loudnessOf(own);
    expect(soft).toBeGreaterThan(0.002);
    expect(soft).toBeLessThan(full * 0.7);
    await drag(name, 0.3, 0, `${name}: 0`);
    expect(await loudnessOf(own)).toBeLessThan(SILENT);
    expect(await loudnessOf(other)).toBeGreaterThan(AUDIBLE);
    await drag(name, 0, 1, `${name}: 100`);
    expect(await loudnessOf(own)).toBeGreaterThan(AUDIBLE);
  });

  it('Crossfader goes from one group to the other, and both are heard in the middle', async () => {
    await drag('Crossfader', 0.5, 0, 'Crossfader: Only group 1');
    expect(await loudnessOf(PAD)).toBeGreaterThan(AUDIBLE);
    expect(await loudnessOf(KEY)).toBeLessThan(SILENT);
    await drag('Crossfader', 0, 1, 'Crossfader: Only group 2');
    expect(await loudnessOf(PAD)).toBeLessThan(SILENT);
    expect(await loudnessOf(KEY)).toBeGreaterThan(AUDIBLE);
    await drag('Crossfader', 1, 0.5, 'Crossfader: ');
    expect(await loudnessOf(PAD)).toBeGreaterThan(AUDIBLE);
    expect(await loudnessOf(KEY)).toBeGreaterThan(AUDIBLE);
  });

  it('Volume makes everything softer, and silent', async () => {
    const full = await loudnessOf(KEY);
    await drag('Volume', 1, 0.3, /Volume: (2[89]|3[0-2])$/);
    const soft = await loudnessOf(KEY);
    expect(soft).toBeGreaterThan(0.002);
    expect(soft).toBeLessThan(full / 2);
    await drag('Volume', 0.3, 0, 'Volume: 0');
    expect(await loudnessOf(KEY)).toBeLessThan(SILENT);
    expect(await loudnessOf(PAD)).toBeLessThan(SILENT);
    await drag('Volume', 0, 1, 'Volume: 100');
    expect(await loudnessOf(PAD)).toBeGreaterThan(AUDIBLE);
  });

  it('has a last step that a mouse can click everywhere, also with more rows than fit', async () => {
    await app.pressOnScreen('Beat grid');
    await [1, 2, 3, 4, 5, 6, 7].reduce(async (before, pad) => {
      await before;
      await app.pressOnScreen('Add');
      await app.press(`Pad ${String(pad)}`);
      await app.pressOnScreen('Add this sound');
      await expect.poll(() => app.texts(ROWS)).toHaveLength(pad);
    }, Promise.resolve());
    const [name = ''] = await app.texts(ROWS);
    const click = async (right: number, pressed: number) => {
      await app.holdOnScreen(`Step 16 of ${name}`, right, 0.5);
      await app.letGo();
      await expect.poll(() => app.texts(STEPS_ON)).toHaveLength(pressed);
    };
    await click(0.1, 1);
    await click(0.5, 0);
    await click(0.9, 1);
    await app.press('Undo');
    await app.press('Undo');
    await app.press('Undo');
    await app.pressOnScreen('Main');
  });

  it('is whole in the smallest window, without scrolling', async () => {
    await app.resize(960, 600);
    await expect.poll(app.sizes).toMatchObject({ window: { width: 960, height: 600 } });
    const { window, page } = await app.sizes();
    expect(page).toEqual(window);
    await hearNothing(app);
    // Each of these is only pressed when it is inside the window.
    await hear(app, () => app.press('Pad 16'));
    await app.press('Octave −');
    await app.press('Key 1');
    await drag('Volume', 1, 0.5, /Volume: (4[89]|5[0-2])$/);
  });

  it.each(TEXTS)('has room there for all text on $where', async ({ look }) => {
    expect(await look(app)).toEqual([]);
  });
});
