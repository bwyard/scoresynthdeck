import type { Deck } from './deck';
import type { LayerApart } from './types/LayerApart';
import { createNewest } from './turns';
import type { ExportedApart } from './types/ExportedApart';
import type { Song } from './types/Song';

type Around = {
  readonly deck: Pick<Deck, 'layersApart' | 'exportApart' | 'stopApart'>;
  readonly say: (message: string) => void;
  /** After it the song itself is in the list of saved ones too. */
  readonly look: () => Promise<unknown>;
};

export const filesText = (count: number) => `${String(count)} ${count === 1 ? 'file' : 'files'}`;

/** What was made, and what is not in it. */
export const exportedText = ({ folder, files, leftOut }: ExportedApart) => {
  const made = `${filesText(files)} in Music, Synth Deck, in the folder ${folder}.`;
  return leftOut.length > 0 ? `${made} Not heard, so left out: ${leftOut.join('; ')}.` : made;
};

/** Exports every layer as a sound file of its own. */
export const createApart = ({ deck, say, look }: Around) => {
  let isWhole = $state(true);
  let layers = $state.raw<readonly LayerApart[]>([]);
  /** Which file is made now, of how many. */
  let progress = $state.raw<readonly [at: number, of: number] | null>(null);
  let result = $state('');
  const ask = createNewest();

  /** `_song` is the one that is shown, so that whoever asks does it again when that changes. */
  const refresh = async (_song?: Song) => {
    const isWanted = ask();
    const next = await deck.layersApart(isWhole);
    // Somebody may have asked for something else meanwhile.
    if (isWanted()) layers = next;
  };
  const make = async () => {
    progress = [0, layers.filter(({ isOff }) => !isOff).length];
    result = '';
    await deck.exportApart(isWhole).then(
      (exported) => {
        result = exportedText(exported);
        say(`${filesText(exported.files)} ready`);
      },
      (problem: unknown) => {
        say(`No files: ${String(problem)}`);
      },
    );
    progress = null;
    await look();
  };

  return {
    get isWhole() {
      return isWhole;
    },
    get layers() {
      return layers;
    },
    /** How many files there would be. */
    get count() {
      return layers.filter(({ isOff }) => !isOff).length;
    },
    get progress() {
      return progress;
    },
    /** What was made last, in words. */
    get result() {
      return result;
    },
    refresh,
    /** For the whole song, or only for the part that is open. */
    setWhole: (next: boolean) => {
      isWhole = next;
      result = '';
      return refresh();
    },
    /** Begins, or stops when it is at it. */
    toggle: () => {
      if (!progress) return make();
      deck.stopApart();
      say('It stops after this file');
      return undefined;
    },
    reach: (next: readonly [at: number, of: number]) => {
      if (progress) progress = next;
    },
  };
};
