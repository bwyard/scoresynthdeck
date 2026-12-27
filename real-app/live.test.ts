import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { setTimeout as wait } from 'node:timers/promises';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { type App, createApp } from './app';
import { hear, hearNothing, PLACES, saveSong, STATUS, STEPS_ON } from './checks';

const real = createApp({ width: 1280, height: 900 });
let app: App;
beforeAll(async () => {
  app = await real.open();
});
afterAll(() => real.close(app));

const KEY_DOWN = [0x90, 60, 100] as const;
const KEY_UP = [0x80, 60, 0] as const;
const PLAY = [0xb0, 30, 127] as const;
const CLICK = [0xb0, 32, 127] as const;
const AUDIBLE = 0.01;
const SILENT = 0.0005;
const HANG = 6000;
/** Every this often the song is saved. */
const SAVED_EVERY = 2000;

const hasRoom = async () => {
  expect(await app.textThatDoesNotFit()).toEqual([]);
};
const openLive = async () => {
  await app.pressOnScreen('Main');
  await app.pressOnScreen('Settings');
  await app.pressOnScreen('Playing live');
};

/** Lets the window hang, does something meanwhile, and makes sure that it still hung at the end of that. */
const whileItHangs = async (act: () => Promise<void>) => {
  let goesOn = false;
  const hanging = app.hang(HANG).then(() => {
    goesOn = true;
  });
  await wait(500);
  await act();
  expect(goesOn, 'the window went on too early').toBe(false);
  await hanging;
};

describe('the real buttons while the window hangs', () => {
  it('Panic ends what is held, and the song goes on', async () => {
    await app.pressOnScreen('Settings');
    await app.pressOnScreen('Buttons');
    await app.pressOnScreen('Click');
    await app.pressOnScreen('Panic');
    await app.pressOnScreen('Sounds');
    await app.pressOnScreen('Leads');
    // It is played once when it is picked.
    await hear(app, () => app.pressOnScreen('Big mono'));
    await hearNothing(app);
    await hear(app, () => app.touch(...KEY_DOWN));
    await wait(1000);
    await whileItHangs(async () => {
      expect(app.ear.now()).toBeGreaterThan(AUDIBLE);
      app.touch(...CLICK);
      await wait(700);
      expect(app.ear.now()).toBeLessThan(SILENT);
      // A new note sounds at once.
      app.touch(...KEY_UP);
      app.touch(...KEY_DOWN);
      await wait(700);
      expect(app.ear.now()).toBeGreaterThan(AUDIBLE);
      app.touch(...CLICK);
      app.touch(...KEY_UP);
    });
    await expect.poll(() => app.text(STATUS)).toContain('The beat goes on');
    await hearNothing(app);
  });

  it('Stop ends the song, and a late press of Play does not begin it again', async () => {
    // Only the click of every beat is heard.
    await hear(app, () => app.press('Play'));
    await whileItHangs(async () => {
      app.ear.forget();
      await wait(1000);
      expect(app.ear.most()).toBeGreaterThan(AUDIBLE);
      app.touch(...PLAY);
      await wait(500);
      app.ear.forget();
      await wait(1500);
      expect(app.ear.most()).toBeLessThan(SILENT);
      app.touch(...PLAY);
    });
    app.ear.forget();
    await wait(1500);
    expect(app.ear.most()).toBeLessThan(SILENT);
    await hear(app, () => app.touch(...PLAY));
    app.touch(...PLAY);
    await hearNothing(app);
  });
});

const filesOf = () =>
  readdirSync(app.songs)
    .filter((name) => name.endsWith('.json'))
    .map((name) => [name, readFileSync(join(app.songs, name), 'utf8')]);

describe('a show', () => {
  it('leaves the files as they were, and gives the saved song back', async () => {
    await app.pressOnScreen('Beat');
    await app.pressOnScreen('Step 1 of pad 1');
    await saveSong(app);
    await openLive();
    await hasRoom();
    await app.pressOnScreen('Play live');
    await expect.poll(() => app.text(STATUS)).toContain('Nothing you change is saved');
    await hasRoom();
    const before = filesOf();
    await app.pressOnScreen('Beat');
    await app.pressOnScreen('Step 9 of pad 1');
    await expect.poll(() => app.texts(STEPS_ON)).toHaveLength(2);
    app.touch(0xb0, 20, 70);
    await wait(2 * SAVED_EVERY);
    expect(filesOf()).toEqual(before);
    await openLive();
    await app.pressOnScreen('Stop playing live');
    await hasRoom();
    await app.pressOnScreen('Back to the saved song');
    await expect.poll(() => app.text(STATUS)).toBe('It is the saved song again');
    await app.pressOnScreen('Beat');
    await expect.poll(() => app.texts(STEPS_ON)).toHaveLength(1);
    await wait(2 * SAVED_EVERY);
    expect(filesOf()).toEqual(before);
  });

  it('can be locked, and then New does nothing', async () => {
    await openLive();
    await app.pressOnScreen('Lock');
    await expect.poll(() => app.text(STATUS)).toContain('Locked');
    await hasRoom();
    await app.press('New');
    await expect.poll(() => app.text(STATUS)).toContain('No new song: it is locked');
    await app.pressOnScreen('Unlock');
    await hasRoom();
    await app.pressOnScreen('Turn the lock off');
    await expect.poll(() => app.text(STATUS)).toBe('The lock is off');
  });

  it('goes on to the next part at the next bar', async () => {
    await app.pressOnScreen('Build');
    await app.pressOnScreen('Copy this part and go on');
    await openLive();
    await app.press('Play');
    await app.pressOnScreen('Next part');
    await expect.poll(() => app.text(STATUS)).toContain('begins at the next bar');
    await hasRoom();
    await expect.poll(() => app.text(STATUS)).not.toContain('begins at the next bar');
    await app.pressOnScreen('Build');
    const chosen = () => app.texts(`${PLACES}[aria-pressed=true]`);
    await expect.poll(chosen).toHaveLength(1);
    expect((await chosen())[0]).toMatch(/^1 /);
    await app.press('Stop');
  });
});
