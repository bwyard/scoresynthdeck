import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { setTimeout as wait } from 'node:timers/promises';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { type App, createApp } from './app';
import {
  hear,
  hearNothing,
  isInTune,
  SAVED,
  showsEmptyBeat,
  NAMES,
  STATUS,
  STEPS_ON,
  TEXTS,
  waitForRecording,
  openSteps,
} from './checks';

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

  it('goes on with another speaker, and shows how loud a microphone is', async () => {
    await app.pressOnScreen('Settings');
    await app.pressOnScreen('Speaker and microphone');
    // After "Automatic" come the ones that Linux names itself. They all lead to the pretend card.
    const firstOf = async (list: string) =>
      (await app.texts(`.device [aria-label="${list}"] option`))[1] ?? '';
    await expect.poll(() => firstOf('Speaker to use')).not.toBe('');
    await app.setOnScreen('Speaker to use', await firstOf('Speaker to use'));
    await expect.poll(() => app.text(STATUS)).toBe('The sound comes from here now');
    await hear(app, () => app.pressOnScreen('Play a note'));
    await hearNothing(app);
    // The only microphone here hears what the speaker plays.
    await app.setOnScreen('Microphone to use', await firstOf('Microphone to use'));
    await app.pressOnScreen('Try it');
    await expect.poll(() => app.text('.device')).toContain('Say something');
    await hear(app, () => app.press('Pad 1'));
    await expect.poll(() => app.text('.device')).toContain('It hears you');
    await app.pressOnScreen('Main');
    await hearNothing(app);
  });

  it('gives a pad another sound, and plays it', async () => {
    await app.press('Pad 3');
    await hearNothing(app);
    await app.press('Sounds');
    await app.pressOnScreen('Drums');
    const sound = (await app.texts(NAMES))[1] ?? '';
    await hear(app, () => app.pressOnScreen(sound));
    await app.press('Sounds');
    await expect.poll(() => app.text('.screen strong')).toBe(sound);
    expect(await app.text('.screen .line')).toContain('Pad 3 › Drums');
    expect(await app.text('[aria-label^="Pad 3,"]')).toContain(sound);
  });

  it('plays a beat round and round, until it is stopped', async () => {
    await app.press('Pad 1');
    await hearNothing(app);
    await openSteps(app);
    await app.pressOnScreen('Step 1 of pad 1');
    await app.pressOnScreen('Step 9 of pad 1');
    await expect.poll(() => app.texts(STEPS_ON)).toHaveLength(2);
    expect(await app.layoutOf('.device [aria-label^="Step "][aria-label$=" of pad 1"]')).toEqual({
      rows: 1,
      columns: 16,
    });
    // The pads are still sounds, and hitting one changes nothing in the beat.
    await hear(app, () => app.press('Pad 3'));
    expect(await app.texts(STEPS_ON)).toHaveLength(2);
    await hearNothing(app);
    // The keys play the row of that pad now, and a step gets the last key.
    await hear(app, () => app.press('Note 60'));
    await app.pressOnScreen('Step 2 of pad 3');
    await expect.poll(() => app.texts(STEPS_ON)).toContain('C4');
    await app.pressOnScreen('Step 2 of pad 3');
    await expect.poll(() => app.texts(STEPS_ON)).toHaveLength(2);
    await hearNothing(app);
    await app.pressOnScreen('Main');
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
    await waitForRecording(app, 'Get ready');
    await waitForRecording(app, 'Bar 1');
    await app.press('Note 60', 'window', 300);
    await app.press('Finish');
    await expect.poll(() => app.text(STATUS)).toBe('Undo takes the last layer away');
    expect(await app.texts(LAYERS)).toHaveLength(1);
    await app.press('Stop');
  });

  it('records nothing while it is paused, and undoes one note at a time', async () => {
    await app.press('Record');
    await waitForRecording(app, 'Bar 1');
    await app.pressOnScreen('Pause');
    await waitForRecording(app, 'PAUSED');
    await app.press('Note 62', 'window', 300);
    expect(await app.texts(LAYERS)).toHaveLength(1);
    await app.pressOnScreen('Go on');
    await waitForRecording(app, '● REC');
    await app.press('Note 64', 'window', 300);
    await expect.poll(() => app.texts(LAYERS)).toHaveLength(2);
    await app.press('Note 65', 'window', 300);
    await app.press('Undo');
    await expect.poll(() => app.text(STATUS)).toBe('Undone. Again takes the one before');
    expect(await app.texts(LAYERS)).toHaveLength(2);
    await app.press('Undo');
    await expect.poll(() => app.texts(LAYERS)).toHaveLength(1);
    await app.press('Finish');
    await app.press('Stop');
  });

  it('saves the song without a sound file, exports one, and opens the song again', async () => {
    const files = () =>
      readdirSync(app.songs)
        .filter((name) => /^song-.*\.(synthdeck|wav)$/.test(name))
        .toSorted();
    await app.press('Save');
    await expect.poll(() => app.text(STATUS)).toContain('Saved. It is in Songs');
    expect(files()).toEqual([expect.stringMatching(/\.synthdeck$/)]);

    await app.press('Export');
    await expect.poll(() => app.text(STATUS)).toMatch(/song-\d+\.wav$/);
    const file = /song-\d+\.wav$/.exec(await app.text(STATUS))?.[0] ?? '';
    expect(files()).toEqual([file.replace('.wav', '.synthdeck'), file]);

    await app.press('New');
    await expect.poll(() => app.texts(LAYERS)).toHaveLength(0);
    await app.press('Pad 1');
    await showsEmptyBeat(app);

    await app.press('Songs');
    await expect.poll(() => app.texts(SAVED)).toHaveLength(1);
    await app.pressOnScreen(await app.text(SAVED));
    await expect.poll(() => app.texts(LAYERS)).toHaveLength(1);
    await app.press('Pad 1');
    await openSteps(app);
    await expect.poll(() => app.texts(STEPS_ON)).toHaveLength(2);
    await app.pressOnScreen('Main');
  });

  it('says in a second copy that it is open already, and leaves the songs alone', async () => {
    const files = () =>
      readdirSync(app.songs, { withFileTypes: true })
        .filter((file) => file.isFile())
        .map(({ name }) => [name, readFileSync(join(app.songs, name)).toString('base64')]);
    // What was changed last is written down by itself.
    await wait(2500);
    const before = files();
    expect(await app.startAgain()).toContain('Synth Deck is open already');
    expect(files()).toEqual(before);
    await hear(app, () => app.press('Pad 1'));
    await hearNothing(app);
  });

  it('shapes a sound', async () => {
    await app.press('Note 60');
    await hearNothing(app);
    await hear(app, () => app.press('Note 60', 'window', 300));
    const open = app.ear.most();
    await hearNothing(app);
    await app.pressOnScreen('Shape');
    await app.set('Cutoff', '10');
    await expect.poll(() => app.text('.screen .line')).toContain('changed');
    await hearNothing(app);
    app.ear.forget();
    await app.press('Note 60', 'window', 300);
    await hearNothing(app);
    expect(app.ear.most()).toBeLessThan(open / 2);
    // Soft, but not gone.
    expect(app.ear.most()).toBeGreaterThan(0.002);
    await app.set('Cutoff', '100');
    await app.pressOnScreen('Shape');
    await app.pressOnScreen('Move');
  });

  it.each([
    { size: 'a normal', height: 800 },
    { size: 'a low', height: 660 },
  ])('plays the theremin in tune in $size window', async ({ height }) => {
    const FIELD = 'Play the theremin here';
    await app.resize(1080, height);
    await expect.poll(app.sizes).toMatchObject({ window: { height } });
    await app.pressOnScreen('Theremin');
    await hearNothing(app);
    await hear(app, () => app.holdOnScreen(FIELD, 0.25, 0.1));
    await isInTune(app, 0.25);
    await app.slideOnScreen(FIELD, 0.75, 0.1);
    await isInTune(app, 0.75);
    await app.letGo();
    await hearNothing(app);
    await app.pressOnScreen('Main');
    await app.resize(1280, 900);
  });

  it('shows a guide from the help on the deck', async () => {
    await app.press('Help');
    await expect.poll(() => app.text('h1')).toBe('Make your first song');
    await app.press('Show me on the deck');
    await expect.poll(() => app.texts('[data-pointed]')).toHaveLength(3);
    await app.press('Close');
    await expect.poll(() => app.texts('[data-pointed]')).toHaveLength(0);
  });

  it.each(TEXTS)('has room for all text on $where', async ({ look }) => {
    expect(await look(app)).toEqual([]);
  });

  it('shows the real deck in other sizes', async () => {
    await app.press('Back to the deck');
    await app.press('Try layouts and sizes');
    await expect.poll(() => app.text('.bar')).toContain('True size');
  });

  it('begins with the size that is planned', async () => {
    expect(await app.text('p')).toContain('This is the size we plan to build');
  });

  it.each([
    { inches: 8, wide: '29.6' },
    { inches: 7, wide: '28.2' },
    { inches: 5, wide: '22' },
  ])('shows the case with a screen of $inches inch, and plays', async ({ inches, wide }) => {
    await app.press(`${String(inches)} inch`);
    await expect.poll(() => app.text('p')).toContain(`The case is ${wide} by`);
    await hearNothing(app);
    await hear(app, () => app.press('Pad 1'));
  });

  it('goes back to the window', async () => {
    await app.press('Back to the start');
    await app.press('Done');
    await expect.poll(() => app.text('body')).not.toContain('True size');
    await app.press('More controls');
  });

  it('still shows everything in the lowest window', async () => {
    await app.resize(960, 600);
    await expect.poll(app.sizes).toMatchObject({ window: { width: 960, height: 600 } });
    const { window, page } = await app.sizes();
    expect(page).toEqual(window);
    await app.press('Pad 16');
    await expect.poll(() => app.text('.screen .line')).toContain('Pad 16');
    await app.press('Note 48');
    await expect.poll(() => app.text('.screen .line')).toContain('Piano');
  });

  it.each(TEXTS)('has room in the lowest window for all text on $where', async ({ look }) => {
    expect(await look(app)).toEqual([]);
  });
});
