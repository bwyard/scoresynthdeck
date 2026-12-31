import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import type { Change } from '../ui/src/types/Change';
import type { Everything } from '../ui/src/types/Everything';
import type { KeptLoop } from '../ui/src/types/KeptLoop';
import type { RigChange } from '../ui/src/types/RigChange';
import { type App, createApp } from './app';
import { hear, SAVED, exportAgain, exportSong, STATUS, STEPS_ON, openSteps } from './checks';
import { openSoundFile } from './sound-file';
import { until } from './until';

const real = createApp({ width: 1280, height: 900 });
let app: App;
beforeAll(async () => {
  app = await real.open();
});
afterAll(() => real.close(app));

const AUDIBLE = 0.02;
const SILENT = 0.0005;
/** A time in which nothing of the kick itself is left, in seconds after it. */
const LATER = [1.2, 2.2] as const;
const CLEAN_ECHO = 1;
/** Numbers of the settings of a box, as the app counts them. */
const PITCH = 2;
const LEVEL = 4;
/** The second box of the echo. */
const FILTER = 1;

// No page shows these effects yet, so the window sends what such a page would send.
const edit = (change: Change) => app.ask('edit', { change });
const change = (rig: number, how: RigChange) => edit({ kind: 'rig', rig, how });
const sendPadThrough = (rig: number) =>
  edit({ kind: 'through', what: { kind: 'part', part: 1 }, to: { rig, share: 1 } });
const rigs = async () => (await app.ask<Everything>('everything')).song.rigs;

const beginWithKick = async () => {
  await app.press('New');
  await app.set('Loop', '2 bars');
  await app.press('Pad 1');
  await openSteps(app);
  await app.pressOnScreen('Step 1 of pad 1');
  await expect.poll(() => app.texts(STEPS_ON)).toHaveLength(1);
};
/** A new song keeps the sounds and effects of the one before, so the effect is taken away by hand. */
const beginWithoutEffect = async () => {
  await app.press('New');
  await expect.poll(() => app.text(STATUS)).toContain('A new song');
  await change(0, { kind: 'ready', ready: null });
  expect(await rigs()).toEqual([]);
};
const pause = (seconds: number) => new Promise((done) => setTimeout(done, 1000 * seconds));
/** Between two echoes it is quiet for a moment too, so this waits for a whole second without a sound. */
const echoesAreOver = () =>
  until(
    async () => {
      app.ear.forget();
      await pause(1);
      return app.ear.most() < SILENT;
    },
    () => `it still echoes, at ${String(app.ear.most())}`,
  );
/** How loud it still is when the kick itself is over. */
const leftOfPad = async () => {
  await echoesAreOver();
  await hear(app, () => app.press('Pad 1'));
  await pause(LATER[0]);
  app.ear.forget();
  await pause(LATER[1] - LATER[0]);
  return app.ear.most();
};
const bytesOf = (name: string) => readFileSync(join(app.songs, `${name}.wav`));

describe('an effect made of boxes', () => {
  let name = '';
  let echo = Buffer.alloc(0);
  const isAsBefore = async () => {
    await exportAgain(app, name);
    expect(bytesOf(name).equals(echo)).toBe(true);
  };

  it('is heard after a pad that goes through it, in the sound file too', async () => {
    await beginWithKick();
    const before = await exportSong(app);
    name = before.name;
    expect(before.file.most(0, 0.5)).toBeGreaterThan(AUDIBLE);
    expect(before.file.most(...LATER)).toBeLessThan(SILENT);

    await change(0, { kind: 'ready', ready: CLEAN_ECHO });
    await sendPadThrough(1);
    // How much, and how often it repeats.
    await change(0, { kind: 'slider', slider: 0, value: 1 });
    await change(0, { kind: 'slider', slider: 2, value: 0.7 });
    expect((await exportAgain(app, name)).most(...LATER)).toBeGreaterThan(AUDIBLE);
    echo = bytesOf(name);
  });

  it('is heard while somebody plays', async () => {
    expect(await leftOfPad()).toBeGreaterThan(AUDIBLE);
    await sendPadThrough(0);
    expect(await leftOfPad()).toBeLessThan(SILENT);
    await sendPadThrough(1);
  });

  it('has one more box, and sounds as before without it', async () => {
    await change(0, { kind: 'add', kindOfBox: 'level', after: FILTER });
    const added = (await rigs())[0]?.boxes.find((box) => box.kind === 'level');
    if (!added) throw new Error('the box is not added');
    await change(0, { kind: 'dial', id: added.id, dial: LEVEL, value: 0 });
    expect((await exportAgain(app, name)).most(...LATER)).toBeLessThan(SILENT);
    await change(0, { kind: 'remove', id: added.id });
    await isAsBefore();
  });

  it('loses a cable, and gets it back', async () => {
    await change(0, { kind: 'cut', from: FILTER, to: null });
    expect((await exportAgain(app, name)).most(...LATER)).toBeLessThan(SILENT);
    await change(0, { kind: 'cable', from: FILTER, to: null, level: 1 });
    await isAsBefore();
  });

  it('has a setting that moves, until it is still again', async () => {
    const what = { kind: 'dial', id: FILTER, dial: PITCH } as const;
    const cause = { kind: 'wave', shape: 'smooth', every: 1, inBeats: true } as const;
    await change(0, { kind: 'move', what, toward: 100, cause });
    await exportAgain(app, name);
    expect(bytesOf(name).equals(echo)).toBe(false);
    await change(0, { kind: 'still', what });
    await isAsBefore();
  });

  it('goes on into another effect, and stops doing that', async () => {
    await change(1, { kind: 'add', kindOfBox: 'level', after: null });
    await change(1, { kind: 'dial', id: 0, dial: LEVEL, value: 0 });
    await change(0, { kind: 'goOn', to: { rig: 2, share: 1 } });
    const silenced = await exportAgain(app, name);
    expect(silenced.most(0, 0.5)).toBeLessThan(SILENT);
    expect(silenced.most(...LATER)).toBeLessThan(SILENT);
    await change(0, { kind: 'goOn', to: { rig: 0, share: 1 } });
    await change(1, { kind: 'ready', ready: null });
    await isAsBefore();
  });

  it('is there again when the song is opened, and sounds the same', async () => {
    const before = await rigs();
    await beginWithoutEffect();
    await app.press('Songs');
    await app.pressOnScreen((await app.texts(SAVED))[0] ?? '');
    await expect.poll(() => app.text(STATUS)).toContain('Opened the song of');
    expect(await rigs()).toEqual(before);
    const again = await exportSong(app);
    expect(bytesOf(again.name).equals(echo)).toBe(true);
  });

  it('comes along with a loop into another song', async () => {
    const [before] = await rigs();
    const kept = await app.ask<KeptLoop>('keep_loop', { layer: null });
    await beginWithoutEffect();
    await app.ask('put_loop', { name: kept.name });
    expect(await rigs()).toEqual([before]);
    const { name: other } = await exportSong(app);
    const file = openSoundFile(join(app.songs, `${other}.wav`));
    expect(file.most(...LATER)).toBeGreaterThan(AUDIBLE);
  });
});
