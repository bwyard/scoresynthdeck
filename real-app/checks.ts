import type { App } from './app';
import { until } from './until';

const AUDIBLE = 0.02;
const SILENT = 0.0005;
const PAGES = ['Main', 'Beat', 'Songs', 'Settings', 'Help', 'Sounds'];

export const GROUPS = '.device [aria-label="Groups of sounds"] button';
export const SOUNDS = '.device :not(nav) > [data-scrolls] button';
export const SAVED = '.songs [data-scrolls] button';
const FIND = 'Find a sound';
export const STATUS = '.device [role=status]';
/** On the screen, where every step has a button too. */
export const STEPS_ON = '.device [aria-label^="Step "][aria-pressed=true]';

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

/** Opens every page of the deck's screen and every group of sounds, and gives what does not fit. */
export const textThatDoesNotFit = async (app: App) => {
  const lookAt = async (name: string) => {
    await app.pressOnScreen(name);
    await until(
      async () => (await app.texts('.device nav [aria-current]')).includes(name),
      () => `the page ${name} does not open`,
    );
    return (await app.textThatDoesNotFit()).map((mistake) => `${name}: ${mistake}`);
  };
  /** One after the other, because there is only one window. */
  const lookAtAll = (names: readonly string[]) =>
    names.reduce<Promise<readonly string[]>>(
      async (before, name) => [...(await before), ...(await lookAt(name))],
      Promise.resolve([]),
    );
  const onPages = await lookAtAll(PAGES);
  const groups = (await app.texts(GROUPS)).filter((name) => name !== FIND);
  const inGroups = await lookAtAll(groups);
  const lookBehind = async (name: string, isOpen: () => Promise<boolean>) => {
    await app.pressOnScreen(name);
    await until(isOpen, () => `${name} does not open`);
    return (await app.textThatDoesNotFit()).map((mistake) => `${name}: ${mistake}`);
  };
  const inFind = await lookBehind(FIND, async () => (await app.texts(GROUPS)).length === 0);
  await app.pressOnScreen('Main');
  const inShape = await lookBehind('Shape', async () =>
    (await app.text('.device .knobs')).startsWith('Start'),
  );
  const inMove = await lookBehind('Shape', async () =>
    (await app.text('.device .knobs')).includes('How much'),
  );
  await app.pressOnScreen('Move');
  const inTheremin = await lookBehind('Theremin', async () =>
    (await app.text('.device')).includes('right is higher'),
  );
  await app.pressOnScreen('Main');
  return [...onPages, ...inGroups, ...inFind, ...inShape, ...inMove, ...inTheremin];
};
