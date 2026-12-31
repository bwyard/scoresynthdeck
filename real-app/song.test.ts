import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { type App, createApp } from './app';
import { CHOSEN_NOTE, hear, hearNothing, PLACES, SAVED, saveSong, openNotes } from './checks';

const real = createApp({ width: 1280, height: 900 });
let app: App;
beforeAll(async () => {
  app = await real.open();
});
afterAll(() => real.close(app));

const LAYERS = '.device [aria-label="What to show"] button';
/** Opens the first layer from the list. */
const showFirst = async () => {
  await app.pressOnScreen('What to show');
  const name = (await app.texts(LAYERS)).find((text) => text.startsWith('1 '));
  await app.pressOnScreen(name ?? '1');
};
/** The notes in the list, from the top. */
const NOTES = '.device [aria-label="Steps"] button b';
const BUTTONS = '.device button';
/** At tempo 100. */
const BAR = 2.4;
const STEP = BAR / 16;
/** A new song has parts of two bars. */
const PART = 2 * BAR;

/** Presses the button that begins like this, for one that also says which note it is about. */
const pressFirst = async (start: string) => {
  const name = (await app.texts(BUTTONS)).find((text) => text.startsWith(start));
  await app.pressOnScreen(name ?? start);
};
const pressTimes = async (name: string, times: number): Promise<void> => {
  if (times === 0) return;
  await app.pressOnScreen(name);
  await pressTimes(name, times - 1);
};
/** Goes to each step and adds the note of the key there. Without a key it is the last one that was heard. */
const addAt = (all: readonly { readonly step: number; readonly key?: number }[]) =>
  all.reduce(async (before, { step, key }) => {
    await before;
    const count = async () => (await app.texts(NOTES)).filter(Boolean).length;
    const old = await count();
    if (key !== undefined) await app.press(`Note ${String(key)}`);
    await app.set('Line', `Bar 1, step ${String(step)}`);
    await pressFirst('Add ');
    await expect.poll(count).toBe(old + 1);
  }, Promise.resolve());
/** What it shows changes a moment after a button is pressed. */
const shows = async (notes: readonly string[]) => {
  await expect.poll(async () => (await app.texts(NOTES)).filter(Boolean)).toEqual(notes);
};

describe('a whole song with only the page Notes', () => {
  it('gives a beat a note on every fourth step', async () => {
    await app.press('New');
    await app.press('Pad 1');
    await openNotes(app);
    await addAt([1, 5, 9, 13].map((step) => ({ step })));
    await expect.poll(async () => (await app.texts(NOTES)).filter(Boolean)).toHaveLength(4);
    await hearNothing(app);
    await hear(app, () => app.press('Play'));
    await app.press('Stop');
  });

  it('puts three notes in a new layer', async () => {
    await app.pressOnScreen('Main');
    await app.press('Note 60');
    await openNotes(app);
    await app.pressOnScreen('More');
    await app.pressOnScreen('New layer');
    await addAt([
      { step: 1, key: 60 },
      { step: 5, key: 64 },
      { step: 9, key: 67 },
    ]);
    await shows(['C4', 'E4', 'G4']);
    await app.pressOnScreen('More');
  });

  it('copies some lines to a later step', async () => {
    await app.set('Line', 'Bar 1, step 1:');
    await app.pressOnScreen('Pick lines');
    await app.set('Line', 'Bar 1, step 5');
    await app.pressOnScreen('Copy');
    await app.set('Line', 'Bar 1, step 11');
    await app.pressOnScreen('Paste');
    await shows(['C4', 'E4', 'G4', 'C4', 'E4']);
    await app.press('Undo');
    await shows(['C4', 'E4', 'G4']);
  });

  it('plays from the chosen line, only this layer', async () => {
    await app.set('Line', 'Bar 1, step 9');
    await app.pressOnScreen('Only this layer');
    await hearNothing(app);
    app.ear.forget();
    await app.pressOnScreen('Play from here');
    await expect.poll(() => app.ear.notes(57, 71)).toEqual([67]);
    await app.press('Stop');
    await app.pressOnScreen('Only this layer');
  });

  it('puts notes between the steps, three in a beat', async () => {
    await pressTimes('Longer steps', 1);
    await expect.poll(() => app.text('.device')).toContain('Eighth Triplet');
    await app.set('Line', 'Bar 1, step 11');
    await app.pressOnScreen('Close');
    await app.press('Note 72');
    await app.pressOnScreen('Add C5');
    await shows(['C4', 'E4', 'G4', 'C5']);
    await app.pressOnScreen('More');
    await pressTimes('Shorter steps', 1);
    await app.pressOnScreen('Close');
    await shows(['C4', 'E4', 'G4', 'C5']);
  });

  it('makes a second part with the same notes higher', async () => {
    await app.pressOnScreen('More');
    await app.pressOnScreen('All parts');
    await app.pressOnScreen('Copy');
    await expect.poll(() => app.texts(PLACES)).toHaveLength(2);
    await app.pressOnScreen('More');
    await app.pressOnScreen('Layers');
    await app.pressOnScreen('Notes');
    await showFirst();
    await app.pressOnScreen('More');
    await app.pressOnScreen('Pick lines');
    await app.pressOnScreen('Pick all');
    await pressTimes('All higher', 5);
    await shows(['F4', 'A4', 'C5', 'F5']);
    await app.pressOnScreen('Close');
    await expect.poll(() => app.text(CHOSEN_NOTE)).not.toBe('C4');
  });

  it('becomes a sound file with both parts', async () => {
    const { file } = await saveSong(app);
    expect(file.channels).toBe(1);
    expect(file.seconds).toBeGreaterThan(2 * PART);
    const heard = [0, 4, 8].flatMap((step) =>
      [0, PART].map((part) => file.notes(part + step * STEP + 0.01)),
    );
    [60, 65, 64, 69, 67, 72].forEach((note, at) => {
      expect(heard[at]).toContain(note);
    });
  });

  it('opens again with every note', async () => {
    await app.press('New');
    await app.press('Songs');
    await app.pressOnScreen(await app.text(`${SAVED}:first-child`));
    await openNotes(app);
    await showFirst();
    await shows(['F4', 'A4', 'C5', 'F5']);
  });
});
