import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { type App, createApp } from './app';
import { hear, hearNothing, saveSong, STATUS } from './checks';

const real = createApp({ width: 1280, height: 900 });
let app: App;
beforeAll(async () => {
  app = await real.open();
});
afterAll(() => real.close(app));

const KICK = '1 Kick';
const OTHER = '3 Snare';
const AUDIBLE = 0.02;
const SILENT = 0.0005;

const hasRoom = async () => {
  expect(await app.textThatDoesNotFit()).toEqual([]);
};
const loudest = async (pad: string) => {
  await hearNothing(app);
  app.ear.forget();
  await app.press(pad);
  await new Promise((done) => setTimeout(done, 400));
  return app.ear.most();
};

describe('the mixer', () => {
  it('is reached from Main, and everything on it fits', async () => {
    await app.press('New');
    await app.pressOnScreen('Main');
    await app.pressOnScreen('Effects');
    await hasRoom();
    await app.pressOnScreen('Mixer');
    await hasRoom();
    await app.pressOnScreen('Whole song');
    await hasRoom();
    await app.pressOnScreen('Whole song');
  });

  it('makes a pad silent, and lets it be heard again', async () => {
    expect(await loudest('Pad 1')).toBeGreaterThan(AUDIBLE);
    await app.pressOnScreen(`${KICK} is on`);
    await expect.poll(() => loudest('Pad 1')).toBeLessThan(SILENT);
    await app.pressOnScreen(`${KICK} is off`);
    await hear(app, () => app.press('Pad 1'));
  });

  it('lets one pad alone be heard in the beat, until the page is left', async () => {
    await app.press('Pad 1');
    await app.pressOnScreen('Beat');
    await app.pressOnScreen('Step 1 of pad 1');
    await app.pressOnScreen('Main');
    await app.pressOnScreen('Mixer');
    await hear(app, () => app.press('Play'));
    await app.press('Click');
    await app.pressOnScreen(`Only ${OTHER}`);
    await expect.poll(() => app.text(STATUS)).toContain(OTHER);
    await hearNothing(app);
    await app.pressOnScreen('Main');
    await hear(app);
    await app.press('Stop');
  });

  it('puts the kick to the right, in the sound file too', async () => {
    const before = await saveSong(app);
    // Only the left side of the file is looked at.
    expect(before.file.most(0, 1)).toBeGreaterThan(AUDIBLE);
    await app.pressOnScreen('Main');
    await app.pressOnScreen('Mixer');
    await app.pressOnScreen('Place');
    await app.setOnScreen(KICK, '100');
    await expect.poll(() => app.texts(`.device [aria-label="${KICK}"] b`)).toEqual(['Right 100']);
    await hasRoom();
    // Otherwise the screen still has the name of the first file.
    await app.pressOnScreen(`Only ${OTHER}`);
    await app.pressOnScreen(`Only ${OTHER}`);
    await expect.poll(() => app.text(STATUS)).toContain('Everything is heard again');
    const after = await saveSong(app);
    expect(after.file.channels).toBe(2);
    expect(after.file.most(0, 1)).toBeLessThan(SILENT);
  });
});
