import type { App } from './app';
import { until } from './until';

const AUDIBLE = 0.02;
const SILENT = 0.0005;
const PAGES = ['Main', 'Beat', 'Songs', 'Settings', 'Help', 'Sounds'];

export const GROUPS = '.device [aria-label="Groups of sounds"] button';
export const SOUNDS = '.device .sounds button';
export const STATUS = '.device [role=status]';
export const STEPS_ON = '[aria-label^="Step "][aria-pressed=true]';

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
  const inGroups = await lookAtAll(await app.texts(GROUPS));
  await app.pressOnScreen('Main');
  return [...onPages, ...inGroups];
};
