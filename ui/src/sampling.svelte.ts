import type { Deck } from './deck';
import { PIANO } from './parts';
import { baseName, cutOf, friendly, SAMPLE, withCut } from './samples';
import type { Begin } from './types/Begin';
import type { Cut } from './types/Cut';
import type { Dressed } from './types/Dressed';
import type { Folder } from './types/Folder';
import type { OwnSample } from './types/OwnSample';
import type { Part } from './types/Part';
import type { Song } from './types/Song';
import type { Tried } from './types/Tried';

/** What samples have to know about the rest. All but the last two say how it is now. */
type Around = {
  readonly deck: Deck;
  readonly song: () => Song;
  readonly parts: () => readonly Part[];
  readonly selected: () => number;
  readonly say: (message: string) => void;
  /** Goes on with other sounds and the song that has their samples. */
  readonly wear: (dressed: Dressed) => void;
  /** The same for a whole kit. Gives what else the deck says about it. */
  readonly wearKit: (open: () => ReturnType<Deck['openKit']>) => Promise<string | null>;
};

/** A file that somebody touched, and how it sounds. */
type Trying = Tried & { readonly path: string; readonly name: string };

const NO_PAD = -1;

/** Own samples: picking a file, how it plays, and the drum kits. */
export const createSampling = ({ deck, song, parts, selected, say, wear, wearKit }: Around) => {
  let own = $state.raw<readonly OwnSample[]>([]);
  let begins = $state.raw<readonly Begin[]>([]);
  let folder = $state.raw<Folder | undefined>();
  let tried = $state.raw<Trying | undefined>();
  let kits = $state.raw<readonly string[]>([]);
  let isBusy = $state(false);

  const part = $derived(parts()[selected()]);
  const cut = $derived(cutOf(part));
  const sample = $derived(song().samples.find(({ id }) => id === cut?.id));

  const look = async () => {
    own = await deck.own();
  };
  /** Does something that can take a while, one at a time, and says why when it does not work. */
  const doing = async (what: string, then: () => Promise<unknown>) => {
    if (isBusy) return false;
    isBusy = true;
    try {
      await then();
      return true;
    } catch (problem) {
      say(`${what}: ${String(problem)}`);
      return false;
    } finally {
      isBusy = false;
    }
  };

  const openFolder = (path: string) =>
    doing('Not opened', async () => {
      folder = await deck.folder(path);
      tried = undefined;
    });
  const tryFile = (path: string, name: string) =>
    doing(`${name} can't be used`, async () => {
      tried = undefined;
      tried = { ...(await deck.tryFile(path)), path, name };
    });
  const change = (changes: readonly (readonly [number, Part])[]) =>
    doing('Not changed', async () => {
      wear(await deck.dress(changes));
    });
  const changePart = (next: (part: Part) => Part) =>
    part ? change([[selected(), next(part)]]) : Promise.resolve(false);

  return {
    look,
    doing,
    get own() {
      return own;
    },
    get begins() {
      return begins;
    },
    get folder() {
      return folder;
    },
    get tried() {
      return tried;
    },
    get kits() {
      return kits;
    },
    get isBusy() {
      return isBusy;
    },
    /** How the chosen part plays its sample. Nothing when it plays something else. */
    get cut() {
      return cut;
    },
    /** The sample that the chosen part plays. */
    get sample() {
      return sample;
    },
    /** Comes to the page with the files, where somebody was the last time. */
    openFiles: async () => {
      begins = await deck.begins();
      const from = folder?.path ?? begins[0]?.path;
      if (from !== undefined) await openFolder(from);
    },
    openFolder,
    tryFile,
    /** Takes the file that was heard. */
    useTried: async () => {
      const file = tried;
      if (!file) return false;
      const name = baseName(friendly(file.name));
      return doing('Not taken', async () => {
        wear(await deck.useFile(file.path, name, selected()));
        await look();
        tried = undefined;
        say('It is in My samples now');
      });
    },
    use: (id: number) =>
      doing('Not opened', async () => {
        wear(await deck.useSample(id, selected()));
      }),
    change,
    changePart,
    changeCut: (next: Partial<Cut>) => changePart((now) => withCut(now, next)),
    /** Which pads end when the chosen one is hit. */
    toggleStop: (pad: number) => {
      const bit = selected() === PIANO ? NO_PAD : 1 << (pad - 1);
      return bit === NO_PAD
        ? Promise.resolve(false)
        : changePart((now) => ({ ...now, stops: (now.stops ?? 0) ^ bit }));
    },
    rename: (name: string) =>
      doing('Not renamed', async () => {
        if (!cut) return;
        wear(await deck.nameSample(cut.id, name));
        await look();
      }),
    keepSettings: () =>
      doing('Not kept', async () => {
        await deck.keepSettings(selected());
        say('From now on it begins like this');
      }),
    takeOff: () =>
      doing('Not taken off', async () => {
        if (!cut) return;
        await deck.hideSample(cut.id);
        await look();
        say('Off the list. Its file stays, and songs still play it');
      }),
    lookAtKits: async () => {
      kits = await deck.kits();
    },
    openKit: (name: string) =>
      doing('Not opened', async () => {
        const news = await wearKit(() => deck.openKit(name));
        say(news ?? `${name}. Undo brings the old one back`);
      }),
    keepKit: (name: string, replaces: boolean) =>
      doing('Not kept', async () => {
        const kept = await deck.keepKit(name, replaces);
        kits = await deck.kits();
        say(`Kept as ${kept}`);
      }),
    hideKit: (name: string) =>
      doing('Not taken off', async () => {
        await deck.hideKit(name);
        kits = await deck.kits();
        say('Off the list. Its file stays in the folder kits');
      }),
    /** Whether the chosen part plays a sample. */
    get isSample() {
      return part?.sound === SAMPLE;
    },
  };
};

export type Sampling = ReturnType<typeof createSampling>;
