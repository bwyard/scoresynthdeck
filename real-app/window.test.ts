import { existsSync } from 'node:fs';
import { join } from 'node:path';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { type App, createApp } from './app';
import { GROUPS, hear, hearNothing, SOUNDS, STATUS, STEPS_ON, textThatDoesNotFit } from './checks';

const real = createApp({ width: 1280, height: 900 });
let app: App;
beforeAll(async () => {
  app = await real.open();
});
afterAll(() => real.close(app));

const LAYERS = '.screen [title="Turn this layer off"]';

describe('the window on a computer', () => {
  it('is quiet until a pad is played', async () => {
    await expect.poll(() => app.texts('[aria-label^="Pad "]')).toHaveLength(16);
    await hearNothing(app);
    await hear(app, () => app.press('Pad 1'));
    await hearNothing(app);
  });

  it('gives a pad another sound, and plays it', async () => {
    await app.press('Pad 3');
    await hearNothing(app);
    await app.press('Sounds');
    const group = (await app.texts(GROUPS))[1] ?? '';
    await app.pressOnScreen(group);
    const sound = (await app.texts(SOUNDS))[1] ?? '';
    await hear(app, () => app.pressOnScreen(sound));
    await app.press('Sounds');
    await expect.poll(() => app.text('.screen strong')).toBe(sound);
    expect(await app.text('.screen .line')).toContain(`Pad 3 › ${group}`);
    expect(await app.text('[aria-label^="Pad 3,"]')).toContain(sound);
  });

  it('plays a beat round and round, until it is stopped', async () => {
    await app.press('Pad 1');
    await app.press('Step 1');
    await app.press('Step 9');
    await expect.poll(() => app.text('[aria-label^="Pad 1,"]')).toContain('2 steps');
    await hearNothing(app);
    await hear(app, () => app.press('Play'));
    await expect.poll(() => app.text('.screen .line')).toContain('Bar 2');
    await hear(app);
    await app.press('Stop');
    await expect.poll(() => app.text('.screen .line')).toContain('Stopped');
    await hearNothing(app);
  });

  it('records what is played as a layer', async () => {
    await app.press('Record');
    await expect.poll(() => app.text('.screen .hot')).toContain('Get ready');
    await expect.poll(() => app.text('.screen .hot')).toContain('Bar 1');
    await app.press('Note 60', 'window', 300);
    await app.press('Finish');
    await expect.poll(() => app.text(STATUS)).toBe('Undo takes the last layer away');
    expect(await app.texts(LAYERS)).toHaveLength(1);
    await app.press('Stop');
  });

  it('saves the song as a sound file, and opens it again', async () => {
    await app.press('Save');
    await expect.poll(() => app.text(STATUS)).toMatch(/song-\d+\.wav$/);
    const file = /song-\d+\.wav$/.exec(await app.text(STATUS))?.[0] ?? '';
    expect(existsSync(join(app.songs, file)), `${file} is in the folder`).toBe(true);

    await app.press('New');
    await expect.poll(() => app.texts(LAYERS)).toHaveLength(0);
    expect(await app.texts(STEPS_ON)).toHaveLength(0);

    await app.press('Songs');
    await expect.poll(() => app.texts('.songs .list button')).toHaveLength(1);
    await app.pressOnScreen(await app.text('.songs .list button'));
    await expect.poll(() => app.texts(LAYERS)).toHaveLength(1);
    await app.press('Pad 1');
    await expect.poll(() => app.texts(STEPS_ON)).toHaveLength(2);
  });

  it('shows a guide from the help on the deck', async () => {
    await app.press('Help');
    await expect.poll(() => app.text('h1')).toBe('Make your first song');
    await app.press('Show me on the deck');
    await expect.poll(() => app.texts('[data-pointed]')).toHaveLength(3);
    await app.press('Close');
    await expect.poll(() => app.texts('[data-pointed]')).toHaveLength(0);
  });

  it('has room for all text on its screen', async () => {
    expect(await textThatDoesNotFit(app)).toEqual([]);
  });

  it('shows the real deck, which plays too', async () => {
    await app.press('See the real deck');
    await expect.poll(() => app.text('.bar')).toContain('The real deck');
    expect(await textThatDoesNotFit(app)).toEqual([]);
    await hearNothing(app);
    await hear(app, () => app.press('Pad 1'));
    await app.press('Back');
  });

  it('still shows everything in the lowest window', async () => {
    await app.resize(960, 660);
    await expect.poll(app.sizes).toMatchObject({ window: { width: 960, height: 660 } });
    const { window, page } = await app.sizes();
    expect(page).toEqual(window);
    expect(await textThatDoesNotFit(app)).toEqual([]);
    await app.press('Pad 16');
    await expect.poll(() => app.text('.screen .line')).toContain('Pad 16');
    await app.press('Note 48');
    await expect.poll(() => app.text('.screen .line')).toContain('Piano');
  });
});
