import { once } from 'node:events';
import { execFileSync } from 'node:child_process';
import {
  closeSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  openSync,
  rmSync,
  writeSync,
} from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { openBrowser } from './browser';
import {
  askApp,
  buttonsOnOthers,
  countNotes,
  countPictures,
  findCap,
  findSpot,
  fingerRoom,
  framed,
  keepNews,
  layoutOf,
  type Place,
  readNews,
  setTo,
  sizes,
  textOf,
  textThatDoesNotFit,
  walkWithArrows,
} from './inside';
import { createProcesses, type Processes } from './processes';
import { startSoundCard } from './sound-card';
import { until } from './until';
import { whatStillWorks } from './still';

const ROOT = resolve(import.meta.dirname, '..');
const BUILT = resolve(ROOT, process.env.CARGO_TARGET_DIR ?? 'target', 'release', 'deck-sim');
const HOLD = 60;
/** Of the picture on the 8 inch screen, in millimetres. */
const SCREEN_WIDTH = 172.8;

/** Keeps the window so busy that it does nothing else for a while. */
const beBusy = (milliseconds: number) => {
  const end = Date.now() + milliseconds;
  while (Date.now() < end);
};

type Options = Readonly<{
  width: number;
  height: number;
  /** Only the screen, as on the deck itself. */
  device?: boolean;
  /** Stays on the drawn deck, which the computer opens with. Otherwise it goes on to "More controls". */
  isDrawn?: boolean;
}>;

/** A screen that nobody sees. It says its number when it is ready. */
const startScreen = async (processes: Processes, { width, height }: Options) => {
  const size = `${String(width)}x${String(height)}x24`;
  const display = `:${String(100 + (process.pid % 10_000))}`;
  const screen = processes.start('Xvfb', [display, '-displayfd', '1', '-screen', '0', size]);
  await Promise.race([once(screen.output, 'data'), screen.failed]);
  return display;
};

const checkPlace = () => {
  if (process.platform !== 'linux') throw new Error('This test only runs on Linux');
  if (!existsSync(BUILT)) throw new Error('Build the app first: pnpm tauri build --no-bundle');
};

/** The real app, with a sound card, a screen and a folder that are only there for this test. */
export const createApp = (options: Options) => {
  const processes = createProcesses();
  const folder = mkdtempSync(join(tmpdir(), 'synth-deck-'));
  const songs = join(folder, 'songs');

  const open = async () => {
    checkPlace();
    mkdirSync(songs);
    // The panel with the real keys and buttons sends its messages into this.
    const panel = join(folder, 'panel');
    execFileSync('mkfifo', [panel]);
    const line = openSync(panel, 'r+');
    const { settings, ear, taken, players } = await startSoundCard(processes, folder);
    const environment = {
      ...process.env,
      ...settings,
      DISPLAY: await startScreen(processes, options),
      WAYLAND_DISPLAY: undefined,
      GDK_BACKEND: 'x11',
      NO_AT_BRIDGE: '1',
      LIBGL_ALWAYS_SOFTWARE: '1',
      WEBKIT_DISABLE_DMABUF_RENDERER: '1',
      XDG_DATA_HOME: folder,
      XDG_CACHE_HOME: folder,
      SYNTH_DECK_FOLDER: songs,
      SYNTH_DECK_PANEL: panel,
      SYNTH_DECK_DEVICE: options.device ? '1' : undefined,
    };
    const browser = await openBrowser(processes, BUILT, environment);

    const text = async (selector: string) => (await browser.run(textOf, selector)).join(' ');
    // Until the sounds are there, it does not know yet whether it is on the deck.
    await until(
      async () => /[a-z]/i.test(await text('.screen strong')),
      () => 'the app opens, but shows no sound',
    );

    const spotOf = async (name: string, place: Place, right = 0.5, down = 0.5) => {
      const spot = await browser.run(findSpot, name, place, right, down);
      if ('problem' in spot) throw new Error(spot.problem);
      return spot;
    };
    const press = async (name: string, place: Place = 'window', hold = HOLD) =>
      browser.clickAt(await spotOf(name, place), hold);
    const set = async (name: string, value: string, place: Place = 'window') => {
      const problem = await browser.run(setTo, name, value, place);
      if (problem) throw new Error(problem);
    };
    const capOf = async (name: string, part: number) => {
      const spot = await browser.run(findCap, name, part);
      if ('problem' in spot) throw new Error(spot.problem);
      return spot;
    };
    /** A hand that goes to an end pushes a little too far. One pixel less is not the end on a short slider. */
    const pushedTo = (part: number) => ({ 0: -0.1, 1: 1.1 })[part] ?? part;
    /** Takes the cap of a drawn slider with the mouse, and moves it. Both places go from 0 to 1. */
    const drag = async (name: string, from: number, to: number) => {
      await browser.holdAt(await capOf(name, from));
      await browser.slideTo(await capOf(name, (from + to) / 2));
      await browser.slideTo(await capOf(name, pushedTo(to)));
      await browser.letGo();
    };
    if (!options.device && !options.isDrawn) await press('More controls');
    return {
      songs,
      ear,
      press,
      pressOnScreen: (name: string) => press(name, 'screen'),
      set,
      drag,
      setOnScreen: (name: string, value: string) => set(name, value, 'screen'),
      /** Keeps a button around the screen down, until `letGo`. */
      hold: async (name: string) => browser.holdAt(await spotOf(name, 'window')),
      /** Puts a finger on a button of the screen, and leaves it there. */
      holdOnScreen: async (name: string, right: number, down: number) =>
        browser.holdAt(await spotOf(name, 'screen', right, down)),
      slideOnScreen: async (name: string, right: number, down: number) =>
        browser.slideTo(await spotOf(name, 'screen', right, down)),
      /** Sends what the real panel sends when somebody touches it. */
      touch: (...message: readonly [number, number, number]) =>
        writeSync(line, Uint8Array.from(message)),
      /** Lets the window hang, and is over when it goes on. */
      hang: (milliseconds: number) => browser.run(beBusy, milliseconds),
      /** For what no button does yet: sends it to the app from its window, and gives the answer. */
      ask: async <Answer = unknown>(
        command: string,
        details: Readonly<Record<string, unknown>> = {},
      ) => (await browser.ask(askApp, command, details)) as Answer,
      countNotes: () => browser.run(countNotes),
      picturesIn: async (milliseconds: number) =>
        (await browser.ask(countPictures, milliseconds)) as number,
      letGo: browser.letGo,
      resize: browser.resize,
      sizes: () => browser.run(sizes),
      texts: (selector: string) => browser.run(textOf, selector),
      text,
      layoutOf: (selector: string) => browser.run(layoutOf, selector),
      textThatDoesNotFit: () => browser.run(textThatDoesNotFit),
      /** For a test that waits in vain: which part of the way from the deck to the window stands still. */
      whatStillWorks: () =>
        whatStillWorks({
          keepNews: () => browser.run(keepNews),
          readNews: () => browser.run(readNews),
          complaints: browser.complaints,
          taken,
          players,
        }),
      buttonsOnOthers: () => browser.run(buttonsOnOthers),
      framed: async () => (await browser.run(framed)).join(' and '),
      walkWithArrows: () => browser.run(walkWithArrows),
      /** Of a button on the 8 inch screen: how wide and how high, in millimetres. */
      fingerRoom: (name: string) => browser.run(fingerRoom, name, SCREEN_WIDTH),
      /** What a second copy of the app says when somebody starts it now. */
      startAgain: async () => {
        const second = await openBrowser(processes, BUILT, environment);
        const said = async () => (await second.run(textOf, 'body')).join(' ');
        await until(
          async () => (await said()) !== '',
          () => 'the second copy says nothing',
        );
        const all = await said();
        await second.close();
        return all;
      },
      closeWindow: async () => {
        closeSync(line);
        await browser.close();
      },
    };
  };

  return {
    open,
    close: async (app: Awaited<ReturnType<typeof open>> | undefined) => {
      try {
        await app?.closeWindow();
      } finally {
        await processes.stopAll();
        rmSync(folder, { recursive: true, force: true, maxRetries: 5 });
      }
    },
  };
};

export type App = Awaited<ReturnType<ReturnType<typeof createApp>['open']>>;
