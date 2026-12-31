import { copyFileSync, readdirSync, renameSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { type App, createApp } from './app';
import { hear, hearNothing, SAVED, STATUS, expectRoom } from './checks';

const real = createApp({ width: 1280, height: 900 });
let app: App;
beforeAll(async () => {
  app = await real.open();
});
afterAll(() => real.close(app));

const RATE = 44_100;
const TITLE = '.screen strong';
const PIECE = '.device [aria-label="Piece"]';
/** What is said below the list of files, where nothing hides a part of it. */
const OUTSIDE_LIST = '.device p:not([data-scrolls] *)';
const FILES = '.device [aria-label^="Files in"] button';

const pitchOf = (note: number) => 440 * 2 ** ((note - 69) / 12);
/** A recording of these notes, so many seconds each. Every one is struck and fades, like on a piano. */
const recordingOf = (notes: readonly number[], long: number) => {
  const values = notes.flatMap((note) =>
    Array.from({ length: long * RATE }, (_, at) => {
      const seconds = at / RATE;
      return 0.8 * Math.exp(-2 * seconds) * Math.sin(2 * Math.PI * pitchOf(note) * seconds);
    }),
  );
  const sound = Buffer.alloc(values.length * 2);
  values.forEach((value, at) => sound.writeInt16LE(Math.round(value * 32_767), at * 2));
  const head = Buffer.alloc(44);
  head.write('RIFF', 0);
  head.writeUInt32LE(36 + sound.length, 4);
  head.write('WAVEfmt ', 8);
  head.writeUInt32LE(16, 16);
  head.writeUInt16LE(1, 20);
  head.writeUInt16LE(1, 22);
  head.writeUInt32LE(RATE, 24);
  head.writeUInt32LE(RATE * 2, 28);
  head.writeUInt16LE(2, 32);
  head.writeUInt16LE(16, 34);
  head.write('data', 36);
  head.writeUInt32LE(sound.length, 40);
  return Buffer.concat([head, sound]);
};

const hearNote = async (button: string, note: number) => {
  await hearNothing(app);
  await hear(app, () => app.hold(button));
  await expect.poll(() => app.ear.notes(50, 80)).toEqual([note]);
  await app.letGo();
};
const openOwn = async () => {
  await app.pressOnScreen('Main');
  await app.pressOnScreen('Sounds');
  await app.pressOnScreen('My samples');
};
const openFile = async (name: string) => {
  await app.pressOnScreen('Open a sample');
  await expect.poll(() => app.texts(FILES)).toContainEqual(expect.stringContaining(name));
  const file = (await app.texts(FILES)).find((text) => text.startsWith(name)) ?? name;
  await hearNothing(app);
  await hear(app, () => app.pressOnScreen(file));
};
/** Takes the file that was heard, and waits until it is copied and its page is open. */
const useIt = async (who: string) => {
  await app.pressOnScreen(`Use it for ${who}`);
  await expect.poll(() => app.texts(FILES)).toHaveLength(0);
  await expect.poll(() => app.text('.device')).toContain('Cut it up');
};

describe('a sample', () => {
  it('is heard before it is taken, and then plays over the keys in tune', async () => {
    writeFileSync(join(app.songs, 'Glass.wav'), recordingOf([60], 3));
    writeFileSync(join(app.songs, 'Three.wav'), recordingOf([60, 67, 72], 1));
    writeFileSync(join(app.songs, 'Broken.wav'), 'this is no sound');
    writeFileSync(join(app.songs, 'Other.ogg'), 'another kind');
    await app.press('Note 60');
    await openOwn();
    await expectRoom(app);
    await openFile('Glass.wav');
    await expectRoom(app);
    expect(await app.text(OUTSIDE_LIST)).toContain("1 other sound file can't be opened");
    await useIt('the piano');
    await expectRoom(app);
    await app.pressOnScreen('More');
    await expectRoom(app);
    await app.pressOnScreen('Give it a name');
    await expectRoom(app);
    await app.pressOnScreen('Back');
    await hearNote('Note 60', 60);
    await hearNote('Note 67', 67);
  });

  /** Half a second of 440 Hz. */
  it.each(['tone.mp3', 'tone.flac'])('can be %s', async (name) => {
    const tones = join(import.meta.dirname, '../crates/deck-files/src/tones');
    copyFileSync(join(tones, name), join(app.songs, name));
    await app.press('Pad 2');
    await openOwn();
    await openFile(name);
    await expectRoom(app);
    await useIt('pad 2');
    await app.pressOnScreen('Goes round');
    await hearNote('Pad 2', 69);
    expect(readdirSync(join(app.songs, 'samples'))).toContainEqual(
      expect.stringMatching(name.replace('tone.', '^tone .*[.]')),
    );
  });

  it('says what is wrong with a file', async () => {
    await openOwn();
    await app.pressOnScreen('Open a sample');
    await expect.poll(() => app.texts(FILES)).toContainEqual(expect.stringContaining('Broken'));
    const file = (await app.texts(FILES)).find((text) => text.startsWith('Broken')) ?? '';
    await app.pressOnScreen(file);
    await expect.poll(() => app.text(STATUS)).toMatch(/Broken.wav can't be used: .*WAV/);
  });

  it('is cut at its hits, and every pad plays a piece', async () => {
    await app.press('Pad 1');
    await openOwn();
    await openFile('Three.wav');
    await useIt('pad 1');
    await app.pressOnScreen('Cut it up');
    await expect.poll(() => app.text(PIECE)).toContain('1 of 3');
    await expectRoom(app);
    await app.pressOnScreen('Put on the pads');
    await expect.poll(() => app.texts(PIECE)).toHaveLength(0);
    await hearNote('Pad 1', 60);
    await hearNote('Pad 2', 67);
    await hearNote('Pad 3', 72);
    await openOwn();
    await expectRoom(app);
    await app.pressOnScreen('Change this sample');
    await app.pressOnScreen('Pads it stops');
    await expectRoom(app);
    await openOwn();
    await app.pressOnScreen('Drum kits');
    await expectRoom(app);
    await app.press('Undo');
    await app.press('Undo');
    await app.press('Pad 1');
    await expect.poll(() => app.text(TITLE)).not.toContain('Three');
  });

  it('comes back with its song, and a song that misses it says so', async () => {
    await app.pressOnScreen('Main');
    await app.pressOnScreen('Build');
    await app.pressOnScreen('Notes');
    await app.press('Note 60');
    await app.pressOnScreen('Add C4');
    await app.press('Save');
    await expect.poll(() => app.text(STATUS)).toContain('Saved. It is in Songs');
    const openSong = async () => {
      await app.press('New');
      await app.press('Songs');
      await expect.poll(() => app.texts(SAVED)).not.toHaveLength(0);
      await app.pressOnScreen(await app.text(`${SAVED}:first-child`));
      // Once it is open, the list makes way for the pads.
      await expect.poll(() => app.texts(SAVED)).toHaveLength(0);
    };
    await openSong();
    await hearNote('Note 67', 67);

    const kept = join(app.songs, 'samples');
    const file = readdirSync(kept).find((name) => name.startsWith('Glass')) ?? '';
    renameSync(join(kept, file), join(app.songs, 'elsewhere.wav.bak'));
    await openSong();
    await expect.poll(() => app.text(STATUS)).toContain('Glass');
    await hearNothing(app);
    app.ear.forget();
    await app.press('Note 60', 'window', 500);
    expect(app.ear.most()).toBeLessThan(0.0005);

    // The same file from anywhere brings it back.
    await openOwn();
    await openFile('Glass.wav');
    await useIt('the piano');
    await openSong();
    await hearNote('Note 60', 60);
  });

  it('is recorded straight onto a pad, by a microphone that only hears this app', async () => {
    await app.press('Pad 4');
    await openOwn();
    await expectRoom(app);
    await app.pressOnScreen('Record a sample');
    await expectRoom(app);
    await app.pressOnScreen('Start recording for pad 4');
    await expect.poll(() => app.text('.device')).toContain('It listens');
    // Half of a second of silence, which is not part of the sound.
    await hearNothing(app);
    await app.press('Note 60', 'window', 1500);
    await expect.poll(() => app.text('.device')).toContain('It hears you');
    await expectRoom(app);
    await app.pressOnScreen('End recording');
    await expect.poll(() => app.text(STATUS)).toContain('is on pad 4 now');
    await app.press('Pad 4');
    await expectRoom(app);
    await hearNote('Pad 4', 60);
    expect(readdirSync(join(app.songs, 'samples'))).toContainEqual(
      expect.stringMatching(/^Recording 1 .*.wav$/),
    );
  });
});
