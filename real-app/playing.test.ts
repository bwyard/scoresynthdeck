import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { setTimeout as pause } from 'node:timers/promises';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { type App, createApp } from './app';
import {
  CHOSEN_NOTE,
  hear,
  hearNothing,
  isInTune,
  PLACES,
  SAVED,
  saveAgain,
  saveSong,
  STATUS,
  waitForRecording,
  writesNotes,
} from './checks';

const real = createApp({ width: 1280, height: 900 });
let app: App;
beforeAll(async () => {
  app = await real.open();
});
afterAll(() => real.close(app));

const DRAW = 'Draw for the theremin here';
const PLAY = 'Play the theremin here';
const LINES = `[aria-label="${DRAW}"] svg g:not(.new)`;
const KNOBS = '.device .knobs';

/** Draws a line from left to right. `height` goes from 0 to 1. */
const draw = async (from: number, to: number, height: number) => {
  await app.holdOnScreen(DRAW, from, 1 - height);
  await app.slideOnScreen(DRAW, to, 1 - height);
};

/** How loud it still is, from one second after a short note. */
const leftOfNote = async () => {
  await hearNothing(app);
  await hear(app, () => app.press('Note 60'));
  await pause(1200);
  app.ear.forget();
  await pause(1200);
  return app.ear.most();
};

describe('easier playing', () => {
  const heardNotes = () => app.ear.notes(57, 71);
  const holdNote = async (note: number) => {
    await hearNothing(app);
    app.ear.forget();
    await app.hold(`Note ${String(note)}`);
  };

  it('plays the note of the key when it is off', async () => {
    await holdNote(61);
    await expect.poll(heardNotes).toEqual([61]);
    await app.letGo();
  });

  it('plays the nearest note of a scale', async () => {
    await app.pressOnScreen('Settings');
    await app.pressOnScreen('Easier playing');
    await app.setOnScreen('Scale', 'Happy');
    await expect.poll(() => app.text('.device')).toContain('Now: Happy in C');
    await holdNote(61);
    await expect.poll(heardNotes).toEqual([60]);
    await app.letGo();
  });

  it('plays a chord with one key', async () => {
    await app.setOnScreen('Chord', 'Simple');
    await holdNote(60);
    await expect.poll(heardNotes).toEqual([60, 64, 67]);
    await app.letGo();
    await holdNote(62);
    await expect.poll(heardNotes).toEqual([62, 65, 69]);
    await app.letGo();
  });

  it('plays a chord one note after another, and stops when the key is let go', async () => {
    await app.setOnScreen('Arpeggio speed', 'Quarter');
    await app.setOnScreen('Arpeggio', 'Up');
    await holdNote(60);
    await expect.poll(heardNotes).toEqual([60]);
    await expect.poll(heardNotes).toEqual([64]);
    await expect.poll(heardNotes).toEqual([67]);
    await expect.poll(heardNotes).toEqual([60]);
    await app.letGo();
    await hearNothing(app);
  });

  it('can be turned off again', async () => {
    await app.pressOnScreen('Turn all off');
    await holdNote(61);
    await expect.poll(heardNotes).toEqual([61]);
    await app.letGo();
    await app.pressOnScreen('Main');
  });
});

type Written = { readonly at: number; readonly velocity: number };
type SongFile = { readonly layers: readonly { readonly notes: readonly Written[] }[] };

/** The notes of the song that is being made. The app writes it down while it is recorded too. */
const written = ({ songs }: Pick<typeof app, 'songs'>) => {
  const song = readFileSync(join(songs, 'current.json'), 'utf8');
  return (JSON.parse(song) as SongFile).layers.flatMap((layer) => layer.notes);
};
/** The same, once all that the app itself has is written down. Before that it can be half of a recording. */
const allWritten = async () => {
  const count = await app.countNotes();
  await expect.poll(() => written(app)).toHaveLength(count);
  return written(app);
};

describe('hold to repeat', () => {
  /** How loud a pad is that was hit more than a second ago, and is still down. */
  const laterOf = async (pad: string) => {
    await hearNothing(app);
    await hear(app, () => app.hold(pad));
    await pause(1300);
    app.ear.forget();
    await pause(1000);
    return app.ear.most();
  };

  it('plays a pad once when it is off', async () => {
    expect(await laterOf('Pad 1')).toBeLessThan(0.01);
    await app.letGo();
  });

  it('plays it again and again while it is held, and ends when it is let go', async () => {
    await app.pressOnScreen('Settings');
    await app.pressOnScreen('Easier playing');
    await app.pressOnScreen('Quarter');
    await expect.poll(() => app.text('.device')).toContain('Now: hold to repeat Quarter');
    expect(await laterOf('Pad 1')).toBeGreaterThan(0.02);
    await app.letGo();
    await hearNothing(app);
    await pause(1000);
    expect(app.ear.now()).toBeLessThan(0.0005);
  });

  it('writes every hit into the song, on the beat and equally hard, and one Undo takes them all', async () => {
    await app.pressOnScreen('16th');
    await app.pressOnScreen('Triplet');
    await app.pressOnScreen('Main');
    await expect.poll(() => app.text('.screen')).toContain('Hold to repeat: 16th Triplet');
    await app.press('Record');
    await waitForRecording(app, 'Bar 1 of');
    await app.press('Note 60', 'window', 1000);
    await app.press('Finish');
    await expect.poll(() => app.text(STATUS)).toBe('Undo takes the last layer away');
    await app.press('Stop');
    const notes = await allWritten();
    // The first hit is where the hand was. Six a beat, at speed 100, make about ten in a second.
    const others = notes.slice(1);
    expect(others.length).toBeGreaterThan(5);
    expect(others.map(({ at }) => at % 160)).toEqual(others.map(() => 0));
    expect(new Set(notes.map(({ velocity }) => velocity)).size).toBe(1);
    await app.press('Undo');
    await expect.poll(() => written(app)).toEqual([]);
  });

  it('can be turned off again', async () => {
    await app.pressOnScreen('Settings');
    await app.pressOnScreen('Easier playing');
    await app.pressOnScreen('Turn all off');
    await expect.poll(() => app.text('.device')).toContain('Every key plays its own note');
    await app.pressOnScreen('Main');
    expect(await laterOf('Pad 1')).toBeLessThan(0.01);
    await app.letGo();
    // From here on the keys play the piano again.
    await app.press('Note 60');
  });
});

describe('pull into time', () => {
  it('writes what a hand plays on the nearest step', async () => {
    await app.pressOnScreen('Build');
    await app.pressOnScreen('More');
    await app.pressOnScreen('Layers');
    await app.pressOnScreen('Pull into time');
    await app.pressOnScreen('Eighth');
    await app.pressOnScreen('Fully');
    await app.pressOnScreen('Main');
    await app.press('Record');
    await waitForRecording(app, 'Bar 1 of');
    await app.press('Note 60', 'window', 100);
    await pause(130);
    await app.press('Note 62', 'window', 100);
    await pause(170);
    await app.press('Note 64', 'window', 100);
    await app.press('Finish');
    await expect.poll(() => app.text(STATUS)).toBe('Undo takes the last layer away');
    await app.press('Stop');
    const notes = await allWritten();
    expect(notes.length).toBeGreaterThan(1);
    expect(notes.map(({ at }) => at % 480)).toEqual(notes.map(() => 0));
    await app.press('Undo');
    await expect.poll(() => written(app)).toEqual([]);
    await app.pressOnScreen('Build');
    await app.pressOnScreen('More');
    await app.pressOnScreen('Layers');
    await app.pressOnScreen('Pull into time');
    await app.pressOnScreen('Off');
    await app.pressOnScreen('Main');
  });
});

describe('the volume of everything', () => {
  const loudnessOfNote = async () => {
    await hearNothing(app);
    app.ear.forget();
    await app.press('Note 60', 'window', 300);
    await hearNothing(app);
    return app.ear.most();
  };

  /** The volume glides, so a note right after it would still be heard. */
  const setVolume = async (value: string) => {
    await app.set('Volume', value);
    await pause(200);
  };

  it('makes it softer, and silent at the end', async () => {
    const full = await loudnessOfNote();
    await setVolume('30');
    const soft = await loudnessOfNote();
    expect(soft).toBeGreaterThan(0.002);
    expect(soft).toBeLessThan(full / 2);
    await setVolume('0');
    expect(await loudnessOfNote()).toBeLessThan(0.0005);
  });

  it('stays where it is when another song begins', async () => {
    await app.press('New');
    await expect.poll(() => app.text(STATUS)).toContain('A new song');
    expect(await loudnessOfNote()).toBeLessThan(0.0005);
    await setVolume('100');
    await hear(app, () => app.press('Note 60', 'window', 300));
  });
});

describe('echo and reverb', () => {
  it('leave nothing of a short note when they are off', async () => {
    expect(await leftOfNote()).toBeLessThan(0.001);
    await app.pressOnScreen('Effects');
    await expect.poll(() => app.text(KNOBS)).toContain('Room size');
  });

  it.each([
    { name: 'Echo', least: 0.01 },
    { name: 'Reverb', least: 0.003 },
  ])('$name is heard after a short note, and ends', async ({ name, least }) => {
    await app.set(name, '60');
    expect(await leftOfNote()).toBeGreaterThan(least);
    await hearNothing(app);
    await app.set(name, '0');
    expect(await leftOfNote()).toBeLessThan(0.001);
  });
});

describe('Move', () => {
  it('moves the pitch of a note that is held', async () => {
    const heardNotes = () => app.ear.notes(53, 67);
    await app.pressOnScreen('Effects');
    await app.pressOnScreen('Shape');
    await app.pressOnScreen('Shape');
    await app.set('Moves', 'Pitch');
    await app.set('How', 'Jump');
    await app.set('How fast', 'Slow');
    await hearNothing(app);
    app.ear.forget();
    await app.hold('Note 60');
    await expect.poll(heardNotes).toEqual([60]);
    await app.set('How much', '100');
    await expect.poll(heardNotes).toEqual([65]);
    await expect.poll(heardNotes).toEqual([55]);
    await expect.poll(heardNotes).toEqual([65]);
    await app.set('How much', '0');
    await expect.poll(heardNotes).toEqual([60]);
    await app.letGo();
    await hearNothing(app);
    await app.pressOnScreen('Move');
  });
});

describe('the theremin in a song', () => {
  it('plays a line while it is drawn', async () => {
    await app.pressOnScreen('Theremin');
    await app.pressOnScreen('Draw');
    await hear(app, () => draw(0.05, 0.45, 0.5));
    await isInTune(app, 0.5);
    await app.letGo();
    await hearNothing(app);
    await expect.poll(() => app.texts(LINES)).toHaveLength(1);
    await draw(0.55, 0.95, 0.75);
    await app.letGo();
    await expect.poll(() => app.texts(LINES)).toHaveLength(2);
    await hearNothing(app);
  });

  it('plays what is drawn round and round', async () => {
    app.ear.forget();
    await app.press('Play');
    await isInTune(app, 0.5);
    await isInTune(app, 0.75);
    await isInTune(app, 0.5);
    await app.press('Stop');
    await hearNothing(app);
  });

  it('keeps the lines in a saved song', async () => {
    await app.press('Save');
    await expect.poll(() => app.text(STATUS)).toMatch(/song-\d+\.wav$/);
    await app.press('New');
    await expect.poll(() => app.texts(LINES)).toHaveLength(0);
    await app.press('Songs');
    await expect.poll(() => app.texts(SAVED)).toHaveLength(1);
    await app.pressOnScreen(await app.text(SAVED));
    await app.pressOnScreen('Main');
    await app.pressOnScreen('Theremin');
    await expect.poll(() => app.texts(LINES)).toHaveLength(2);
  });

  it('records what is played on it', async () => {
    await app.pressOnScreen('Clear');
    await app.pressOnScreen('Draw');
    await app.pressOnScreen('Main');
    await app.press('Click');
    await app.press('Record');
    await waitForRecording(app, 'Bar 1');
    await app.pressOnScreen('Theremin');
    await app.holdOnScreen(PLAY, 0.25, 0.1);
    await isInTune(app, 0.25);
    await app.letGo();
    await app.press('Finish');
    await hearNothing(app);
    app.ear.forget();
    await isInTune(app, 0.25);
    await app.press('Stop');
    await hearNothing(app);
    await app.pressOnScreen('Draw');
    await expect.poll(() => app.texts(LINES)).toHaveLength(1);
  });
});

describe('a song of two parts', () => {
  const openLines = async () => {
    await app.pressOnScreen('Main');
    await app.pressOnScreen('Theremin');
  };
  const drawAcross = async (height: number) => {
    await draw(0.05, 0.95, height);
    await app.letGo();
    await expect.poll(() => app.texts(LINES)).toHaveLength(1);
    await hearNothing(app);
  };

  it('changes a copy, and leaves the first part as it was', async () => {
    await app.press('New');
    await expect.poll(() => app.texts(LINES)).toHaveLength(0);
    await drawAcross(0.5);
    await app.pressOnScreen('Build');
    await app.pressOnScreen('Copy');
    await expect.poll(() => app.texts(PLACES)).toHaveLength(2);
    await openLines();
    await app.pressOnScreen('Clear');
    await expect.poll(() => app.texts(LINES)).toHaveLength(0);
    await drawAcross(0.75);
  });

  it('plays one part after the other, and stops at the end', async () => {
    await app.pressOnScreen('Build');
    await app.pressOnScreen('Whole song');
    await app.pressOnScreen('Main');
    app.ear.forget();
    await app.press('Play');
    await isInTune(app, 0.5);
    await isInTune(app, 0.75);
    await expect.poll(() => app.text('.screen')).toContain('Stopped');
    await hearNothing(app);
  });

  it('keeps the parts in a saved song', async () => {
    await app.press('Save');
    await expect.poll(() => app.text(STATUS)).toMatch(/song-\d+\.wav$/);
    await app.press('New');
    await app.pressOnScreen('Build');
    await expect.poll(() => app.texts(PLACES)).toHaveLength(1);
    await app.press('Songs');
    await app.pressOnScreen(await app.text(`${SAVED}:first-child`));
    await app.pressOnScreen('Build');
    await expect.poll(() => app.texts(PLACES)).toHaveLength(2);
  });
});

describe('the list of steps', () => {
  it('adds, changes and plays a note, and Undo takes it back', async () => {
    await app.press('New');
    await writesNotes(app);
  });

  it('plays a note in some of the rounds, the same ones in every file, and with the sound of a pad', async () => {
    const BAR = 2.4;
    type File = Awaited<ReturnType<typeof saveAgain>>;
    /** Four rounds of two bars are in the file. */
    const roundsIn = (file: File) =>
      [0, 1, 2, 3].filter((round) => file.most(round * 2 * BAR, round * 2 * BAR + 0.3) > 0.01);
    await app.press('New');
    await app.set('Speed', '100');
    await app.set('Loop', '2 bars');
    await app.press('Note 60');
    await app.pressOnScreen('Main');
    await app.pressOnScreen('Build');
    await app.pressOnScreen('Notes');
    await app.pressOnScreen('More');
    await app.pressOnScreen('New layer');
    await app.pressOnScreen('Add C4');
    await expect.poll(() => app.text(CHOSEN_NOTE)).toBe('C4');
    const { name, file: always } = await saveSong(app);
    expect(roundsIn(always)).toEqual([0, 1, 2, 3]);

    await app.pressOnScreen('More');
    await app.pressOnScreen('Extras');
    await app.pressOnScreen('Plays less often');
    await app.pressOnScreen('Plays less often');
    await app.pressOnScreen('Plays less often');
    await app.pressOnScreen('Plays less often');
    await expect.poll(() => app.text('.device')).toContain('Chance 50%');
    expect(await app.textThatDoesNotFit()).toEqual([]);
    expect(await app.buttonsOnOthers()).toEqual([]);
    const rounds = roundsIn(await saveAgain(app, name));
    expect(rounds.length).toBeGreaterThan(0);
    expect(rounds.length).toBeLessThan(4);

    await app.press('New');
    await app.press('Songs');
    await app.pressOnScreen(await app.text(`${SAVED}:first-child`));
    await expect.poll(() => app.text(STATUS)).toContain('Opened the song of');
    const again = await saveAgain(app, name);
    expect(roundsIn(again)).toEqual(rounds);

    await app.pressOnScreen('Main');
    await app.pressOnScreen('Build');
    await app.pressOnScreen('Notes');
    await app.pressOnScreen('More');
    await app.pressOnScreen('Extras');
    const [first = 0] = rounds;
    const isC4 = (file: File) => file.notes(first * 2 * BAR + 0.1).includes(60);
    expect(isC4(again)).toBe(true);
    const sound = () => app.text('[aria-label="Sound of this note"] option:checked');
    await app.setOnScreen('Sound of this note', 'pad 1');
    await expect.poll(sound).toMatch(/^pad 1, /);
    const other = await saveAgain(app, name);
    expect(roundsIn(other).length).toBeGreaterThan(0);
    const same = (file: File) => file.most(0, 8 * BAR);
    expect(same(other)).not.toBe(same(again));
    await app.press('Undo');
    await expect.poll(sound).not.toMatch(/^pad 1, /);
  });
});

describe('groups and the volume, while notes are changed', () => {
  const GROUP = '.device [aria-label^="Layer 1:"] [aria-pressed=true]';
  const openNotes = async () => {
    await app.pressOnScreen('Main');
    await app.pressOnScreen('Build');
    await app.pressOnScreen('Notes');
  };
  const openGroups = async () => {
    await app.pressOnScreen('Main');
    await app.pressOnScreen('Groups');
    await expect.poll(() => app.texts(GROUP)).toHaveLength(1);
  };
  /** Changes the chosen note, and gives how loud it is then. */
  const loudnessAfter = async (button: string, note: string) => {
    await hearNothing(app);
    app.ear.forget();
    await app.pressOnScreen(button);
    await expect.poll(() => app.text(CHOSEN_NOTE)).toBe(note);
    await pause(800);
    return app.ear.most();
  };

  it('puts a layer that was made on Notes in the group of the piano', async () => {
    await app.press('New');
    await app.press('Note 60');
    await openNotes();
    await app.pressOnScreen('More');
    await app.pressOnScreen('New layer');
    await hearNothing(app);
    await hear(app, () => app.pressOnScreen('Add C4'));
    await openGroups();
    expect(await app.text(GROUP)).toBe('Group 2');
  });

  it('lets a changed note be as loud as the group of its layer', async () => {
    await app.pressOnScreen('Layer 1 › Group 1');
    await expect.poll(() => app.text(GROUP)).toBe('Group 1');
    await app.set('Group 1', '0');
    await openNotes();
    expect(await loudnessAfter('Higher note', 'C#4')).toBeLessThan(0.0005);
    await openGroups();
    await app.set('Group 1', '100');
    await app.set('Group 2', '0');
    await openNotes();
    expect(await loudnessAfter('Higher note', 'D4')).toBeGreaterThan(0.02);
  });

  it('plays the changed layer, until the fade goes to the other group', async () => {
    await hearNothing(app);
    await hear(app, () => app.press('Play'));
    await openGroups();
    await app.set('Fade', '100');
    await hearNothing(app);
    await hear(app, () => app.set('Fade', '0'));
    await app.press('Stop');
    await app.set('Fade', '50');
    await app.set('Group 2', '100');
  });

  it('makes a changed note softer with the volume of everything, which Undo leaves alone', async () => {
    await openNotes();
    const full = await loudnessAfter('Higher note', 'D#4');
    await app.set('Volume', '30');
    await app.press('Undo');
    await expect.poll(() => app.text(CHOSEN_NOTE)).toBe('D4');
    const soft = await loudnessAfter('Higher note', 'D#4');
    expect(soft).toBeGreaterThan(0.002);
    expect(soft).toBeLessThan(full / 2);
    await app.set('Volume', '100');
  });

  it('keeps the note and its group in a saved song', async () => {
    await app.press('Save');
    await expect.poll(() => app.text(STATUS)).toMatch(/song-\d+\.wav$/);
    await app.press('New');
    await app.press('Songs');
    await app.pressOnScreen(await app.text(`${SAVED}:first-child`));
    await openGroups();
    expect(await app.text(GROUP)).toBe('Group 1');
    await openNotes();
    await expect.poll(() => app.text(CHOSEN_NOTE)).toBe('D#4');
  });
});

describe('a robot that says the next word', () => {
  const isAt = async (word: string) => {
    await expect.poll(() => app.text(KNOBS), { timeout: 5000 }).toContain(`Word ${word}`);
  };

  it('goes on with every key, and back to the chosen word when it is turned off', async () => {
    await app.press('Sounds');
    await app.pressOnScreen('Effects');
    await app.pressOnScreen('Counting robot');
    await app.pressOnScreen('Main');
    await isAt('three');
    await app.pressOnScreen('Settings');
    await app.pressOnScreen('Easier playing');
    await app.pressOnScreen('The next word');
    await expect.poll(() => app.text('.device')).toContain('robot voice says the next word');
    await app.pressOnScreen('Main');
    await hear(app, () => app.press('Note 60'));
    await isAt('three');
    await app.press('Note 64');
    await isAt('four');
    await app.press('Note 60');
    await isAt('five');
    await app.pressOnScreen('Settings');
    await app.pressOnScreen('Easier playing');
    await app.pressOnScreen('Turn all off');
    await app.pressOnScreen('Main');
    await isAt('three');
  });
});
