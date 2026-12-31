import { readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { vi } from 'vitest';
import type { Change } from '../ui/src/types/Change';
import type { Song } from '../ui/src/types/Song';
import type { App } from './app';
import { openSoundFile } from './sound-file';
import { until } from './until';

const AUDIBLE = 0.02;
const SILENT = 0.0005;
const PAGES = ['Main', 'Beat grid', 'Songs', 'Build', 'Settings', 'Help', 'Sounds'];

export const GROUPS = '.device [aria-label="Groups of sounds"] button';
export const SOUNDS = '.device :not(nav) > [data-scrolls] button';
/** Only the names, without what is under them. */
export const NAMES = `${SOUNDS}[aria-pressed] > span`;
/** The buttons that open the rest of a group. */
const FAMILIES = `${SOUNDS}[aria-expanded] .line > span`;
const COUNTS = `${SOUNDS}[aria-expanded] .line > i`;
export const SAVED = '.songs [data-scrolls] button';
/** The parts of a song, in the order they play. */
export const PLACES = '.device [aria-label*=", place "]';
const FIND = 'Find a sound';
export const STATUS = '.device [role=status]';
/** On the screen, where every step has a button too. */
export const STEPS = '.device [aria-label^="Step "]';
export const STEPS_ON = '.device [aria-label^="Step "][aria-pressed=true]';

/** Waits for these words where the screen says what is recorded. When they don't come, it says what stands still. */
export const waitForRecording = async (app: App, words: string) => {
  const look = async () => {
    const shown = await app.text('.screen .hot');
    // The first recording says how long it is, and not in which bar.
    const isFirst = words.startsWith('Bar 1') && /[0-9] s$/.test(shown.trim());
    if (!isFirst && !shown.includes(words))
      throw new Error(`"${words}" does not come, but "${shown}"`);
  };
  try {
    await vi.waitFor(look, { timeout: 10_000, interval: 50 });
  } catch (error) {
    throw new Error(`${String(error)}. ${await app.whatStillWorks()}`, { cause: error });
  }
};

/** Saves the song, and opens the sound file that is made. */
export const saveSong = async (app: App) => {
  const find = async () => /(song-\d+)\.wav$/.exec(await app.text(STATUS))?.[1];
  await app.press('Save');
  await until(
    async () => (await find()) !== undefined,
    () => 'the song is not saved',
  );
  const name = (await find()) ?? '';
  return { name, file: openSoundFile(join(app.songs, `${name}.wav`)) };
};

/** The same for a song that was saved before. It keeps its name, so only its file tells when it is done. */
export const saveAgain = async (app: App, name: string) => {
  const path = join(app.songs, `${name}.wav`);
  const before = statSync(path).mtimeMs;
  await app.press('Save');
  await until(
    () => statSync(path).mtimeMs > before,
    () => 'the song is not saved again',
  );
  return openSoundFile(path);
};

/** Does something, and waits until there is a sound. */
export const hear = async ({ ear }: App, act: () => unknown = () => undefined) => {
  ear.forget();
  await act();
  await until(
    () => ear.most() > AUDIBLE,
    () => `no sound was heard, only ${String(ear.most())}`,
  );
};
export const hearNothing = ({ ear }: App) =>
  until(
    () => ear.now() < SILENT,
    () => `it does not get quiet, but stays at ${String(ear.now())}`,
  );

/** How many notes above C3 it is, when only one pure tone is heard. */
export const notesAboveC3 = ({ ear }: App) => 12 * Math.log2(ear.pitch() / 130.81);
/** The theremin and what is drawn for it go over three octaves, from C3. */
export const isInTune = (app: App, place: number) => {
  const off = () => notesAboveC3(app) - place * 36;
  return until(
    () => Math.abs(off()) < 0.4,
    () => `at ${String(place)} it is ${off().toFixed(2)} notes off`,
  );
};

export const CHOSEN_NOTE = '.device [data-chosen] b';

/** What the page Notes shows now, and all that it can show. */
const SHOWN = '.device strong';
const LIST = '.device [aria-label="What to show"] button';

/**
 * Writes a note in the beat and one in a new layer, changes them and takes all of it back. Each is seen
 * and heard.
 */
export const writesNotes = async (app: App) => {
  const shows = (wanted: readonly string[]) =>
    until(
      async () => (await app.texts(CHOSEN_NOTE)).join() === wanted.join(),
      () => `the chosen line does not show "${wanted.join()}"`,
    );
  const hearNote = async (button: string, note: number) => {
    await hearNothing(app);
    await hear(app, () => app.pressOnScreen(button));
    await until(
      () => app.ear.notes(57, 71).join() === String(note),
      () => `${button} plays ${app.ear.notes(57, 71).join()} and not ${String(note)}`,
    );
  };
  const inMore = async (act: () => Promise<unknown>) => {
    await app.pressOnScreen('More');
    await act();
    await app.pressOnScreen('Close');
  };
  await openNotes(app);
  await app.press('Note 60');
  await shows([]);
  await hearNote('Add C4', 60);
  await shows(['C4']);
  await hearNote('Higher note', 61);
  await shows(['C#4']);
  await inMore(async () => {
    await app.pressOnScreen('Next line');
    await shows([]);
    await hearNote('Line before', 61);
  });
  await app.press('Undo');
  await shows(['C4']);
  await app.press('Undo');
  await shows([]);
  await app.pressOnScreen('More');
  await app.pressOnScreen('New layer');
  await hearNothing(app);
  await app.press('Play');
  await app.press('Stop');
  await hearNote('Add C4', 60);
  await shows(['C4']);
  await inMore(() => hearNote('Later', 60));
  await until(
    async () => (await app.texts('.device [data-chosen] .number'))[0] === '2',
    () => 'Later does not move the note to step 2',
  );
  await app.press('Undo');
  await hearNothing(app);
  await hear(app, () => app.press('Play'));
  await app.press('Stop');
  await app.press('Undo');
  await shows([]);
  await app.press('Undo');
  await until(
    async () => (await app.text(SHOWN)) !== '1 Empty',
    () => 'Undo does not take the new layer away',
  );
  await app.pressOnScreen('More');
  await app.pressOnScreen('All parts');
  await until(
    async () => (await app.texts(PLACES)).length > 0,
    () => 'All parts does not go back to Build',
  );
};

/** The steps can only be counted on the page that shows them. */
export const showsEmptyBeat = async (app: App) => {
  await openSteps(app);
  await until(
    async () => (await app.texts(STEPS)).length > 0,
    () => 'the steps of one sound are not there',
  );
  await until(
    async () => (await app.texts(STEPS_ON)).length === 0,
    () => 'the steps are not empty',
  );
};

type Family = { readonly button: string; readonly isOpen: boolean };
/** The families of the group that is open. A sound can have the same name, but not the same number. */
const familiesOf = async (app: App): Promise<readonly Family[]> => {
  const counts = await app.texts(COUNTS);
  return (await app.texts(FAMILIES)).map((text, at) => ({
    button: `${text.slice(2)}, ${counts[at] ?? ''} more`,
    isOpen: text.startsWith('▾'),
  }));
};

/** Opens the family of a sound, unless the group shows it already. */
export const showSound = async (app: App, sound: string) => {
  const isShown = async () => (await app.texts(NAMES)).includes(sound);
  await (
    await familiesOf(app)
  ).reduce(async (before, { button }) => {
    await before;
    if (!(await isShown())) await app.pressOnScreen(button);
  }, Promise.resolve());
  await until(isShown, () => `no family has ${sound}`);
};

/** Opens one thing after another on the deck's screen, and gives what does not fit there. */
const createLook = (app: App) => {
  const mistakesOn = async (name: string) =>
    [...(await app.textThatDoesNotFit()), ...(await app.buttonsOnOthers())].map(
      (mistake) => `${name}: ${mistake}`,
    );
  const lookAt = async (name: string) => {
    await app.pressOnScreen(name);
    await until(
      async () => (await app.texts('.device nav [aria-current]')).includes(name),
      () => `the page ${name} does not open`,
    );
    return mistakesOn(name);
  };
  /** One after the other, because there is only one window. */
  const lookAtAll = (names: readonly string[]) =>
    names.reduce<Promise<readonly string[]>>(
      async (before, name) => [...(await before), ...(await lookAt(name))],
      Promise.resolve([]),
    );
  const lookBehind = async (name: string, isOpen: () => Promise<boolean>) => {
    await app.pressOnScreen(name);
    await until(isOpen, () => `${name} does not open`);
    return mistakesOn(name);
  };
  return { mistakesOn, lookAtAll, lookBehind };
};

/** Opens the page of the sounds, wherever it was, and gives the names of its groups. */
const openGroups = async (app: App) => {
  await app.pressOnScreen('Main');
  await app.pressOnScreen('Sounds');
  const find = async () => (await app.texts(GROUPS)).filter((name) => name !== FIND);
  await until(
    async () => (await find()).length > 0,
    () => 'the page Sounds shows no groups',
  );
  return find();
};

const lookAtPages = async (app: App) => {
  const { lookAtAll } = createLook(app);
  const onPages = await lookAtAll(PAGES);
  return [...onPages, ...(await lookAtAll(await openGroups(app)))];
};

const lookAtFamilies = async (app: App) => {
  const { mistakesOn } = createLook(app);
  const openFamily = async (group: string, { button, isOpen }: Family) => {
    if (!isOpen) await app.pressOnScreen(button);
    await until(
      async () => (await familiesOf(app)).some((one) => one.isOpen && one.button === button),
      () => `${button} does not open`,
    );
    return mistakesOn(`${group}, ${button}`);
  };
  return (await openGroups(app)).reduce<Promise<readonly string[]>>(async (before, group) => {
    const found = await before;
    await app.pressOnScreen(group);
    const families = await familiesOf(app);
    return families.reduce<Promise<readonly string[]>>(
      async (others, family) => [...(await others), ...(await openFamily(group, family))],
      Promise.resolve(found),
    );
  }, Promise.resolve([]));
};

const ALL_SOUNDS = 'Show all sounds';
const ONE_SOUND = 'Show one sound';

/** The grid with one row, and its box More. It ends on Main, with nothing in the song. */
const lookInGrid = async (app: App) => {
  const { mistakesOn } = createLook(app);
  await goBy(app, ['Main', 'Beat grid', 'Add', 'Add this sound']);
  await until(
    async () => (await app.texts(STEPS)).length > 0,
    () => 'the new row does not come',
  );
  const inRows = await mistakesOn('Beat grid');
  await app.pressOnScreen('More');
  const inMore = await mistakesOn('Beat grid, More');
  await app.pressOnScreen('Close');
  await app.press('Undo');
  await app.pressOnScreen('Main');
  return [...inRows, ...inMore];
};

/** The steps of one sound with short steps, which take the most room, and its box More. It ends on Main. */
const lookInBeat = async (app: App) => {
  const { mistakesOn } = createLook(app);
  const shows = (words: string) =>
    until(
      async () => (await app.text('.device')).includes(words),
      () => `Beat does not show "${words}"`,
    );
  const twice = async (button: string) => {
    await app.pressOnScreen(button);
    await app.pressOnScreen(button);
  };
  await openSteps(app);
  await until(
    async () => (await app.texts(STEPS)).length > 0,
    () => 'the steps of one sound are not there',
  );
  // Only "More controls" has room for all sounds at once. There the length of a step has its own buttons.
  const hasAll = (await app.text('.device')).includes(ONE_SOUND);
  const lookAtAll = async () => {
    await twice('Shorter steps');
    await shows('Beats 1');
    const found = await mistakesOn('Beat, all sounds');
    await twice('Longer steps');
    await app.pressOnScreen(ONE_SOUND);
    await shows(ALL_SOUNDS);
    return found;
  };
  const withAll = hasAll ? await lookAtAll() : [];
  await app.pressOnScreen('More');
  await shows('A step is');
  await twice('Shorter steps');
  const inMore = await mistakesOn('Beat, More');
  await app.pressOnScreen('Close');
  await shows('Beats 1');
  const withOne = await mistakesOn('Beat, one sound');
  await app.pressOnScreen('More');
  await twice('Longer steps');
  await app.pressOnScreen('Close');
  if (hasAll) await app.pressOnScreen(ALL_SOUNDS);
  await app.pressOnScreen('Main');
  return [...withAll, ...inMore, ...withOne];
};

/** What only opens behind a button of another page. It ends on Main. */
const lookBehindButtons = async (app: App) => {
  const { lookBehind } = createLook(app);
  await openGroups(app);
  const inFind = await lookBehind(FIND, async () => (await app.texts(GROUPS)).length === 0);
  await app.pressOnScreen('Main');
  const inShape = await lookBehind('Shape', async () =>
    (await app.text('.device .knobs')).startsWith('Attack'),
  );
  const inMove = await lookBehind('Shape', async () =>
    (await app.text('.device .knobs')).includes('How much'),
  );
  await app.pressOnScreen('Move');
  const inTheremin = await lookBehind('Theremin', async () =>
    (await app.text('.device')).includes('right is higher'),
  );
  const inDraw = await lookBehind('Draw', async () =>
    (await app.text('.device')).includes('Right is later'),
  );
  await app.pressOnScreen('Draw');
  await app.pressOnScreen('Settings');
  const inEasier = await lookBehind('Easier playing', async () =>
    (await app.text('.device')).includes('Every key plays its own note'),
  );
  /** From here on, every page of Settings is opened from its list. */
  const lookInSettings = async (name: string, words: string) => {
    await app.pressOnScreen('Settings');
    return lookBehind(name, async () => (await app.text('.device')).includes(words));
  };
  const inGear = await lookInSettings('Speaker and microphone', 'Another speaker stops the song');
  const inLooks = await lookInSettings('Screen and colours', 'Background');
  const inPads = await lookInSettings('Pads', 'Its note');
  const inButtons = await lookInSettings('Buttons', 'Put all back');
  const inNews = await lookInSettings("What's new", 'What each version brought');
  const inLicences = await lookInSettings('Licences', 'Thank you all');
  const inMidi = await lookInSettings('MIDI knobs and pedals', 'Sustain');
  const inShows = await lookInSettings('Which sounds show', 'Off only hides them');
  await app.pressOnScreen('Main');
  const inEffects = await lookBehind('Effects', async () =>
    (await app.text('.device .knobs')).includes('Room size'),
  );
  await app.pressOnScreen('Effects');
  await app.pressOnScreen('Build');
  const inParts = await lookBehind('Copy', async () => (await app.texts(PLACES)).length > 1);
  const inAdded = await lookBehind('Add', async () => (await app.texts(PLACES)).length > 2);
  await app.pressOnScreen('Take out');
  await until(
    async () => (await app.texts(PLACES)).length === 2,
    () => 'Take out does not take the empty part away',
  );
  // It opens the first layer, or the beat when there is none.
  await app.pressOnScreen('More');
  await app.pressOnScreen('Layers');
  const inNotes = await lookBehind('Notes', async () => (await app.texts(SHOWN)).length > 0);
  const inShown = await lookBehind('What to show', async () => (await app.texts(LIST)).length > 0);
  await app.pressOnScreen('Close');
  const inNotesMore = await lookBehind('More', async () =>
    (await app.text('.device')).includes('Pick lines'),
  );
  const inNewLayer = await lookBehind('New layer', async () =>
    (await app.text('.device')).includes('then press Add'),
  );
  await app.pressOnScreen('More');
  await app.pressOnScreen('All parts');
  const inMore = await lookBehind('More', async () =>
    (await app.text('.device')).includes('Less often'),
  );
  const inLayers = await lookBehind('Layers', async () =>
    (await app.text('.device .knobs')).includes('How loud'),
  );
  const inLoops = await lookBehind('Kept loops', async () =>
    (await app.text('.device')).includes('Nothing is kept yet'),
  );
  await app.pressOnScreen('Layers');
  await app.pressOnScreen('All parts');
  await app.pressOnScreen('Take out');
  await app.pressOnScreen('Songs');
  const inApart = await lookBehind('Save its layers apart', async () =>
    (await app.text('.device')).includes('A sound file of every layer'),
  );
  await app.pressOnScreen('Main');
  return [
    ...inFind,
    ...inShape,
    ...inMove,
    ...inTheremin,
    ...inDraw,
    ...inEasier,
    ...inGear,
    ...inLooks,
    ...inPads,
    ...inButtons,
    ...inNews,
    ...inLicences,
    ...inMidi,
    ...inShows,
    ...inEffects,
    ...inParts,
    ...inAdded,
    ...inNotes,
    ...inShown,
    ...inNotesMore,
    ...inNewLayer,
    ...inMore,
    ...inLayers,
    ...inLoops,
    ...inApart,
  ];
};

/**
 * Everything on the deck's screen, in parts. Each is a test of its own, so that one more page or family of sounds takes
 * no time from the others.
 */
export const TEXTS = [
  { where: 'every page and every group of sounds', look: lookAtPages },
  { where: 'every family of sounds', look: lookAtFamilies },
  { where: 'every page behind another one', look: lookBehindButtons },
  { where: 'the beat grid with a row', look: lookInGrid },
  { where: 'a beat with short steps', look: lookInBeat },
] as const;

export const expectRoom = async (app: App) => {
  const tooLong = await app.textThatDoesNotFit();
  if (tooLong.length > 0) throw new Error(`these words do not fit: ${tooLong.join(', ')}`);
};
/** The bytes of the sound file of the song that is open. */
export const soundOf = async (app: App) => {
  const { name } = await saveSong(app);
  return readFileSync(join(app.songs, `${name}.wav`));
};
/**
 * Does a change of the song that no button on the screen does for now. The window knows of it after the next one it
 * does itself, such as opening a part.
 */
export const changeSong = (app: App, change: Change) => app.ask<Song>('edit', { change });
/** One button after the other. It begins on Main, because a page goes back there when its button is pressed again. */
const goBy = (app: App, names: readonly string[]) =>
  names.reduce(async (before, name) => {
    await before;
    await app.pressOnScreen(name);
  }, Promise.resolve());
export const openNotes = (app: App) => goBy(app, ['Main', 'Build', 'More', 'Layers', 'Notes']);
/** The steps of the row that is chosen on the grid, or of the pad that was hit when nothing has a row. */
export const openSteps = (app: App) =>
  goBy(app, ['Main', 'Beat grid', 'More', 'Steps of this sound']);
