import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { type App, createApp } from './app';
import { GROUPS, hear, hearNothing, SOUNDS, STATUS, STEPS_ON, textThatDoesNotFit } from './checks';

/** The size of the screen in the handheld. */
const SCREEN = { width: 1280, height: 720 };
/** The names of the knobs stick out below the screen, so it can scroll. Make this 0 when that is repaired. */
const TOO_HIGH = 1;

const real = createApp({ ...SCREEN, device: true });
let app: App;
beforeAll(async () => {
  app = await real.open();
  // Nothing here makes a window as large as the screen, as on the deck, so this does.
  await app.resize(SCREEN.width, SCREEN.height);
});
afterAll(() => real.close(app));

describe('the deck itself', () => {
  it('fills its screen, and shows nothing else', async () => {
    await expect.poll(app.sizes).toMatchObject({ window: SCREEN });
    const { page } = await app.sizes();
    expect(page.width).toBe(SCREEN.width);
    expect(page.height).toBeLessThanOrEqual(SCREEN.height + TOO_HIGH);
    expect(await app.texts('button:not(.device *)')).toEqual([]);
  });

  it('has room for all text on every page', async () => {
    expect(await textThatDoesNotFit(app)).toEqual([]);
  });

  it('plays a sound that is picked', async () => {
    await hearNothing(app);
    await app.pressOnScreen('Sounds');
    await app.pressOnScreen((await app.texts(GROUPS))[1] ?? '');
    const sound = (await app.texts(SOUNDS))[0] ?? '';
    await hear(app, () => app.pressOnScreen(sound));
    await app.pressOnScreen('Main');
    await expect.poll(() => app.text('.screen strong')).toBe(sound);
  });

  it('makes a beat, saves it and opens it again', async () => {
    await app.pressOnScreen('Beat');
    await app.pressOnScreen('Step 5');
    await expect.poll(() => app.texts(STEPS_ON)).toHaveLength(1);
    await app.pressOnScreen('Songs');
    await app.pressOnScreen('Save this song');
    await expect.poll(() => app.text(STATUS)).toMatch(/song-\d+\.wav$/);
    await app.pressOnScreen('New song');
    await expect.poll(() => app.text(STATUS)).toContain('Undo brings the song back');
    await app.pressOnScreen(await app.text('.songs .list button'));
    await app.pressOnScreen('Beat');
    await expect.poll(() => app.texts(STEPS_ON)).toHaveLength(1);
  });
});
