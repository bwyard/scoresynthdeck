import type { Deck } from './deck';
import { PIANO } from './parts';
import { baseName, cutOf, friendly, SAMPLE, withCut } from './samples';
import { createNewest, createTurns } from './turns';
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
  /** How many things are done now, or wait for their turn. */
  let count = $state(0);
  const inTurn = createTurns();
  const ask = createNewest();

  const part = $derived(parts()[selected()]);
  const cut = $derived(cutOf(part));
  const sample = $derived(song().samples.find(({ id }) => id === cut?.id));

  const look = async () => {
    own = await deck.own();
  };
  /** Does something that can take a while after what came before it, and says why when it does not work. */
  const doing = async (what: string, then: () => Promise<unknown>) => {
    count += 1;
    try {
      await inTurn(then);
      return true;
    } catch (problem) {
      say(`${what}: ${String(problem)}`);
      return false;
    } finally {
      count -= 1;
    }
  };

  /** Of what was touched quickly, only the last one is read. */
  const openFolder = (path: string) => {
    const isWanted = ask();
    return doing('Not opened', async () => {
      if (!isWanted()) return;
      folder = await deck.folder(path);
      tried = undefined;
    });
  };
  const tryFile = (path: string, name: string) => {
    const isWanted = ask();
    return doing(`${name} can't be used`, async () => {
      if (!isWanted()) return;
      tried = undefined;
      const heard = await deck.tryFile(path);
      if (isWanted()) tried = { ...heard, path, name };
    });
  };
  const change = (changes: readonly (readonly [number, Part])[]) =>
    doing('Not changed', async () => {
      wear(await deck.dress(changes));
    });
  /** Goes on from how the part is when it is the turn of this, so that quick presses all count. */
  const changePart = (next: (part: Part) => Part) => {
    const at = selected();
    return doing('Not changed', async () => {
      const now = parts()[at];
      if (now) wear(await deck.dress([[at, next(now)]]));
    });
  };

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
      return count > 0;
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
      const at = selected();
      return doing('Not taken', async () => {
        wear(await deck.useFile(file.path, name, at));
        await look();
        if (tried === file) tried = undefined;
        say('It is in My samples now');
      });
    },
    use: async (id: number, at: number) => {
      wear(await deck.useSample(id, at));
    },
    change,
    changePart,
    /** Either what it is from now on, or how that follows from what it is. */
    changeCut: (next: Partial<Cut> | ((cut: Cut) => Partial<Cut>)) => {
      const id = cut?.id;
      return changePart((part) => {
        const now = cutOf(part);
        // Another sample is not what somebody changed.
        if (!now || now.id !== id) return part;
        return withCut(part, typeof next === 'function' ? next(now) : next);
      });
    },
    /** Which pads end when the chosen one is hit. */
    toggleStop: (pad: number) => {
      const bit = selected() === PIANO ? NO_PAD : 1 << (pad - 1);
      return bit === NO_PAD
        ? Promise.resolve(false)
        : changePart((now) => ({ ...now, stops: (now.stops ?? 0) ^ bit }));
    },
    rename: (name: string) => {
      const id = cut?.id;
      return doing('Not renamed', async () => {
        if (id === undefined) return;
        wear(await deck.nameSample(id, name));
        await look();
      });
    },
    keepSettings: () => {
      const at = selected();
      return doing('Not kept', async () => {
        await deck.keepSettings(at);
        say('From now on it begins like this');
      });
    },
    takeOff: () => {
      const id = cut?.id;
      return doing('Not taken off', async () => {
        if (id === undefined) return;
        await deck.hideSample(id);
        await look();
        say('Off the list. Its file stays, and songs still play it');
      });
    },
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
