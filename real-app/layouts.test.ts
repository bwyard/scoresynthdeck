import { setTimeout as pause } from 'node:timers/promises';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { type App, createApp } from './app';
import { hear, hearNothing, STATUS, STEPS_ON, openSteps } from './checks';

const real = createApp({ width: 1920, height: 1000, isDrawn: true });
let app: App;
beforeAll(async () => {
  app = await real.open();
});
afterAll(() => real.close(app));

const STEPS = 16;
/** With fewer pictures in a second, a press is seen and heard too late. */
const FLUENT = 15;
/** A beat is never this many seconds quieter than it is on its own. */
const SPARE = 0.1;

describe('trying other layouts and sizes', () => {
  it('plays a beat that is never quiet for long', async () => {
    await app.press('Pad 1');
    await openSteps(app);
    await Array.from({ length: STEPS }, (_, at) => `Step ${String(at + 1)}`).reduce(
      async (before, step) => {
        await before;
        await app.pressOnScreen(step);
      },
      Promise.resolve(),
    );
    await expect.poll(async () => (await app.texts(STEPS_ON)).length).toBe(STEPS);
    await hearNothing(app);
    await hear(app, () => app.press('Play'));
  });

  it('keeps drawing while it plays, also in a large window', async () => {
    await app.resize(1920, 1000);
    await expect.poll(app.sizes).toMatchObject({ window: { width: 1920, height: 1000 } });
    await pause(1000);
    expect(await app.picturesIn(3000)).toBeGreaterThan(3 * FLUENT);
    await app.resize(1080, 800);
    await expect.poll(app.sizes).toMatchObject({ window: { width: 1080, height: 800 } });
  });

  it('switches while the song plays, and no gap is heard', async () => {
    await pause(1000);
    app.ear.forget();
    await pause(3000);
    const usual = app.ear.quiet();
    expect(usual).toBeLessThan(0.3);
    await app.press('Try layouts and sizes');
    app.ear.forget();
    const names = ['Buttons B', 'Buttons C', '5 inch', '7 inch', '8 inch', 'Buttons Now'];
    await names.reduce(async (before, name) => {
      await before;
      await app.press(name);
      await pause(700);
    }, Promise.resolve());
    expect(app.ear.most()).toBeGreaterThan(0.02);
    expect(app.ear.quiet()).toBeLessThan(usual + SPARE);
    await app.press('Play');
    await hearNothing(app);
  });

  it.each(['Now', 'B', 'C'])('plays with layout %s, and moves its sliders', async (layout) => {
    await app.press(`Buttons ${layout}`);
    await hear(app, () => app.press('Pad 16'));
    await hearNothing(app);
    await hear(app, () => app.press('Key 25', 'window', 300));
    await app.drag('Volume', 1, 0.5);
    await expect.poll(() => app.text(STATUS)).toMatch(/Volume: (4[89]|5[0-2])$/);
    await app.drag('Volume', 0.5, 1);
    await expect.poll(() => app.text(STATUS)).toBe('Volume: 100');
    await app.press('Octave +');
    await app.press('Octave −');
    await hear(app, () => app.press('Play'));
    await app.press('Play');
    await hearNothing(app);
  });

  it.each([
    { scale: 1.2, step: '350', opens: 'True size' },
    { scale: 0.5, step: '0', opens: 'Measure again' },
  ])('moves a slider down and up at $scale pixels per millimeter', async ({ step, opens }) => {
    await app.press(opens);
    await app.set('Width of the card', step);
    await app.press('It fits');
    await app.drag('Volume', 1, 0.5);
    await expect.poll(() => app.text(STATUS)).toMatch(/Volume: (4|5)[0-9]$/);
    const half = Number(/[0-9]+$/.exec(await app.text(STATUS))?.[0]);
    await app.drag('Volume', half / 100, 1);
    await expect.poll(() => app.text(STATUS)).toBe('Volume: 100');
  });

  it('goes back to the start, and to the deck', async () => {
    await app.press('Back to the start');
    await expect.poll(() => app.text('.words')).toContain('As it is planned today.');
    await app.press('Done');
    await expect.poll(() => app.text('.bar')).toContain('More controls');
  });
});
