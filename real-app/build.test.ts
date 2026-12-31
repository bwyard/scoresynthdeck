import { readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { type App, createApp } from './app';
import {
  changeSong,
  hear,
  hearNothing,
  PLACES,
  SAVED,
  saveSong,
  showSound,
  STATUS,
  STEPS_ON,
  waitForRecording,
  soundOf,
} from './checks';
import { openSoundFile } from './sound-file';

const real = createApp({ width: 1280, height: 900 });
let app: App;
beforeAll(async () => {
  app = await real.open();
});
afterAll(() => real.close(app));

type SoundFile = ReturnType<typeof openSoundFile>;

/** At tempo 100. */
const BAR = 2.4;
/** Every part has four bars. */
const PART = 4 * BAR;
const ROWS = '.device [data-scrolls] [role=group] button';
const KEEP = '.device .change > button:first-child';
const PUT = '.device .change > button:nth-child(2)';
const FILES = '.device [aria-label="Files of this song"] li';

const record = async (note: number) => {
  await app.press('Record');
  await waitForRecording(app, 'Bar 1 of 4');
  await app.press(`Note ${String(note)}`, 'window', 300);
  await app.press('Finish');
  await expect.poll(() => app.text(STATUS)).toBe('Undo takes the last layer away');
  await app.press('Stop');
};
/** The button of a layer says how loud it is too. The small words in between are not in its name. */
const pickLayer = async (start: string) => {
  const name = (await app.texts(ROWS)).find((text) => text.startsWith(start));
  await app.pressOnScreen(
    name?.replace(/ (every|different|last|not in) .*(?= [0-9]+$)/, '') ?? start,
  );
};
const openBuild = async () => {
  await app.pressOnScreen('Main');
  await app.pressOnScreen('Build');
};

/** The bars with this note in them. A drum has a bit of every note, but much less of it. */
const barsWith = (file: SoundFile, note: number) => {
  const bars = Array.from({ length: 12 }, (_, bar) =>
    Math.max(...Array.from({ length: 12 }, (_, at) => file.strength(bar * BAR + at * 0.2, note))),
  );
  const most = Math.max(...bars);
  return bars.flatMap((strength, bar) => (strength > most / 3 ? [bar] : []));
};

describe('a whole song with only Build and what it opens', () => {
  it('begins with a loop of a beat and a short layer that goes round', async () => {
    await app.press('New');
    await app.set('Loop', '4 bars');
    await app.press('Pad 1');
    await app.pressOnScreen('Beat');
    await app.pressOnScreen('Step 1 of pad 1');
    await app.pressOnScreen('Step 9 of pad 1');
    await expect.poll(() => app.texts(STEPS_ON)).toHaveLength(2);
    await app.pressOnScreen('Main');
    await app.press('Note 60');
    await record(60);
    await app.pressOnScreen('Layers');
    await pickLayer('1 ');
    await app.pressOnScreen('Loop 4 bars');
    await app.pressOnScreen('1, 2.4 seconds');
    await app.pressOnScreen('Close');
    await expect.poll(() => app.text('.device')).toContain('Length 1 bar');
    await hearNothing(app);
    await hear(app, () => app.press('Play'));
    await app.press('Stop');
  });

  it('gets a chorus with one more layer', async () => {
    await openBuild();
    // Only a song of more parts has names.
    await app.pressOnScreen('Copy');
    await expect.poll(() => app.texts(PLACES)).toHaveLength(2);
    await app.pressOnScreen('New part, place 1');
    await app.pressOnScreen('Name of this part');
    await app.pressOnScreen('Verse');
    await expect.poll(async () => (await app.texts(PLACES))[0]).toContain('1 Verse');
    await app.pressOnScreen('New part, place 2');
    await app.pressOnScreen('Name of this part');
    await app.pressOnScreen('Own name');
    for (const letter of ['H', 'O', 'O', 'K']) await app.pressOnScreen(letter);
    await app.pressOnScreen('Take this name');
    await expect.poll(async () => (await app.texts(PLACES))[1]).toContain('2 Hook');
    await app.pressOnScreen('Name of this part');
    await app.pressOnScreen('Chorus');
    await app.pressOnScreen('Main');
    await record(67);
    await openBuild();
    await changeSong(app, { kind: 'arrange', how: { kind: 'again', section: 1 } });
    await app.pressOnScreen('Chorus, place 2');
    await expect.poll(() => app.texts(PLACES)).toHaveLength(3);
  });

  it('has a layer that is silent in the last place only', async () => {
    await app.pressOnScreen('Chorus, place 3');
    await changeSong(app, { kind: 'arrange', how: { kind: 'here', place: 2 } });
    await app.pressOnScreen('Chorus, place 2');
    await expect.poll(async () => (await app.texts(PLACES))[2]).toContain('3 Chorus, only here');
    await app.pressOnScreen('Chorus, only here, place 3');
    await app.pressOnScreen('More');
    await expect.poll(() => app.text('.device')).toContain('Heard in place 3 and nowhere else');
    await app.pressOnScreen('Layers');
    const isOn = (await app.texts(ROWS)).find((text) => text.startsWith('1 '));
    expect(isOn).toContain('every bar');
    await pickLayer('1 ');
    await app.set('Heard', 'Off');
    await expect
      .poll(() => app.texts(ROWS))
      .toContainEqual(expect.stringContaining('different here'));
    await app.pressOnScreen('Notes');
    expect(await app.text('.device')).toContain('Chorus, only here');
  });

  it('becomes a sound file in which all of that is heard', async () => {
    const { file } = await saveSong(app);
    expect(file.seconds).toBeGreaterThan(3 * PART);
    // The first layer goes round every bar, and is not in the last part.
    expect(barsWith(file, 60)).toEqual([0, 1, 2, 3, 4, 5, 6, 7]);
    expect(barsWith(file, 67)).toEqual([4, 8]);
  });

  it('becomes a sound file for every layer, all equally long', async () => {
    await app.pressOnScreen('Songs');
    await app.pressOnScreen('Save its layers apart');
    await expect.poll(() => app.texts(FILES)).toHaveLength(3);
    await app.pressOnScreen('Make 3 files');
    await expect.poll(() => app.text('.device'), { timeout: 30_000 }).toContain('in the folder');
    const folder = readdirSync(app.songs).find((name) => name.endsWith(' layers')) ?? '';
    const names = readdirSync(join(app.songs, folder)).toSorted();
    expect(names).toHaveLength(3);
    expect(names.at(-1)).toBe('Beat.wav');
    const files = names.map((name) => openSoundFile(join(app.songs, folder, name)));
    expect(new Set(files.map(({ seconds }) => seconds)).size).toBe(1);
    const [first, second, beat] = files;
    if (!first || !second || !beat) throw new Error('a file is missing');
    expect(barsWith(first, 60)).toEqual([0, 1, 2, 3, 4, 5, 6, 7]);
    expect(first.most(2 * PART + 1, 3 * PART)).toBeLessThan(0.001);
    expect(barsWith(second, 67)).toEqual([4, 8]);
    expect(beat.most(2 * PART, 2 * PART + 0.5)).toBeGreaterThan(0.02);
  });

  it('opens again with the place that is different, which can be as elsewhere again', async () => {
    await app.press('New');
    await app.press('Songs');
    await app.pressOnScreen(await app.text(`${SAVED}:first-child`));
    await openBuild();
    await expect.poll(() => app.texts(PLACES)).toHaveLength(3);
    expect((await app.texts(PLACES))[2]).toContain('3 Chorus, only here');
    await app.pressOnScreen('Chorus, only here, place 3');
    await expect.poll(() => app.text('.device')).toContain('Part Chorus, only here');
    await changeSong(app, { kind: 'arrange', how: { kind: 'asElsewhere' } });
    await app.pressOnScreen('Chorus, place 2');
    await expect.poll(async () => (await app.texts(PLACES))[2]).not.toContain('only here');
    const { file } = await saveSong(app);
    expect(barsWith(file, 60)).toEqual(Array.from({ length: 12 }, (_, bar) => bar));
  });

  it('takes the last change back with Undo', async () => {
    await app.press('Undo');
    await expect.poll(async () => (await app.texts(PLACES))[2]).toContain('only here');
  });

  it('stops for a bar before the chorus, and fades out at the end', async () => {
    await openBuild();
    await app.pressOnScreen('Verse, place 1');
    await app.set('Ending', 'Silence 1 bar');
    await expect.poll(async () => (await app.texts(PLACES))[0]).toContain('silence');
    await app.pressOnScreen('Chorus, place 2');
    await app.set('Ending', 'Fade out 4 bars');
    await app.pressOnScreen('Chorus, only here, place 3');
    await app.set('Ending', 'Rise 2 bars');
    const { file } = await saveSong(app);
    expect(barsWith(file, 60).slice(0, 4)).toEqual([0, 1, 2, 4]);
    // An echo or the end of a note would be louder than this.
    expect(file.most(PART - BAR + 0.1, PART - 0.1)).toBeLessThan(0.001);
    const fading = [4, 5, 6, 7].map((bar) => file.strength(bar * BAR + 0.2, 60));
    expect(fading).toEqual(fading.toSorted((a, b) => b - a));
    expect(file.most(2 * PART - 0.1, 2 * PART - 0.02)).toBeLessThan(0.01);
    // The noise comes after everything else, and is over when the song is.
    expect(file.most(3 * PART - 0.5, 3 * PART)).toBeGreaterThan(0.05);
    expect(file.most(3 * PART + 0.1, file.seconds)).toBeLessThan(0.05);
  });

  it('plays the end of a part and the begin of the next one round and round', async () => {
    // No button does this for now. Only the first bar of the chorus has the higher note.
    const isBegin = () => app.ear.notes(57, 71).includes(67);
    await hear(app, () => app.ask('run_around', { place: 0 }));
    await expect.poll(isBegin, { timeout: 15_000 }).toBe(true);
    await expect.poll(isBegin, { timeout: 15_000 }).toBe(false);
    await expect.poll(isBegin, { timeout: 15_000 }).toBe(true);
    await app.ask('stop');
    await hearNothing(app);
  });

  it('has a fill in the last bar of a part, and a beat that makes room for it', async () => {
    await openBuild();
    await app.pressOnScreen('Chorus, place 2');
    await app.set('Ending', 'None');
    await app.pressOnScreen('More');
    await app.pressOnScreen('Layers');
    await pickLayer('Beat');
    await app.set('Heard', 'Not last bar');
    await expect
      .poll(() => app.texts(ROWS))
      .toContainEqual(expect.stringContaining('not in the last bar'));
    await pickLayer('1 ');
    await app.set('Heard', 'Last bar only');
    await expect
      .poll(() => app.texts(ROWS))
      .toContainEqual(expect.stringContaining('last bar only'));
    const { file } = await saveSong(app);
    expect(barsWith(file, 60)).toEqual([0, 1, 2, 7]);
    await app.press('Undo');
    await app.press('Undo');
  });

  it('gives a loop to another song, with its sound and at another speed', async () => {
    await openBuild();
    await app.pressOnScreen('Verse, place 1');
    await app.pressOnScreen('More');
    await app.pressOnScreen('Layers');
    await pickLayer('1 ');
    await app.pressOnScreen('Kept loops');
    await app.pressOnScreen(await app.text(KEEP));
    await expect.poll(() => app.text(STATUS)).toContain('It is here in every song');
    await app.press('New');
    // New shows the whole song again when it is done, with the speed from before.
    await expect.poll(() => app.text(STATUS)).toContain('A new song');
    await app.set('Tempo', '120');
    await openBuild();
    await app.pressOnScreen('More');
    await app.pressOnScreen('Layers');
    await app.pressOnScreen('Kept loops');
    await expect.poll(() => app.text('.device')).toContain('It was made at tempo 100');
    // The song is still empty, so without the click all that is heard is the loop.
    await app.press('Click');
    await hearNothing(app);
    await hear(app, () => app.pressOnScreen('Hear it'));
    await app.pressOnScreen('Hear it');
    await hearNothing(app);
    await app.press('Click');
    await app.pressOnScreen(await app.text(PUT));
    await expect.poll(() => app.text(STATUS)).toContain('Undo takes it out');
    const { file } = await saveSong(app);
    // A new song after an opened one has two bars again, whatever that one had. That is four times two bars of two
    // seconds, and the loop has one bar.
    expect(file.seconds).toBeGreaterThanOrEqual(16);
    const strengths = Array.from({ length: 8 }, (_, bar) =>
      Math.max(...[0, 0.2, 0.4].map((at) => file.strength(bar * 2 + at, 60))),
    );
    expect(Math.min(...strengths)).toBeGreaterThan(Math.max(...strengths) / 3);
  });

  it('says that a kept loop is damaged, and throws one away only after a question', async () => {
    writeFileSync(join(app.songs, 'loop-1000000000.json'), '{ half');
    const kept = () => readdirSync(app.songs).filter((name) => /^loop-.*json$/.test(name));
    expect(kept()).toHaveLength(2);
    await openBuild();
    await app.pressOnScreen('More');
    await app.pressOnScreen('Layers');
    await app.pressOnScreen('Kept loops');
    // The list from before is shown until the files are read.
    await expect.poll(() => app.text('.device')).toContain('Loop without a name');
    await app.pressOnScreen('Loop without a name');
    await expect.poll(() => app.text('.device')).toContain('the file is damaged');
    await app.pressOnScreen('Throw away');
    await app.pressOnScreen('No');
    expect(kept()).toHaveLength(2);
    await app.pressOnScreen('Throw away');
    expect([...(await app.textThatDoesNotFit()), ...(await app.buttonsOnOthers())]).toEqual([]);
    await app.pressOnScreen('Yes, throw away');
    await expect.poll(() => app.text(STATUS)).toContain('is thrown away');
    expect(kept()).toHaveLength(1);
    // The other one is thrown away too, and stays in the song that has it.
    await app.pressOnScreen('Throw away');
    await app.pressOnScreen('Yes, throw away');
    await expect.poll(kept).toHaveLength(0);
    const { file } = await saveSong(app);
    expect(file.most(0, 2)).toBeGreaterThan(0.02);
  });

  it('swings: in the sound file a second step comes later, and Undo brings it back', async () => {
    await app.press('New');
    await app.set('Tempo', '100');
    await app.press('Pad 1');
    await app.pressOnScreen('Beat');
    await app.pressOnScreen('Show one sound');
    await app.pressOnScreen('Step 4');
    await expect.poll(() => app.texts(STEPS_ON)).toHaveLength(1);
    // A step takes 0.15 seconds, so the fourth one begins at 0.45. The screen may still name the
    // file from before, so it is saved until the new one is there.
    const begins = async (at: number) => {
      const isThere = async () => {
        const { file } = await saveSong(app);
        return file.most(0, at - 0.005) < 0.001 && file.most(at, at + 0.04) > 0.02;
      };
      await expect.poll(isThere, { timeout: 15_000, interval: 300 }).toBe(true);
    };
    await begins(0.45);
    await app.pressOnScreen('More');
    await app.setOnScreen('Swing', '100');
    await expect.poll(() => app.text('.device')).toContain('Swing 100 %');
    await begins(0.5);
    await app.press('Undo');
    await expect.poll(() => app.text('.device')).toContain('Swing 0 %');
    await begins(0.45);
    await app.pressOnScreen('Close');
    await app.pressOnScreen('Show all sounds');
    // On Beat the keys go on with the pad.
    await app.pressOnScreen('Main');
  });

  it('opens a filter slowly over a part that plays twice, and the sound file gets brighter', async () => {
    await app.press('New');
    await app.set('Loop', '2 bars');
    await app.press('Pad 5');
    await app.pressOnScreen('Beat');
    await app.pressOnScreen('Show one sound');
    for (const step of [1, 5, 9, 13]) await app.pressOnScreen(`Step ${String(step)}`);
    await expect.poll(() => app.texts(STEPS_ON)).toHaveLength(4);
    await app.pressOnScreen('Show all sounds');
    await openBuild();
    await app.pressOnScreen('Copy');
    await app.pressOnScreen('New part, place 1');
    await app.pressOnScreen('More');
    await app.pressOnScreen('More often');
    await app.pressOnScreen('Layers');
    await expect.poll(() => app.texts(ROWS)).toContainEqual(expect.stringContaining('Beat'));
    const dial = { kind: 'shape', dial: 'cutoff' } as const;
    await changeSong(app, { kind: 'sweep', layer: null, dial, from: 0.2, to: 1, bars: 4 });
    await openBuild();
    await app.pressOnScreen('New part, place 1');
    await app.pressOnScreen('More');
    await app.pressOnScreen('Layers');
    await expect.poll(() => app.texts(ROWS)).toContainEqual(expect.stringContaining('4 bars'));
    const { file } = await saveSong(app);
    const bars = [0, 1, 2, 3].map((bar) => file.most(bar * BAR, (bar + 1) * BAR));
    expect(bars).toEqual(bars.toSorted((a, b) => a - b));
    expect(bars[3]).toBeGreaterThan(2 * (bars[0] ?? 1));
  });

  it('records a knob that is turned while the song plays, as a layer that Undo takes away', async () => {
    const moves = async () => (await app.texts(ROWS)).filter((text) => text.includes(' move'));
    await app.pressOnScreen('Main');
    await app.pressOnScreen('Shape');
    // Without Record it is only tried.
    await app.press('Play');
    await app.set('Resonance', '30');
    await app.press('Record');
    await waitForRecording(app, 'Bar 1');
    await app.set('Resonance', '60');
    await waitForRecording(app, 'Bar 2');
    await app.set('Resonance', '90');
    await app.press('Finish');
    await expect.poll(() => app.text(STATUS)).toBe('Undo takes the last layer away');
    await app.press('Stop');
    await openBuild();
    await app.pressOnScreen('More');
    await app.pressOnScreen('Layers');
    await expect.poll(moves).toHaveLength(2);
    expect((await moves())[1]).toContain('Resonance move');
    await app.press('Undo');
    await expect.poll(moves).toHaveLength(1);
    await app.pressOnScreen('Main');
  });

  it('opens a song with a new synth in a short loop again, and it sounds the same', async () => {
    const pick = async (group: string, sound: string) => {
      await app.press('Sounds');
      await app.pressOnScreen(group);
      await showSound(app, sound);
      await app.pressOnScreen(sound);
      await app.press('Sounds');
      await expect.poll(() => app.text('.screen strong')).toBe(sound);
    };
    await app.press('New');
    await app.set('Loop', '4 bars');
    await app.press('Note 60');
    await pick('Leads', 'Big mono');
    await record(48);
    await pick('Soft pads', 'Warm poly');
    await record(60);
    await app.pressOnScreen('Layers');
    await pickLayer('1 ');
    await app.pressOnScreen('Loop 4 bars');
    await app.pressOnScreen('1, 2.4 seconds');
    await app.pressOnScreen('Close');
    await expect.poll(() => app.text('.device')).toContain('Length 1 bar');
    const { name } = await saveSong(app);
    const sound = readFileSync(join(app.songs, `${name}.wav`));

    await app.press('New');
    await app.press('Songs');
    // The newest is on top.
    await app.pressOnScreen((await app.texts(SAVED))[0] ?? '');
    await expect.poll(() => app.text(STATUS)).toContain('Opened the song of');
    await openBuild();
    await app.pressOnScreen('More');
    await app.pressOnScreen('Layers');
    const rows = await app.texts(ROWS);
    expect(rows).toContainEqual(expect.stringMatching(/^1 .*Big mono.*every bar/));
    expect(rows).toContainEqual(expect.stringMatching(/^2 .*Warm poly/));
    await hearNothing(app);
    await hear(app, () => app.press('Play'));
    await app.press('Stop');
    const again = await saveSong(app);
    expect(readFileSync(join(app.songs, `${again.name}.wav`)).equals(sound)).toBe(true);
  });

  it('gives every sound of a layer one of its own, and the sound file stays the same to the last bit', async () => {
    // The first row is the beat.
    const layers = async () => (await app.texts('.device [data-scrolls] [role=group]')).length - 1;
    await app.press('New');
    await app.pressOnScreen('Main');
    await app.press('Record');
    await waitForRecording(app, 'Bar 1 of');
    await app.press('Note 60', 'window', 200);
    await app.press('Pad 1');
    await app.press('Pad 2');
    await app.press('Note 64', 'window', 200);
    await app.press('Finish');
    await expect.poll(() => app.text(STATUS)).toBe('Undo takes the last layer away');
    await app.press('Stop');
    await openBuild();
    await app.pressOnScreen('More');
    await app.pressOnScreen('Layers');
    await pickLayer('1 ');
    const one = await soundOf(app);
    await app.pressOnScreen('Split by sound');
    await expect.poll(() => app.text(STATUS)).toContain('It is 3 layers now');
    expect(await layers()).toBe(3);
    expect((await soundOf(app)).equals(one)).toBe(true);
    await app.press('Undo');
    await expect.poll(layers).toBe(1);
  });
});
