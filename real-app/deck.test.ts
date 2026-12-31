import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { type App, createApp } from './app';
import {
  hear,
  hearNothing,
  SAVED,
  showsEmptyBeat,
  NAMES,
  STATUS,
  STEPS,
  STEPS_ON,
  TEXTS,
  openSteps,
} from './checks';

/** What the real panel sends for its button Play. */
const PLAY = [0xb0, 30, 127] as const;

/** The size of the screen in the handheld. */
const SCREEN = { width: 1280, height: 800 };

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
    expect((await app.sizes()).page).toEqual(SCREEN);
    expect(await app.texts('button:not(.device *)')).toEqual([]);
  });

  it.each(TEXTS)('has room for all text on $where', async ({ look }) => {
    expect(await look(app)).toEqual([]);
  });

  it('plays a sound that is picked', async () => {
    await hearNothing(app);
    await app.pressOnScreen('Sounds');
    await app.pressOnScreen('Bass');
    const sound = (await app.texts(NAMES))[0] ?? '';
    await hear(app, () => app.pressOnScreen(sound));
    await app.pressOnScreen('Main');
    await expect.poll(() => app.text('.screen strong')).toBe(sound);
  });

  it('makes a beat, saves it and opens it again', async () => {
    await openSteps(app);
    await app.pressOnScreen('Step 5');
    await expect.poll(() => app.texts(STEPS_ON)).toHaveLength(1);
    await app.pressOnScreen('Menu');
    await app.pressOnScreen('Songs');
    await app.pressOnScreen('Save this song');
    await expect.poll(() => app.text(STATUS)).toMatch(/song-\d+\.wav$/);
    expect(await app.buttonsOnOthers()).toEqual([]);
    expect(await app.textThatDoesNotFit()).toEqual([]);
    await app.pressOnScreen('New song');
    await expect.poll(() => app.text(STATUS)).toContain('The other one is in Songs');
    await showsEmptyBeat(app);
    await app.pressOnScreen('Menu');
    await app.pressOnScreen('Songs');
    await app.pressOnScreen(await app.text(SAVED));
    await openSteps(app);
    await expect.poll(() => app.texts(STEPS_ON)).toHaveLength(1);
  });

  it('puts a triplet in the beat, says so on the other steps, and still has it when opened', async () => {
    const turnSteps = async (name: string) => {
      await app.pressOnScreen('More');
      await app.pressOnScreen(name);
      await app.pressOnScreen('Close');
    };
    const isSaid = async () => {
      await expect
        .poll(() => app.text('.device'))
        .toContain('1 note between the steps. See Eighth Triplet');
    };
    await app.pressOnScreen('Menu');
    await app.pressOnScreen('Songs');
    await app.pressOnScreen('New song');
    await showsEmptyBeat(app);
    expect(await app.layoutOf(STEPS)).toEqual({ rows: 2, columns: 8 });
    await turnSteps('Longer steps');
    await expect.poll(() => app.layoutOf(STEPS)).toEqual({ rows: 2, columns: 6 });
    await app.pressOnScreen('Step 2');
    await expect.poll(() => app.texts(STEPS_ON)).toHaveLength(1);
    expect(await app.buttonsOnOthers()).toEqual([]);
    expect(await app.textThatDoesNotFit()).toEqual([]);
    await turnSteps('Shorter steps');
    await isSaid();
    expect(await app.texts(STEPS_ON)).toEqual([]);
    expect(await app.buttonsOnOthers()).toEqual([]);
    expect(await app.textThatDoesNotFit()).toEqual([]);
    await hearNothing(app);
    await hear(app, () => app.touch(...PLAY));
    app.touch(...PLAY);
    await app.pressOnScreen('Menu');
    await app.pressOnScreen('Songs');
    await app.pressOnScreen('Save this song');
    await expect.poll(() => app.text(STATUS)).toMatch(/song-\d+\.wav$/);
    await app.pressOnScreen('New song');
    await showsEmptyBeat(app);
    await app.pressOnScreen('Menu');
    await app.pressOnScreen('Songs');
    await app.pressOnScreen(await app.text(`${SAVED}:first-child`));
    await openSteps(app);
    await isSaid();
    await turnSteps('Longer steps');
    await expect.poll(() => app.texts(STEPS_ON)).toHaveLength(1);
    await turnSteps('Shorter steps');
  });
});
