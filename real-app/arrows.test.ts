import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { type App, createApp } from './app';
import { hear, hearNothing, PLACES } from './checks';

const real = createApp({ width: 1280, height: 900, isDrawn: true });
let app: App;
beforeAll(async () => {
  app = await real.open();
});
afterAll(() => real.close(app));

const COPY = 'Copy';
const TITLE = '.screen strong';
/** Presses the arrows one after the other, and gives what was in the frame after each. */
const walk = (arrows: string) =>
  arrows.split(' ').reduce<Promise<readonly string[]>>(async (before, arrow) => {
    const seen = await before;
    await app.press(arrow);
    return [...seen, await app.framed()];
  }, Promise.resolve([]));
const open = async (way: readonly string[]) => {
  // The button of a page that is open already leads back to Main.
  await ['Main', ...way].reduce(async (before, name) => {
    await before;
    const places = await app.texts(PLACES);
    await app.pressOnScreen(name);
    // The page has other buttons once the copy is there, and nobody can walk over them before that.
    if (name === COPY) await expect.poll(() => app.texts(PLACES)).toHaveLength(places.length + 1);
  }, Promise.resolve());
};

describe('the arrows and OK', () => {
  it('show where they are before the first press, and go over no row of Main', async () => {
    expect(await app.framed()).toBe('Main');
    const [before, ...rest] = await walk('▼ ▼ ▼ ▼');
    expect(before).toContain('Previous sound');
    expect(rest[0]).toBe('Layers');
    // Which one is the closest depends on how wide the words are here.
    expect(['Shape', 'Effects', 'Theremin', 'Microphone']).toContain(rest[1]);
    expect(rest[2]).toBe(rest[1]);
    const back = await walk('▲ ▲ ▲');
    expect(back[0]).toBe('Layers');
    expect(['Main', 'Sounds', 'Beat grid', 'Build', 'Sampler', 'Mixer', 'Menu']).toContain(back[2]);
    expect(back[1]).toMatch(/(Previous|Next) sound/);
  });

  it('choose the next sound with OK, again and again', async () => {
    await app.pressOnScreen('Main');
    const first = await app.text(TITLE);
    await walk('▼ ▶');
    expect(await app.framed()).toContain('Next sound');
    expect(await app.text(TITLE)).toBe(first);
    await hearNothing(app);
    await hear(app, () => app.press('OK'));
    await expect.poll(() => app.text(TITLE)).not.toBe(first);
    const second = await app.text(TITLE);
    expect(await app.framed()).toContain('Next sound');
    await app.press('OK');
    await expect.poll(() => app.text(TITLE)).not.toBe(second);
    await walk('◀');
    await app.press('OK');
    await expect.poll(() => app.text(TITLE)).toBe(second);
    await app.press('OK');
    await expect.poll(() => app.text(TITLE)).toBe(first);
  });

  it('jump to the next group when they are held, and back to the top bar with OK', async () => {
    await app.pressOnScreen('Main');
    const holdDown = async (arrow: string, there: string) => {
      await app.hold(arrow);
      await expect.poll(() => app.framed()).toContain(there);
      await app.letGo();
      expect(await app.framed()).toContain(there);
    };
    await holdDown('▼', 'Previous sound');
    await holdDown('▼', 'Shape');
    expect(await app.text('.device footer [role=status]')).toBe('Bottom bar');
    await holdDown('▲', 'Previous sound');
    await holdDown('▼', 'Shape');
    await holdDown('OK', 'Main');
    await holdDown('▼', 'Previous sound');
    expect(await walk('▲')).toEqual(['Main']);
  });

  it('leave room for a finger on the names of the other sounds', async () => {
    const sizes = [
      ...(await app.fingerRoom('Previous sound')),
      ...(await app.fingerRoom('Next sound')),
    ];
    expect(sizes).toHaveLength(4);
    expect(Math.min(...sizes)).toBeGreaterThan(7);
  });

  it('go on from the same place after a pad was hit', async () => {
    await app.pressOnScreen('Main');
    await walk('▼ ▼');
    await app.press('Pad 1');
    expect(await app.framed()).toBe('Layers');
    await app.press('OK');
    await expect.poll(() => app.framed()).toBe('Build');
    expect((await walk('▼'))[0]).toMatch(/^(Kept loops|Notes|All parts)$/);
    await app.pressOnScreen('Main');
  });
});

const TO_STEPS = ['Beat grid', 'More', 'Steps of this sound'];
const TO_NOTES = ['Build', 'More', 'Layers', 'Notes'];
const PAGES: readonly (readonly string[])[] = [
  [],
  ['Mixer'],
  ['Mixer', 'Whole song'],
  ['Mixer', 'Groups'],
  ['Theremin'],
  ['Beat grid'],
  ['Beat grid', 'More'],
  [...TO_STEPS],
  [...TO_STEPS, 'Loop 2 bars'],
  [...TO_STEPS, 'More'],
  ['Sounds', 'Keys'],
  ['Sounds', 'Keys', 'Organs'],
  ['Sounds', 'Make your own'],
  ['Sounds', 'My sounds'],
  ['Sounds', 'My samples'],
  ['Menu', 'Songs'],
  ['Build', COPY],
  ['Build', 'More'],
  ['Build', 'More', 'Layers'],
  ['Build', 'More', 'Layers', 'Quantize'],
  [...TO_NOTES],
  [...TO_NOTES, 'More'],
  [...TO_NOTES, 'What to show'],
  ['Menu', 'Settings'],
  ['Menu', 'Settings', 'Easier playing'],
  ['Menu', 'Settings', 'Speaker and microphone'],
  ['Menu', 'Settings', 'Screen and colours'],
  ['Menu', 'Settings', 'Pads'],
  ['Menu', 'Settings', 'Buttons'],
  ['Menu', 'Settings', 'MIDI knobs and pedals'],
  ['Menu', 'Settings', 'MIDI knobs and pedals', 'This deck leads'],
  ['Menu', 'Settings', 'Playing live'],
  ['Menu', 'Settings', 'Songs for a show'],
  ['Menu', 'Settings', 'Tempo by hand'],
  ['Menu', 'Settings', 'Which sounds show'],
  ['Menu', 'Settings', 'Click notes'],
  ['Menu', 'Help'],
  ['Menu'],
  ['Sampler'],
  ['Sampler', 'Open a sample'],
  ['Sampler', 'Record a sample'],
  ['Sampler', 'Drum kits'],
];

describe('everything on the screen can be reached with the arrows', () => {
  it.each(PAGES.map((way) => ({ page: ['Main', ...way].join(' > '), way })))(
    '$page',
    async ({ way }) => {
      await open(way);
      const { count, missed } = await app.walkWithArrows();
      expect(count).toBeGreaterThan(7);
      expect(missed).toEqual([]);
    },
  );

  it.each(['Buttons B', 'Buttons C', '5 inch', '7 inch'])('with %s', async (tried) => {
    await app.press('Try layouts and sizes');
    await app.press(tried);
    await ['Main', 'Beat grid', 'Build'].reduce(async (before, page) => {
      await before;
      await app.pressOnScreen(page);
      expect((await app.walkWithArrows()).missed).toEqual([]);
    }, Promise.resolve());
    await app.press('Back to the start');
    await app.press('Done');
  });
});
